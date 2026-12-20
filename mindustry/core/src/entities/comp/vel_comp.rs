// port of: Mindustry-160.8/core/src/mindustry/entities/comp/VelComp.java

use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::entities::entity_collisions::SolidPred;
use crate::gen_::*;
use crate::vars::Vars;

#[implements(Posc)]
#[component]
pub struct VelComp {
    #[sync_local]
    #[init(Vec2::new(0.0, 0.0))]
    vel: Vec2,
    #[transient]
    drag: f32,
}

impl VelComp {
    /// velocity needs to be called first, as it affects delta and lastPosition
    /// `update()`
    #[method_priority(-1)]
    pub fn update<E: Velc + ?Sized>(this: &E) {
        // do not update velocity on the client at all, unless it's non-interpolated
        // velocity conflicts with interpolation.
        if !Vars::net().client() || this.is_local() {
            let px = this.x();
            let py = this.y();
            let (vx, vy) = {
                let vel = this.vel();
                (vel.x, vel.y)
            };
            let d = Time::get().delta;
            this.move_xy(vx * d, vy * d);
            let mut vel = this.vel();
            if Mathf::equal(px, this.x()) {
                vel.x = 0.0;
            }
            if Mathf::equal(py, this.y()) {
                vel.y = 0.0;
            }

            vel.scl(java_fmax(1.0 - this.drag() * Time::get().delta, 0.0));
        }
    }

    /// @return function to use for check solid state. if null, no checking is done.
    /// `solidity()`
    pub fn solidity<E: Velc + ?Sized>(_this: &E) -> Option<SolidPred> {
        None
    }

    /// `ignoreSolids()`
    pub fn ignore_solids<E: Velc + ?Sized>(_this: &E) -> bool {
        false
    }

    /// @return whether this entity can move through a location
    /// `canPass(int tileX, int tileY)`
    pub fn can_pass<E: Velc + ?Sized>(this: &E, tile_x: i32, tile_y: i32) -> bool {
        match this.solidity() {
            None => true,
            Some(s) => !s(tile_x, tile_y),
        }
    }

    /// @return whether this entity can exist on its current location
    /// `canPassOn()`
    pub fn can_pass_on<E: Velc + ?Sized>(this: &E) -> bool {
        this.can_pass(this.tile_x(), this.tile_y())
    }

    /// `moving()`
    pub fn moving<E: Velc + ?Sized>(this: &E) -> bool {
        !this.vel().is_zero_margin(0.01)
    }

    /// `move(Vec2 v)`
    pub fn move_vec<E: Velc + ?Sized>(this: &E, v: Vec2) {
        this.move_xy(v.x, v.y);
    }

    /// `move(float cx, float cy)`
    pub fn move_xy<E: Velc + Hitboxc + ?Sized>(this: &E, cx: f32, cy: f32) {
        match this.solidity() {
            Some(check) => Vars::collisions().move_pred(this.as_hitboxc().unwrap_or_else(|| panic!("ClassCastException: not a Hitboxc")), cx, cy, &*check),
            None => {
                this.set_x(this.x() + cx);
                this.set_y(this.y() + cy);
            }
        }
    }

    /// `velAddNet(Vec2 v)`
    pub fn vel_add_net<E: Velc + ?Sized>(this: &E, v: Vec2) {
        this.vel_add_net_xy(v.x, v.y);
    }

    /// `velAddNet(float vx, float vy)`
    pub fn vel_add_net_xy<E: Velc + ?Sized>(this: &E, vx: f32, vy: f32) {
        this.vel().add_xy(vx, vy);
        if this.is_remote() {
            this.set_x(this.x() + vx);
            this.set_y(this.y() + vy);
        }
    }
}
