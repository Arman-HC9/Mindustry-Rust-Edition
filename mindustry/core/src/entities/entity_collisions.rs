// port of: Mindustry-160.8/core/src/mindustry/entities/EntityCollisions.java

//! Port notes: the scratch rectangles and vectors of the Java instance are fields behind `RefCell`s; `collide` and
//! `updatePhysics` take the group's entities as `Rc<T>` with `T: Hitboxc + ?Sized`. `SolidPred` is a closure.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::rt::java::math_round_f;
use arc_core::struct_::seq::Seq;

use crate::entities::entity_group::EntityGroup;
use crate::gen_::Hitboxc;
use crate::vars::Vars;

/// `SolidPred`: `boolean solid(int x, int y)`
pub type SolidPred = Rc<dyn Fn(i32, i32) -> bool>;

// move in 1-unit chunks (can this be made more efficient?)
const SEG: f32 = 1.0;
const MAX_DELTA: f32 = 1000.0;

struct Scratch {
    // tile collisions
    vector: Vec2,
    l1: Vec2,
    r1: Rect,
    r2: Rect,
    tmp: Rect,
}

/// `EntityCollisions`
pub struct EntityCollisions {
    s: RefCell<Scratch>,
    // entity collisions
    arr_out: RefCell<Seq<Rc<dyn Hitboxc>>>,
}

impl Default for EntityCollisions {
    fn default() -> Self {
        Self::new()
    }
}

impl EntityCollisions {
    pub fn new() -> EntityCollisions {
        EntityCollisions {
            s: RefCell::new(Scratch { vector: Vec2::default(), l1: Vec2::default(), r1: Rect::default(), r2: Rect::default(), tmp: Rect::default() }),
            arr_out: RefCell::new(Seq::new()),
        }
    }

    /// `moveCheck(Hitboxc entity, float deltax, float deltay, SolidPred solidCheck)`
    pub fn move_check(&self, entity: &dyn Hitboxc, deltax: f32, deltay: f32, solid_check: &dyn Fn(i32, i32) -> bool) {
        if !solid_check(entity.tile_x(), entity.tile_y()) {
            self.move_pred(entity, deltax, deltay, solid_check);
        }
    }

    /// `move(Hitboxc entity, float deltax, float deltay)`
    pub fn move_(&self, entity: &dyn Hitboxc, deltax: f32, deltay: f32) {
        self.move_pred(entity, deltax, deltay, &Self::solid);
    }

    /// `move(Hitboxc entity, float deltax, float deltay, SolidPred solidCheck)`
    pub fn move_pred(&self, entity: &dyn Hitboxc, mut deltax: f32, mut deltay: f32, solid_check: &dyn Fn(i32, i32) -> bool) {
        // check for NaN
        #[allow(clippy::eq_op)]
        if (deltax.abs() < 0.0001 && deltay.abs() < 0.0001) || deltax != deltax || deltay != deltay {
            return;
        }

        deltax = Mathf::clamp(deltax, -MAX_DELTA, MAX_DELTA);
        deltay = Mathf::clamp(deltay, -MAX_DELTA, MAX_DELTA);

        let mut movedx = false;
        let r = {
            let mut s = self.s.borrow_mut();
            entity.hitbox_tile(&mut s.r1);
            math_round_f(s.r1.width / Vars::tilesize as f32).max(1)
        };

        while deltax.abs() > 0.0 || !movedx {
            movedx = true;
            self.move_delta(entity, java_fmin(deltax.abs(), SEG) * Mathf::sign(deltax) as f32, 0.0, r, true, solid_check);

            if deltax.abs() >= SEG {
                deltax -= SEG * Mathf::sign(deltax) as f32;
            } else {
                deltax = 0.0;
            }
        }

        let mut movedy = false;

        while deltay.abs() > 0.0 || !movedy {
            movedy = true;
            self.move_delta(entity, 0.0, java_fmin(deltay.abs(), SEG) * Mathf::sign(deltay) as f32, r, false, solid_check);

            if deltay.abs() >= SEG {
                deltay -= SEG * Mathf::sign(deltay) as f32;
            } else {
                deltay = 0.0;
            }
        }
    }

