// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/UnitAssembler.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{self, Mathf};
use arc_core::struct_::int_seq::IntSeq;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ai::types::assembler_ai::AssemblerAI;
use crate::content::fx::Fx;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content::{leak, same, ContentT, ContentVt};
use crate::ctype::unlockable_content::UnlockableT;
use crate::entities::entity_collisions::EntityCollisions;
use crate::entities::units_class::Units;
use crate::game::event_type::UnitCreateEvent;
use crate::game::team::Team;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Groups, Unitc};
use crate::io::type_io::TypeIO;
use crate::logic::l_access::LAccess;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::liquid_stack::LiquidStack;
use crate::type_::payload_seq::PayloadSeq;
use crate::type_::payload_stack::PayloadStack;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::construct_block::ConstructBlock;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::payload_block::{PayloadBlock, PayloadBlockBuild, PayloadBlockBuildVt};
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_item_dynamic::ConsumeItemDynamic;
use crate::world::consumers::consume_liquids_dynamic::ConsumeLiquidsDynamic;
use crate::world::consumers::consume_payload_dynamic::ConsumePayloadDynamic;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::meta::block_group::BlockGroup;
use crate::world::meta::block_status::BlockStatus;
use crate::world::tile::Tile;

/// `UnitAssembler.AssemblerUnitPlan`
#[derive(Clone)]
pub struct AssemblerUnitPlan {
    pub unit: Option<&'static dyn UnitTypeT>,
    pub requirements: Option<Vec<PayloadStack>>,
    pub item_req: Option<Vec<ItemStack>>,
    pub liquid_req: Option<Vec<LiquidStack>>,
    pub time: f32,
}

impl AssemblerUnitPlan {
    /// `AssemblerUnitPlan(UnitType unit, float time, Seq<PayloadStack> requirements)`
    pub fn new(unit: &'static dyn UnitTypeT, time: f32, requirements: Vec<PayloadStack>) -> Self {
        Self { unit: Some(unit), requirements: Some(requirements), item_req: None, liquid_req: None, time }
    }

    /// `AssemblerUnitPlan()`
    pub fn new_empty() -> Self {
        Self { unit: None, requirements: None, item_req: None, liquid_req: None, time: 0.0 }
    }

    /// `unit` (non-null in a configured plan)
    pub fn unit(&self) -> &'static dyn UnitTypeT {
        self.unit.expect("NullPointerException: plan.unit")
    }

    /// `requirements` (non-null in a configured plan)
    pub fn requirements(&self) -> Vec<PayloadStack> {
        self.requirements.clone().expect("NullPointerException: plan.requirements")
    }
}

/// `UnitAssembler.YeetData`
pub struct YeetData {
    pub target: Vec2,
    pub item: &'static dyn UnlockableT,
}

impl YeetData {
    pub fn new(target: Vec2, item: &'static dyn UnlockableT) -> Self {
        Self { target, item }
    }
}

#[mindustry_attrs::loads]
pub struct UnitAssembler {
    pub payload_block: PayloadBlock,
    #[load("@-side1")]
    pub side_region1: RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    #[load("@-side2")]
    pub side_region2: RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,

    pub area_size: Cell<i32>,
    /// Note: The spawned unit MUST have AssemblerAI as a controller and 'tether' (BuildingTetherComp) as a unit component.
    pub drone_type: Cell<Option<&'static dyn UnitTypeT>>,
    pub drones_created: Cell<i32>,
    pub drone_construct_time: Cell<f32>,
    pub capacities: RefCell<Vec<i32>>,

    pub plans: RefCell<Vec<AssemblerUnitPlan>>,

    pub create_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub create_sound_volume: Cell<f32>,

    pub cons_payload: Cell<Option<&'static ConsumePayloadDynamic>>,
    pub cons_item: Cell<Option<&'static ConsumeItemDynamic>>,
}

impl std::ops::Deref for UnitAssembler {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(UnitAssembler, payload_block, UnitAssembler::VT, unlockable);
crate::impl_block!(UnitAssembler, UnitAssembler::BVT);

impl UnitAssembler {
    /// `assemblerUnitSpawned(Tile tile)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "AssemblerUnitSpawnedCallPacket")]
    pub fn assembler_unit_spawned(tile: Option<Rc<crate::world::tile::Tile>>) {
        let Some(build) = tile.and_then(|t| t.build()) else { return };
        let Some(me) = build.find_class::<UnitAssemblerBuild>() else { return };
        me.spawned(&*build);
    }

    /// `assemblerDroneSpawned(Tile tile, int id)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "AssemblerDroneSpawnedCallPacket")]
    pub fn assembler_drone_spawned(tile: Option<Rc<crate::world::tile::Tile>>, id: i32) {
        let Some(build) = tile.and_then(|t| t.build()) else { return };
        let Some(me) = build.find_class::<UnitAssemblerBuild>() else { return };
        me.drone_spawned(&*build, id);
    }

    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,

        class_name: "mindustry.world.blocks.units.UnitAssembler",
        init: Self::init_content,
        after_patch: Self::after_patch,
        ..PayloadBlock::VT
    };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
        draw_plan_region: Self::dpr,

