// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/DuctBridge.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::item::Item;
use crate::world::blocks::distribution::direction_bridge::DirectionBridgeBuild;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::distribution::direction_bridge::DirectionBridge;

/// `DuctBridge`
pub struct DuctBridge {
    pub direction_bridge: DirectionBridge,
    pub speed: Cell<f32>,
}

impl std::ops::Deref for DuctBridge {
    type Target = DirectionBridge;

    fn deref(&self) -> &DirectionBridge {
        &self.direction_bridge
    }
}

crate::impl_content!(DuctBridge, direction_bridge, DuctBridge::VT, unlockable);
crate::impl_block!(DuctBridge, DuctBridge::BVT);

impl DuctBridge {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.DuctBridge", ..DirectionBridge::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(DuctBridgeBuild::create), ..DirectionBridge::BVT };

    /// The fields and the constructor body of `DuctBridge(String name)`.
    pub fn new_part(name: &str) -> DuctBridge {
        let this = DuctBridge {
            direction_bridge: DirectionBridge::new_part(name),
            speed: Cell::new(5.0),
        };
        this.item_capacity.set(4);
        this.has_items.set(true);
        this.under_bullets.set(true);
        this.is_duct.set(true);
        this
    }

    /// `DuctBridge(String name)`
    pub fn new(name: &str) -> &'static DuctBridge {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `DuctBridge.DuctBridgeBuild`
pub struct DuctBridgeBuild {
    pub direction_bridge_build: DirectionBridgeBuild,
    /// the outer block (`DuctBridge.this`)
    pub outer: &'static DuctBridge,
    pub progress: Cell<f32>,
}

impl std::ops::Deref for DuctBridgeBuild {
    type Target = DirectionBridgeBuild;

    fn deref(&self) -> &DirectionBridgeBuild {
        &self.direction_bridge_build
    }
}

crate::gen_::building::impl_building!(DuctBridgeBuild, direction_bridge_build, DuctBridgeBuild::VT);

impl DuctBridgeBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        accept_item: Self::accept_item,
        simple_class_name: |_| "DuctBridgeBuild".to_string(),
        ..DirectionBridgeBuild::VT
    };

    /// The fields of a new `DuctBridgeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DuctBridgeBuild {
        let c: &'static dyn ContentT = outer;
        DuctBridgeBuild {
            direction_bridge_build: DirectionBridgeBuild::new_part(outer),
            outer: c.find_class::<DuctBridge>().expect("ClassCastException: not a DuctBridge"),
            progress: Cell::new(0.0),
        }
    }

    /// `new DuctBridgeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DuctBridgeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DuctBridgeBuild {
        this.find_class::<DuctBridgeBuild>().expect("ClassCastException: not a DuctBridgeBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let db = &me.direction_bridge_build;
        let link = DirectionBridgeBuild::find_link(this);
        *db.last_link.borrow_mut() = link.clone();
        let speed = me.outer.speed.get();
        if let Some(link) = &link {
            let lb = DirectionBridgeBuild::of(&**link);
            lb.occupied.borrow_mut()[(this.rotation() % 4) as usize] = this.rc_buildingc();
            let link_full = link.items().as_ref().unwrap().total() >= link.block().item_capacity.get();
            if this.items().as_ref().unwrap().any() && !link_full {
                me.progress.set(me.progress.get() + this.edelta());
                while me.progress.get() > speed {
                    let next = this.items().as_mut().unwrap().take();
                    if let (Some(next), Some(me_rc)) = (next, this.rc_buildingc()) {
                        if link.items().as_ref().unwrap().total() < link.block().item_capacity.get() {
                            link.handle_item(&me_rc, next);
                        }
                    }
                    me.progress.set(me.progress.get() - speed);
                }
            }
        }

        if link.is_none() && this.items().as_ref().unwrap().any() {
            let next = this.items().as_ref().unwrap().first();
            if let Some(next) = next {
                if this.move_forward(next) {
                    this.items().as_mut().unwrap().remove(next, 1);
                }
            }
        }

        for i in 0..4usize {
            let drop = {
                let occ = db.occupied.borrow();
                match &occ[i] {
                    None => true,
                    Some(o) => {
                        o.rotation() != i as i32
                            || !o.is_valid()
                            || !DirectionBridgeBuild::of(&**o).last_link.borrow().as_ref().is_some_and(|l| std::ptr::addr_eq(Rc::as_ptr(l), this as *const dyn Buildingc))
                    }
                }
            };
            if drop {
                db.occupied.borrow_mut()[i] = None;
            }
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        if DirectionBridgeBuild::find_link(this).is_none() {
            return false;
        }
        let rel = this.relative_to_edge(&source.tile()) as i32;
        let db = &Self::of(this).direction_bridge_build;
        this.items().as_ref().unwrap().total() < this.block().item_capacity.get() && rel != this.rotation() && db.occupied.borrow()[((rel + 2) % 4) as usize].is_none()
    }
}

#[allow(unused_variables)]
impl DuctBridge {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<DuctBridge>().expect("ClassCastException: not a DuctBridge");
        (DirectionBridge::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), 60.0 / a.speed.get(), StatUnit::itemsSecond());
    }

}
