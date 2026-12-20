// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PhysicsComp.java

use arc_core::math::geom::vec2::Vec2;
use mindustry_attrs::*;

use crate::gen_::*;

/// Affected by physics.
/// Will bounce off of other objects that are at similar elevations.
/// Has mass.
#[implements(Velc, Hitboxc)]
#[component]
pub struct PhysicsComp {
    #[transient]
    has_physics_ref: bool,
}

impl PhysicsComp {
    /// mass is simply the area of this object
    /// `mass()`
    pub fn mass<E: Physicsc + ?Sized>(this: &E) -> f32 {
        let hit_size = this.hit_size_field();
        hit_size * hit_size * arc_core::math::mathf::pi
    }

    /// `impulse(float x, float y)`
    pub fn impulse<E: Physicsc + ?Sized>(this: &E, x: f32, y: f32) {
        let mass = this.mass();
        this.vel().add_xy(x / mass, y / mass);
    }

    /// `impulse(Vec2 v)`
    pub fn impulse_vec<E: Physicsc + ?Sized>(this: &E, v: Vec2) {
        this.impulse(v.x, v.y);
    }

    /// `impulseNet(Vec2 v)`
    pub fn impulse_net<E: Physicsc + ?Sized>(this: &E, v: Vec2) {
        this.impulse(v.x, v.y);

        // manually move units to simulate velocity for remote players
        if this.is_remote() {
            let mass = this.mass();
            this.move_xy(v.x / mass, v.y / mass);
        }
    }
}