        build_type: Some(UnitAssemblerBuild::create),
        check_content_array_capacity: |this, items, liquids| {
            (PayloadBlock::BVT.check_content_array_capacity)(this, items, liquids);
            let a = (this as &dyn ContentT).find_class::<UnitAssembler>().expect("ClassCastException: not a UnitAssembler");
            a.capacities.borrow_mut().resize(items as usize, 0);
        },
        can_place_on: Self::can_place_on_assembler,
        ..PayloadBlock::BVT
    };

    /// The fields and the constructor body of `UnitAssembler(String name)`.
    pub fn new_part(name: &str) -> UnitAssembler {
        let this = UnitAssembler {
            payload_block: PayloadBlock::new_part(name),
            side_region1: RefCell::new(Default::default()),
            side_region2: RefCell::new(Default::default()),
            area_size: Cell::new(11),
            drone_type: Cell::new(UnitTypes::assembly_drone_opt()),
            drones_created: Cell::new(4),
            drone_construct_time: Cell::new(60.0 * 4.0),
            capacities: RefCell::new(Vec::new()),
            plans: RefCell::new(Vec::with_capacity(4)),
            create_sound: RefCell::new(crate::gen_::Sounds::unitCreateBig()),
            create_sound_volume: Cell::new(1.0),
            cons_payload: Cell::new(None),
            cons_item: Cell::new(None),
        };
        this.update.set(true);
        this.solid.set(true);
        this.rotate.set(true);
        this.rotate_draw.set(false);
        this.accepts_payload.set(true);
        this.has_items.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[BlockFlag::unitAssembler]);
        this.region_rotated1.set(1);
        this.sync.set(true);
        this.group.set(BlockGroup::units);
        this.commandable.set(true);
        this.quick_rotate.set(false);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopUnitBuilding();
        this.ambient_sound_volume.set(0.13);
        this
    }

    /// `UnitAssembler(String name)`
    pub fn new(name: &str) -> &'static UnitAssembler {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `getRect(Rect rect, float x, float y, int rotation)`
    pub fn get_rect<'a>(&self, rect: &'a mut Rect, x: f32, y: f32, rotation: i32) -> &'a mut Rect {
        let ts = Vars::tilesize as f32;
        rect.set_centered(x, y, self.area_size.get() as f32 * ts);
        let len = ts * (self.area_size.get() + self.size.get()) as f32 / 2.0;

        rect.x += Geometry::d4x(rotation) as f32 * len;
        rect.y += Geometry::d4y(rotation) as f32 * len;

        rect
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_assembler(this: &dyn BlockT, tile: &Rc<Tile>, team: &'static Team, rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<UnitAssembler>().expect("UnitAssembler");
        // overlapping construction areas not allowed unless it s being replaced; grow by a tiny amount so edges can't overlap either.
        let mut rect = Rect::default();
        me.get_rect(&mut rect, tile.worldx() + me.offset.get(), tile.worldy() + me.offset.get(), rotation).grow(0.1);
        let tile_build = tile.build();
        let is_tile_build = |b: &Rc<dyn Buildingc>| tile_build.as_ref().is_some_and(|t| Rc::ptr_eq(t, b));

        let overlap = |b: &Rc<dyn Buildingc>, assembler: &UnitAssembler| {
            let mut r2 = Rect::default();
            assembler.get_rect(&mut r2, b.x(), b.y(), b.rotation()).overlaps(&rect)
        };

        !Vars::indexer().get_flagged(team, BlockFlag::unitAssembler).iter().any(|b| {
            !is_tile_build(b) && (b.block() as &dyn ContentT).find_class::<UnitAssembler>().is_some_and(|a| overlap(b, a))
        }) && !team.data().get_buildings(ConstructBlock::get(me.size.get()).expect("ConstructBlock")).iter().any(|b| {
            !is_tile_build(b)
                && b.find_class::<crate::world::blocks::construct_block::ConstructBuild>()
                    .and_then(|cb| (cb.current.get() as &dyn ContentT).find_class::<UnitAssembler>())
                    .is_some_and(|a| overlap(b, a))
        })
    }

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<UnitAssembler>().expect("UnitAssembler");
        this.update_clip_radius(((this.area_size.get() + 1) * Vars::tilesize) as f32);

        let cons_payload: &'static ConsumePayloadDynamic = crate::world::consumers::consume::leak(ConsumePayloadDynamic::new(Rc::new(
            |e: &dyn Buildingc| UnitAssemblerBuild::of(e).plan().requirements.unwrap_or_default(),
        )));
        this.cons_payload.set(Some(cons_payload));
        this.consume(cons_payload);
        let cons_item: &'static ConsumeItemDynamic = crate::world::consumers::consume::leak(ConsumeItemDynamic::new(Rc::new(|e: &dyn Buildingc| {
            UnitAssemblerBuild::of(e).plan().item_req.unwrap_or_default()
        })));
        this.cons_item.set(Some(cons_item));
        this.consume(cons_item);
        this.consume(crate::world::consumers::consume::leak(ConsumeLiquidsDynamic::new(Rc::new(|e: &dyn Buildingc| {
            UnitAssemblerBuild::of(e).plan().liquid_req.unwrap_or_default()
        }))));

        Block::init_block(c);

        this.init_capacities();
    }

    /// `afterPatch()`
    pub fn after_patch(c: &dyn ContentT) {
        (PayloadBlock::VT.after_patch)(c);
        c.find_class::<UnitAssembler>().expect("UnitAssembler").init_capacities();
    }

    /// `initCapacities()`
    pub fn init_capacities(&self) {
        for c in self.consume_builder.borrow().iter() {
            *c.consume().multiplier.borrow_mut() = Rc::new(|b: &dyn Buildingc| Vars::state().rules.unit_cost(b.team()));
        }

        self.item_capacity.set(10);
        let mut capacities = vec![0; Vars::content().items().len()];
        for plan in self.plans.borrow().iter() {
            if let Some(item_req) = &plan.item_req {
                for stack in item_req {
                    let id = stack.item.id.get() as usize;
                    capacities[id] = capacities[id].max(stack.amount * 2);
                    self.item_capacity.set(self.item_capacity.get().max(stack.amount * 2));
                }
            }

            if let Some(liquid_req) = &plan.liquid_req {
                for stack in liquid_req {
                    let id = stack.liquid.liquid().id.get() as usize;
                    let mut filter = self.liquid_filter.borrow_mut();
                    if id < filter.len() {
                        filter[id] = true;
                    }
                }
            }
        }
        *self.capacities.borrow_mut() = capacities;
    }
}