    /// `moveDelta(Hitboxc entity, float deltax, float deltay, int r, boolean x, SolidPred solidCheck)`
    pub fn move_delta(&self, entity: &dyn Hitboxc, deltax: f32, deltay: f32, r: i32, x: bool, solid_check: &dyn Fn(i32, i32) -> bool) {
        let ts = Vars::tilesize as f32;
        let (dx_total, dy_total) = {
            let mut s = self.s.borrow_mut();
            let s = &mut *s;
            entity.hitbox_tile(&mut s.r1);
            entity.hitbox_tile(&mut s.r2);
            s.r1.x += deltax;
            s.r1.y += deltay;

            let tilex = math_round_f((s.r1.x + s.r1.width / 2.0) / ts);
            let tiley = math_round_f((s.r1.y + s.r1.height / 2.0) / ts);

            for dx in -r..=r {
                for dy in -r..=r {
                    let wx = dx + tilex;
                    let wy = dy + tiley;
                    if solid_check(wx, wy) {
                        s.tmp.set_size_xy(ts).set_center(wx as f32 * ts, wy as f32 * ts);

                        if s.tmp.overlaps(&s.r1) {
                            let v = Geometry::overlap(&s.r1, &s.tmp, x);
                            s.r1.x += v.x;
                            s.r1.y += v.y;
                        }
                    }
                }
            }
            (s.r1.x - s.r2.x, s.r1.y - s.r2.y)
        };

        entity.trns(dx_total, dy_total);
    }

    /// `overlapsTile(Rect rect, @Nullable SolidPred solidChecker)`
    pub fn overlaps_tile(&self, rect: &Rect, solid_checker: Option<&dyn Fn(i32, i32) -> bool>) -> bool {
        let Some(solid_checker) = solid_checker else {
            return false;
        };
        let ts = Vars::tilesize as f32;
        let mut s = self.s.borrow_mut();
        let s = &mut *s;

        rect.get_center(&mut s.vector);
        // (the Java code uses r1, the last moved hitbox, for the radius)
        let r = math_round_f(s.r1.width / ts).max(1);

        // assumes tiles are centered
        let tilex = math_round_f(s.vector.x / ts);
        let tiley = math_round_f(s.vector.y / ts);

        for dx in -r..=r {
            for dy in -r..=r {
                let wx = dx + tilex;
                let wy = dy + tiley;
                if solid_checker(wx, wy) && s.r2.set_centered(wx as f32 * ts, wy as f32 * ts, ts).overlaps(rect) {
                    return true;
                }
            }
        }
        false
    }

    /// `updatePhysics(EntityGroup<T> group)`
    pub fn update_physics<T: Hitboxc + ?Sized + 'static>(&self, group: &EntityGroup<T>)
    where
        Rc<T>: Clone,
    {
        {
            let seq = group.raw_seq().clone();
            group.tree().fill(&seq);
        }

        group.each(|e| e.update_last_position());
    }

    /// `legsSolid(int x, int y)`
    pub fn legs_solid(x: i32, y: i32) -> bool {
        Vars::world().tile(x, y).is_none_or(|tile| tile.leg_solid())
    }

    /// `waterSolid(int x, int y)`
    pub fn water_solid(x: i32, y: i32) -> bool {
        Vars::world().tile(x, y).is_none_or(|tile| tile.solid() || !tile.floor().is_liquid.get())
    }

    /// `solid(int x, int y)`
    pub fn solid(x: i32, y: i32) -> bool {
        Vars::world().tile(x, y).is_none_or(|tile| tile.solid())
    }

    fn check_collide(&self, a: &dyn Hitboxc, b: &dyn Hitboxc) {
        let (collide, lx, ly) = {
            let mut s = self.s.borrow_mut();
            let s = &mut *s;
            a.hitbox(&mut s.r1);
            b.hitbox(&mut s.r2);

            s.r1.x += a.last_x() - a.get_x();
            s.r1.y += a.last_y() - a.get_y();
            s.r2.x += b.last_x() - b.get_x();
            s.r2.y += b.last_y() - b.get_y();

            let vax = a.get_x() - a.last_x();
            let vay = a.get_y() - a.last_y();
            let vbx = b.get_x() - b.last_x();
            let vby = b.get_y() - b.last_y();

            let same = std::ptr::addr_eq(a as *const dyn Hitboxc, b as *const dyn Hitboxc);
            if !same && a.collides(b) && b.collides(a) {
                s.l1.set_xy(a.get_x(), a.get_y());
                let (r1, r2) = (s.r1, s.r2);
                let collide = r1.overlaps(&r2)
                    || Self::collide(r1.x, r1.y, r1.width, r1.height, vax, vay, r2.x, r2.y, r2.width, r2.height, vbx, vby, &mut s.l1);
                (collide, s.l1.x, s.l1.y)
            } else {
                (false, 0.0, 0.0)
            }
        };
        if collide {
            a.collision(b, lx, ly);
            b.collision(a, lx, ly);
        }
    }

