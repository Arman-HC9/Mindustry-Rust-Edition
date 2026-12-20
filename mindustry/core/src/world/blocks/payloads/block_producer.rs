// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/BlockProducer.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use crate::world::blocks::payloads::payload_block::PayloadBlockBuild;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use arc_core::math::mathf::Mathf;
use crate::type_::item::Item;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `BlockProducer`
pub struct BlockProducer {
    pub payload_block: PayloadBlock,
    pub build_speed: Cell<f32>,
}

impl std::ops::Deref for BlockProducer {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(BlockProducer, payload_block, BlockProducer::VT, unlockable);
crate::impl_block!(BlockProducer, BlockProducer::BVT);

impl BlockProducer {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.BlockProducer", ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
 build_type: Some(BlockProducerBuild::create), ..PayloadBlock::BVT };

    /// The fields and the constructor body of `BlockProducer(String name)`.
    pub fn new_part(name: &str) -> BlockProducer {
        let this = BlockProducer {
            payload_block: PayloadBlock::new_part(name),
            build_speed: Cell::new(0.4),
        };
        this.size.set(3);
        this.update.set(true);
        this.outputs_payload.set(true);
        this.has_items.set(true);
        this.solid.set(true);
        this.has_power.set(true);
        this.accepts_unit_payloads.set(false);
        this.rotate.set(true);
        this.region_rotated1.set(1);
        // the requirements of the recipe, scaled by the build cost multiplier
        let stacks: std::cell::RefCell<std::collections::HashMap<usize, Vec<crate::type_::item_stack::ItemStack>>> = std::cell::RefCell::new(std::collections::HashMap::new());
        this.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_item_dynamic::ConsumeItemDynamic::new(std::rc::Rc::new(move |e: &dyn crate::gen_::Buildingc| {
            let Some(block) = BlockProducerBuild::recipe(e) else { return Vec::new() };
            let key = block as *const dyn BlockT as *const () as usize;
            let reqs: Vec<crate::type_::item_stack::ItemStack> = block.requirements.borrow().clone();
            let mut st = stacks.borrow_mut();
            let clone = st.entry(key).or_insert_with(|| reqs.clone());
            if clone.len() != reqs.len() {
                *clone = reqs.clone();
            }
            for i in 0..clone.len() {
                clone[i].item = reqs[i].item;
                clone[i].amount = arc_core::math::mathf::Mathf::ceil(reqs[i].amount as f32 * crate::vars::Vars::state().rules.build_cost_multiplier);
            }
            clone.clone()
        }))));
        this
    }

    /// `BlockProducer(String name)`
    pub fn new(name: &str) -> &'static BlockProducer {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `BlockProducer.BlockProducerBuild`
pub struct BlockProducerBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`BlockProducer.this`)
    pub outer: &'static BlockProducer,
    pub progress: Cell<f32>,
    pub time: Cell<f32>,
    pub heat: Cell<f32>,
    pub recipe_fn: Cell<fn(&dyn Buildingc) -> Option<&'static dyn BlockT>>,
}

impl std::ops::Deref for BlockProducerBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(BlockProducerBuild, payload_block_build, BlockProducerBuild::VT);