/// `UnitAssembler.UnitAssemblerBuild`
pub struct UnitAssemblerBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`UnitAssembler.this`)
    pub outer: &'static UnitAssembler,
    pub read_units: RefCell<IntSeq>,
    // holds drone IDs that have been sent, but not synced yet - add to list as soon as possible
    pub when_synced_units: RefCell<IntSeq>,

    pub command_pos: Cell<Option<Vec2>>,
    pub units: RefCell<Vec<Rc<dyn Unitc>>>,
    pub modules: RefCell<Vec<Rc<dyn Buildingc>>>,
    pub blocks: Rc<PayloadSeq>,
    pub progress: Cell<f32>,
    pub warmup: Cell<f32>,
    pub drone_warmup: Cell<f32>,
    pub power_warmup: Cell<f32>,
    pub same_type_warmup: Cell<f32>,
    pub invalid_warmup: Cell<f32>,
    pub current_tier: Cell<i32>,
    pub last_tier: Cell<i32>,
    pub was_occupied: Cell<bool>,

    pub drone_progress: Cell<f32>,
    pub total_drone_progress: Cell<f32>,
}

impl std::ops::Deref for UnitAssemblerBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(UnitAssemblerBuild, payload_block_build, UnitAssemblerBuild::VT);

impl UnitAssemblerBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_select: Self::draw_select_vt,
        display: Self::display,
        should_consume: Self::should_consume,
        update_tile: Self::update_tile,
        status: Self::status,
        sense: Self::sense,
        accept_payload: Self::accept_payload,
        get_payloads: |this| Some(Self::of(this).blocks.clone()),
        get_maximum_accepted: Self::get_maximum_accepted,
        accept_item: Self::accept_item,
        get_command_position: |this| Self::of(this).command_pos.get(),
        on_command: |this, target| Self::of(this).command_pos.set(Some(target)),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "UnitAssemblerBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    pub const PVT: PayloadBlockBuildVt = PayloadBlockBuildVt { accept_unit_payload: Self::accept_unit_payload, ..PayloadBlockBuild::PVT };

    /// The fields of a new `UnitAssemblerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnitAssemblerBuild {
        let c: &'static dyn ContentT = outer;
        UnitAssemblerBuild {
            payload_block_build: {
                let p = PayloadBlockBuild::new_part(outer);
                p.pvt.set(&UnitAssemblerBuild::PVT);
                p
            },
            outer: c.find_class::<UnitAssembler>().expect("ClassCastException: not a UnitAssembler"),
            read_units: RefCell::new(IntSeq::new()),
            when_synced_units: RefCell::new(IntSeq::new()),
            command_pos: Cell::new(None),
            units: RefCell::new(Vec::new()),
            modules: RefCell::new(Vec::new()),
            blocks: Rc::new(PayloadSeq::new()),
            progress: Cell::new(0.0),
            warmup: Cell::new(0.0),
            drone_warmup: Cell::new(0.0),
            power_warmup: Cell::new(0.0),
            same_type_warmup: Cell::new(0.0),
            invalid_warmup: Cell::new(0.0),
            current_tier: Cell::new(0),
            last_tier: Cell::new(-2),
            was_occupied: Cell::new(false),
            drone_progress: Cell::new(0.0),
            total_drone_progress: Cell::new(0.0),
        }
    }

    /// `new UnitAssemblerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnitAssemblerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnitAssemblerBuild {
        this.find_class::<UnitAssemblerBuild>().expect("ClassCastException: not a UnitAssemblerBuild")
    }

    /// `getUnitSpawn()`
    pub fn get_unit_spawn(&self, this: &dyn Buildingc) -> Vec2 {
        let ts = Vars::tilesize as f32;
        let len = ts * (self.outer.area_size.get() + this.block().size.get()) as f32 / 2.0;
        let unit_x = this.x() + Geometry::d4x(this.rotation()) as f32 * len;
        let unit_y = this.y() + Geometry::d4y(this.rotation()) as f32 * len;
        Vec2::new(unit_x, unit_y)
    }

    /// `moduleFits(Block other, float ox, float oy, int rotation)`
    pub fn module_fits(&self, this: &dyn Buildingc, other: &dyn BlockT, ox: f32, oy: f32, rotation: i32) -> bool {
        let ts = Vars::tilesize as f32;
        let dx = ox + Geometry::d4x(rotation) as f32 * (other.block().size.get() as f32 / 2.0 + 0.5) * ts;
        let dy = oy + Geometry::d4y(rotation) as f32 * (other.block().size.get() as f32 / 2.0 + 0.5) * ts;

        let spawn = self.get_unit_spawn(this);

        if Tile::relative_to_float(ox, oy, spawn.x, spawn.y) != rotation {
            return false;
        }

        let dst = (dx - spawn.x).abs().max((dy - spawn.y).abs());
        Mathf::equal(dst, ts * self.outer.area_size.get() as f32 / 2.0 - ts / 2.0)
    }

    /// `updateModules(UnitAssemblerModuleBuild build)`
    pub fn update_modules(&self, build: &Rc<dyn Buildingc>) {
        {
            let mut m = self.modules.borrow_mut();
            if !m.iter().any(|b| Rc::ptr_eq(b, build)) {
                m.push(build.clone());
            }
        }
        self.check_tier();
    }

    /// `removeModule(UnitAssemblerModuleBuild build)`
    pub fn remove_module(&self, build: &Rc<dyn Buildingc>) {
        self.modules.borrow_mut().retain(|b| !Rc::ptr_eq(b, build));
        self.check_tier();
    }

    /// `checkTier()`
    pub fn check_tier(&self) {
        let mut modules = self.modules.borrow_mut();
        modules.sort_by_key(|b| crate::world::blocks::units::unit_assembler_module::UnitAssemblerModuleBuild::of(&**b).tier());
        let mut max = 0;
        for m in modules.iter() {
            let tier = crate::world::blocks::units::unit_assembler_module::UnitAssemblerModuleBuild::of(&**m).tier();
            if tier == max || tier == max + 1 {
                max = tier;
            } else {
                // tier gap, TODO warning?
                break;
            }
        }

        self.current_tier.set(max);
    }

    /// `unit()`
    pub fn unit(&self) -> &'static dyn UnitTypeT {
        self.plan().unit()
    }

    /// `plan()`
    pub fn plan(&self) -> AssemblerUnitPlan {
        // clamp plan pos
        let plans = self.outer.plans.borrow();
        plans[(self.current_tier.get() as usize).min(plans.len() - 1)].clone()
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        // liquid is only consumed when building is being done
        this.enabled()
            && !me.was_occupied.get()
            && Units::can_create(this.team(), me.plan().unit())
            && me.outer.cons_payload.get().unwrap().efficiency(this) > 0.0
            && me.outer.cons_item.get().unwrap().efficiency(this) > 0.0
            && this.team().activate_unit_factories()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let pb = PayloadBlockBuild::of(this);
        let state = Vars::state();

        if !me.read_units.borrow().is_empty() {
            me.units.borrow_mut().clear();
            let ids: Vec<i32> = me.read_units.borrow().items[..me.read_units.borrow().size as usize].to_vec();
            for i in ids {
                if let Some(unit) = Groups::unit().get_by_id(i) {
                    me.units.borrow_mut().push(unit as Rc<dyn Unitc>);
                }
            }
            me.read_units.borrow_mut().clear();
        }

        if me.last_tier.get() != me.current_tier.get() {
            if me.last_tier.get() >= 0 {
                me.progress.set(0.0);
            }

            me.last_tier.set(if me.last_tier.get() == -2 { -1 } else { me.current_tier.get() });
        }

        // read newly synced drones on client end
        if (me.units.borrow().len() as i32) < o.drones_created.get() && me.when_synced_units.borrow().size > 0 {
            let ids: Vec<i32> = me.when_synced_units.borrow().items[..me.when_synced_units.borrow().size as usize].to_vec();
            for id in ids {
                if let Some(unit) = Groups::unit().get_by_id(id) {
                    let unit: Rc<dyn Unitc> = unit;
                    let mut units = me.units.borrow_mut();
                    if !units.iter().any(|u| Rc::ptr_eq(u, &unit)) {
                        units.push(unit);
                    }
                }
            }
        }

        me.units.borrow_mut().retain(|u| !(!u.is_added() || u.dead() || !(*u.controller()).controller_any().is::<AssemblerAI>()));

        // unsupported
        if !this.allow_update() {
            me.progress.set(0.0);
            for u in me.units.borrow().iter() {
                u.kill();
            }
            me.units.borrow_mut().clear();
        }

        let power_status = if !this.enabled() {
            0.0
        } else {
            match this.power().as_ref() {
                None => 1.0,
                Some(p) => p.status.get(),
            }
        };
        me.power_warmup.set(Mathf::lerp_delta(power_status, if power_status > 0.0001 { 1.0 } else { 0.0 }, 0.1));
        me.drone_warmup.set(Mathf::lerp_delta(
            me.drone_warmup.get(),
            if (me.units.borrow().len() as i32) < o.drones_created.get() { power_status } else { 0.0 },
            0.1,
        ));
        me.total_drone_progress.set(me.total_drone_progress.get() + me.drone_warmup.get() * this.delta());

        if (me.units.borrow().len() as i32) < o.drones_created.get() && this.enabled() && {
            me.drone_progress.set(me.drone_progress.get() + this.delta() * state.rules.unit_build_speed(this.team()) * power_status / o.drone_construct_time.get());
            me.drone_progress.get() >= 1.0
        } {
            if !Vars::net().client() {
                let unit = o.drone_type.get().expect("drone type").create(this.team());
                // If a unit isn't using AssemblerAI, it's bugged, likely because of an incorrect data patch or mod.
                // In that case, just ignore it and don't spawn anything
                if (*unit.controller()).controller_any().is::<AssemblerAI>() {
                    if let Some(bt) = unit.as_building_tetherc() {
                        bt.set_building(this.rc_buildingc());
                    }
                    crate::gen_::Posc::set(&*unit, this.x(), this.y());
                    unit.set_rotation(90.0);
                    unit.add();
                    me.units.borrow_mut().push(unit.clone());
                    crate::gen_::call::Call::assembler_drone_spawned(Some(this.tile()), unit.id());
                } else {
                    me.drone_progress.set(0.0);
                }
            }
        }

        if me.units.borrow().len() as i32 >= o.drones_created.get() {
            me.drone_progress.set(0.0);
        }

        let spawn = me.get_unit_spawn(this);

        if PayloadBlockBuild::move_in_payload(this) && !me.was_occupied.get() {
            let payload = pb.payload.borrow().clone().expect("payload");
            me.yeet_payload(this, &payload);
            *pb.payload.borrow_mut() = None;
        }

        // arrange units around perimeter
        for (i, unit) in me.units.borrow().iter().enumerate() {
            let ctrl = unit.controller();
            let ai = (*ctrl).controller_any().downcast_ref::<AssemblerAI>().expect("AssemblerAI");

            let mut p = Vec2::default();
            p.trns(i as f32 * 90.0 + 45.0, o.area_size.get() as f32 / 2.0 * mathf::sqrt2 * Vars::tilesize as f32).add(&spawn);
            *ai.target_pos.borrow_mut() = p;
            ai.target_angle.set(i as f32 * 90.0 + 45.0 + 180.0);
        }

        me.was_occupied.set(me.check_solid(&spawn, false));
        let visual_occupied = me.check_solid(&spawn, true);
        let in_position = me
            .units
            .borrow()
            .iter()
            .filter(|u| (*u.controller()).controller_any().downcast_ref::<AssemblerAI>().expect("AssemblerAI").in_position())
            .count();
        let eff = in_position as f32 / o.drones_created.get() as f32;

        me.same_type_warmup.set(Mathf::lerp_delta(me.same_type_warmup.get(), if me.was_occupied.get() && !visual_occupied { 0.0 } else { 1.0 }, 0.1));
        me.invalid_warmup.set(Mathf::lerp_delta(me.invalid_warmup.get(), if visual_occupied { 1.0 } else { 0.0 }, 0.1));

        let plan = me.plan();

        // check if all requirements are met
        if !me.was_occupied.get() && this.efficiency() > 0.0 && Units::can_create(this.team(), plan.unit()) {
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), this.efficiency(), 0.1));

            me.progress.set(me.progress.get() + this.edelta() * state.rules.unit_build_speed(this.team()) * eff / plan.time);
            if me.progress.get() >= 1.0 {
                crate::gen_::call::Call::assembler_unit_spawned(Some(this.tile()));
            }
        } else {
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 0.0, 0.1));
        }
    }

    /// `droneSpawned(int id)`
    pub fn drone_spawned(&self, this: &dyn Buildingc, id: i32) {
        Fx::spawn().at(this.x(), this.y());
        self.drone_progress.set(0.0);
        if Vars::net().client() {
            self.when_synced_units.borrow_mut().add(id);
        }
    }

    /// `spawned()`
    pub fn spawned(&self, this: &dyn Buildingc) {
        let plan = self.plan();
        let spawn = self.get_unit_spawn(this);
        this.consume();

        let unit = plan.unit().create(this.team());
        if unit.is_commandable() {
            if let Some(pos) = self.command_pos.get() {
                crate::ai::types::command_ai::CommandAI::command_position(&*unit.command(), Some(pos));
            }
        }
        crate::gen_::Posc::set(&*unit, spawn.x + Mathf::range(0.001), spawn.y + Mathf::range(0.001));
        unit.set_rotation(this.rotdeg());
        let target_build = unit.build_on();
        // 'source' is the target build instead of this building; this is because some blocks only accept things from certain angles, and this is a non-standard payload
        let payload: Rc<dyn Payload> = Rc::new(UnitPayload::new(unit.clone()));
        match target_build {
            Some(tb) if std::ptr::eq(tb.team(), this.team()) && tb.accept_payload(&tb, &payload) => {
                tb.handle_payload(&tb, &payload);
            }
            _ => {
                if !Vars::net().client() {
                    unit.add();
                    Units::notify_unit_spawn(&unit);
                }
            }
        }

        self.outer.create_sound.borrow().at_volume(spawn.x, spawn.y, 1.0 + Mathf::range(0.06), self.outer.create_sound_volume.get());

        self.progress.set(0.0);
        Fx::unit_assemble().at_rot_data(spawn.x, spawn.y, this.rotdeg() - 90.0, Some(Rc::new(plan.unit()) as arc_core::rt::java::AnyObj));
        self.blocks.clear();

        Events::fire(&UnitCreateEvent { unit, spawner: this.rc_buildingc(), spawner_unit: None });
    }

    /// `checkSolid(Vec2 v, boolean same)`
    pub fn check_solid(&self, v: &Vec2, same_type: bool) -> bool {
        let output = self.unit();
        let hsize = output.hit_size.get() * 1.4;
        let mut r = Rect::default();
        r.set_centered(v.x, v.y, output.hit_size.get());
        (!output.flying.get() && Vars::collisions().overlaps_tile(&r, Some(&EntityCollisions::solid)))
            || Units::any_entities_check(v.x - hsize / 2.0, v.y - hsize / 2.0, hsize, hsize, |u| {
                (!same_type || !same(u.type_(), output))
                    && !u.spawned_by_core()
                    && ((u.type_().allow_leg_step.get() && output.allow_leg_step.get())
                        || (output.flying.get() && u.is_flying())
                        || (!output.flying.get() && u.is_grounded()))
            })
    }

    /// @return true if this block is ready to produce units, e.g. requirements met
    pub fn ready(&self, this: &dyn Buildingc) -> bool {
        this.efficiency() > 0.0 && !self.was_occupied.get()
    }

    /// `yeetPayload(Payload payload)`
    pub fn yeet_payload(&self, this: &dyn Buildingc, payload: &Rc<dyn Payload>) {
        let spawn = self.get_unit_spawn(this);
        self.blocks.add(payload.content());
        let rot = payload.angle_to_xy(spawn.x, spawn.y);
        Fx::shoot_payload_driver().at_rot(payload.x(), payload.y(), rot);
        Fx::payload_deposit().at_rot_data(payload.x(), payload.y(), rot, Some(Rc::new(YeetData::new(spawn, payload.content())) as arc_core::rt::java::AnyObj));
        crate::gen_::Sounds::shootPayload().at_volume(this.x(), this.y(), 1.0 + Mathf::range(0.1), 1.0);
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        if !this.team().activate_unit_factories() {
            return BlockStatus::inactiveUnitFactory;
        }
        (PayloadBlockBuild::VT.status)(this)
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Self::of(this).progress.get() as f64;
        }
        (PayloadBlockBuild::VT.sense)(this, sensor)
    }

    /// `acceptUnitPayload(Unit unit)`
    pub fn accept_unit_payload(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) -> bool {
        let me = Self::of(this);
        let plan = me.plan();
        plan.requirements().iter().any(|b| {
            same(b.item, unit.type_())
                && me.blocks.get(unit.type_()) < Mathf::round(b.amount as f32 * Vars::state().rules.unit_cost(this.team()))
        })
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        use crate::world::blocks::units::unit_assembler_module::UnitAssemblerModuleBuild;
        let me = Self::of(this);
        let pb = PayloadBlockBuild::of(this);
        let plan = me.plan();
        let from_module = source.find_class::<UnitAssemblerModuleBuild>().is_some();
        let has_payload = pb.payload.borrow().clone();
        (has_payload.is_none() || from_module)
            && plan.requirements().iter().any(|b| {
                same(b.item, payload.content())
                    && me.blocks.get(payload.content())
                        < Mathf::round(b.amount as f32 * Vars::state().rules.unit_cost(this.team()))
                            - (if from_module && has_payload.as_ref().is_some_and(|p| p.content_equals(&**payload)) { 1 } else { 0 })
            })
    }

    /// `getMaximumAccepted(Item item)`
    pub fn get_maximum_accepted(this: &dyn Buildingc, item: &'static Item) -> i32 {
        let me = Self::of(this);
        let cap = me.outer.capacities.borrow().get(item.id.get() as usize).copied().unwrap_or(0);
        Mathf::round(cap as f32 * Vars::state().rules.unit_cost(this.team()))
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let me = Self::of(this);
        match me.plan().item_req {
            Some(req) => this.items().as_ref().unwrap().get(item) < Self::get_maximum_accepted(this, item) && req.iter().any(|s| std::ptr::eq(s.item, item)),
            None => false,
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadBlockBuild::VT.write)(this, write);
        let me = Self::of(this);

        write.f(me.progress.get());
        write.b(me.units.borrow().len() as i32);
        for unit in me.units.borrow().iter() {
            write.i(unit.id());
        }

        me.blocks.write(write);
        TypeIO::write_vec_nullable(write, me.command_pos.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadBlockBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.progress.set(read.f());
        let count = read.b();
        me.read_units.borrow_mut().clear();
        for _ in 0..count {
            me.read_units.borrow_mut().add(read.i());
        }
        me.when_synced_units.borrow_mut().clear();

        me.blocks.read(read);
        if revision >= 1 {
            me.command_pos.set(TypeIO::read_vec_nullable(read));
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &Rc<dyn UnlockableT>) {
    let _ = UnitAssembler::new;
}

#[allow(unused_variables)]
impl UnitAssembler {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (PayloadBlock::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssembler>().expect("ClassCastException: not a UnitAssembler");
        let ts = crate::vars::Vars::tilesize as f32;
        let (wx, wy) = (x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get());
        let mut rect = arc_core::math::geom::rect::Rect::default();
        let rect = this_.get_rect(&mut rect, wx, wy, rotation);
        crate::graphics::drawf::Drawf::dash_rect(if valid { crate::graphics::pal::Pal::accent } else { crate::graphics::pal::Pal::remove }, *rect);
    }

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssembler>().expect("ClassCastException: not a UnitAssembler");
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&(if plan.rotation.get() >= 2 { this_.side_region2.borrow().clone() } else { this_.side_region1.borrow().clone() }), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

#[allow(unused_variables)]
impl UnitAssembler {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PayloadBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssembler>().expect("ClassCastException: not a UnitAssembler");
        let mut plan_liquids = false;
        for plan in a.plans.borrow().iter() {
            if let Some(req) = plan.liquid_req.as_ref().filter(|r| !r.is_empty()) {
                for stack in req {
                    a.add_liquid_bar(stack.liquid);
                }
                plan_liquids = true;
            }
        }
        if plan_liquids {
            a.remove_bar("liquid");
        }
        a.add_bar("progress", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.progress", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(UnitAssemblerBuild::of(&*e1).progress.get() * 100.0, 0))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || UnitAssemblerBuild::of(&*e2).progress.get()),
            ))
        }));
        a.add_bar("units", crate::world::block::unit_cap_bar(std::rc::Rc::new(|e| Some(UnitAssemblerBuild::of(&**e).unit()))));
    }

}

