// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadLoader.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::world::blocks::payloads::payload_block::PayloadBlockBuild;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use arc_core::math::mathf::Mathf;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::blocks::sandbox::liquid_void::LiquidVoid;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `PayloadLoader`
#[mindustry_attrs::loads]
pub struct PayloadLoader {
    pub payload_block: PayloadBlock,
    pub timer_load: Cell<i32>,
    pub load_time: Cell<f32>,
    pub items_loaded: Cell<i32>,
    pub liquids_loaded: Cell<f32>,
    pub max_block_size: Cell<i32>,
    pub max_power_consumption: Cell<f32>,
    pub load_power_dynamic: Cell<bool>,
    #[load("@-over")]
    pub over_region: RefCell<TextureRegion>,
    pub base_power_use: Cell<f32>,
}

impl std::ops::Deref for PayloadLoader {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(PayloadLoader, payload_block, PayloadLoader::VT, unlockable);
crate::impl_block!(PayloadLoader, PayloadLoader::BVT);

impl PayloadLoader {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadLoader", init: Self::init_content, ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
 build_type: Some(PayloadLoaderBuild::create), outputs_items: |_| false, ..PayloadBlock::BVT };

    /// The fields and the constructor body of `PayloadLoader(String name)`.
    pub fn new_part(name: &str) -> PayloadLoader {
        let this = PayloadLoader {
            payload_block: PayloadBlock::new_part(name),
            timer_load: Cell::new(0),
            load_time: Cell::new(2.0),
            items_loaded: Cell::new(8),
            liquids_loaded: Cell::new(40.0),
            max_block_size: Cell::new(3),
            max_power_consumption: Cell::new(40.0),
            load_power_dynamic: Cell::new(true),
            over_region: RefCell::new(Default::default()),
            base_power_use: Cell::new(0.0),
        };
        this.timer_load.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.has_items.set(true);
        this.has_liquids.set(true);
        this.has_power.set(true);
        this.item_capacity.set(100);
        this.liquid_capacity.set(100.0);
        this.update.set(true);
        this.outputs_payload.set(true);
        this.size.set(3);
        this.rotate.set(true);
        this.can_overdrive.set(false);
        this
    }

    /// `PayloadLoader(String name)`
    pub fn new(name: &str) -> &'static PayloadLoader {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl PayloadLoader {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<PayloadLoader>().expect("PayloadLoader");
        if this.load_power_dynamic.get() {
            this.base_power_use.set(this.cons_power.get().map_or(0.0, |c| c.power_part().usage.get()));
            let base = this.base_power_use.get();
            let max = this.max_power_consumption.get();
            this.consume_power_dynamic_displayed(
                base,
                Rc::new(move |b: &dyn Buildingc| {
                    let loader = PayloadLoaderBuild::of(b);
                    if b.should_consume() {
                        if PayloadLoaderBuild::has_battery(b) && !loader.exporting.get() { max + base } else { base }
                    } else {
                        0.0
                    }
                }),
            );
        }
        crate::world::block::Block::init_block(c);
    }
}

/// The methods of `PayloadLoaderBuild` that the unloader overrides.
pub struct PayloadLoaderBuildVt {
    pub should_export: fn(&dyn Buildingc) -> bool,
}

/// `PayloadLoader.PayloadLoaderBuild`
pub struct PayloadLoaderBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`PayloadLoader.this`)
    pub outer: &'static PayloadLoader,
    pub exporting: Cell<bool>,
    pub lvt: Cell<&'static PayloadLoaderBuildVt>,
}

impl std::ops::Deref for PayloadLoaderBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(PayloadLoaderBuild, payload_block_build, PayloadLoaderBuild::VT);

