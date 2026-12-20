// port of: Mindustry-160.8/core/src/mindustry/entities/comp/WaterMoveComp.java

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::entities::entity_collisions::{EntityCollisions, SolidPred};
use crate::gen_::*;
use crate::graphics::layer::Layer;
use crate::graphics::trail::Trail;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;

/// `Blocks.water.mapColor`
pub fn water_map_color() -> Color {
    let c: &'static dyn crate::world::block::BlockT = Blocks::water();
    c.map_color.get()
}

#[implements(Posc, Velc, Hitboxc, Unitc)]
#[component]
pub struct WaterMoveComp {
    #[transient]
    #[init(Trail::new(1))]
    tleft: Trail,
    #[transient]
    #[init(Trail::new(1))]
    tright: Trail,
    #[transient]
    #[init({ let mut c = crate::entities::comp::water_move_comp::water_map_color(); c.mul_f(1.5); c })]
    trail_color: Color,
}

impl WaterMoveComp {
    /// `update()`
    pub fn update<E: Unitc + WaterMovec + ?Sized>(this: &E) {
        let flying = this.is_flying();
        let ty = this.type_();
        for i in 0..2 {
            let sign = if i == 0 { -1.0 } else { 1.0 };
            let rotation = this.rotation();
            let cx = Angles::trnsx_xy(rotation - 90.0, ty.wave_trail_x.get() * sign, ty.wave_trail_y.get()) + this.x();
            let cy = Angles::trnsy_xy(rotation - 90.0, ty.wave_trail_x.get() * sign, ty.wave_trail_y.get()) + this.y();
            let width = if Vars::world().floor_world(cx, cy).is_liquid.get() && !flying { 1.0 } else { 0.0 };
            let mut t = if i == 0 { this.tleft() } else { this.tright() };
            t.length = ty.trail_length.get();
            t.update_width(cx, cy, width);
        }
    }

    /// `add()`
    pub fn add<E: WaterMovec + ?Sized>(this: &E) {
        this.tleft().clear();
        this.tright().clear();
    }

    /// `draw()`
    pub fn draw<E: Unitc + WaterMovec + ?Sized>(this: &E) {
        // TODO: move to UnitType
        let z = Draw::get_z();

        Draw::z(Layer::debris);

        let floor = match this.tile_on() {
            None => Floor::of_block(Blocks::air()),
            Some(t) => t.floor(),
        };
        // `Tmp.c1`
        let mut color = if floor.map_color.get() == Color::black { water_map_color() } else { floor.map_color.get() };
        color.mul_f(1.5);
        this.trail_color().lerp(&color, Mathf::clamp(Time::get().delta * 0.04, 0.0, 1.0));

        let trail_color = *this.trail_color();
        let scl = this.type_().trail_scl.get();
        this.tleft().draw(&trail_color, scl);
        this.tright().draw(&trail_color, scl);

        Draw::z(z);
    }

    /// `solidity()`
    #[replace]
    pub fn solidity<E: Unitc + ?Sized>(this: &E) -> Option<SolidPred> {
        if this.is_flying() || this.ignore_solids() { None } else { Some(Rc::new(EntityCollisions::water_solid)) }
    }

    /// `onSolid()`
    #[replace]
    pub fn on_solid<E: Unitc + ?Sized>(this: &E) -> bool {
        EntityCollisions::water_solid(this.tile_x(), this.tile_y())
    }

    /// `floorSpeedMultiplier()`
    #[replace]
    pub fn floor_speed_multiplier<E: Unitc + ?Sized>(this: &E) -> f32 {
        let on = if this.is_flying() { Floor::of_block(Blocks::air()) } else { this.floor_on() };
        (if on.shallow.get() { 1.0 } else { 1.3 }) * this.speed_multiplier()
    }

    /// `onLiquid()`
    pub fn on_liquid<E: Unitc + ?Sized>(this: &E) -> bool {
        this.tile_on().is_some_and(|t| t.floor().is_liquid.get())
    }
}