#[allow(unused_variables)]
impl UnitAssembler {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<UnitAssembler>().expect("ClassCastException: not a UnitAssembler");
        (PayloadBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let plans: Vec<AssemblerUnitPlan> = a.plans.borrow().clone();
        stats.add(Stat::output(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            use arc_core::scene::element::ElementRef;
            use arc_core::util::scaling::Scaling;
            use arc_core::util::strings::Strings;
            use crate::ctype::unlockable_content::UnlockableExt;
            table.row();
            for (ttier, plan) in plans.iter().enumerate() {
                let ttier = ttier as i32;
                let plan = plan.clone();
                table.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), move |t| {
                    let unit = plan.unit.expect("unit");
                    let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = unit;
                    if unit.is_banned() {
                        t.image_color(Some(crate::gen_::Icon::cancel()), crate::graphics::pal::Pal::remove).size(40.0).pad(10.0);
                        return;
                    }
                    if u.unlocked_now() {
                        t.image_region(&u.unlockable_part().ui_icon.borrow().clone().unwrap_or_default()).scaling(Scaling::fit).size(40.0).pad(10.0).left().with(|i| StatValues::with_tooltip_default(&(i.clone() as ElementRef), Some(u)));
                        let (time, uname) = (plan.time, u.unlockable_part().localized_name.borrow().clone());
                        t.table_cons(|info| {
                            info.defaults().left();
                            info.add_str(&uname);
                            info.row();
                            info.add_str(&format!("{} {}", Strings::auto_fixed(time / 60.0, 1), arc_core::core::Core::bundle().get("unit.seconds"))).color(&arc_core::graphics::color::Color::lightGray);
                            if ttier > 0 {
                                info.row();
                                info.add_str(&format!("{}: {}", Stat::moduleTier().localized(), ttier)).color(&arc_core::graphics::color::Color::lightGray);
                            }
                        })
                        .left();
                        t.table_cons(|req| {
                            req.add_empty().grow(); // it refuses to go to the right unless I do this. please help.
                            req.table_cons(|solid| {
                                let mut length = 0;
                                if let Some(ir) = plan.item_req.as_ref() {
                                    for stack in ir {
                                        if length % 6 == 0 {
                                            solid.row();
                                        }
                                        solid.add(StatValues::stack(stack)).pad(5.0);
                                        length += 1;
                                    }
                                }
                                for stack in plan.requirements.iter().flatten() {
                                    if length % 6 == 0 {
                                        solid.row();
                                    }
                                    solid.add(StatValues::stack_content(stack.item, stack.amount)).pad(5.0);
                                    length += 1;
                                }
                            })
                            .right();
                            if let Some(stacks) = plan.liquid_req.as_ref() {
                                for stack in stacks {
                                    req.row();
                                    req.add_empty().grow(); // another one.
                                    req.add(StatValues::display_liquid(stack.liquid, stack.amount * 60.0, true)).right();
                                }
                            }
                        })
                        .grow()
                        .pad(10.0);
                    } else {
                        t.image_color(Some(crate::gen_::Icon::lock()), crate::graphics::pal::Pal::darkerGray).size(40.0).pad(10.0);
                    }
                })
                .grow_x()
                .pad(5.0);
                table.row();
            }
        }));
    }

}

