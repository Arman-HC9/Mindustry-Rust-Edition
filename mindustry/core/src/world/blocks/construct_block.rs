// port of: Mindustry-160.8/core/src/mindustry/world/blocks/ConstructBlock.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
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
use std::cell::{Cell, RefCell};
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::blocks::Blocks;
use crate::content::fx::Fx;
use crate::game::event_type::{BlockBuildEndEvent};
use crate::game::team::Team;
use crate::gen_::Unitc;
use crate::io::type_io::JObj;
use crate::logic::l_var::LObj;
use crate::logic::senseable::Sensed;
use crate::type_::item_stack::ItemStack;
use crate::world::tile::Tile;
use crate::world::blocks::storage::core_block::CoreBuild;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::environment::overlay_floor::OverlayFloor;
use crate::ctype::content::{leak, ContentVt};
use crate::vars::Vars;
use crate::world::block::{Block, BlockVt};

/// `consBlocks`
static CONS_BLOCKS: arc_core::rt::global::Global<[Option<&'static ConstructBlock>; crate::vars::Vars::maxBlockSize as usize]> =
    arc_core::rt::global::Global::lazy(|| [None; crate::vars::Vars::maxBlockSize as usize]);

/// `ConstructBlock`
pub struct ConstructBlock {
    pub block: Block,

}

impl std::ops::Deref for ConstructBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ConstructBlock, block, ConstructBlock::VT, unlockable);
crate::impl_block!(ConstructBlock, ConstructBlock::BVT);

impl ConstructBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.ConstructBlock", is_hidden: |_| true, ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ConstructBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `ConstructBlock(int size)`.
    pub fn new_part(size: i32) -> ConstructBlock {
        let this = ConstructBlock {
            block: Block::new_part(&format!("build{size}")),
        };
        this.size.set(size);
        this.update.set(true);
        this.health.set(10);
        this.consumes_tap.set(true);
        this.solidifes.set(true);
        this.generate_icons.set(false);
        this.in_editor.set(false);
        this.sync.set(true);
        this
    }

    /// `ConstructBlock(int size)`
    pub fn new(size: i32) -> &'static ConstructBlock {
        let b = leak(Self::new_part(size));
        Block::init(b);
        CONS_BLOCKS.get()[(size - 1) as usize] = Some(b);
        b
    }

    /// Returns a ConstructBlock by size.
    /// `get(int size)`
    pub fn get(size: i32) -> Option<&'static ConstructBlock> {
        if size > Vars::maxBlockSize {
            panic!("IllegalArgumentException: No. Don't place ConstructBlocks of size greater than {}", Vars::maxBlockSize);
        }
        CONS_BLOCKS.get()[(size - 1) as usize]
    }
}

thread_local! {
    static LAST_TIME: Cell<i64> = const { Cell::new(0) };
    static PITCH_SEQ: Cell<i32> = const { Cell::new(0) };
    static LAST_PLAYED: Cell<i64> = const { Cell::new(0) };
}

impl ConstructBlock {
    /// `deconstructFinish(Tile tile, Block block, Unit builder)`
    #[mindustry_attrs::remote(called = server, packet = "DeconstructFinishCallPacket")]
    pub fn deconstruct_finish(tile: Option<Rc<Tile>>, block: Option<&'static dyn BlockT>, builder: Option<Rc<dyn Unitc>>) {
        let (Some(tile), Some(block)) = (tile, block) else { return };
        let tile = &tile;
        let builder = builder.as_ref();
        let team = tile.team();
        if !Vars::headless() && Vars::fog_control().is_visible_tile(Some(Vars::player().team()), tile.x.get() as i32, tile.y.get() as i32) {
            block.break_effect.get().at_rot_color(tile.drawx(), tile.drawy(), block.size.get() as f32, block.map_color.get());
            if Self::should_play() {
                block.break_sound.borrow().at_pos_pitch(&**tile, if block.break_pitch_change.get() { Self::calc_pitch(false) } else { 1.0 });
            }
        }

        Events::fire(&BlockBuildEndEvent { tile: tile.clone(), unit: builder.cloned(), team, breaking: true, config: None });
        tile.remove();
    }