    /// `collide(float x1, float y1, float w1, float h1, float vx1, float vy1, float x2, float y2, float w2, float h2, float vx2, float vy2, Vec2 out)`
    #[allow(clippy::too_many_arguments)]
    pub fn collide(x1: f32, y1: f32, w1: f32, h1: f32, mut vx1: f32, mut vy1: f32, x2: f32, y2: f32, w2: f32, h2: f32, vx2: f32, vy2: f32, out: &mut Vec2) -> bool {
        let px = vx1;
        let py = vy1;

        vx1 -= vx2;
        vy1 -= vy2;

        let (x_inv_entry, x_inv_exit) = if vx1 > 0.0 { (x2 - (x1 + w1), (x2 + w2) - x1) } else { ((x2 + w2) - x1, x2 - (x1 + w1)) };
        let (y_inv_entry, y_inv_exit) = if vy1 > 0.0 { (y2 - (y1 + h1), (y2 + h2) - y1) } else { ((y2 + h2) - y1, y2 - (y1 + h1)) };

        let x_entry = x_inv_entry / vx1;
        let x_exit = x_inv_exit / vx1;
        let y_entry = y_inv_entry / vy1;
        let y_exit = y_inv_exit / vy1;

        let entry_time = java_fmax(x_entry, y_entry);
        let exit_time = java_fmin(x_exit, y_exit);

        if entry_time > exit_time || x_exit < 0.0 || y_exit < 0.0 || x_entry > 1.0 || y_entry > 1.0 {
            false
        } else {
            let dx = x1 + w1 / 2.0 + px * entry_time;
            let dy = y1 + h1 / 2.0 + py * entry_time;

            out.set_xy(dx, dy);

            true
        }
    }

    /// `collide(EntityGroup<T> groupa)`
    pub fn collide_group<T: Hitboxc + ?Sized + 'static>(&self, groupa: &EntityGroup<T>) {
        groupa.each(|e| self.update_collision(e.as_hitboxc().expect("hitbox entity")));
    }

    fn update_collision(&self, solid: &dyn Hitboxc) {
        let r2 = {
            let mut s = self.s.borrow_mut();
            let s = &mut *s;
            solid.hitbox(&mut s.r1);
            s.r1.x += solid.last_x() - solid.get_x();
            s.r1.y += solid.last_y() - solid.get_y();

            solid.hitbox(&mut s.r2);
            let r1 = s.r1;
            s.r2.merge(&r1);
            s.r2
        };

        self.arr_out.borrow_mut().clear();

        // get all targets based on what entity wants to collide with
        let arr_out = Rc::new(RefCell::new(Seq::<Rc<dyn Hitboxc>>::new()));
        {
            let out = arr_out.clone();
            solid.get_collisions(Rc::new(move |tree| crate::entities::comp::hitbox_comp::HitboxTree::intersect_rect(tree, &r2, &mut out.borrow_mut())));
        }
        let items: Vec<Rc<dyn Hitboxc>> = arr_out.borrow().iter().cloned().collect();
        *self.arr_out.borrow_mut() = arr_out.borrow().clone();

        for sc in items {
            let overlaps = {
                let mut s = self.s.borrow_mut();
                let s = &mut *s;
                sc.hitbox(&mut s.r1);
                // the shared r2, overwritten by checkCollide like in Java
                s.r2.overlaps(&s.r1)
            };
            if overlaps {
                self.check_collide(solid, &*sc);
                // break out of loop when this object hits something
                if !solid.is_added() {
                    return;
                }
            }
        }
    }
}