#[allow(unused_variables, unused_imports)]
impl UnitAssemblerBuild {
    /// `drawSelect()`
    pub fn display(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ctype::unlockable_content::UnlockableExt;
        (PayloadBlockBuild::VT.display)(this, table);

        if !std::ptr::eq(this.team(), Vars::player().team()) {
            return;
        }

        table.row();
        let Some(b) = this.rc_buildingc() else { return };
        table
            .table_cons(move |t| {
                t.left().defaults().left();

                let me = Self::of(&*b);
                let mut prev: Option<&'static dyn BlockT> = None;
                for m in me.modules.borrow().iter() {
                    let mb = m.block();
                    if prev.is_some_and(|p| crate::ctype::content::same(p, mb)) {
                        continue;
                    }
                    // TODO crosses for missing reqs?
                    t.image_region(&mb.ui_icon.borrow().clone().unwrap_or_default()).size(Vars::iconMed).pad_right(4.0);

                    prev = Some(mb);
                }

                let b2 = b.clone();
                t.label(Rc::new(move || {
                    let u = Self::of(&*b2).unit();
                    format!("[accent] -> []{} {}", u.emoji(), u.unlockable_part().localized_name.borrow())
                }));
            })
            .pad(4.0)
            .pad_left(0.0)
            .fill_x()
            .left();
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::ctype::unlockable_content::UnlockableExt;
        use crate::gen_::{Healthc, Hitboxc, Posc, Rotc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::layer::Layer;
        use crate::graphics::pal::Pal;
        use crate::graphics::shaders::Shaders;
        use arc_core::graphics::color::Color;
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::angles::Angles;
        use arc_core::util::time::Time;
        let me = Self::of(this);
        let o = me.outer;
        let pb = &o.payload_block;
        let (x, y, rotation, rotdeg) = (Posc::x(this), Posc::y(this), this.rotation(), this.rotdeg());

        Draw::rect_region(&this.block().region.borrow(), x, y);

        // draw input conveyors
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) && i != rotation {
                Draw::rect_rot(&pb.in_region.borrow(), x, y, (i * 90 - 180) as f32);
            }
        }

