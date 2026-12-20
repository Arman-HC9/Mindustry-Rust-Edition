// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/BuildPayload.java

// PORT-INCOMPLETE: `icon()` (fullIcon region).

use std::any::Any;
use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::position::Position;
use arc_core::util::io::writes::Writes;

use crate::ctype::unlockable_content::UnlockableT;
use crate::game::team::Team;
use crate::gen_::{Buildingc, Unitc};
use crate::type_::item_stack::ItemStack;
use crate::vars::Vars;
use arc_core::math::mathf::java_fmin;
use crate::world::block::BlockT;
use crate::world::blocks::payloads::payload::{payloadBlock, Payload};
use crate::world::tile::Tile;

/// `BuildPayload`
pub struct BuildPayload {
    pub build: Rc<dyn Buildingc>,
}

impl BuildPayload {
    /// `BuildPayload(Block block, Team team)`
    pub fn new(block: &'static dyn BlockT, team: &'static Team) -> BuildPayload {
        let build = block.new_building().create(block, team);
        build.set_tile(Vars::empty_tile());
        BuildPayload { build }
    }

    /// `BuildPayload(Building build)`
    pub fn new_build(build: Rc<dyn Buildingc>) -> BuildPayload {
        BuildPayload { build }
    }

    /// `block()`
    pub fn block(&self) -> &'static dyn BlockT {
        self.build.block()
    }

    /// `place(Tile tile)`
    pub fn place(&self, tile: &Rc<Tile>) {
        self.place_rot(tile, 0);
    }

    /// `place(Tile tile, int rotation)`
    pub fn place_rot(&self, tile: &Rc<Tile>, rotation: i32) {
        let build = self.build.clone();
        tile.set_block_prov(self.build.block(), self.build.team(), rotation, &move || build.clone());
        self.build.dropped();
    }
}

impl Position for BuildPayload {
    fn get_x(&self) -> f32 {
        self.x()
    }

    fn get_y(&self) -> f32 {
        self.y()
    }
}

impl Payload for BuildPayload {
    fn set(&self, x: f32, y: f32, _rotation: f32) {
        self.build.set(x, y);
    }

    fn draw(&self) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        use crate::graphics::layer::Layer;
        let prev_z = Draw::get_z();
        Draw::z(prev_z - 0.001);
        self.drawShadow(1.0);
        Draw::z(prev_z);
        Draw::z_transform(Some(Rc::new(move |z: f32| {
            if z >= Layer::flyingUnitLow + 1.0 {
                z
            } else {
                0.0011 + java_fmin(Mathf::clamp((z - prev_z) / 100.0, -0.0009, 0.9) + prev_z, Layer::flyingUnitLow - 1.0)
            }
        })));
        self.build.set_tile(Vars::empty_tile());
        self.build.payload_draw();
        Draw::z_transform_reset();
        Draw::z(prev_z);
    }

    fn drawShadow(&self, alpha: f32) {
        crate::graphics::drawf::Drawf::square_shadow(self.build.x(), self.build.y(), self.build.block().size.get() as f32 * Vars::tilesize as f32 * 1.85, alpha);
    }

    fn size(&self) -> f32 {
        self.build.block().size.get() as f32 * Vars::tilesize as f32
    }

    fn x(&self) -> f32 {
        self.build.x()
    }

    fn y(&self) -> f32 {
        self.build.y()
    }

    fn requirements(&self) -> Vec<ItemStack> {
        self.build.block().requirements.borrow().clone()
    }

    fn build_time(&self) -> f32 {
        self.build.block().build_time.get()
    }

    fn content_equals(&self, other: &dyn Payload) -> bool {
        other.as_any().downcast_ref::<BuildPayload>().is_some_and(|bp| std::ptr::addr_eq(bp.block() as *const dyn BlockT, self.build.block() as *const dyn BlockT))
    }

    fn update(&self, unit_holder: Option<&Rc<dyn Unitc>>, building_holder: Option<&Rc<dyn Buildingc>>) {
        let block = self.build.block();
        if unit_holder.is_some() && (!block.update_in_units.get() || (!Vars::state().rules.unit_payload_update && !block.always_update_in_units.get())) {
            return;
        }
        self.build.set_tile(Vars::empty_tile());
        self.build.update_payload(unit_holder, building_holder);
    }

    fn is_dead(&self) -> bool {
        self.build.dead()
    }

    fn destroyed(&self) {
        self.build.set_dead(true);
        self.build.on_destroyed();
        self.build.after_destroyed();
    }

    fn remove(&self) {
        self.build.remove();
    }

    fn write(&self, write: &mut Writes) {
        write.b(payloadBlock);
        write.s(self.build.block().id.get() as i32);
        write.b(self.build.version() as i32);
        self.build.write_all(write);
    }

    fn icon(&self) -> TextureRegion {
        self.build.block().full_icon.borrow().clone().unwrap_or_default()
    }

    fn content(&self) -> &'static dyn UnlockableT {
        self.build.block()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