impl BlockProducerBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        accept_item: |this, _, item| this.items().as_ref().unwrap().get(item) < Self::get_maximum_accepted(this, item),
        get_maximum_accepted: Self::get_maximum_accepted,
        accept_payload: |_, _, _| false,
        should_consume: |this| (PayloadBlockBuild::VT.should_consume)(this) && Self::recipe(this).is_some() && PayloadBlockBuild::of(this).payload.borrow().is_none(),
        update_tile: Self::update_tile,
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "BlockProducerBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::graphics::shaders::Shaders;
        let me = Self::of(this);
        let pbk = &me.outer.payload_block;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&pbk.out_region.borrow(), this.x(), this.y(), this.rotdeg());

        if let Some(recipe) = Self::recipe(this) {
            let (x, y, rotdeg) = (this.x(), this.y(), this.rotdeg());
            let (progress, time) = (me.progress.get(), me.time.get());
            let rbt = recipe.build_time.get();
            Drawf::shadow_alpha(x, y, recipe.size.get() as f32 * Vars::tilesize as f32 * 2.0, progress / rbt);
            Draw::draw(Layer::blockBuilding, std::rc::Rc::new(move || {
                Draw::color_c(&Pal::accent);

                for region in recipe.get_generated_icons().iter() {
                    let bb = Shaders::blockbuild();
                    *bb.region.borrow_mut() = region.clone();
                    bb.time.set(time);
                    bb.progress.set(progress / rbt);

                    Draw::rect_rot(region, x, y, if recipe.rotate.get() { rotdeg } else { 0.0 });
                    Draw::flush();
                }

                Draw::color();
            }));
            Draw::z(Layer::blockBuilding + 1.0);
            Draw::color_ca(&Pal::accent, me.heat.get());

            Lines::line_angle_center(this.x() + Mathf::sin_scl(me.time.get(), 10.0, Vars::tilesize as f32 / 2.0 * recipe.size.get() as f32 + 1.0), this.y(), 90.0, recipe.size.get() as f32 * Vars::tilesize as f32 + 1.0);

            Draw::reset();
        }

        PayloadBlockBuild::draw_payload(this);

        Draw::z(Layer::blockBuilding + 1.1);
        Draw::rect_region(&pbk.top_region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `BlockProducerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BlockProducerBuild {
        let c: &'static dyn ContentT = outer;
        BlockProducerBuild {
            payload_block_build: PayloadBlockBuild::new_part(outer),
            outer: c.find_class::<BlockProducer>().expect("ClassCastException: not a BlockProducer"),
            progress: Cell::new(0.0),
            time: Cell::new(0.0),
            heat: Cell::new(0.0),
            recipe_fn: Cell::new(|_| None),
        }
    }

    /// `new BlockProducerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BlockProducerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BlockProducerBuild {
        this.find_class::<BlockProducerBuild>().expect("ClassCastException: not a BlockProducerBuild")
    }

    /// `recipe()`
    pub fn recipe(this: &dyn Buildingc) -> Option<&'static dyn BlockT> {
        (Self::of(this).recipe_fn.get())(this)
    }

    /// `fraction()`
    pub fn fraction(this: &dyn Buildingc) -> f32 {
        match Self::recipe(this) {
            None => 0.0,
            Some(r) => Self::of(this).progress.get() / r.build_time.get(),
        }
    }

    /// `getMaximumAccepted(Item item)`
    pub fn get_maximum_accepted(this: &dyn Buildingc, item: &'static Item) -> i32 {
        let Some(r) = Self::recipe(this) else { return 0 };
        for stack in r.requirements.borrow().iter() {
            if std::ptr::eq(stack.item, item) {
                return stack.amount * 2;
            }
        }
        0
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let pb = PayloadBlockBuild::of(this);
        let recipe = Self::recipe(this);
        let produce = recipe.is_some() && this.efficiency() > 0.0 && pb.payload.borrow().is_none();

        if produce {
            let recipe = recipe.unwrap();
            me.progress.set(me.progress.get() + me.outer.build_speed.get() * this.edelta());

            if me.progress.get() >= recipe.build_time.get() {
                this.consume();
                let payload = BuildPayload::new(recipe, this.team());
                let size = payload.size();
                recipe.place_effect.get().at_rot(this.x(), this.y(), size / crate::vars::Vars::tilesize as f32);
                *pb.payload.borrow_mut() = Some(Rc::new(payload) as Rc<dyn Payload>);
                *pb.pay_vector.borrow_mut() = arc_core::math::geom::vec2::Vec2::new(0.0, 0.0);
                me.progress.set(me.progress.get() % 1.0);
            }
        }

        me.heat.set(Mathf::lerp_delta(me.heat.get(), Mathf::num(produce) as f32, 0.15));
        me.time.set(me.time.get() + me.heat.get() * this.delta());

        PayloadBlockBuild::move_out_payload(this);
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Self::of(this).progress.get() as f64;
        }
        (PayloadBlockBuild::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadBlockBuild::VT.write)(this, write);
        write.f(Self::of(this).progress.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadBlockBuild::VT.read_revision)(this, read, revision);
        Self::of(this).progress.set(read.f());
    }
}

#[allow(unused_variables)]
impl BlockProducer {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        use arc_core::graphics::g2d::draw::Draw;
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&pb.out_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

#[allow(unused_variables)]
impl BlockProducer {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PayloadBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BlockProducer>().expect("ClassCastException: not a BlockProducer");
        a.add_bar("progress", std::rc::Rc::new(move |e| {
            let (e1, e2) = (e.clone(), e.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.progress", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(BlockProducerBuild::fraction(&*e1) * 100.0, 0))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || BlockProducerBuild::fraction(&*e2)),
            ))
        }));
    }

}

impl BlockProducer {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BlockProducer>().expect("BlockProducer");
        vec![a.region.borrow().clone(), a.out_region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