impl PayloadLoaderBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        accept_payload: Self::accept_payload,
        handle_payload: Self::handle_payload,
        accept_item: |this, source, _| this.items().as_ref().unwrap().total() < this.block().item_capacity.get() && !source.find_class::<crate::world::blocks::payloads::payload_unloader::PayloadUnloaderBuild>().is_some(),
        accept_liquid: |this, source, liquid| { let l = this.liquids(); let l = l.as_ref().unwrap(); (std::ptr::addr_eq(l.current() as *const dyn LiquidT, liquid as *const dyn LiquidT) || l.current_amount() < 0.2) && source.find_class::<crate::world::blocks::payloads::payload_unloader::PayloadUnloaderBuild>().is_none() },
        update_tile: Self::update_tile,
        should_consume: |this| PayloadBlockBuild::of(this).payload.borrow().is_some(),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadLoaderBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        let pbk = &o.payload_block;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());

        // draw input
        let mut fallback = true;
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) && i != this.rotation() {
                Draw::rect_rot(&pbk.in_region.borrow(), this.x(), this.y(), (i * 90 - 180) as f32);
                fallback = false;
            }
        }
        if fallback {
            Draw::rect_rot(&pbk.in_region.borrow(), this.x(), this.y(), (this.rotation() * 90) as f32);
        }

        Draw::rect_rot(&pbk.out_region.borrow(), this.x(), this.y(), this.rotdeg());

        // drawn below payload so 3x3 blocks don't look even even weirder
        Draw::rect_region(&pbk.top_region.borrow(), this.x(), this.y());

        Draw::z(Layer::blockOver);
        PayloadBlockBuild::draw_payload(this);

        if o.over_region.borrow().found() {
            Draw::z(Layer::blockOver + 0.1);
            Draw::rect_region(&o.over_region.borrow(), this.x(), this.y());
        }
    }

    /// The fields of a new `PayloadLoaderBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadLoaderBuild {
        let c: &'static dyn ContentT = outer;
        PayloadLoaderBuild {
            payload_block_build: PayloadBlockBuild::new_part(outer),
            outer: c.find_class::<PayloadLoader>().expect("ClassCastException: not a PayloadLoader"),
            exporting: Cell::new(false),
            lvt: Cell::new(&Self::LVT),
        }
    }

    /// `new PayloadLoaderBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadLoaderBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadLoaderBuild {
        this.find_class::<PayloadLoaderBuild>().expect("ClassCastException: not a PayloadLoaderBuild")
    }

    pub const LVT: PayloadLoaderBuildVt = PayloadLoaderBuildVt { should_export: Self::should_export_base };

    /// the building of the payload, if it is a building
    pub fn payload_build(this: &dyn Buildingc) -> Option<Rc<dyn Buildingc>> {
        PayloadBlockBuild::of(this).payload.borrow().as_ref().and_then(|p| p.as_any().downcast_ref::<BuildPayload>().map(|b| b.build.clone()))
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        if !(PayloadBlockBuild::VT.accept_payload)(this, source, payload) {
            return false;
        }
        let max = Self::of(this).outer.max_block_size.get();
        if !payload.fits(max as f32) {
            return false;
        }
        let Some(build) = payload.as_any().downcast_ref::<BuildPayload>() else { return false };
        let b = build.block();
        (b.has_items.get() && b.unloadable.get() && b.item_capacity.get() >= 10 && b.size.get() <= max)
            || (b.has_liquids.get() && b.liquid_capacity.get() >= 10.0)
            || b.cons_power.get().is_some_and(|c| c.power_part().buffered.get())
    }

    /// `handlePayload(Building source, Payload payload)`
    pub fn handle_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) {
        (PayloadBlockBuild::VT.handle_payload)(this, source, payload);
        Self::of(this).exporting.set(false);
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let o = me.outer;

        if (me.lvt.get().should_export)(this) {
            PayloadBlockBuild::move_out_payload(this);
        } else if PayloadBlockBuild::move_in_payload(this) {
            let pb = Self::payload_build(this).expect("BuildPayload");
            let pblock = pb.block();

            // load items
            if pblock.has_items.get() && this.items().as_ref().unwrap().any() {
                let mut accepted_any = true;
                if this.efficiency() > 0.01 && this.timer_index(o.timer_load.get(), o.load_time.get() / this.efficiency()) {
                    accepted_any = false;
                    let mut j = 0;
                    while j < o.items_loaded.get() && this.items().as_ref().unwrap().any() {
                        let n = this.items().as_ref().unwrap().length();
                        for i in 0..n {
                            if this.items().as_ref().unwrap().get_id(i) > 0 {
                                let item = Vars::content().item(i).expect("item");
                                // try loading items
                                if pb.accept_item(&pb, item) {
                                    pb.handle_item(&pb, item);
                                    this.items().as_mut().unwrap().remove(item, 1);
                                    accepted_any = true;
                                    break;
                                } else if pblock.separate_item_capacity.get() || pblock.consumes_item(item) {
                                    // the block has stopped accepting items or is full
                                    me.exporting.set(true);
                                    break;
                                }
                            }
                        }
                        j += 1;
                    }
                }

                // if the block did not accept any items, assume it's full
                if !accepted_any {
                    me.exporting.set(true);
                }
            }

            // load liquids
            if pblock.has_liquids.get() && this.liquids().as_ref().unwrap().current_amount() >= 0.001 {
                let (liq, total) = {
                    let l = this.liquids();
                    let l = l.as_ref().unwrap();
                    (l.current(), l.current_amount())
                };
                let flow = (o.liquids_loaded.get() * this.edelta()).min(pblock.liquid_capacity.get() - pb.liquids().as_ref().unwrap().get(liq)).min(total);
                if pb.accept_liquid(&pb, liq) {
                    // TODO this is a hack
                    if (pblock as &dyn ContentT).find_class::<LiquidVoid>().is_none() {
                        pb.liquids().as_mut().unwrap().add(liq, flow);
                    }
                    this.liquids().as_mut().unwrap().remove(liq, flow);
                } else {
                    me.exporting.set(true);
                }
            }

            // load battery
            if Self::has_battery(this) {
                let power_input = this.power().as_ref().unwrap().status * (o.base_power_use.get() + o.max_power_consumption.get());
                let available_input = (power_input - o.base_power_use.get()).max(0.0);
                let cap = pblock.cons_power.get().unwrap().power_part().capacity.get();
                pb.power().as_mut().unwrap().status += available_input / cap * this.edelta();
                if pb.power().as_ref().unwrap().status >= 1.0 {
                    me.exporting.set(true);
                    let st = pb.power().as_ref().unwrap().status;
                    pb.power().as_mut().unwrap().status = Mathf::clamp01(st);
                }
            }
        }
    }

    /// `fraction()`
    pub fn fraction(this: &dyn Buildingc) -> f32 {
        let Some(pb) = Self::payload_build(this) else { return 0.0 };
        if let Some(items) = pb.items().as_ref() {
            return items.total() as f32 / pb.block().item_capacity.get() as f32;
        }
        if let Some(l) = pb.liquids().as_ref() {
            return l.current_amount() / pb.block().liquid_capacity.get();
        }
        if Self::has_battery(this) {
            return pb.power().as_ref().unwrap().status;
        }
        0.0
    }

    /// `shouldExport()`
    pub fn should_export(this: &dyn Buildingc) -> bool {
        (Self::of(this).lvt.get().should_export)(this)
    }

    /// `shouldExport()` of `PayloadLoaderBuild`
    pub fn should_export_base(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let Some(pb) = Self::payload_build(this) else { return false };
        let pblock = pb.block();
        me.exporting.get()
            || (pblock.has_liquids.get() && this.liquids().as_ref().unwrap().current_amount() >= 0.1 && pb.liquids().as_ref().unwrap().current_amount() >= pblock.liquid_capacity.get() - 0.001)
            || (pblock.has_items.get()
                && this.items().as_ref().unwrap().any()
                && pblock.separate_item_capacity.get()
                && Vars::content().items().iter().any(|i| pb.items().as_ref().unwrap().get(i) >= pblock.item_capacity.get()))
            || (Self::has_battery(this) && pb.power().as_ref().unwrap().status >= 0.999999999)
    }

    /// `hasBattery()`
    pub fn has_battery(this: &dyn Buildingc) -> bool {
        Self::payload_build(this).is_some_and(|b| b.block().cons_power.get().is_some_and(|c| c.power_part().buffered.get()))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadBlockBuild::VT.write)(this, write);
        write.bool(Self::of(this).exporting.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadBlockBuild::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            Self::of(this).exporting.set(read.bool());
        }
    }
}

