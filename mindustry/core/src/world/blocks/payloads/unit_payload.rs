// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/UnitPayload.java

// PORT-INCOMPLETE: the warning icon of the overlay (`Icon.warning`, Fonts); the assembler requirements of `UnitType.getRequirements`.

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::io::writes::Writes;

use crate::core::world::World;
use crate::ctype::unlockable_content::UnlockableT;
use crate::entities::units_class::Units;
use crate::game::event_type::UnitUnloadEvent;
use crate::gen_::{Buildingc, Unitc};
use crate::type_::item_stack::ItemStack;
use crate::vars::Vars;
use arc_core::math::mathf::java_fmax;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use crate::world::blocks::payloads::payload::{payloadUnit, Payload};

/// `UnitPayload`
pub struct UnitPayload {
    pub unit: Rc<dyn Unitc>,
    pub overlay_time: Cell<f32>,
    pub overlay_region: std::cell::RefCell<Option<TextureRegion>>,
}

impl UnitPayload {
    /// `UnitPayload.overlayDuration`
    pub const overlayDuration: f32 = 40.0;

    /// `UnitPayload(Unit unit)`
    pub fn new(unit: Rc<dyn Unitc>) -> UnitPayload {
        UnitPayload { unit, overlay_time: Cell::new(0.0), overlay_region: std::cell::RefCell::new(None) }
    }

    /// Flashes a red overlay region.
    /// `showOverlay(TextureRegion icon)`
    pub fn show_overlay(&self, icon: TextureRegion) {
        *self.overlay_region.borrow_mut() = Some(icon);
        self.overlay_time.set(1.0);
    }
}

impl Position for UnitPayload {
    fn get_x(&self) -> f32 {
        self.x()
    }

    fn get_y(&self) -> f32 {
        self.y()
    }
}

impl Payload for UnitPayload {
    fn set(&self, x: f32, y: f32, rotation: f32) {
        self.unit.set(x, y);
        self.unit.set_rotation(rotation);
    }

    fn draw(&self) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::color::Color;
        use arc_core::util::time::Time;
        use crate::graphics::layer::Layer;
        // TODO should not happen
        let utype = self.unit.type_();

        let e = self.unit.elevation();
        self.unit.set_elevation(0.0);
        Draw::scl_xy(1.0, 1.0);
        utype.draw(&*self.unit);
        self.unit.set_elevation(e);

        // draw warning
        if self.overlay_time.get() > 0.0 {
            let z = Draw::get_z();
            Draw::z(Layer::groundUnit + 1.0);
            let region = self.overlay_region.borrow().clone().or_else(|| crate::gen_::Icon::warning().as_texture_region_drawable().and_then(|d| d.get_region()));
            if let Some(region) = region.as_ref() {
                Draw::color_c(&Color::scarlet);
                Draw::alpha(0.8 * arc_core::math::interp::exp5Out.apply(self.overlay_time.get()));

                let size = 8.0;
                Draw::rect_wh(region, self.unit.x(), self.unit.y(), size, size);

                Draw::reset();
            }

            self.overlay_time.set(java_fmax(self.overlay_time.get() - Time::get().delta / Self::overlayDuration, 0.0));
            Draw::z(z);
        }
    }

    fn drawShadow(&self, alpha: f32) {
        self.unit.type_().draw_soft_shadow_alpha(&*self.unit, alpha);
    }

    fn size(&self) -> f32 {
        self.unit.hit_size()
    }

    fn x(&self) -> f32 {
        self.unit.x()
    }

    fn y(&self) -> f32 {
        self.unit.y()
    }

    fn rotation(&self) -> f32 {
        self.unit.rotation()
    }

    fn requirements(&self) -> Vec<ItemStack> {
        crate::type_::unit_type::UnitType::of(self.unit.type_()).get_total_requirements()
    }

    fn build_time(&self) -> f32 {
        crate::type_::unit_type::UnitType::of(self.unit.type_()).get_build_time()
    }

    fn content_equals(&self, other: &dyn Payload) -> bool {
        other.as_any().downcast_ref::<UnitPayload>().is_some_and(|up| std::ptr::addr_eq(up.unit.type_() as *const _, self.unit.type_() as *const _))
    }

    fn update(&self, unit_holder: Option<&Rc<dyn Unitc>>, building_holder: Option<&Rc<dyn Buildingc>>) {
        self.unit.type_().update_payload(&self.unit, unit_holder, building_holder);
    }

    fn dump(&self) -> bool {
        // TODO check for dumping when overlapping units?
        if !Units::can_create(self.unit.team(), self.unit.type_()) {
            self.overlay_time.set(1.0);
            *self.overlay_region.borrow_mut() = None;
            return false;
        }

        // check if unit can be dumped here
        if let Some(solid) = self.unit.solidity() {
            let mut v = Vec2::new(0.0, 0.0);
            v.trns(self.unit.rotation(), 1.0);
            let tx = World::to_tile(self.unit.x() + v.x);
            let ty = World::to_tile(self.unit.y() + v.y);

            // unit would be dumped into a wall
            if solid(tx, ty) {
                return false;
            }
        }

        let allow_leg_step = self.unit.type_().allow_leg_step.get();
        if !self.unit.type_().flying.get() && Units::count_square(self.unit.x(), self.unit.y(), self.unit.physic_size() * 1.05, |o| o.is_grounded() && o.type_().allow_leg_step.get() == allow_leg_step) > 0 {
            return false;
        }

        // cannot dump when there's a lot of overlap going on
        if Vars::net().client() {
            return true;
        }

        // no client dumping
        self.unit.vel().add_xy(Mathf::range(0.5), Mathf::range(0.5));
        self.unit.add();
        self.unit.unloaded();
        Events::fire(&UnitUnloadEvent { unit: self.unit.clone() });
        Units::notify_unit_spawn(&self.unit);

        true
    }

    fn write(&self, write: &mut Writes) {
        write.b(payloadUnit);
        write.b(self.unit.class_id());
        self.unit.write(write);
    }

    fn icon(&self) -> TextureRegion {
        self.unit.type_().full_icon.borrow().clone().unwrap_or_default()
    }

    fn content(&self) -> &'static dyn UnlockableT {
        self.unit.type_()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
