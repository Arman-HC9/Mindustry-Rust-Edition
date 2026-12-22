// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadUnloader.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::world::blocks::payloads::payload_loader::{PayloadLoaderBuild, PayloadLoaderBuildVt};
use crate::world::blocks::payloads::payload_block::PayloadBlockBuild;
use crate::vars::Vars;
use crate::type_::liquid::LiquidT;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_loader::PayloadLoader;

/// `PayloadUnloader`
pub struct PayloadUnloader {
    pub payload_loader: PayloadLoader,
    pub offload_speed: Cell<i32>,
    pub max_power_unload: Cell<f32>,
}

impl std::ops::Deref for PayloadUnloader {
    type Target = PayloadLoader;

    fn deref(&self) -> &PayloadLoader {
        &self.payload_loader
    }
}

crate::impl_content!(PayloadUnloader, payload_loader, PayloadUnloader::VT, unlockable);
crate::impl_block!(PayloadUnloader, PayloadUnloader::BVT);

impl PayloadUnloader {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadUnloader", ..PayloadLoader::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(PayloadUnloaderBuild::create), outputs_items: |_| true, rotated_output: |_, _, _| false, ..PayloadLoader::BVT };

    /// The fields and the constructor body of `PayloadUnloader(String name)`.
    pub fn new_part(name: &str) -> PayloadUnloader {
        let this = PayloadUnloader {
            payload_loader: PayloadLoader::new_part(name),
            offload_speed: Cell::new(4),
            max_power_unload: Cell::new(80.0),
        };
        this.outputs_power.set(true);
        this.consumes_power.set(true);
        this.outputs_liquid.set(true);
        this.load_power_dynamic.set(false);
        this.can_overdrive.set(false);
        this
    }

    /// `PayloadUnloader(String name)`
    pub fn new(name: &str) -> &'static PayloadUnloader {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PayloadUnloader.PayloadUnloaderBuild`
pub struct PayloadUnloaderBuild {
    pub payload_loader_build: PayloadLoaderBuild,
    /// the outer block (`PayloadUnloader.this`)
    pub outer: &'static PayloadUnloader,
    pub last_output_power: Cell<f32>,
}

impl std::ops::Deref for PayloadUnloaderBuild {
    type Target = PayloadLoaderBuild;

    fn deref(&self) -> &PayloadLoaderBuild {
        &self.payload_loader_build
    }
}

crate::gen_::building::impl_building!(PayloadUnloaderBuild, payload_loader_build, PayloadUnloaderBuild::VT);

impl PayloadUnloaderBuild {
    pub const VT: BuildingVt = BuildingVt {
        accept_item: |_, _, _| false,
        accept_liquid: |_, _, _| false,
        get_power_production: |this| Self::of(this).last_output_power.get(),
        update_tile: Self::update_tile,
        simple_class_name: |_| "PayloadUnloaderBuild".to_string(),
        ..PayloadLoaderBuild::VT
    };

    /// The fields of a new `PayloadUnloaderBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadUnloaderBuild {
        let c: &'static dyn ContentT = outer;
        PayloadUnloaderBuild {
            payload_loader_build: { let l = PayloadLoaderBuild::new_part(outer); l.lvt.set(&PayloadUnloaderBuild::LVT); l },
            outer: c.find_class::<PayloadUnloader>().expect("ClassCastException: not a PayloadUnloader"),
            last_output_power: Cell::new(0.0),
        }
    }

    /// `new PayloadUnloaderBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadUnloaderBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadUnloaderBuild {
        this.find_class::<PayloadUnloaderBuild>().expect("ClassCastException: not a PayloadUnloaderBuild")
    }

    pub const LVT: PayloadLoaderBuildVt = PayloadLoaderBuildVt { should_export: Self::should_export };

    /// `full()`
    pub fn full(this: &dyn Buildingc) -> bool {
        this.items().as_ref().unwrap().total() >= this.block().item_capacity.get()
    }

    /// `shouldExport()`
    pub fn should_export(this: &dyn Buildingc) -> bool {
        let Some(pb) = PayloadLoaderBuild::payload_build(this) else { return false };
        let pblock = pb.block();
        (!pblock.has_items.get() || pb.items().as_ref().unwrap().empty())
            && (!pblock.has_liquids.get() || pb.liquids().as_ref().unwrap().current_amount() <= 0.011)
            && (!PayloadLoaderBuild::has_battery(this) || pb.power().as_ref().unwrap().status.get() <= 0.0000001)
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let pbk = PayloadBlockBuild::of(this);
        let payload = pbk.payload.borrow().clone();
        if let Some(p) = payload {
            p.update(None, this.rc_buildingc().as_ref());
            if p.is_dead() {
                *pbk.payload.borrow_mut() = None;
            }
        }

        me.last_output_power.set(0.0);

        if Self::should_export(this) {
            let pb = PayloadLoaderBuild::payload_build(this).expect("BuildPayload");
            if pb.block().instant_deconstruct.get() {
                pb.block().break_effect.get().at_rot(this.x(), this.y(), pb.block().size.get() as f32);
                *pbk.payload.borrow_mut() = None;
            } else {
                PayloadBlockBuild::move_out_payload(this);
            }
        } else if PayloadBlockBuild::move_in_payload(this) {
            let pb = PayloadLoaderBuild::payload_build(this).expect("BuildPayload");
            let pblock = pb.block();

            // unload items
            if pblock.has_items.get() && !Self::full(this) && this.efficiency() > 0.01 && this.timer_index(o.payload_loader.timer_load.get(), o.payload_loader.load_time.get() / this.efficiency()) {
                let mut j = 0;
                while j < o.payload_loader.items_loaded.get() && !Self::full(this) {
                    let n = this.items().as_ref().unwrap().length();
                    for i in 0..n {
                        if pb.items().as_ref().unwrap().get_id(i) > 0 {
                            let item = Vars::content().item(i).expect("item");
                            pb.items().as_mut().unwrap().remove(item, 1);
                            this.items().as_mut().unwrap().add(item, 1);
                            break;
                        }
                    }
                    j += 1;
                }
            }

            // unload liquids
            if pblock.has_liquids.get() && pb.liquids().as_ref().unwrap().current_amount() >= 0.01 {
                let (cur, have) = {
                    let l = this.liquids();
                    let l = l.as_ref().unwrap();
                    (l.current(), l.current_amount())
                };
                let pcur = pb.liquids().as_ref().unwrap().current();
                if std::ptr::addr_eq(cur as *const dyn LiquidT, pcur as *const dyn LiquidT) || have <= 0.2 {
                    let remaining = this.block().liquid_capacity.get() - have;
                    let flow = (o.payload_loader.liquids_loaded.get() * this.edelta()).min(remaining).min(pb.liquids().as_ref().unwrap().current_amount());
                    this.liquids().as_mut().unwrap().add(pcur, flow);
                    pb.liquids().as_mut().unwrap().remove(pcur, flow);
                }
            }

            // unload battery
            if PayloadLoaderBuild::has_battery(this) {
                let cap = pblock.cons_power.get().unwrap().power_part().capacity.get();
                let total = pb.power().as_ref().unwrap().status.get() * cap;
                let unloaded = (o.max_power_unload.get() * this.edelta()).min(total);
                me.last_output_power.set(unloaded);
                let power = pb.power().unwrap();
                power.status.set(power.status.get() - unloaded / cap);
            }
        }

        let cur = this.liquids().as_ref().unwrap().current();
        this.dump_liquid(cur);

        for _ in 0..o.offload_speed.get() {
            this.dump_accumulate();
        }
    }
}
