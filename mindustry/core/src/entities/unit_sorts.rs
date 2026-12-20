// port of: Mindustry-160.8/core/src/mindustry/entities/UnitSorts.java

use std::rc::Rc;

use arc_core::math::mathf::Mathf;
use arc_core::rt::global::Global;

use crate::content::liquids::Liquids;
use crate::entities::units_class::{BuildingPriorityf, Sortf};
use crate::gen_::{Buildingc, Unitc};

struct UnitSortsStatics {
    closest: Sortf,
    farthest: Sortf,
    strongest: Sortf,
    weakest: Sortf,
    most_armor: Sortf,
    least_armor: Sortf,
    most_shield: Sortf,
    least_shield: Sortf,
    grouped: Sortf,
    building_default: BuildingPriorityf,
    building_water: BuildingPriorityf,
}

static STATICS: Global<UnitSortsStatics> = Global::lazy(|| UnitSortsStatics {
    closest: Rc::new(|u: &dyn Unitc, x: f32, y: f32| u.dst2_xy(x, y)),
    farthest: Rc::new(|u: &dyn Unitc, x: f32, y: f32| -u.dst2_xy(x, y)),
    strongest: Rc::new(|u: &dyn Unitc, x: f32, y: f32| -u.max_health() + Mathf::dst2(u.x(), u.y(), x, y) / 6400.0),
    weakest: Rc::new(|u: &dyn Unitc, x: f32, y: f32| u.max_health() + Mathf::dst2(u.x(), u.y(), x, y) / 6400.0),
    most_armor: Rc::new(|u: &dyn Unitc, x: f32, y: f32| -u.armor() + Mathf::dst2(u.x(), u.y(), x, y) / 6400.0),
    least_armor: Rc::new(|u: &dyn Unitc, x: f32, y: f32| u.armor() + Mathf::dst2(u.x(), u.y(), x, y) / 6400.0),
    most_shield: Rc::new(|u: &dyn Unitc, x: f32, y: f32| -u.shield() + Mathf::dst2(u.x(), u.y(), x, y) / 6400.0),
    least_shield: Rc::new(|u: &dyn Unitc, x: f32, y: f32| u.shield() + Mathf::dst2(u.x(), u.y(), x, y) / 6400.0),
    grouped: UnitSorts::grouped(0.003),
    building_default: Rc::new(|b: &dyn Buildingc| b.block().priority.get()),
    building_water: Rc::new(|b: &dyn Buildingc| {
        b.block().priority.get()
            + if b.liquids().as_ref().is_some_and(|l| l.get(Liquids::water()) > 5.0) {
                10.0
            } else {
                0.0
            }
    }),
});

/// `UnitSorts`
pub struct UnitSorts;

impl UnitSorts {
    pub fn closest() -> Sortf {
        STATICS.get().closest.clone()
    }

    pub fn farthest() -> Sortf {
        STATICS.get().farthest.clone()
    }

    pub fn strongest() -> Sortf {
        STATICS.get().strongest.clone()
    }

    pub fn weakest() -> Sortf {
        STATICS.get().weakest.clone()
    }

    pub fn most_armor() -> Sortf {
        STATICS.get().most_armor.clone()
    }

    pub fn least_armor() -> Sortf {
        STATICS.get().least_armor.clone()
    }

    pub fn most_shield() -> Sortf {
        STATICS.get().most_shield.clone()
    }

    pub fn least_shield() -> Sortf {
        STATICS.get().least_shield.clone()
    }

    pub fn grouped_default() -> Sortf {
        STATICS.get().grouped.clone()
    }

    pub fn building_default() -> BuildingPriorityf {
        STATICS.get().building_default.clone()
    }

    pub fn building_water() -> BuildingPriorityf {
        STATICS.get().building_water.clone()
    }

    /// @param dstWeight higher values make distance more important. Set to <= 0 to ignore distance. Ignores flying units.
    /// `grouped(float dstWeight)`
    pub fn grouped(dst_weight: f32) -> Sortf {
        Rc::new(move |u: &dyn Unitc, x: f32, y: f32| {
            -(u.team().data().get_clustered(u.x(), u.y()) as f32) + if dst_weight > 0.0 { Mathf::dst(u.x(), u.y(), x, y) * dst_weight } else { 0.0 }
        })
    }
}