    /// `constructFinish(Tile tile, Block block, Unit builder, byte rotation, Team team, Object config)`
    #[mindustry_attrs::remote(called = server, packet = "ConstructFinishCallPacket")]
    pub fn construct_finish(tile: Option<Rc<Tile>>, block: Option<&'static dyn BlockT>, builder: Option<Rc<dyn Unitc>>, rotation: i8, team: Option<&'static Team>, config: Option<JObj>) {
        let (Some(tile), Some(block), Some(team)) = (tile, block, team) else { return };
        let tile = &tile;
        let builder = builder.as_ref();

        let healthf = match tile.build() {
            None => 1.0,
            Some(b) => b.healthf(),
        };
        let prev: Option<Vec<Rc<dyn Buildingc>>> = tile.build().and_then(|b| b.find_class::<ConstructBuild>().and_then(|co| co.prev_build.borrow().clone()));

        let block_c: &'static dyn ContentT = block;
        if block_c.find_class::<OverlayFloor>().is_some() {
            tile.set_overlay(block);
        } else if let Some(floor) = block_c.find_class::<Floor>() {
            tile.set_floor(block);

            if !tile.overlay().is_overlay() && !floor.supports_overlay.get() {
                tile.set_overlay(Blocks::air());
            }
        } else {
            tile.set_block_rot(block, team, rotation as i32);
        }

        if let Some(build) = tile.build() {
            if std::ptr::addr_eq(build.block() as *const dyn BlockT, block as *const dyn BlockT) {
                build.set_health(block.health.get() as f32 * healthf);

                if config.is_some() {
                    build.configured(builder, config.as_ref());
                }

                if let Some(prev) = &prev {
                    if !prev.is_empty() {
                        build.overwrote(&arc_core::struct_::seq::Seq::with(prev.clone()));
                    }
                }

                if let Some(b) = builder {
                    if let Some(name) = b.get_controller_name() {
                        build.set_last_accessed(Some(name));
                    }
                }

                Vars::indexer().notify_health_changed(build.clone());

                // `if(!headless && builder == player.unit()) tile.build.playerPlaced(config)`
                if !Vars::headless() && builder.is_some_and(|b| Vars::player_opt().and_then(|p| p.unit()).is_some_and(|u| Rc::ptr_eq(&u, b))) {
                    build.player_placed(config.clone());
                }
            }
        }

        // last builder was this local client player, call placed()
        if Vars::fog_control().is_visible_tile(Some(team), tile.x.get() as i32, tile.y.get() as i32) {
            block.place_effect.get().at_rot(tile.drawx(), tile.drawy(), block.size.get() as f32);
            if Self::should_play() {
                block.place_sound.borrow().at_pos_pitch(&**tile, if block.place_pitch_change.get() { Self::calc_pitch(true) } else { 1.0 });
            }
        }

        block.place_ended(tile, builder, rotation as i32, config.as_ref());
        Events::fire(&BlockBuildEndEvent { tile: tile.clone(), unit: builder.cloned(), team, breaking: false, config });
    }

    /// `shouldPlay()`
    pub fn should_play() -> bool {
        if Time::time_since_millis(LAST_PLAYED.with(|l| l.get())) >= 32 {
            LAST_PLAYED.with(|l| l.set(Time::millis()));
            true
        } else {
            false
        }
    }

    /// `calcPitch(boolean up)`
    pub fn calc_pitch(up: bool) -> f32 {
        if Time::time_since_millis(LAST_TIME.with(|l| l.get())) < 16 * 30 {
            LAST_TIME.with(|l| l.set(Time::millis()));
            let seq = PITCH_SEQ.with(|p| {
                p.set(p.get() + 1);
                if p.get() > 30 {
                    p.set(0);
                }
                p.get()
            });
            1.0 + Mathf::clamp01(seq as f32 / 30.0) * (if up { 1.9 } else { -0.4 })
        } else {
            PITCH_SEQ.with(|p| p.set(0));
            LAST_TIME.with(|l| l.set(Time::millis()));
            Mathf::random_range(0.7, 1.3)
        }
    }

