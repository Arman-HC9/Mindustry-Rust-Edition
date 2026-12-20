// port of: Mindustry-160.8/core/src/mindustry/entities/comp/WaterCrawlComp.java

use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::entities::entity_collisions::{EntityCollisions, SolidPred};
use crate::gen_::*;
use crate::world::blocks::environment::floor::Floor;

#[implements(Posc, Velc, Hitboxc, Unitc, Crawlc)]
#[component]
pub struct WaterCrawlComp {}

impl WaterCrawlComp {
    /// `solidity()`
    #[replace]
    pub fn solidity<E: Unitc + WaterCrawlc + ?Sized>(this: &E) -> Option<SolidPred> {
        if this.is_flying() || this.ignore_solids() {
            None
        } else {
            Some(std::rc::Rc::new(EntityCollisions::water_solid))
        }
    }

    /// `onSolid()`
    #[replace]
    pub fn on_solid<E: Unitc + WaterCrawlc + ?Sized>(this: &E) -> bool {
        EntityCollisions::water_solid(this.tile_x(), this.tile_y())
    }

    /// `floorSpeedMultiplier()`
    #[replace]
    pub fn floor_speed_multiplier<E: Unitc + WaterCrawlc + ?Sized>(this: &E) -> f32 {
        let on = if this.is_flying() { Floor::of_block(Blocks::air()) } else { this.floor_on() };
        (if on.shallow.get() { 1.0 } else { 1.3 }) * this.speed_multiplier()
    }

    /// `onLiquid()`
    pub fn on_liquid<E: Unitc + WaterCrawlc + ?Sized>(this: &E) -> bool {
        this.tile_on().is_some_and(|t| t.floor().is_liquid.get())
    }
}
