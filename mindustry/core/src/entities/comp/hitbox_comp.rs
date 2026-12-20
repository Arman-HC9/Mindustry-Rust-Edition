// port of: Mindustry-160.8/core/src/mindustry/entities/comp/HitboxComp.java

use std::rc::Rc;

use arc_core::math::geom::quad_tree::QuadTree;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::{java_fmin, Mathf};
use mindustry_attrs::*;

use crate::gen_::*;

/// A quad tree of any kind of hitbox entities, as `getCollisions` receives it (the trees of the teams hold units).
pub trait HitboxTree {
    /// `intersect(Rect toCheck, Seq<T> out)`
    fn intersect_rect(&self, to_check: &Rect, out: &mut arc_core::struct_::seq::Seq<Rc<dyn Hitboxc>>);
}

impl HitboxTree for QuadTree<Rc<dyn Hitboxc>> {
    fn intersect_rect(&self, to_check: &Rect, out: &mut arc_core::struct_::seq::Seq<Rc<dyn Hitboxc>>) {
        QuadTree::intersect_rect(self, to_check, out)
    }
}

impl HitboxTree for QuadTree<Rc<dyn Unitc>> {
    fn intersect_rect(&self, to_check: &Rect, out: &mut arc_core::struct_::seq::Seq<Rc<dyn Hitboxc>>) {
        self.intersect_rect_each(to_check, &mut |u| {
            out.add(u.clone() as Rc<dyn Hitboxc>);
        });
    }
}

/// `Cons<QuadTree>`
pub type QuadTreeCons = Rc<dyn Fn(&dyn HitboxTree)>;

#[implements(Posc, crate::entities::sized::Sized_, arc_core::math::geom::quad_tree::QuadTreeObject)]
#[component]
pub struct HitboxComp {
    #[transient]
    last_x: f32,
    #[transient]
    last_y: f32,
    #[transient]
    delta_x: f32,
    #[transient]
    delta_y: f32,
    /// getter `hit_size_field()`: `hitSize()` is the method of `Sized`
    #[transient]
    #[getter(hit_size_field)]
    hit_size: f32,
}

impl HitboxComp {
    /// `update()`
    pub fn update<E: Hitboxc + ?Sized>(_this: &E) {}

    /// `add()`
    pub fn add<E: Hitboxc + ?Sized>(this: &E) {
        this.update_last_position();
    }

    /// `afterRead()`
    pub fn after_read<E: Hitboxc + ?Sized>(this: &E) {
        this.update_last_position();
    }

    /// `hitSize()`
    #[iface(crate::entities::sized::Sized_)]
    pub fn hit_size<E: Hitboxc + ?Sized>(this: &E) -> f32 {
        this.hit_size_field()
    }

    /// `getCollisions(Cons<QuadTree> consumer)`
    pub fn get_collisions<E: Hitboxc + ?Sized>(_this: &E, _consumer: QuadTreeCons) {}

    /// `updateLastPosition()`
    pub fn update_last_position<E: Hitboxc + ?Sized>(this: &E) {
        this.set_delta_x(this.x() - this.last_x());
        this.set_delta_y(this.y() - this.last_y());
        this.set_last_x(this.x());
        this.set_last_y(this.y());
    }

    /// `collision(Hitboxc other, float x, float y)`
    pub fn collision<E: Hitboxc + ?Sized>(_this: &E, _other: &dyn Hitboxc, _x: f32, _y: f32) {}

    /// `deltaLen()`
    pub fn delta_len<E: Hitboxc + ?Sized>(this: &E) -> f32 {
        Mathf::len(this.delta_x(), this.delta_y())
    }

    /// `deltaAngle()`
    pub fn delta_angle<E: Hitboxc + ?Sized>(this: &E) -> f32 {
        Mathf::angle(this.delta_x(), this.delta_y())
    }

    /// `collides(Hitboxc other)`
    pub fn collides<E: Hitboxc + ?Sized>(_this: &E, _other: &dyn Hitboxc) -> bool {
        true
    }

    /// `hitbox(Rect rect)`
    #[iface(arc_core::math::geom::quad_tree::QuadTreeObject)]
    pub fn hitbox<E: Hitboxc + ?Sized>(this: &E, rect: &mut Rect) {
        rect.set_centered_wh(this.x(), this.y(), this.hit_size_field(), this.hit_size_field());
    }

    /// `hitboxTile(Rect rect)`
    pub fn hitbox_tile<E: Hitboxc + ?Sized>(this: &E, rect: &mut Rect) {
        // tile hitboxes are never bigger than a tile, otherwise units get stuck
        let size = java_fmin(this.hit_size_field() * 0.66, 7.8);
        // TODO: better / more accurate version is
        // float size = hitSize * 0.85f;
        // - for tanks?
        rect.set_centered_wh(this.x(), this.y(), size, size);
    }
}