    /// `playRepairSound(Team team, Tile tile)`
    pub fn play_repair_sound(team: &'static Team, tile: &Rc<Tile>) {
        if !Vars::headless() && Self::should_play() && Vars::fog_control().is_visible_tile(Some(team), tile.x.get() as i32, tile.y.get() as i32) {
            crate::gen_::Sounds::blockRepair().at_pos_pitch(&**tile, Self::calc_pitch(true));
        }
    }

    /// `constructed(Tile tile, Block block, Unit builder, byte rotation, Team team, Object config)`
    pub fn constructed(tile: &Rc<Tile>, block: &'static dyn BlockT, builder: Option<&Rc<dyn Unitc>>, rotation: i8, team: &'static Team, config: Option<JObj>) {
        crate::gen_::call::Call::construct_finish(Some(tile.clone()), Some(block), builder.cloned(), rotation, Some(team), config);
        if let Some(b) = tile.build() {
            b.placed();
        }
    }
}

/// `ConstructBlock.ConstructBuild`
pub struct ConstructBuild {
    pub building: Building,
    /// the outer block (`ConstructBlock.this`)
    pub outer: &'static ConstructBlock,
    pub current: Cell<&'static dyn BlockT>,
    pub previous: Cell<&'static dyn BlockT>,
    pub prev_build: RefCell<Option<Vec<Rc<dyn Buildingc>>>>,
    pub progress: Cell<f32>,
    pub build_cost: Cell<f32>,
    pub last_config: RefCell<Option<JObj>>,
    pub last_builder: RefCell<Option<Rc<dyn Unitc>>>,
    pub was_constructing: Cell<bool>,
    pub active_deconstruct: Cell<bool>,
    pub construct_color: Cell<f32>,
    pub accumulator: RefCell<Option<Vec<f32>>>,
    pub total_accumulator: RefCell<Option<Vec<f32>>>,
    pub items_left: RefCell<Option<Vec<i32>>>,
}

impl std::ops::Deref for ConstructBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ConstructBuild, building, ConstructBuild::VT);

