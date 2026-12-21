// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadSource.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::world::blocks::payloads::payload_block::PayloadBlockBuild;
use crate::world::blocks::payloads::payload::Payload;
use std::cell::Cell;
use arc_core::events::Events;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use crate::game::event_type::UnitCreateEvent;
use crate::io::type_io::{JObj, TypeIO};
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `PayloadSource`
pub struct PayloadSource {
    pub payload_block: PayloadBlock,

}

impl std::ops::Deref for PayloadSource {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(PayloadSource, payload_block, PayloadSource::VT, unlockable);
crate::impl_block!(PayloadSource, PayloadSource::BVT);

impl PayloadSource {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadSource", ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
        build_type: Some(PayloadSourceBuild::create),
        icons: Self::icons_vt,
        get_plan_configs: |this, options| {
            use crate::ctype::unlockable_content::UnlockableT;
            let s = (this as &dyn ContentT).find_class::<PayloadSource>().expect("ClassCastException: not a PayloadSource");
            options.extend(Vars::content().blocks().into_iter().map(|b| Block::of(b).this()).filter(|b| s.can_produce_block(*b)).map(|b| b as &'static dyn UnlockableT));
            options.extend(Vars::content().units().into_iter().map(|u| crate::type_::unit_type::UnitType::of(u).this()).filter(|u| s.can_produce_unit(*u)).map(|u| u as &'static dyn UnlockableT));
        },
        ..PayloadBlock::BVT
    };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<PayloadSource>().expect("ClassCastException: not a PayloadSource");
        vec![this.block().region.borrow().clone(), b.payload_block.out_region.borrow().clone(), b.payload_block.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `PayloadSource(String name)`.
    pub fn new_part(name: &str) -> PayloadSource {
        let this = PayloadSource {
            payload_block: PayloadBlock::new_part(name),
        };
        this.size.set(3);
        this.update.set(true);
        this.outputs_payload.set(true);
        this.has_power.set(false);
        this.rotate.set(true);
        this.configurable.set(true);
        this.selection_rows.set(8);
        this.selection_columns.set(8);
        this.clip_size.set(120.0);
        this.no_update_disabled.set(true);
        this.clear_on_double_tap.set(true);
        this.region_rotated1.set(1);
        this.accepts_unit_payloads.set(false);
        this.commandable.set(true);
        this.config(ConfigKind::Block, |tile, value| {
            if let JObj::Content(c) = value {
                let block = Vars::content().block_by_id(c.id.get() as i32).expect("block");
                let o = (tile.block() as &dyn ContentT).find_class::<PayloadSource>().expect("PayloadSource");
                let build = PayloadSourceBuild::of(&**tile);
                if o.can_produce_block(block) && !build.config_block.get().is_some_and(|b| std::ptr::addr_eq(b as *const dyn BlockT, block as *const dyn BlockT)) {
                    build.config_block.set(Some(block));
                    build.unit.set(None);
                    *PayloadBlockBuild::of(&**tile).payload.borrow_mut() = None;
                    build.scl.set(0.0);
                }
            }
        });
        this.config(ConfigKind::UnitType, |tile, value| {
            if let JObj::Content(c) = value {
                let unit = Vars::content().unit(c.id.get() as i32).expect("unit type");
                let o = (tile.block() as &dyn ContentT).find_class::<PayloadSource>().expect("PayloadSource");
                let build = PayloadSourceBuild::of(&**tile);
                if o.can_produce_unit(unit) && !build.unit.get().is_some_and(|u| std::ptr::addr_eq(u as *const dyn UnitTypeT, unit as *const dyn UnitTypeT)) {
                    build.unit.set(Some(unit));
                    build.config_block.set(None);
                    *PayloadBlockBuild::of(&**tile).payload.borrow_mut() = None;
                    build.scl.set(0.0);
                }
            }
        });
        this.config_clear(|tile| {
            let build = PayloadSourceBuild::of(&**tile);
            build.config_block.set(None);
            build.unit.set(None);
            *PayloadBlockBuild::of(&**tile).payload.borrow_mut() = None;
            build.scl.set(0.0);
        });
        this
    }

    /// `PayloadSource(String name)`
    pub fn new(name: &str) -> &'static PayloadSource {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl PayloadSource {
    /// `canProduce(Block b)`
    pub fn can_produce_block(&self, b: &'static dyn BlockT) -> bool {
        !b.removed.get() && b.is_visible() && b.size.get() < self.size.get() && b.allowed_in_payloads.get() && !Vars::state().rules.is_banned_block(b) && b.environment_buildable()
    }

    /// `canProduce(UnitType t)`
    pub fn can_produce_unit(&self, t: &'static dyn UnitTypeT) -> bool {
        use crate::ctype::unlockable_content::UnlockableExt;
        !t.removed.get() && !t.is_hidden() && !t.is_banned() && t.supports_env(Vars::state().rules.env)
    }
}

/// `PayloadSource.PayloadSourceBuild`
pub struct PayloadSourceBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`PayloadSource.this`)
    pub outer: &'static PayloadSource,
    pub unit: Cell<Option<&'static dyn UnitTypeT>>,
    pub config_block: Cell<Option<&'static dyn BlockT>>,
    pub command_pos: Cell<Option<Vec2>>,
    pub scl: Cell<f32>,
}

impl std::ops::Deref for PayloadSourceBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(PayloadSourceBuild, payload_block_build, PayloadSourceBuild::VT);

impl PayloadSourceBuild {
    pub const VT: BuildingVt = BuildingVt {
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        get_command_position: |this| Self::of(this).command_pos.get(),
        on_command: |this, target| Self::of(this).command_pos.set(Some(target)),
        config: Self::config,
        accept_payload: |_, _, _| false,
        update_tile: Self::update_tile,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadSourceBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&o.payload_block.out_region.borrow(), this.x(), this.y(), this.rotdeg());
        Draw::rect_region(&o.payload_block.top_region.borrow(), this.x(), this.y());

        Draw::scl_xy(me.scl.get(), me.scl.get());
        PayloadBlockBuild::draw_payload(this);
        Draw::reset();
    }

    /// The fields of a new `PayloadSourceBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadSourceBuild {
        let c: &'static dyn ContentT = outer;
        PayloadSourceBuild {
            payload_block_build: PayloadBlockBuild::new_part(outer),
            outer: c.find_class::<PayloadSource>().expect("ClassCastException: not a PayloadSource"),
            unit: Cell::new(None),
            config_block: Cell::new(None),
            command_pos: Cell::new(None),
            scl: Cell::new(0.0),
        }
    }