        Draw::rect_rot(&if rotation >= 2 { &o.side_region2 } else { &o.side_region1 }.borrow(), x, y, rotdeg);

        Draw::z(Layer::blockOver);

        PayloadBlockBuild::of(this).pay_rotation.set(rotdeg);
        PayloadBlockBuild::draw_payload(this);

        Draw::z(Layer::blockOver + 0.1);

        Draw::rect_region(&pb.top_region.borrow(), x, y);

        if this.is_payload() {
            return;
        }

        // draw drone construction
        if me.drone_warmup.get() > 0.001 {
            let build = this.rc_buildingc().expect("ClassCastException: not a Building");
            Draw::draw(
                Layer::blockOver + 0.2,
                Rc::new(move || {
                    let me = Self::of(&*build);
                    let icon = me.outer.drone_type.get().expect("NullPointerException: droneType").unlockable_part().full_icon.borrow().clone().expect("NullPointerException: fullIcon");
                    Drawf::construct_building_size(&*build, &icon, Pal::accent, 0.0, me.drone_progress.get(), me.drone_warmup.get(), me.total_drone_progress.get(), 14.0);
                }),
            );
        }

        let spawn = me.get_unit_spawn(this);
        let plan = me.plan();
        let unit = plan.unit.expect("NullPointerException: unit");
        let icon = unit.unlockable_part().full_icon.borrow().clone().expect("NullPointerException: fullIcon");
        let hit_size = unit.hit_size.get();
        let warmup = me.warmup.get();