impl ConstructBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if this.interactable(Vars::player().team()) { arc_core::graphics_class::SystemCursor::hand } else { arc_core::graphics_class::SystemCursor::arrow },
        draw: Self::draw,
        tapped: |this| {
            let me = Self::of(this);
            let current = me.current.get();
            // if the target is constructable, begin constructing
            let player = Vars::player();
            if current.is_placeable() && player.is_builder() {
                if let Some(input) = Vars::control().input_opt() {
                    if input.build_was_auto_paused.get() && !input.is_building.get() {
                        input.is_building.set(true);
                    }
                }
                let tile = this.tile();
                if let Some(u) = player.unit() {
                    let plan = crate::entities::units::build_plan::BuildPlan::new_config(tile.x.get() as i32, tile.y.get() as i32, this.rotation(), Some(current), me.last_config.borrow().clone());
                    u.add_build_tail(std::rc::Rc::new(plan), false);
                }
            }
        },
        get_display_name: |this| arc_core::core::Core::bundle().format("block.constructing", &[arc_core::rt::message_format::FmtArg::Str(Self::of(this).current.get().localized_name.borrow().clone())]),
        get_display_icon: |this| Self::of(this).current.get().full_icon.borrow().clone(),
        check_solid: |this| { let me = Self::of(this); me.current.get().solid.get() || me.previous.get().solid.get() },
        sense: Self::sense,
        sense_object: Self::sense_object,
        on_destroyed: Self::on_destroyed,
        update_tile: Self::update_tile,
        progress: |this| Self::of(this).progress.get(),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ConstructBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::graphics::shaders::Shaders;
        use std::rc::Rc;
        let me = Self::of(this);
        let current = me.current.get();
        let previous = me.previous.get();
        // do not draw air
        if current.is_air() {
            return;
        }

        let same = std::ptr::addr_eq(previous as *const dyn BlockT, current as *const dyn BlockT);
        if !same && !previous.is_air() {
            let __tmp = previous.full_icon.borrow().clone();
            if let Some(icon) = __tmp {
                if icon.found() {
                    Draw::rect_rot(&icon, this.x(), this.y(), if previous.rotate.get() { this.rotdeg() } else { 0.0 });
                }
            }
        }

        let (x, y, rotdeg) = (this.x(), this.y(), this.rotdeg());
        let (progress, color) = (me.progress.get(), me.construct_color.get());
        Draw::draw(
            Layer::blockBuilding,
            Rc::new(move || {
                Draw::color_lerp(&Pal::accent, &Pal::remove, color);
                let no_overrides = current.region_rotated1.get() == -1 && current.region_rotated2.get() == -1;

                for (i, region) in current.get_generated_icons().iter().enumerate() {
                    let bb = Shaders::blockbuild();
                    *bb.region.borrow_mut() = region.clone();
                    bb.time.set(Time::get().time);
                    bb.progress.set(progress);

                    let i = i as i32;
                    Draw::rect_rot(region, x, y, if current.rotate.get() && (no_overrides || current.region_rotated2.get() == i || current.region_rotated1.get() == i) { rotdeg + current.visual_rotation_offset.get() } else { 0.0 });
                    Draw::flush();
                }

                Draw::color();
            }),
        );
    }

    /// The fields of a new `ConstructBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ConstructBuild {
        let c: &'static dyn ContentT = outer;
        ConstructBuild {
            building: Building::new_part(),
            outer: c.find_class::<ConstructBlock>().expect("ClassCastException: not a ConstructBlock"),
            current: Cell::new(Blocks::air()),
            previous: Cell::new(Blocks::air()),
            prev_build: RefCell::new(None),
            progress: Cell::new(0.0),
            build_cost: Cell::new(0.0),
            last_config: RefCell::new(None),
            last_builder: RefCell::new(None),
            was_constructing: Cell::new(false),
            active_deconstruct: Cell::new(false),
            construct_color: Cell::new(0.0),
            accumulator: RefCell::new(None),
            total_accumulator: RefCell::new(None),
            items_left: RefCell::new(None),
        }
    }

    /// `new ConstructBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ConstructBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ConstructBuild {
        this.find_class::<ConstructBuild>().expect("ClassCastException: not a ConstructBuild")
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        match sensor {
            LAccess::progress => Mathf::clamp01(me.progress.get()) as f64,
            LAccess::breaking => if me.active_deconstruct.get() { 1.0 } else { 0.0 },
            _ => (Building::VT.sense)(this, sensor),
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> Sensed {
        match sensor {
            LAccess::building => Sensed::Value(Some(LObj::Content(Self::of(this).current.get()))),
            _ => (Building::VT.sense_object)(this, sensor),
        }
    }

    /// `onDestroyed()`
    pub fn on_destroyed(this: &dyn Buildingc) {
        Fx::block_explosion_smoke().at_pos(&*this.tile());
        let floor = this.tile().floor();
        if !floor.solid.get() && floor.has_surface() {
            crate::entities::effect_class::Effect::rubble(this.x(), this.y(), this.block().size.get());
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        // auto-remove air blocks
        if std::ptr::addr_eq(me.current.get() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
            this.remove();
        }

        me.construct_color.set(Mathf::lerp_delta(me.construct_color.get(), if me.active_deconstruct.get() { 1.0 } else { 0.0 }, 0.2));
        me.active_deconstruct.set(false);
    }

    /// `construct(Unit builder, Building core, float amount, Object config)`
    pub fn construct(this: &dyn Buildingc, builder: &Rc<dyn Unitc>, core: Option<&Rc<dyn Buildingc>>, amount: f32, config: Option<JObj>) {
        let me = Self::of(this);
        if me.accumulator.borrow().is_none() || me.total_accumulator.borrow().is_none() {
            return;
        }

        me.was_constructing.set(true);
        me.active_deconstruct.set(false);

        if builder.is_player() {
            *me.last_builder.borrow_mut() = Some(builder.clone());
        }

        *me.last_config.borrow_mut() = config.clone();

        let current = me.current.get();
        let reqs: Vec<ItemStack> = current.requirements.borrow().clone();
        if reqs.len() != me.accumulator.borrow().as_ref().unwrap().len() || me.total_accumulator.borrow().as_ref().unwrap().len() != reqs.len() {
            me.set_construct(this, me.previous.get(), current);
        }

        let rules = &mut Vars::state().rules;
        let team_infinite = this.team().rules().infinite_resources;
        let infinite = team_infinite || rules.infinite_resources;
        let build_cost_multiplier = rules.build_cost_multiplier;

        let mut max_progress = match core {
            Some(c) if !team_infinite => me.check_required(this, c, amount, false),
            _ => amount,
        };

        for (i, req) in reqs.iter().enumerate() {
            let reqamount = Mathf::round(build_cost_multiplier * req.amount as f32);
            let mut acc = me.accumulator.borrow_mut();
            let mut tot = me.total_accumulator.borrow_mut();
            let (acc, tot) = (acc.as_mut().unwrap(), tot.as_mut().unwrap());
            // add min amount progressed to the accumulator
            acc[i] += (reqamount as f32 * max_progress).min(reqamount as f32 - tot[i]);
            tot[i] = (tot[i] + reqamount as f32 * max_progress).min(reqamount as f32);
        }

        max_progress = match core {
            Some(c) if !team_infinite => me.check_required(this, c, max_progress, true),
            _ => max_progress,
        };

        me.progress.set(Mathf::clamp01(me.progress.get() + max_progress));

        if me.progress.get() >= 1.0 || Vars::state().rules.infinite_resources {
            let mut can_finish = !current.is_over_placement_limit(this.team());

            // set the cost to deconstruct
            if !infinite {
                let n = me.items_left.borrow().as_ref().unwrap().len();
                for i in 0..n {
                    let left = me.items_left.borrow().as_ref().unwrap()[i];
                    if left > 0 {
                        if let Some(c) = core.filter(|c| c.items().as_ref().unwrap().has_amount(reqs[i].item, left)) {
                            c.items().as_mut().unwrap().remove(reqs[i].item, left);
                            me.items_left.borrow_mut().as_mut().unwrap()[i] = 0;
                        } else {
                            can_finish = false;
                            break;
                        }
                    }
                }
            }

            if can_finish {
                if me.last_builder.borrow().is_none() {
                    *me.last_builder.borrow_mut() = Some(builder.clone());
                }

                if !Vars::net().client() {
                    let lb = me.last_builder.borrow().clone();
                    ConstructBlock::constructed(&this.tile(), current, lb.as_ref(), this.rotation() as i8, builder.team(), config);
                }
            }
        }
    }

    /// `deconstruct(Unit builder, CoreBuild core, float amount)`
    pub fn deconstruct(this: &dyn Buildingc, builder: &Rc<dyn Unitc>, core: Option<&Rc<dyn Buildingc>>, amount: f32) {
        let me = Self::of(this);
        if me.accumulator.borrow().is_none() || me.total_accumulator.borrow().is_none() {
            return;
        }

        // reset accumulated resources when switching modes
        if me.was_constructing.get() {
            me.accumulator.borrow_mut().as_mut().unwrap().iter_mut().for_each(|v| *v = 0.0);
            me.total_accumulator.borrow_mut().as_mut().unwrap().iter_mut().for_each(|v| *v = 0.0);
        }

        me.was_constructing.set(false);
        me.active_deconstruct.set(true);
        let rules = &Vars::state().rules;
        let deconstruct_multiplier = rules.deconstruct_refund_multiplier;
        let build_cost_multiplier = rules.build_cost_multiplier;
        let infinite_rules = rules.infinite_resources;

        if builder.is_player() {
            *me.last_builder.borrow_mut() = Some(builder.clone());
        }

        let current = me.current.get();
        let requirements: Vec<ItemStack> = current.requirements.borrow().clone();

        if requirements.len() != me.accumulator.borrow().as_ref().unwrap().len() || me.total_accumulator.borrow().as_ref().unwrap().len() != requirements.len() {
            me.set_deconstruct(this, current);
        }

        // make sure you take into account that you can't deconstruct more than there is deconstructed
        let clamped_amount = amount.min(me.progress.get());

        for (i, req) in requirements.iter().enumerate() {
            let reqamount = Mathf::round(build_cost_multiplier * req.amount as f32);
            let accumulated;
            {
                let mut acc = me.accumulator.borrow_mut();
                let mut tot = me.total_accumulator.borrow_mut();
                let (acc, tot) = (acc.as_mut().unwrap(), tot.as_mut().unwrap());
                // add scaled amount progressed to the accumulator
                acc[i] += (clamped_amount * deconstruct_multiplier * reqamount as f32).min(deconstruct_multiplier * reqamount as f32 - tot[i]);
                tot[i] = (tot[i] + reqamount as f32 * clamped_amount * deconstruct_multiplier).min(reqamount as f32);
                // get amount
                accumulated = acc[i] as i32;
            }

            // if it's positive, add it to the core
            if clamped_amount > 0.0 && accumulated > 0 {
                // only accept items that are unlocked
                if let Some(c) = core.filter(|_| crate::ctype::unlockable_content::UnlockableExt::unlocked_now_host(req.item)) {
                    let cap = c.find_class::<CoreBuild>().expect("CoreBuild").storage_capacity.get();
                    let accepting = accumulated.min(cap - c.items().as_ref().unwrap().get(req.item));
                    // transfer items directly, as this is not production.
                    if !infinite_rules {
                        c.items().as_mut().unwrap().add(req.item, accepting);
                    }
                    me.items_left.borrow_mut().as_mut().unwrap()[i] += accepting;
                    me.accumulator.borrow_mut().as_mut().unwrap()[i] -= accepting as f32;
                } else {
                    me.accumulator.borrow_mut().as_mut().unwrap()[i] -= accumulated as f32;
                }
            }
        }

        me.progress.set(Mathf::clamp01(me.progress.get() - amount));

        if me.progress.get() <= current.deconstruct_threshold.get() || infinite_rules {
            // add any leftover items that weren't refunded
            if let Some(c) = core {
                if !infinite_rules {
                    let cap = c.find_class::<CoreBuild>().expect("CoreBuild").storage_capacity.get();
                    let n = me.items_left.borrow().as_ref().unwrap().len();
                    for i in 0..n {
                        let target = Mathf::round(requirements[i].amount as f32 * build_cost_multiplier * deconstruct_multiplier);
                        let remaining = target - me.items_left.borrow().as_ref().unwrap()[i];

                        if crate::ctype::unlockable_content::UnlockableExt::unlocked_now_host(requirements[i].item) {
                            let have = c.items().as_ref().unwrap().get(requirements[i].item);
                            c.items().as_mut().unwrap().add(requirements[i].item, Mathf::clamp_int(remaining, 0, cap - have));
                        }
                        me.items_left.borrow_mut().as_mut().unwrap()[i] = target;
                    }
                }
            }

            if me.last_builder.borrow().is_none() {
                *me.last_builder.borrow_mut() = Some(builder.clone());
            }
            let lb = me.last_builder.borrow().clone();
            crate::gen_::call::Call::deconstruct_finish(Some(this.tile()), Some(current), lb.clone());
        }
    }

    /// `checkRequired(ItemModule inventory, float amount, boolean remove)`
    fn check_required(&self, this: &dyn Buildingc, core: &Rc<dyn Buildingc>, amount: f32, remove: bool) -> f32 {
        let mut max_progress = amount;
        let rules = &Vars::state().rules;
        let infinite = this.team().rules().infinite_resources || rules.infinite_resources;
        let build_cost_multiplier = rules.build_cost_multiplier;
        let reqs: Vec<ItemStack> = self.current.get().requirements.borrow().clone();

        for (i, req) in reqs.iter().enumerate() {
            // don't take items that are already done being built
            if self.items_left.borrow().as_ref().unwrap()[i] == 0 {
                continue;
            }

            let sclamount = Mathf::round(build_cost_multiplier * req.amount as f32);
            // calculate items that are required now
            let required = self.accumulator.borrow().as_ref().unwrap()[i] as i32;

            let have = core.items().as_ref().unwrap().get(req.item);
            if have == 0 && sclamount != 0 {
                // if there's no items, you can't build anything.
                max_progress = 0.0;
            } else if required > 0 {
                // if this amount is positive...
                // calculate how many items it can actually use
                let max_use = required.min(have);
                // get this fraction
                let fraction = max_use as f32 / required as f32;
                // move the progress if that's lower
                max_progress = max_progress.min(max_progress * fraction);

                self.accumulator.borrow_mut().as_mut().unwrap()[i] -= max_use as f32;

                // remove stuff that is actually used
                if remove && !infinite {
                    core.items().as_mut().unwrap().remove(req.item, max_use);
                    self.items_left.borrow_mut().as_mut().unwrap()[i] -= max_use;
                }
            }
        }

        max_progress
    }

    /// `setConstruct(Block previous, Block block)`
    pub fn set_construct(&self, this: &dyn Buildingc, previous: &'static dyn BlockT, block: &'static dyn BlockT) {
        self.construct_color.set(0.0);
        self.was_constructing.set(true);
        self.current.set(block);
        self.previous.set(previous);
        let mult = Vars::state().rules.build_cost_multiplier;
        self.build_cost.set(block.build_time.get() * mult);
        let reqs: Vec<ItemStack> = block.requirements.borrow().clone();
        *self.items_left.borrow_mut() = Some(reqs.iter().map(|r| Mathf::round(r.amount as f32 * mult)).collect());
        *self.accumulator.borrow_mut() = Some(vec![0.0; reqs.len()]);
        *self.total_accumulator.borrow_mut() = Some(vec![0.0; reqs.len()]);
        Vars::pathfinder().update_tile(&this.tile());
    }

    /// `setDeconstruct(Block previous)`
    pub fn set_deconstruct(&self, this: &dyn Buildingc, previous: &'static dyn BlockT) {
        self.construct_color.set(1.0);
        self.was_constructing.set(false);
        self.previous.set(previous);
        self.progress.set(1.0);
        self.current.set(previous);
        self.build_cost.set(previous.build_time.get() * Vars::state().rules.build_cost_multiplier);
        let n = previous.requirements.borrow().len();
        *self.items_left.borrow_mut() = Some(vec![0; n]);
        *self.accumulator.borrow_mut() = Some(vec![0.0; n]);
        *self.total_accumulator.borrow_mut() = Some(vec![0.0; n]);
        Vars::pathfinder().update_tile(&this.tile());
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.progress.get());
        write.s(me.previous.get().id.get() as i32);
        write.s(me.current.get().id.get() as i32);

        match me.accumulator.borrow().as_ref() {
            None => write.b(-1),
            Some(acc) => {
                write.b(acc.len() as i32);
                let tot = me.total_accumulator.borrow();
                let left = me.items_left.borrow();
                for i in 0..acc.len() {
                    write.f(acc[i]);
                    write.f(tot.as_ref().unwrap()[i]);
                    write.i(left.as_ref().unwrap()[i]);
                }
            }
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.progress.set(read.f());
        let pid = read.s() as i32;
        let rid = read.s() as i32;
        let acsize = read.b();

        if acsize != -1 {
            let n = acsize as usize;
            let mut acc = vec![0.0; n];
            let mut tot = vec![0.0; n];
            let mut left = vec![0; n];
            for i in 0..n {
                acc[i] = read.f();
                tot[i] = read.f();
                if revision >= 1 {
                    left[i] = read.i();
                }
            }
            *me.accumulator.borrow_mut() = Some(acc);
            *me.total_accumulator.borrow_mut() = Some(tot);
            *me.items_left.borrow_mut() = Some(left);
        }

        if pid != -1 {
            me.previous.set(Vars::content().block_by_id(pid).unwrap_or(Blocks::air()));
        }
        if rid != -1 {
            me.current.set(Vars::content().block_by_id(rid).unwrap_or(Blocks::air()));
        }

        me.build_cost.set(me.current.get().build_time.get() * Vars::state().rules.build_cost_multiplier);
    }
}