    /// `new PayloadSourceBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadSourceBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadSourceBuild {
        this.find_class::<PayloadSourceBuild>().expect("ClassCastException: not a PayloadSourceBuild")
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        let me = Self::of(this);
        match me.unit.get() {
            Some(u) => Some(JObj::Content(u as &'static dyn ContentT)),
            None => me.config_block.get().map(|b| JObj::Content(b as &'static dyn ContentT)),
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let pb = PayloadBlockBuild::of(this);
        if pb.payload.borrow().is_none() {
            me.scl.set(0.0);
            if let Some(unit) = me.unit.get() {
                let p = unit.create(this.team());
                *pb.payload.borrow_mut() = Some(Rc::new(UnitPayload::new(p.clone())) as Rc<dyn Payload>);
                if let Some(pos) = me.command_pos.get() {
                    if p.is_commandable() {
                        { let c = p.command(); crate::ai::types::command_ai::CommandAI::command_position(&*c, Some(pos)); }
                    }
                }
                Events::fire(&UnitCreateEvent { unit: p, spawner: this.rc_buildingc(), spawner_unit: None });
            } else if let Some(b) = me.config_block.get() {
                *pb.payload.borrow_mut() = Some(Rc::new(BuildPayload::new(b, this.team())) as Rc<dyn Payload>);
            }
            *pb.pay_vector.borrow_mut() = Vec2::new(0.0, 0.0);
            pb.pay_rotation.set(this.rotdeg());
        }
        me.scl.set(Mathf::lerp_delta(me.scl.get(), 1.0, 0.1));

        PayloadBlockBuild::move_out_payload(this);
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadBlockBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.s(me.unit.get().map_or(-1, |u| u.id.get() as i32));
        write.s(me.config_block.get().map_or(-1, |b| b.id.get() as i32));
        TypeIO::write_vec_nullable(write, me.command_pos.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadBlockBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.unit.set(Vars::content().unit(read.s() as i32));
        me.config_block.set(Vars::content().block_by_id(read.s() as i32));
        if revision >= 1 {
            me.command_pos.set(TypeIO::read_vec_nullable(read));
        }
    }
}

#[allow(unused_variables)]
impl PayloadSource {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        use arc_core::graphics::g2d::draw::Draw;
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&pb.out_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

impl PayloadSourceBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ctype::unlockable_content::UnlockableT;
        let me = Self::of(this);
        let outer: &'static crate::world::blocks::payloads::payload_source::PayloadSource = me.outer;
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        let b2 = weak.clone();
        let holder: std::rc::Rc<dyn Fn() -> Option<&'static dyn UnlockableT>> = std::rc::Rc::new(move || {
            let b = weak.as_ref()?.upgrade()?;
            match b.config() {
                Some(crate::io::type_io::JObj::Content(c)) => c.as_unlockable(),
                _ => None,
            }
        });
        let consumer: std::rc::Rc<dyn Fn(Option<&'static dyn UnlockableT>)> = std::rc::Rc::new(move |c| {
            if let Some(b) = b2.as_ref().and_then(|w| w.upgrade()) {
                b.configure(c.map(|c| crate::io::type_io::JObj::Content(c.content())));
            }
        });
        let mut list: Vec<&'static dyn UnlockableT> = crate::vars::Vars::content().blocks().into_iter().filter(|b| outer.can_produce_block(*b)).map(|b| b as &'static dyn UnlockableT).collect();
        list.extend(crate::vars::Vars::content().units().into_iter().filter(|u| outer.can_produce_unit(*u)).map(|u| u as &'static dyn UnlockableT));
        crate::world::blocks::item_selection::ItemSelection::build_table_full(Some(this.block().this()), table, list, holder, consumer, true, outer.selection_rows.get(), outer.selection_columns.get());
    }
}