        // draw the unit construction as outline
        {
            let (icon, progress) = (icon.clone(), me.progress.get());
            Draw::draw(
                Layer::blockBuilding,
                Rc::new(move || {
                    Draw::color_ca(&Pal::accent, warmup);

                    let shader = Shaders::blockbuild();
                    *shader.region.borrow_mut() = icon.clone();
                    shader.time.set(Time::get().time);
                    shader.alpha.set(warmup);
                    // margin due to units not taking up whole region
                    shader.progress.set(Mathf::clamp01(progress + 0.05));

                    Draw::rect_rot(&icon, spawn.x, spawn.y, rotdeg - 90.0);
                    Draw::flush();
                    Draw::color();
                    shader.alpha.set(1.0);
                }),
            );
        }

        Draw::reset();

        Draw::z(Layer::buildBeam);

        // draw unit silhouette
        let invalid_warmup = me.invalid_warmup.get();
        let mut c: Color = Pal::accent;
        c.lerp(&Pal::remove, invalid_warmup);
        Draw::mixcol_a(&c, 1.0);
        Draw::alpha(me.power_warmup.get().min(me.same_type_warmup.get()));
        Draw::rect_rot(&icon, spawn.x, spawn.y, rotdeg - 90.0);

        // build beams do not draw when invalid
        Draw::alpha((1.0 - invalid_warmup).min(warmup));

