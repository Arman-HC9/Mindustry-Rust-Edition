// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/Payload.java

use std::any::Any;
use std::rc::Rc;

use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::position::Position;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ctype::unlockable_content::UnlockableT;
use crate::game::team::Team;
use crate::gen_::{Buildingc, EntityMapping, Unitc};
use crate::type_::item_stack::ItemStack;
use crate::vars::Vars;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;

/// `Payload.payloadUnit`
pub const payloadUnit: i32 = 0;
/// `Payload.payloadBlock`
pub const payloadBlock: i32 = 1;

/// `Payload`: a unit or a building carried by a unit or a payload block.
pub trait Payload: Position {
    /// sets this payload's position on the map.
    /// `set(float x, float y, float rotation)`
    fn set(&self, x: f32, y: f32, rotation: f32);

    /// draws this payload at a position.
    /// `draw()`
    fn draw(&self);

    /// `drawShadow(float alpha)`
    fn drawShadow(&self, alpha: f32);

    /// @return hitbox size of the payload.
    /// `size()`
    fn size(&self) -> f32;

    /// `x()`
    fn x(&self) -> f32;

    /// `y()`
    fn y(&self) -> f32;

    /// @return the items needed to make this payload; may be empty.
    /// `requirements()`
    fn requirements(&self) -> Vec<ItemStack>;

    /// @return the time taken to build this payload.
    /// `buildTime()`
    fn build_time(&self) -> f32;

    /// `contentEquals(Payload other)`
    fn content_equals(&self, other: &dyn Payload) -> bool;

    /// update this payload inside a container unit or building. either can be null.
    /// `update(Unit unitHolder, Building buildingHolder)`
    fn update(&self, _unit_holder: Option<&Rc<dyn Unitc>>, _building_holder: Option<&Rc<dyn Buildingc>>) {}

    /// @return if this payload died for whatever reason (e.g. reactor/combustion generator exploding itself)
    /// `isDead()`
    fn is_dead(&self) -> bool {
        false
    }

    /// @return whether this payload was dumped.
    /// `dump()`
    fn dump(&self) -> bool {
        false
    }

    /// @return whether this payload fits in a given size. 3 is the max for a standard 3x3 conveyor.
    /// `fits(float s)`
    fn fits(&self, s: f32) -> bool {
        self.size() / Vars::tilesize as f32 <= s
    }

    /// @return rotation of this payload.
    /// `rotation()`
    fn rotation(&self) -> f32 {
        0.0
    }

    /// `destroyed()`
    fn destroyed(&self) {}

    /// writes the payload for saving.
    /// `write(Writes write)`
    fn write(&self, write: &mut Writes);

    /// @return icon describing the contents.
    /// `icon()`
    fn icon(&self) -> TextureRegion;

    /// @return content describing this payload (block or unit)
    /// `content()`
    fn content(&self) -> &'static dyn UnlockableT;

    /// `remove()`
    fn remove(&self) {}

    fn as_any(&self) -> &dyn Any;
}

/// `Payload.write(Payload payload, Writes write)`
pub fn write_payload(payload: Option<&Rc<dyn Payload>>, write: &mut Writes) {
    match payload {
        None => write.bool(false),
        Some(p) => {
            write.bool(true);
            p.write(write);
        }
    }
}

/// `Payload.read(Reads read)`
pub fn read_payload(read: &mut Reads) -> Option<Rc<dyn Payload>> {
    let exists = read.bool();
    if !exists {
        return None;
    }

    let type_ = read.b() as i32;
    if type_ == payloadBlock {
        let block = Vars::content().block(read.s() as i32);
        let payload = BuildPayload::new(block, Team::derelict());
        let version = read.b();
        payload.build.read_all(read, version);
        payload.build.set_tile(Vars::empty_tile());
        Some(Rc::new(payload))
    } else if type_ == payloadUnit {
        let id = read.b() as i32;
        let Some(prov) = EntityMapping::map(id) else { panic!("RuntimeException: No type with ID {id} found.") };
        let unit = prov().rc_unitc().expect("Unit");
        unit.read(read);
        Some(Rc::new(UnitPayload::new(unit)))
    } else {
        panic!("IllegalArgumentException: Unknown payload type: {type_}")
    }
}