#[allow(unused_variables)]
impl PayloadLoader {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        use arc_core::graphics::g2d::draw::Draw;
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        let rot = (plan.rotation.get() * 90) as f32;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&pb.in_region.borrow(), plan.drawx(), plan.drawy(), rot);
        Draw::rect_rot(&pb.out_region.borrow(), plan.drawx(), plan.drawy(), rot);
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

#[allow(unused_variables)]
impl PayloadLoader {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PayloadBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadLoader>().expect("ClassCastException: not a PayloadLoader");
        a.add_bar("progress", std::rc::Rc::new(move |e| {
            let (e1, e2) = (e.clone(), e.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || {
                    let b = PayloadLoaderBuild::of(&*e1);
                    let pay = b.payload.borrow();
                    let bp = pay.as_ref().and_then(|p| p.as_any().downcast_ref::<crate::world::blocks::payloads::build_payload::BuildPayload>());
                    let has_items = bp.is_some_and(|p| p.block().has_items.get());
                    let total = if bp.is_none() || !has_items { 0 } else { bp.and_then(|p| p.build.items().as_ref().map(|i| i.total())).unwrap_or(0) };
                    arc_core::core::Core::bundle().format(if has_items { "bar.items" } else { "bar.loadprogress" }, &[arc_core::rt::message_format::FmtArg::Long(total as i64)])
                }),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::items),
                std::rc::Rc::new(move || PayloadLoaderBuild::fraction(&*e2)),
            ))
        }));
    }

}

impl PayloadLoader {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadLoader>().expect("PayloadLoader");
        vec![a.region.borrow().clone(), a.in_region.borrow().clone(), a.out_region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