        // draw build beams
        for unit in me.units.borrow().iter() {
            let controller = unit.controller();
            if !(*controller).controller_any().downcast_ref::<AssemblerAI>().expect("ClassCastException: not an AssemblerAI").in_position() {
                continue;
            }

            let offset = unit.type_().build_beam_offset.get();
            let (px, py) = (unit.x() + Angles::trnsx(unit.rotation(), offset), unit.y() + Angles::trnsy(unit.rotation(), offset));

            Drawf::build_beam(px, py, spawn.x, spawn.y, hit_size / 2.0);
        }

        // fill square in middle
        Fill::square(spawn.x, spawn.y, hit_size / 2.0);

        Draw::reset();

        Draw::z(Layer::buildBeam);

        let fulls = (o.area_size.get() * Vars::tilesize) as f32 / 2.0;

        // draw full area
        Lines::stroke_color(2.0, &Pal::accent);
        Draw::alpha(me.power_warmup.get());
        Drawf::dash_rect_basic(spawn.x - fulls, spawn.y - fulls, fulls * 2.0, fulls * 2.0);

        Draw::reset();

        let out_size = hit_size + 9.0;

        if invalid_warmup > 0.0 {
            // draw small square for area
            let mut c: Color = Pal::accent;
            c.lerp(&Pal::remove, invalid_warmup);
            c.a = invalid_warmup;
            Lines::stroke_color(2.0, &c);
            Drawf::dash_square_basic(spawn.x, spawn.y, out_size);
        }

        Draw::reset();
    }

    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (PayloadBlockBuild::VT.draw_select)(this);
        for module in me.modules.borrow().iter() {
            Drawf::selected_tile(&module.tile(), Pal::accent);
        }

        let mut c = Pal::accent;
        c.lerp(&Pal::remove, me.invalid_warmup.get());
        let mut r = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
        me.outer.get_rect(&mut r, x, y, this.rotation());
        Drawf::dash_rect(c, r);
    }
}

impl UnitAssembler {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssembler>().expect("UnitAssembler");
        vec![a.region.borrow().clone(), a.side_region1.borrow().clone(), a.top_region.borrow().clone()]
    }
}
