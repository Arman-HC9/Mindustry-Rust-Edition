// port of: Mindustry-160.8/core/src/mindustry/entities/comp/BuildingComp.java

//! Port notes: `Building` is the non-final entity definition: the generator writes the base class `Building`, its
//! class table `BuildingVt` and `impl_building!` (see `gen_entity_open`); the block classes declare their building
//! class in `BlockVt.build_type`. `tile`/`block` are nullable fields in Java (null before `init`/`create`): their
//! accessors are `tile_opt()`/`block_opt()`, and `tile()`/`block()` read them like Java (NullPointerException if
//! unset). Overloads: `nearby(int, int)` = `nearby_xy`, `relativeTo(Tile)` = `relative_to_tile`,
//! `relativeTo(Building)` = `relative_to_build`, `applyHealSuppression(float, Color)` = `apply_heal_suppression_color`,
//! `damage(Team, float)` = `damage_team`, `dumpAccumulate(Item)` = `dump_accumulate_item`, `dump(Item)` = `dump_item`,
//! `read(Reads, byte)` = `read_revision` (EntityComp has `read(Reads)`).

use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::{Mathf, java_fmax, java_fmin};
use arc_core::rt::global::Global;
use arc_core::rt::java::AnyObj;
use arc_core::struct_::seq::Seq;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::fx::Fx;
use crate::ctype::content::ContentExt;
use crate::game::team::Team;
use crate::gen_::*;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::type_::item::Item;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::edges::Edges;
use crate::world::meta::block_status::BlockStatus;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::world::blocks::power::power_graph::PowerGraph;
use crate::world::consumers::consume::ConsumeT;
use crate::world::consumers::consume_power::ConsumePowerT;
use crate::world::modules::block_module::BlockModule;
use crate::world::modules::item_module::ItemModule;
use crate::world::modules::liquid_module::LiquidModule;
use crate::world::modules::power_module::PowerModule;
use crate::world::tile::Tile;

#[implements(
    Posc,
    Teamc,
    Healthc,
    Buildingc,
    Timerc,
    arc_core::math::geom::quad_tree::QuadTreeObject,
    crate::entities::sized::Sized_
)]
#[entity_def(Buildingc; exclude_groups = ["all"], is_final = false, genio = false, serialize = false)]
#[component(base = true, gen_interface = false)]
pub struct BuildingComp {
    #[transient]
    #[getter(tile_opt)]
    tile: Option<Rc<Tile>>,
    #[transient]
    #[getter(block_opt)]
    block: Option<&'static dyn BlockT>,
    #[transient]
    #[init(Seq::with_capacity(6))]
    proximity: Seq<Rc<dyn Buildingc>>,
    #[transient]
    cdump: i32,
    #[transient]
    rotation: i32,
    #[transient]
    last_accessed: Option<String>,
    #[transient]
    visual_liquid: f32,

    /// TODO Each bit corresponds to a team ID. Only 64 are supported. Does not work on servers.
    #[transient]
    visible_flags: i64,
    /// used only by the block renderer when fog is on (TODO replace with discovered check?)
    #[transient]
    was_visible: bool,

    #[transient]
    #[init(true)]
    enabled: bool,
    #[transient]
    last_disabler: Option<Rc<dyn Buildingc>>,

    power: Option<PowerModule>,
    items: Option<ItemModule>,
    liquids: Option<LiquidModule>,

    /// Base efficiency. Takes the minimum value of all consumers.
    #[transient]
    efficiency: f32,
    /// Same as efficiency, but for optional consumers only.
    #[transient]
    optional_efficiency: f32,
    /// The efficiency this block *would* have if shouldConsume() returned true.
    #[transient]
    potential_efficiency: f32,
    /// Whether there are any consumers (aside from power) that have efficiency > 0.
    #[transient]
    should_consume_power: bool,

    #[transient]
    #[init(-1.0)]
    heal_suppression_time: f32,
    #[transient]
    #[init(-120.0 * 10.0)]
    last_heal_time: f32,
    #[transient]
    #[cell]
    #[init(crate::graphics::pal::Pal::sapBullet)]
    suppress_color: arc_core::graphics::color::Color,

    #[transient]
    #[init(-crate::entities::comp::building_comp::BuildingComp::recentDamageTime)]
    last_damage_time: f32,
    #[transient]
    #[init(1.0)]
    time_scale: f32,
    #[transient]
    time_scale_duration: f32,
    #[transient]
    dump_accum: f32,

    #[transient]
    sleeping: bool,
    #[transient]
    sleep_time: f32,
    #[transient]
    initialized: bool,

    /// used only by the indexer
    #[transient]
    was_damaged: bool,
    #[transient]
    indexer_build_index: i32,
    #[transient]
    indexer_build_type_index: i32,
}

/// `sleepingEntities`
static SLEEPING_ENTITIES: Global<i32> = Global::lazy(|| 0);

/// `ObjectSet<Building>.add`: Java iterates such sets in identity-hash order (arbitrary); here, insertion order.
pub(crate) fn set_add(set: &mut Vec<Rc<dyn Buildingc>>, b: Rc<dyn Buildingc>) {
    if !set.iter().any(|o| same_build(o, &b)) {
        set.push(b);
    }
}

/// Iteration over a set filled by `set_add`.
pub(crate) fn set_iter(set: &[Rc<dyn Buildingc>]) -> impl Iterator<Item = &Rc<dyn Buildingc>> {
    set.iter()
}

/// `==` on buildings.
pub fn same_build(a: &Rc<dyn Buildingc>, b: &Rc<dyn Buildingc>) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}

fn same_team(a: &Team, b: &Team) -> bool {
    std::ptr::eq(a, b)
}

impl BuildingComp {
    pub const timeToSleep: f32 = 60.0 * 1.0;
    pub const recentDamageTime: f32 = 60.0 * 5.0;

    /// `sleepingEntities`
    pub fn sleeping_entities() -> i32 {
        *SLEEPING_ENTITIES.get()
    }

    // region vars and initialization

    /// `self()`
    fn self_<E: Buildingc + ?Sized>(this: &E) -> Rc<dyn Buildingc> {
        this.rc_buildingc().expect("building is not shared")
    }

    /// `tile` (NullPointerException when unset, as in Java)
    pub fn tile<E: Buildingc + ?Sized>(this: &E) -> Rc<Tile> {
        this.tile_opt()
            .unwrap_or_else(|| panic!("NullPointerException: Building.tile is null"))
    }

    /// `block` (NullPointerException when unset, as in Java)
    pub fn block<E: Buildingc + ?Sized>(this: &E) -> &'static dyn BlockT {
        this.block_opt()
            .unwrap_or_else(|| panic!("NullPointerException: Building.block is null"))
    }

    /// Sets this tile entity data to this and adds it if necessary.
    /// `init(Tile tile, Team team, boolean shouldAdd, int rotation)`
    pub fn init<E: Buildingc + ?Sized>(
        this: &E,
        tile: Rc<Tile>,
        team: &'static Team,
        should_add: bool,
        rotation: i32,
    ) -> Rc<dyn Buildingc> {
        if !this.initialized() {
            this.create(tile.block(), team);
        } else if this.block().has_power.get() {
            this.power().expect("NullPointerException: power").init.set(false);
            // reinit power graph
            PowerGraph::new().add(Some(&Self::self_(this)));
        }
        this.proximity().clear();
        this.set_rotation(rotation);
        this.set_tile(Some(tile.clone()));

        this.set(tile.drawx(), tile.drawy());

        if should_add {
            this.add();

            if !std::sync::Arc::ptr_eq(&this.block().ambient_sound.borrow(), &crate::gen_::Sounds::none()) && !Vars::headless() {
                if let Some(me) = this.rc_buildingc() {
                    Vars::control().sound.add_ambient_source(Rc::new(BuildingAmbient(me)));
                }
            }
        }

        this.check_allow_update();
        this.created();

        Self::self_(this)
    }

    /// Sets up all the necessary variables, but does not add this entity anywhere.
    /// `create(Block block, Team team)`
    pub fn create<E: Buildingc + ?Sized>(
        this: &E,
        block: &'static dyn BlockT,
        team: &'static Team,
    ) -> Rc<dyn Buildingc> {
        this.set_block(Some(block));
        this.set_team(team);

        this.set_health(block.health.get() as f32);
        this.set_max_health(block.health.get() as f32);
        *this.timer() = arc_core::util::interval::Interval::with_capacity(block.timers.get());

        if block.has_items.get() {
            this.set_items(Some(ItemModule::new()));
        }
        if block.has_liquids.get() {
            this.set_liquids(Some(LiquidModule::new()));
        }
        if block.has_power.get() {
            this.set_power(Some(PowerModule::new()));
            let graph = this.power().as_ref().unwrap().graph();
            graph.add(Some(&Self::self_(this)));
        }

        this.set_initialized(true);

        Self::self_(this)
    }

    /// `add()`
    pub fn add<E: Buildingc + ?Sized>(this: &E) {
        let graph = this.power().as_ref().map(|p| p.graph());
        if let Some(graph) = graph {
            graph.check_add();
        }
    }

    /// `kill()`
    #[replace]
    pub fn kill<E: Buildingc + ?Sized>(this: &E) {
        crate::gen_::call::Call::build_destroyed(this.rc_buildingc());
    }

    /// `tileX()`
    #[replace]
    pub fn tile_x<E: Buildingc + ?Sized>(this: &E) -> i32 {
        this.tile().x.get() as i32
    }

    /// `tileY()`
    #[replace]
    pub fn tile_y<E: Buildingc + ?Sized>(this: &E) -> i32 {
        this.tile().y.get() as i32
    }

    // endregion
    // region io

    /// `writeBase(Writes write)` (final)
    pub fn write_base<E: Buildingc + ?Sized>(this: &E, write: &mut Writes) {
        // TODO: this code is a legacy mess; in future versions, it should be replaced with a different system that has
        // a 1-integer module bitmask + byte version.
        let write_visibility = Vars::state().rules.fog && this.visible_flags() != 0;

        write.f(this.health());
        write.b(this.rotation() | 0b10000000);
        write.b(this.team().id);
        write.b(if write_visibility { 4 } else { 3 }); // version
        write.b(if this.enabled() { 1 } else { 0 });
        // write presence of items/power/liquids/cons, so removing/adding them does not corrupt future saves.
        write.b(this.module_bitmask());
        if let Some(items) = this.items().as_ref() {
            items.write(write);
        }
        if let Some(power) = this.power().as_ref() {
            power.write(write);
        }
        if let Some(liquids) = this.liquids().as_ref() {
            liquids.write(write);
        }

        // write timescale if relevant
        if this.time_scale() != 1.0 {
            write.f(this.time_scale());
            write.f(this.time_scale_duration());
        }

        if let Some(d) = this.last_disabler() {
            if d.is_valid() {
                write.i(d.pos());
            }
        }

        // efficiency is written as two bytes to save space
        write.b((Mathf::clamp01(this.efficiency()) * 255.0) as i32 as i8 as i32);
        write.b((Mathf::clamp01(this.optional_efficiency()) * 255.0) as i32 as i8 as i32);

        // only write visibility when necessary, saving 8 bytes - implies new version
        if write_visibility {
            write.l(this.visible_flags());
        }
    }

    /// `readBase(Reads read)` (final)
    pub fn read_base<E: Buildingc + ?Sized>(this: &E, read: &mut Reads) {
        // cap health by block health in case of nerfs
        this.set_health(java_fmin(read.f(), this.block().health.get() as f32));
        let rot = read.b();
        this.set_team(Team::get(read.b() as i32));

        this.set_rotation(rot as i32 & 0b01111111);

        let mut module_bits = this.module_bitmask();
        let mut legacy = true;
        let mut version: i8 = 0;

        // new version
        if (rot as i32 & 0b10000000) != 0 {
            version = read.b(); // version of entity save
            if version >= 1 {
                let on = read.b();
                this.set_enabled(on == 1);
            }

            // get which modules should actually be read; this was added in version 2
            if version >= 2 {
                module_bits = read.ub();
            }
            legacy = false;
        }

        if (module_bits & 1) != 0 {
            let has = this.items().is_some();
            if has {
                this.items().as_mut().unwrap().read_legacy(read, legacy);
            } else {
                ItemModule::new().read_legacy(read, legacy);
            }
        }
        if (module_bits & (1 << 1)) != 0 {
            let has = this.power().is_some();
            if has {
                this.power().as_mut().unwrap().read_legacy(read, legacy);
            } else {
                PowerModule::new().read_legacy(read, legacy);
            }
        }
        if (module_bits & (1 << 2)) != 0 {
            let has = this.liquids().is_some();
            if has {
                this.liquids().as_mut().unwrap().read_legacy(read, legacy);
            } else {
                LiquidModule::new().read_legacy(read, legacy);
            }
        }
        // 1 << 3 is skipped (old consume module)
        if (module_bits & (1 << 4)) != 0 {
            this.set_time_scale(read.f());
            this.set_time_scale_duration(read.f());
        }
        if (module_bits & (1 << 5)) != 0 {
            this.set_last_disabler(Vars::world().build_pos(read.i()));
        }

        // unnecessary consume module read in version 2 and below
        if version <= 2 {
            read.bool();
        }

        // version 3 has efficiency numbers instead of bools
        if version >= 3 {
            let e = read.ub() as f32 / 255.0;
            this.set_efficiency(e);
            this.set_potential_efficiency(e);
            this.set_optional_efficiency(read.ub() as f32 / 255.0);
        }

        // version 4 has visibility flags
        if version == 4 {
            this.set_visible_flags(read.l());
        }
    }

    /// `moduleBitmask()`
    pub fn module_bitmask<E: Buildingc + ?Sized>(this: &E) -> i32 {
        (if this.items().is_some() { 1 } else { 0 })
            | (if this.power().is_some() { 1 << 1 } else { 0 })
            | (if this.liquids().is_some() { 1 << 2 } else { 0 })
            // old consume module
            | 1 << 3
            | (if this.time_scale() != 1.0 { 1 << 4 } else { 0 })
            | (if this.last_disabler().is_some_and(|d| d.is_valid()) { 1 << 5 } else { 0 })
    }

    /// `writeAll(Writes write)`
    pub fn write_all<E: Buildingc + ?Sized>(this: &E, write: &mut Writes) {
        this.write_base(write);
        this.write(write);
    }

    /// `readAll(Reads read, byte revision)`
    pub fn read_all<E: Buildingc + ?Sized>(this: &E, read: &mut Reads, revision: i8) {
        this.read_base(read);
        this.read_revision(read, revision);
    }

    /// `writeSync(Writes write)`
    pub fn write_sync<E: Buildingc + ?Sized>(this: &E, write: &mut Writes) {
        this.write_all(write);
    }

    /// `readSync(Reads read, byte revision)`
    pub fn read_sync<E: Buildingc + ?Sized>(this: &E, read: &mut Reads, revision: i8) {
        this.read_all(read, revision);
    }

    /// `write(Writes write)`: overriden by subclasses!
    pub fn write<E: Buildingc + ?Sized>(_this: &E, _write: &mut Writes) {}

    /// `read(Reads read, byte revision)`: overriden by subclasses! (`read_revision`: EntityComp has `read(Reads)`)
    pub fn read_revision<E: Buildingc + ?Sized>(_this: &E, _read: &mut Reads, _revision: i8) {}

    // endregion
    // region utility methods

    /// `addPlan(boolean checkPrevious)`
    pub fn add_plan<E: Buildingc + ?Sized>(this: &E, check_previous: bool) {
        Self::add_plan_ignore(this, check_previous, false);
    }

    /// `addPlan(boolean checkPrevious, boolean ignoreConditions)`
    pub fn add_plan_ignore<E: Buildingc + ?Sized>(
        this: &E,
        check_previous: bool,
        ignore_conditions: bool,
    ) {
        let state = Vars::state();
        if !ignore_conditions
            && (!this.block().rebuildable.get()
                || (std::ptr::eq(this.team(), state.rules.default_team)
                    && state.is_campaign()
                    && !this.block().is_visible()))
        {
            return;
        }

        let mut override_config: Option<crate::io::type_io::JObj> = None;
        let mut to_add: &'static dyn crate::world::block::BlockT = this.block();

        let me = Self::self_(this);
        if let Some(entity) =
            me.find_class::<crate::world::blocks::construct_block::ConstructBuild>()
        {
            // update block to reflect the fact that something was being constructed
            if entity.current.get().synthetic() && entity.was_constructing.get() {
                to_add = entity.current.get();
                override_config = entity.last_config.borrow().clone();
            } else {
                // otherwise this was a deconstruction that was interrupted, don't want to rebuild that
                return;
            }
        }

        let data = this.team().data();
        let tile = this.tile();
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);

        if check_previous {
            // remove existing blocks that have been placed here.
            // painful O(n) iteration + copy
            let mut plans = data.plans.borrow_mut();
            if let Some(i) = plans
                .iter()
                .position(|b| b.x as i32 == tx && b.y as i32 == ty)
            {
                plans.remove(i);
            }
        }

        let config = match override_config {
            Some(c) => Some(c),
            None => this.config(),
        };
        data.plans
            .borrow_mut()
            .push_front(crate::game::teams::BlockPlan::new(
                tx,
                ty,
                this.rotation() as i16,
                to_add,
                config,
            ));
    }

    /// `findClosestEdge(Position to, Boolf<Tile> solid)`
    pub fn find_closest_edge<E: Buildingc + ?Sized>(
        this: &E,
        to: Option<&dyn Position>,
        solid: &dyn Fn(&Tile) -> bool,
    ) -> Option<Rc<Tile>> {
        let to = to?;
        let mut best: Option<Rc<Tile>> = None;
        let mut mindst = 0.0f32;
        let tile = this.tile();
        for point in Edges::get_edges(this.block().size.get()) {
            let other =
                Vars::world().tile(tile.x.get() as i32 + point.x, tile.y.get() as i32 + point.y);
            if let Some(other) = other {
                if !solid(&other) && (best.is_none() || to.dst2_pos(&*other) < mindst) {
                    mindst = other.dst2_pos(to);
                    best = Some(other);
                }
            }
        }
        best
    }

    /// Called clientside when the client taps a block to config.
    /// @return whether the configuration UI should be shown.
    pub fn config_tapped<E: Buildingc + ?Sized>(_this: &E) -> bool {
        true
    }

    /// Sets the time scale of the building to the given intensity, unless it's above that value
    pub fn apply_boost<E: Buildingc + ?Sized>(this: &E, intensity: f32, duration: f32) {
        if !this.block().can_overdrive.get() {
            return;
        }
        // do not refresh time scale when getting a lower intensity
        if intensity >= this.time_scale() - 0.001 {
            this.set_time_scale_duration(java_fmax(this.time_scale_duration(), duration));
        }
        this.set_time_scale(java_fmax(this.time_scale(), intensity));
    }

    /// Sets the time scale of the building to the given intensity, unless it's below that value
    pub fn apply_slowdown<E: Buildingc + ?Sized>(this: &E, intensity: f32, duration: f32) {
        // do not refresh time scale when getting a higher intensity
        if intensity <= this.time_scale() + 0.001 {
            this.set_time_scale_duration(java_fmax(this.time_scale_duration(), duration));
        }
        this.set_time_scale(java_fmin(this.time_scale(), intensity));
    }

    /// `applyHealSuppression(float amount)`
    pub fn apply_heal_suppression<E: Buildingc + ?Sized>(this: &E, amount: f32) {
        this.apply_heal_suppression_color(amount, Pal::sapBullet);
    }

    /// `applyHealSuppression(float amount, Color suppressColor)`
    pub fn apply_heal_suppression_color<E: Buildingc + ?Sized>(
        this: &E,
        amount: f32,
        suppress_color: Color,
    ) {
        this.set_heal_suppression_time(java_fmax(
            this.heal_suppression_time(),
            Time::get().time + amount,
        ));
        this.set_suppress_color(suppress_color);
    }

    /// `isHealSuppressed()`
    pub fn is_heal_suppressed<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().suppressable.get() && Time::get().time <= this.heal_suppression_time()
    }

    /// `recentlyHealed()`
    pub fn recently_healed<E: Buildingc + ?Sized>(this: &E) {
        this.set_last_heal_time(Time::get().time);
    }

    /// `wasRecentlyHealed(float duration)`
    pub fn was_recently_healed<E: Buildingc + ?Sized>(this: &E, duration: f32) -> bool {
        this.last_heal_time() + duration >= Time::get().time
    }

    /// `wasRecentlyDamaged()`
    pub fn was_recently_damaged<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.last_damage_time() + Self::recentDamageTime >= Time::get().time
    }

    /// `eachEdge(Cons<Tile> cons)`
    pub fn each_edge<E: Buildingc + ?Sized>(this: &E, cons: &dyn Fn(Rc<Tile>)) {
        let tile = this.tile();
        for edge in this.block().get_edges() {
            if let Some(other) =
                Vars::world().tile(tile.x.get() as i32 + edge.x, tile.y.get() as i32 + edge.y)
            {
                cons(other);
            }
        }
    }

    /// `nearby(int dx, int dy)`
    pub fn nearby_xy<E: Buildingc + ?Sized>(
        this: &E,
        dx: i32,
        dy: i32,
    ) -> Option<Rc<dyn Buildingc>> {
        let tile = this.tile();
        Vars::world().build(tile.x.get() as i32 + dx, tile.y.get() as i32 + dy)
    }

    /// `nearby(int rotation)`
    pub fn nearby<E: Buildingc + ?Sized>(this: &E, rotation: i32) -> Option<Rc<dyn Buildingc>> {
        let tile = this.tile();
        let (x, y) = (tile.x.get() as i32, tile.y.get() as i32);
        match rotation {
            0 => Vars::world().build(x + 1, y),
            1 => Vars::world().build(x, y + 1),
            2 => Vars::world().build(x - 1, y),
            3 => Vars::world().build(x, y - 1),
            _ => None,
        }
    }

    /// `relativeTo(Tile tile)`
    pub fn relative_to_tile<E: Buildingc + ?Sized>(this: &E, tile: &Tile) -> i8 {
        this.relative_to(tile.x.get() as i32, tile.y.get() as i32)
    }

    /// `relativeTo(Building build)`
    pub fn relative_to_build<E: Buildingc + ?Sized>(this: &E, build: &dyn Buildingc) -> i8 {
        let (x, y, bx, by) = (this.x(), this.y(), build.x(), build.y());
        if (x - bx).abs() > (y - by).abs() {
            if x <= bx - 1.0 {
                return 0;
            }
            if x >= bx + 1.0 {
                return 2;
            }
        } else {
            if y <= by - 1.0 {
                return 1;
            }
            if y >= by + 1.0 {
                return 3;
            }
        }
        -1
    }

    /// `relativeToEdge(Tile other)`
    pub fn relative_to_edge<E: Buildingc + ?Sized>(this: &E, other: &Rc<Tile>) -> i8 {
        this.relative_to_tile(&Edges::get_facing_edge(other, &this.tile()))
    }

    /// `relativeTo(int cx, int cy)`
    pub fn relative_to<E: Buildingc + ?Sized>(this: &E, cx: i32, cy: i32) -> i8 {
        this.tile().absolute_relative_to(cx, cy)
    }

    /// Multiblock front.
    pub fn front<E: Buildingc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        let trns = this.block().size.get() / 2 + 1;
        let d = Geometry::d4(this.rotation());
        this.nearby_xy(d.x * trns, d.y * trns)
    }

    /// Multiblock back.
    pub fn back<E: Buildingc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        let trns = this.block().size.get() / 2 + 1;
        let d = Geometry::d4(this.rotation() + 2);
        this.nearby_xy(d.x * trns, d.y * trns)
    }

    /// Multiblock left.
    pub fn left<E: Buildingc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        let trns = this.block().size.get() / 2 + 1;
        let d = Geometry::d4(this.rotation() + 1);
        this.nearby_xy(d.x * trns, d.y * trns)
    }

    /// Multiblock right.
    pub fn right<E: Buildingc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        let trns = this.block().size.get() / 2 + 1;
        let d = Geometry::d4(this.rotation() + 3);
        this.nearby_xy(d.x * trns, d.y * trns)
    }

    /// Any class that overrides this method and changes the value must call Vars.fogControl.forceUpdate(team).
    pub fn fog_radius<E: Buildingc + ?Sized>(this: &E) -> f32 {
        this.block().fog_radius.get() as f32
    }

    /// `pos()`
    pub fn pos<E: Buildingc + ?Sized>(this: &E) -> i32 {
        this.tile().pos()
    }

    /// `rotdeg()`
    pub fn rotdeg<E: Buildingc + ?Sized>(this: &E) -> f32 {
        (this.rotation() * 90) as f32
    }

    /// `drawStatus()`
    pub fn draw_status<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        if block.enable_draw_status.get() && !block.consumers.borrow().is_empty() {
            let tilesize = Vars::tilesize as f32;
            let multiplier = if block.size.get() > 1 { 1.0 } else { 0.64 };
            let brcx = this.x() + (block.size.get() as f32 * tilesize / 2.0)
                - (tilesize * multiplier / 2.0);
            let brcy = this.y() - (block.size.get() as f32 * tilesize / 2.0)
                + (tilesize * multiplier / 2.0);

            Draw::z(Layer::power + 1.0);
            Draw::color_ca(&Pal::gray, crate::graphics::lod::STATE.get().alpha2);
            Fill::square_rot(brcx, brcy, 2.5 * multiplier, 45.0);
            Draw::color_ca(
                &this.status().color(),
                crate::graphics::lod::STATE.get().alpha2,
            );
            Fill::square_rot(brcx, brcy, 1.5 * multiplier, 45.0);
            Draw::color();
        }
    }

    /// `drawCracks()`
    pub fn draw_cracks<E: Buildingc + ?Sized>(this: &E) {
        use crate::graphics::block_renderer::BlockRenderer;
        let block = this.block();
        if !block.draw_cracks.get()
            || !this.damaged()
            || block.size.get() > BlockRenderer::maxCrackSize
        {
            return;
        }

        let id = this.pos();
        let renderer = Vars::renderer();
        let cracks = renderer.blocks.cracks.borrow();
        let region = &cracks[(block.size.get() - 1) as usize][Mathf::clamp_int(
            ((1.0 - this.healthf()) * BlockRenderer::crackRegions as f32) as i32,
            0,
            BlockRenderer::crackRegions - 1,
        ) as usize];
        Draw::colorl_a(0.2, 0.1 + (1.0 - this.healthf()) * 0.6);
        // TODO could be random, flipped, pseudorandom, etc
        Draw::rect_rot(region, this.x(), this.y(), ((id % 4) * 90) as f32);
        Draw::color();
    }

    /// `recache()`
    pub fn recache<E: Buildingc + ?Sized>(this: &E) {
        if !Vars::headless() {
            Vars::renderer()
                .blocks
                .recache_building(this.block().building_cache_layer.get(), &this.tile());
        }
    }

    /// `drawLight()`
    pub fn draw_light<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        if !block.has_liquids.get() {
            return;
        }
        let (liq, amount) = {
            let liquids = this.liquids();
            let liquids = liquids.as_ref().expect("NullPointerException: liquids");
            let liq = block
                .light_liquid
                .get()
                .unwrap_or_else(|| liquids.current());
            (liq, liquids.get(liq))
        };
        if block.draw_liquid_light.get() && liq.light_color.get().a > 0.001 {
            // yes, I am updating in draw()... but this is purely visual anyway, better have it here than in update() where it wastes time
            this.set_visual_liquid(Mathf::lerp_delta(
                this.visual_liquid(),
                if amount >= 0.01 { 1.0 } else { 0.0 },
                0.06,
            ));
            Self::draw_liquid_light(this, liq, this.visual_liquid());
        }
    }

    /// `drawLiquidLight(Liquid liquid, float amount)`
    pub fn draw_liquid_light<E: Buildingc + ?Sized>(this: &E, liquid: &dyn LiquidT, amount: f32) {
        if amount > 0.01 {
            let color = liquid.light_color.get();
            let fract = 1.0;
            let opacity = color.a * fract;
            if opacity > 0.001 {
                crate::graphics::drawf::Drawf::light(
                    this.x(),
                    this.y(),
                    this.block().size.get() as f32 * 30.0 * fract,
                    &color,
                    opacity * amount,
                );
            }
        }
    }

    /// `drawItemSelection(UnlockableContent selection)`
    pub fn draw_item_selection<E: Buildingc + ?Sized>(
        this: &E,
        selection: Option<&crate::ctype::unlockable_content::UnlockableContent>,
    ) {
        if let Some(selection) = selection {
            let block = this.block();
            let tilesize = Vars::tilesize as f32;
            let full_icon = selection
                .full_icon
                .borrow()
                .clone()
                .expect("NullPointerException: fullIcon");
            let dx = this.x() - block.size.get() as f32 * tilesize / 2.0;
            let dy = this.y() + block.size.get() as f32 * tilesize / 2.0;
            let s = Vars::iconSmall / 4.0 * full_icon.ratio();
            let h = Vars::iconSmall / 4.0;
            Draw::mixcol_a(&Color::darkGray, 1.0);
            Draw::rect_wh(&full_icon, dx, dy - 1.0, s, h);
            Draw::reset();
            Draw::rect_wh(&full_icon, dx, dy, s, h);
        }
    }

    /// Called only if `Block.drawDynamic` is true (on by default).
    /// `draw()`
    pub fn draw<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        let variants = block.variant_regions.borrow();
        if block.variants.get() == 0 || variants.is_empty() {
            Draw::rect_rot(
                &block.region.borrow(),
                this.x(),
                this.y(),
                this.drawrot(),
            );
        } else {
            let i = Mathf::random_seed_int(
                this.tile().pos() as i64,
                0,
                0.max(variants.len() as i32 - 1),
            );
            Draw::rect_rot(
                &variants[i as usize],
                this.x(),
                this.y(),
                this.drawrot(),
            );
        }
        drop(variants);

        this.draw_team_top();
    }

    /// Called only if `Block.drawCached` is true (off by default).
    /// `drawCached()`
    pub fn draw_cached<E: Buildingc + ?Sized>(this: &E) {
        this.draw();
    }

    /// `payloadDraw()`
    pub fn payload_draw<E: Buildingc + ?Sized>(this: &E) {
        let z = Draw::get_z();
        let block = this.block();
        if block.draw_cached.get() {
            Draw::z(block.building_cache_layer.get().layer());
            this.draw_cached();
        }
        if block.draw_dynamic.get() {
            Draw::z(z);
            this.draw();
        }
    }

    /// `drawDisabled()`
    pub fn draw_disabled<E: Buildingc + ?Sized>(this: &E) {
        use arc_core::graphics::g2d::draw::Draw;
        Draw::color_c(&arc_core::graphics::color::Color::scarlet);
        Draw::alpha(0.8);

        let size = 6.0;
        if let Some(r) = crate::gen_::Icon::cancel().as_texture_region_drawable().and_then(|d| d.get_region()) {
            Draw::rect_wh(&r, this.x(), this.y(), size, size);
        }

        Draw::reset();
    }

    /// `drawTeamTop()`
    pub fn draw_team_top<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        if block.team_region.borrow().found() {
            let team = this.team();
            let regions = block.team_regions.borrow();
            let same = regions[team.id as usize]
                .texture
                .as_ref()
                .zip(block.team_region.borrow().texture.as_ref())
                .is_some_and(|(a, b)| Rc::ptr_eq(a, b))
                && regions[team.id as usize].u == block.team_region.borrow().u
                && regions[team.id as usize].v == block.team_region.borrow().v;
            if same {
                Draw::color_c(&team.color.get());
            }
            Draw::rect_region(&regions[team.id as usize], this.x(), this.y());
            Draw::color();
        }
    }

    /// `drawTeam()`
    pub fn draw_team<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        let tilesize = Vars::tilesize as f32;
        Draw::color_c(&this.team().color.get());
        Draw::rect_name(
            "block-border",
            this.x() - block.size.get() as f32 * tilesize / 2.0 + 4.0,
            this.y() - block.size.get() as f32 * tilesize / 2.0 + 4.0,
        );
        Draw::color();
    }

    /// preferred rotation of main texture region to be drawn
    pub fn drawrot<E: Buildingc + ?Sized>(this: &E) -> f32 {
        if this.block().rotate.get() && this.block().rotate_draw.get() {
            (this.rotation() * 90) as f32
        } else {
            0.0
        }
    }

    /// `floor()`
    pub fn floor<E: Buildingc + ?Sized>(this: &E) -> &'static Floor {
        this.tile().floor()
    }

    /// `interactable(Team team)`
    pub fn interactable<E: Buildingc + ?Sized>(this: &E, team: &'static Team) -> bool {
        Vars::state().teams.can_interact(team, this.team())
    }

    /// `timeScale()`
    pub fn time_scale<E: Buildingc + ?Sized>(this: &E) -> f32 {
        this.base_entity().time_scale.get()
    }

    /// the building's 'warmup', a smooth value from 0 to 1.
    /// usually used for crafters and things that need to spin up before reaching full efficiency.
    /// many blocks will just return 0.
    pub fn warmup<E: Buildingc + ?Sized>(_this: &E) -> f32 {
        0.0
    }

    /// total time this block has been producing something; non-crafter blocks usually return Time.time.
    pub fn total_progress<E: Buildingc + ?Sized>(_this: &E) -> f32 {
        Time::get().time
    }

    /// `progress()`
    pub fn progress<E: Buildingc + ?Sized>(_this: &E) -> f32 {
        0.0
    }

    /// whether this block is allowed to update based on team/environment
    pub fn allow_update<E: Buildingc + ?Sized>(this: &E) -> bool {
        let rules = &Vars::state().rules;
        let block = this.block();
        let tile = this.tile();
        !same_team(this.team(), Team::derelict())
            && block.supports_env(rules.env)
            // check if outside map limit (privileged blocks are exempt)
            && (tile.is_editor_tile()
                || block.privileged.get()
                || !rules.limit_map_area
                || !rules.disable_outside_area
                || Rect::contains_point_static(
                    rules.limit_x as f32,
                    rules.limit_y as f32,
                    rules.limit_width as f32,
                    rules.limit_height as f32,
                    tile.x.get() as f32,
                    tile.y.get() as f32,
                ))
    }

    /// `inMapArea()`
    pub fn in_map_area<E: Buildingc + ?Sized>(this: &E) -> bool {
        let rules = &Vars::state().rules;
        let ts = Vars::tilesize;
        !rules.limit_map_area
            || Rect::contains_point_static(
                (rules.limit_x * ts) as f32,
                (rules.limit_y * ts) as f32,
                (rules.limit_width * ts) as f32,
                (rules.limit_height * ts) as f32,
                this.x(),
                this.y(),
            )
    }

    /// `status()`
    pub fn status<E: Buildingc + ?Sized>(this: &E) -> BlockStatus {
        if !this.enabled() {
            return BlockStatus::logicDisable;
        }

        if !this.should_consume() {
            return BlockStatus::noOutput;
        }

        if this.efficiency() <= 0.0 || !this.production_valid() {
            return BlockStatus::noInput;
        }

        if ((Vars::state().tick / 30.0) as f32 % 1.0) < this.efficiency() {
            BlockStatus::active
        } else {
            BlockStatus::noInput
        }
    }

    /// Call when nothing is happening to the entity. This increments the internal sleep timer.
    pub fn sleep<E: Buildingc + ?Sized>(this: &E) {
        this.set_sleep_time(this.sleep_time() + Time::get().delta);
        if !this.sleeping() && this.sleep_time() >= Self::timeToSleep {
            this.remove();
            this.set_sleeping(true);
            *SLEEPING_ENTITIES.get() += 1;
        }
    }

    /// Call when this entity is updating. This wakes it up.
    pub fn no_sleep<E: Buildingc + ?Sized>(this: &E) {
        this.set_sleep_time(0.0);
        if this.sleeping() {
            this.add();
            this.set_sleeping(false);
            *SLEEPING_ENTITIES.get() -= 1;
        }
    }

    /// Returns the version of this Building IO code.
    pub fn version<E: Buildingc + ?Sized>(_this: &E) -> i8 {
        0
    }

    // endregion
    // region handler methods

    /// `canWithdraw()`
    pub fn can_withdraw<E: Buildingc + ?Sized>(_this: &E) -> bool {
        true
    }

    /// `canUnload()`
    pub fn can_unload<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().unloadable.get()
    }

    /// `canResupply()`
    pub fn can_resupply<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().allow_resupply.get()
    }

    /// `payloadCheck(int conveyorRotation)`
    pub fn payload_check<E: Buildingc + ?Sized>(this: &E, conveyor_rotation: i32) -> bool {
        this.block().rotate.get() && (this.rotation() + 2) % 4 == conveyor_rotation
    }

    /// Called when an unloader takes an item.
    pub fn item_taken<E: Buildingc + ?Sized>(_this: &E, _item: &'static Item) {}

    /// `allowDeposit()`
    pub fn allow_deposit<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().always_allow_deposit.get() || !Vars::state().rules.only_deposit_core
    }

    /// Called when this block is dropped as a payload.
    pub fn dropped<E: Buildingc + ?Sized>(_this: &E) {}

    /// This is for logic blocks.
    pub fn handle_string<E: Buildingc + ?Sized>(_this: &E, _value: Option<AnyObj>) {}

    /// `created()`
    pub fn created<E: Buildingc + ?Sized>(_this: &E) {}

    /// whether this block is currently "active" and should be consuming requirements.
    pub fn should_consume<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.enabled()
    }

    /// `productionValid()`
    pub fn production_valid<E: Buildingc + ?Sized>(_this: &E) -> bool {
        true
    }

    /// whether this building is currently "burning" a trigger consumer (an item) - if true, valid() on those will
    /// return true.
    pub fn consume_trigger_valid<E: Buildingc + ?Sized>(_this: &E) -> bool {
        false
    }

    /// `getPowerProduction()`
    pub fn get_power_production<E: Buildingc + ?Sized>(_this: &E) -> f32 {
        0.0
    }

    /// Returns the amount of items this block can accept.
    /// `acceptStack(Item item, int amount, Teamc source)`
    pub fn accept_stack<E: Buildingc + ?Sized>(
        this: &E,
        item: &'static Item,
        amount: i32,
        source: Option<&dyn Teamc>,
    ) -> i32 {
        let self_ = Self::self_(this);
        if this.accept_item(&self_, item)
            && this.block().has_items.get()
            && source.is_none_or(|s| same_team(s.team(), this.team()))
        {
            let have = this.items().as_ref().unwrap().get(item);
            (this.get_maximum_accepted(item) - have).min(amount)
        } else {
            0
        }
    }

    /// `getMaximumAccepted(Item item)`
    pub fn get_maximum_accepted<E: Buildingc + ?Sized>(this: &E, _item: &'static Item) -> i32 {
        this.block().item_capacity.get()
    }

    /// Remove a stack from this inventory, and return the amount removed.
    pub fn remove_stack<E: Buildingc + ?Sized>(this: &E, item: &'static Item, amount: i32) -> i32 {
        if this.items().is_none() {
            return 0;
        }
        let amount = amount.min(this.items().as_ref().unwrap().get(item));
        this.no_sleep();
        this.items().as_mut().unwrap().remove(item, amount);
        amount
    }

    /// Handle a stack input.
    pub fn handle_stack<E: Buildingc + ?Sized>(
        this: &E,
        item: &'static Item,
        amount: i32,
        _source: Option<&dyn Teamc>,
    ) {
        this.no_sleep();
        this.items()
            .as_mut()
            .expect("NullPointerException: items")
            .add(item, amount);
    }

    /// Returns offset for stack placement.
    pub fn get_stack_offset<E: Buildingc + ?Sized>(
        _this: &E,
        _item: &'static Item,
        _trns: &mut Vec2,
    ) {
    }

    /// `canBeReplaced(Block other)`
    pub fn can_be_replaced<E: Buildingc + ?Sized>(this: &E, other: &'static dyn BlockT) -> bool {
        other.can_replace(this.block())
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item<E: Buildingc + ?Sized>(
        this: &E,
        _source: &Rc<dyn Buildingc>,
        item: &'static Item,
    ) {
        this.items()
            .as_mut()
            .expect("NullPointerException: items")
            .add(item, 1);
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item<E: Buildingc + ?Sized>(
        this: &E,
        _source: &Rc<dyn Buildingc>,
        item: &'static Item,
    ) -> bool {
        this.block().consumes_item(item)
            && this
                .items()
                .as_ref()
                .expect("NullPointerException: items")
                .get(item)
                < this.get_maximum_accepted(item)
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid<E: Buildingc + ?Sized>(
        this: &E,
        _source: &Rc<dyn Buildingc>,
        liquid: &'static dyn LiquidT,
    ) -> bool {
        this.block().has_liquids.get() && this.block().consumes_liquid(liquid)
    }

    /// `handleLiquid(Building source, Liquid liquid, float amount)`
    pub fn handle_liquid<E: Buildingc + ?Sized>(
        this: &E,
        _source: &Rc<dyn Buildingc>,
        liquid: &'static dyn LiquidT,
        amount: f32,
    ) {
        this.liquids()
            .as_mut()
            .expect("NullPointerException: liquids")
            .add(liquid, amount);
    }

    /// `canDumpLiquid(Building to, Liquid liquid)`
    pub fn can_dump_liquid<E: Buildingc + ?Sized>(
        _this: &E,
        _to: &Rc<dyn Buildingc>,
        _liquid: &'static dyn LiquidT,
    ) -> bool {
        true
    }

    /// `transferLiquid(Building next, float amount, Liquid liquid)`
    pub fn transfer_liquid<E: Buildingc + ?Sized>(
        this: &E,
        next: &Rc<dyn Buildingc>,
        amount: f32,
        liquid: &'static dyn LiquidT,
    ) {
        let next_have = next
            .liquids()
            .as_ref()
            .expect("NullPointerException: liquids")
            .get(liquid);
        let flow = java_fmin(next.block().liquid_capacity.get() - next_have, amount);

        let self_ = Self::self_(this);
        if next.accept_liquid(&self_, liquid) {
            next.handle_liquid(&self_, liquid, flow);
            this.liquids().as_mut().unwrap().remove(liquid, flow);
        }
    }

    /// `dumpLiquid(Liquid liquid)`
    pub fn dump_liquid<E: Buildingc + ?Sized>(this: &E, liquid: &'static dyn LiquidT) {
        this.dump_liquid_scaling(liquid, 2.0);
    }

    /// `dumpLiquid(Liquid liquid, float scaling)`
    pub fn dump_liquid_scaling<E: Buildingc + ?Sized>(
        this: &E,
        liquid: &'static dyn LiquidT,
        scaling: f32,
    ) {
        this.dump_liquid_dir(liquid, scaling, -1);
    }

    /// @param outputDir output liquid direction relative to rotation, or -1 to use any direction.
    /// `dumpLiquid(Liquid liquid, float scaling, int outputDir)`
    pub fn dump_liquid_dir<E: Buildingc + ?Sized>(
        this: &E,
        liquid: &'static dyn LiquidT,
        scaling: f32,
        output_dir: i32,
    ) {
        let dump = this.cdump();

        if this
            .liquids()
            .as_ref()
            .expect("NullPointerException: liquids")
            .get(liquid)
            <= 0.0001
        {
            return;
        }

        if !Vars::net().client() && Vars::state().is_campaign() && std::ptr::eq(this.team(), Vars::state().rules.default_team) {
            crate::ctype::unlockable_content::UnlockableExt::unlock(liquid);
        }

        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let size = proximity.len() as i32;
        let Some(me) = this.rc_buildingc() else {
            return;
        };
        for i in 0..size {
            this.increment_dump(size);

            let other = proximity[((i + dump) % size) as usize].clone();
            if output_dir != -1
                && (output_dir + this.rotation()) % 4 != this.relative_to_build(&*other) as i32
            {
                continue;
            }

            let other = other.get_liquid_destination(&me, liquid);

            if other.block().has_liquids.get()
                && this.can_dump_liquid(&other, liquid)
                && other.liquids().is_some()
            {
                let ofract = other.liquids().as_ref().unwrap().get(liquid)
                    / other.block().liquid_capacity.get();
                let fract = this.liquids().as_ref().unwrap().get(liquid)
                    / this.block().liquid_capacity.get();

                if ofract < fract {
                    this.transfer_liquid(
                        &other,
                        (fract - ofract) * this.block().liquid_capacity.get() / scaling,
                        liquid,
                    );
                }
            }
        }
    }

    /// `moveLiquidForward(boolean leaks, Liquid liquid)`
    pub fn move_liquid_forward<E: Buildingc + ?Sized>(
        this: &E,
        leaks: bool,
        liquid: &'static dyn LiquidT,
    ) -> f32 {
        let tile = this.tile();
        let Some(next) = tile.nearby(
            Geometry::d4x(this.rotation()),
            Geometry::d4y(this.rotation()),
        ) else {
            return 0.0;
        };

        if let Some(build) = next.build() {
            return this.move_liquid(Some(&build), liquid);
        } else if leaks && !next.block().solid.get() && !next.block().has_liquids.get() {
            let leak_amount = this.liquids().as_ref().unwrap().get(liquid) / 1.5;
            crate::entities::puddles::Puddles::deposit_cap(
                Some(&next),
                &tile,
                liquid,
                leak_amount,
                true,
                true,
            );
            this.liquids().as_mut().unwrap().remove(liquid, leak_amount);
        }
        0.0
    }

    /// `moveLiquid(Building next, Liquid liquid)`
    pub fn move_liquid<E: Buildingc + ?Sized>(
        this: &E,
        next: Option<&Rc<dyn Buildingc>>,
        liquid: &'static dyn LiquidT,
    ) -> f32 {
        let Some(next) = next else { return 0.0 };

        let self_ = Self::self_(this);
        let next = next.get_liquid_destination(&self_, liquid);

        let have = this
            .liquids()
            .as_ref()
            .expect("NullPointerException: liquids")
            .get(liquid);
        if same_team(next.team(), this.team()) && next.block().has_liquids.get() && have > 0.0 {
            let block = this.block();
            let ncap = next.block().liquid_capacity.get();
            let ofract = next.liquids().as_ref().unwrap().get(liquid) / ncap;
            let fract = have / block.liquid_capacity.get() * block.liquid_pressure.get();
            let mut flow = java_fmin(
                Mathf::clamp01(fract - ofract) * block.liquid_capacity.get(),
                have,
            );
            flow = java_fmin(flow, ncap - next.liquids().as_ref().unwrap().get(liquid));

            if flow > 0.0 && ofract <= fract && next.accept_liquid(&self_, liquid) {
                next.handle_liquid(&self_, liquid, flow);
                this.liquids().as_mut().unwrap().remove(liquid, flow);
                return flow;
                // handle reactions between different liquid types ▼
            } else if !next.block().consumes_liquid(liquid)
                && next.liquids().as_ref().unwrap().current_amount() / ncap > 0.1
                && fract > 0.1
            {
                // TODO !IMPORTANT! uses current(), which is 1) wrong for multi-liquid blocks and 2) causes unwanted
                // reactions, e.g. hydrogen + slag in pump
                // TODO these are incorrect effect positions
                let (fx, fy) = ((this.x() + next.x()) / 2.0, (this.y() + next.y()) / 2.0);

                let other = next.liquids().as_ref().unwrap().current();
                if other.block_reactive.get() && liquid.block_reactive.get() {
                    // TODO liquid reaction handler for extensibility
                    if (other.flammability.get() > 0.3 && liquid.temperature.get() > 0.7)
                        || (liquid.flammability.get() > 0.3 && other.temperature.get() > 0.7)
                    {
                        this.damage_continuous(1.0);
                        next.damage_continuous(1.0);
                        if Mathf::chance_delta(0.1) {
                            Fx::fire().at(fx, fy);
                        }
                    } else if (liquid.temperature.get() > 0.7 && other.temperature.get() < 0.55)
                        || (other.temperature.get() > 0.7 && liquid.temperature.get() < 0.55)
                    {
                        let have = this.liquids().as_ref().unwrap().get(liquid);
                        this.liquids()
                            .as_mut()
                            .unwrap()
                            .remove(liquid, java_fmin(have, 0.7 * Time::get().delta));
                        if Mathf::chance_delta(0.2f32 as f64) {
                            Fx::steam().at(fx, fy);
                        }
                    }
                }
            }
        }
        0.0
    }

    /// `getLiquidDestination(Building from, Liquid liquid)`
    pub fn get_liquid_destination<E: Buildingc + ?Sized>(
        this: &E,
        _from: &Rc<dyn Buildingc>,
        _liquid: &'static dyn LiquidT,
    ) -> Rc<dyn Buildingc> {
        Self::self_(this)
    }

    /// Tries to put this item into a nearby container. Returns success. Unlike #offload(), this method does not
    /// change the block inventory.
    pub fn put<E: Buildingc + ?Sized>(this: &E, item: &'static Item) -> bool {
        let dump = this.cdump();
        let self_ = Self::self_(this);
        let prox: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let size = prox.len() as i32;

        for i in 0..size {
            this.increment_dump(size);
            let other = &prox[((i + dump) % size) as usize];
            if other.accept_item(&self_, item) && this.can_dump(other, item) {
                other.handle_item(&self_, item);
                return true;
            }
        }

        false
    }

    /// Dumps any item with an accumulator. May dump multiple times per frame. Use with care.
    /// `dumpAccumulate()`
    pub fn dump_accumulate<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.dump_accumulate_item(None)
    }

    /// Dumps any item with an accumulator. May dump multiple times per frame. Use with care.
    /// `dumpAccumulate(Item item)`
    pub fn dump_accumulate_item<E: Buildingc + ?Sized>(
        this: &E,
        item: Option<&'static Item>,
    ) -> bool {
        let mut res = false;
        this.set_dump_accum(this.dump_accum() + this.delta());
        while this.dump_accum() >= 1.0 {
            res |= this.dump_item(item);
            this.set_dump_accum(this.dump_accum() - 1.0);
        }
        res
    }

    /// Try dumping any item near the building.
    /// `dump()`
    pub fn dump<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.dump_item(None)
    }

    /// Offloads an item to a nearby container: gives it to a neighbour if possible, else keeps it.
    /// `offload(Item item)`
    pub fn offload<E: Buildingc + ?Sized>(this: &E, item: &'static Item) {
        this.produced(item, 1);
        let dump = this.cdump();
        let self_ = Self::self_(this);
        let prox: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let size = prox.len() as i32;

        for i in 0..size {
            this.increment_dump(size);
            let other = &prox[((i + dump) % size) as usize];
            if other.accept_item(&self_, item) && this.can_dump(other, item) {
                other.handle_item(&self_, item);
                return;
            }
        }

        this.handle_item(&self_, item);
    }

    /// `produced(Item item)`
    pub fn produced_one<E: Buildingc + ?Sized>(this: &E, item: &'static Item) {
        this.produced(item, 1);
    }

    /// `produced(Item item, int amount)`
    pub fn produced<E: Buildingc + ?Sized>(this: &E, item: &'static Item, amount: i32) {
        let state = Vars::state();
        if let Some(sector) = state.rules.sector.0.clone() {
            if std::ptr::eq(this.team(), state.rules.default_team) {
                sector.info.borrow_mut().handle_production(item, amount);

                if !Vars::net().client() {
                    crate::ctype::unlockable_content::UnlockableExt::unlock(item);
                }
            }
        }
    }

    /// Try dumping a specific item near the building.
    /// `dump(Item todump)`: Item to dump. Can be null to dump anything.
    pub fn dump_item<E: Buildingc + ?Sized>(this: &E, todump: Option<&'static Item>) -> bool {
        {
            let items = this.items();
            let prox_size = this.proximity().size();
            let Some(items) = items.as_ref() else {
                if !this.block().has_items.get() {
                    return false;
                }
                panic!("NullPointerException: items");
            };
            if !this.block().has_items.get()
                || items.total() == 0
                || prox_size == 0
                || todump.is_some_and(|t| !items.has(t))
            {
                return false;
            }
        }

        let dump = this.cdump();
        let all_items = Vars::content().items();
        let item_size = all_items.len();
        let self_ = Self::self_(this);
        let prox: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let size = prox.len() as i32;

        match todump {
            None => {
                for i in 0..size {
                    let other = &prox[((i + dump) % size) as usize];

                    for ii in 0..item_size {
                        if !this.items().as_ref().unwrap().has_id(ii as i32) {
                            continue;
                        }
                        let item = all_items[ii];

                        if other.accept_item(&self_, item) && this.can_dump(other, item) {
                            other.handle_item(&self_, item);
                            this.items().as_mut().unwrap().remove(item, 1);
                            this.increment_dump(size);
                            return true;
                        }
                    }

                    this.increment_dump(size);
                }
            }
            Some(todump) => {
                for i in 0..size {
                    let other = &prox[((i + dump) % size) as usize];

                    if other.accept_item(&self_, todump) && this.can_dump(other, todump) {
                        other.handle_item(&self_, todump);
                        this.items().as_mut().unwrap().remove(todump, 1);
                        this.increment_dump(size);
                        return true;
                    }

                    this.increment_dump(size);
                }
            }
        }

        false
    }

    /// `incrementDump(int prox)`
    pub fn increment_dump<E: Buildingc + ?Sized>(this: &E, prox: i32) {
        // this is possible if transferring an item changed a block
        if prox != 0 {
            this.set_cdump((this.cdump() + 1) % prox);
        }
    }

    /// Used for dumping items.
    pub fn can_dump<E: Buildingc + ?Sized>(
        _this: &E,
        _to: &Rc<dyn Buildingc>,
        _item: &'static Item,
    ) -> bool {
        true
    }

    /// Try offloading an item to a nearby container in its facing direction. Returns true if success.
    pub fn move_forward<E: Buildingc + ?Sized>(this: &E, item: &'static Item) -> bool {
        let other = this.front();
        let self_ = Self::self_(this);
        if let Some(other) = other {
            if same_team(other.team(), this.team()) && other.accept_item(&self_, item) {
                other.handle_item(&self_, item);
                return true;
            }
        }
        false
    }

    /// Called shortly before this building is removed.
    pub fn on_proximity_removed<E: Buildingc + ?Sized>(this: &E) {
        if this.power().is_some() {
            this.power_graph_removed();
        }
    }

    /// Called after this building is created in the world. May be called multiple times, or when adjacent buildings
    /// change.
    pub fn on_proximity_added<E: Buildingc + ?Sized>(this: &E) {
        if this.power().is_some() {
            this.update_power_graph();
        }
    }

    /// `updatePowerGraph()`
    pub fn update_power_graph<E: Buildingc + ?Sized>(this: &E) {
        let mut temp_builds = Seq::new();
        this.get_power_connections(&mut temp_builds);
        for other in temp_builds.iter() {
            let og = other.power().as_ref().map(|p| p.graph());
            if let Some(og) = og {
                // (read again for each neighbour: merging the graphs changes the graph of this building)
                let graph = this.power().expect("NullPointerException: power").graph();
                og.add_graph(&graph);
            }
        }
    }

    /// `powerGraphRemoved()`
    pub fn power_graph_removed<E: Buildingc + ?Sized>(this: &E) {
        let Some(graph) = this.power().as_ref().map(|p| p.graph()) else {
            return;
        };

        graph.remove(&Self::self_(this));
        let links: Vec<i32> = this.power().as_ref().unwrap().links.to_array();
        let pos = this.pos();
        for link in links {
            if let Some(other) = Vars::world().tile_pos(link) {
                if let Some(ob) = other.build() {
                    if let Some(op) = ob.power().as_mut() {
                        op.links.remove_value(pos);
                    }
                }
            }
        }
        this.power().as_mut().unwrap().links.clear();
    }

    /// `getPowerConnections(Seq<Building> out)`: fills `out`.
    pub fn get_power_connections<E: Buildingc + ?Sized>(
        this: &E,
        out: &mut Seq<Rc<dyn Buildingc>>,
    ) {
        out.clear();
        if this.power().is_none() {
            return;
        }

        let self_ = Self::self_(this);
        let block = this.block();
        let prox: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        for other in prox {
            let ob = other.block();
            if other.power().is_some()
                && same_team(other.team(), this.team())
                && !(block.consumes_power.get()
                    && ob.consumes_power.get()
                    && !block.outputs_power.get()
                    && !ob.outputs_power.get()
                    && !block.conductive_power.get()
                    && !ob.conductive_power.get())
                && this.conducts_to(&other)
                && other.conducts_to(&self_)
                && !this.power().as_ref().unwrap().links.contains(other.pos())
            {
                out.add(other);
            }
        }

        let links: Vec<i32> = this.power().as_ref().unwrap().links.to_array();
        for l in links {
            if let Some(link) = Vars::world().tile_pos(l) {
                if let Some(lb) = link.build() {
                    if lb.power().is_some() && same_team(lb.team(), this.team()) {
                        out.add(lb);
                    }
                }
            }
        }
    }

    /// Called when anything adjacent to this building is placed/removed, including itself.
    pub fn on_proximity_update<E: Buildingc + ?Sized>(this: &E) {
        this.no_sleep();
    }

    /// `conductsTo(Building other)`
    pub fn conducts_to<E: Buildingc + ?Sized>(this: &E, _other: &Rc<dyn Buildingc>) -> bool {
        !this.block().insulated.get()
    }

    /// `getProgressIncrease(float baseTime)`
    pub fn get_progress_increase<E: Buildingc + ?Sized>(this: &E, base_time: f32) -> f32 {
        1.0 / base_time * this.edelta()
    }

    /// `getDisplayEfficiency()`
    pub fn get_display_efficiency<E: Buildingc + ?Sized>(this: &E) -> f32 {
        this.get_progress_increase(1.0) / this.edelta()
    }

    /// whether this block should play its idle sound.
    pub fn should_ambient_sound<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.should_consume()
    }

    /// whether a building has regen/healing suppressed; if so, spawns particles on it.
    pub fn check_suppression<E: Buildingc + ?Sized>(this: &E) -> bool {
        if this.is_heal_suppressed() {
            if Mathf::chance_delta(0.03) {
                let r = (this.block().size.get() * Vars::tilesize) as f32 / 2.0 - 1.0;
                Fx::regen_suppress_particle().at_color(
                    this.x() + Mathf::range(r),
                    this.y() + Mathf::range(r),
                    this.suppress_color(),
                );
            }

            return true;
        }

        false
    }

    /// `isCommandable()`
    pub fn is_commandable<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().commandable.get()
    }

    /// whether this building is in a payload
    pub fn is_payload<E: Buildingc + ?Sized>(this: &E) -> bool {
        match (this.tile_opt(), Vars::empty_tile()) {
            (Some(a), Some(b)) => Rc::ptr_eq(&a, &b),
            (None, None) => true,
            _ => false,
        }
    }

    /// Called when a block is placed over some other blocks. This seq will always have at least one item.
    /// Should load some previous state, if necessary.
    pub fn overwrote<E: Buildingc + ?Sized>(_this: &E, _previous: &Seq<Rc<dyn Buildingc>>) {}

    /// `sense(LAccess sensor)`
    pub fn sense<E: Buildingc + ?Sized>(this: &E, sensor: crate::logic::l_access::LAccess) -> f64 {
        use crate::logic::l_access::LAccess as L;
        let block = this.block();
        let b = |v: bool| if v { 1.0 } else { 0.0 };
        match sensor {
            L::x => crate::core::world::World::conv(this.x()) as f64,
            L::y => crate::core::world::World::conv(this.y()) as f64,
            L::color => {
                let c = this.team().color.get();
                arc_core::graphics::color::Color::to_double_bits_f(c.r, c.g, c.b, 1.0)
            }
            L::dead => b(!this.is_valid()),
            L::solid => b(block.solid.get() || this.check_solid()),
            L::team => this.team().id as f64,
            L::health => this.health() as f64,
            L::maxHealth => this.max_health() as f64,
            L::efficiency => this.efficiency() as f64,
            L::timescale => this.time_scale() as f64,
            // `this instanceof Ranged r ? r.range() / tilesize : 0`
            L::range => this
                .as_ranged()
                .map_or(0.0, |r| (r.range() / Vars::tilesize as f32) as f64),
            L::rotation => this.rotation() as f64,
            L::totalItems => this.items().as_ref().map_or(0.0, |i| i.total() as f64),
            // totalLiquids is inherently bad design, but unfortunately it is useful for conduits/tanks
            L::totalLiquids => this
                .liquids()
                .as_ref()
                .map_or(0.0, |l| l.current_amount() as f64),
            L::totalPower => match (this.power().as_ref(), block.cons_power.get()) {
                (Some(p), Some(c)) => {
                    (p.status.get()
                        * if c.buffered.get() {
                            c.capacity.get()
                        } else {
                            1.0
                        }) as f64
                }
                _ => 0.0,
            },
            L::itemCapacity => {
                if block.has_items.get() {
                    block.item_capacity.get() as f64
                } else {
                    0.0
                }
            }
            L::liquidCapacity => {
                if block.has_liquids.get() {
                    block.liquid_capacity.get() as f64
                } else {
                    0.0
                }
            }
            L::powerCapacity => block
                .cons_power
                .get()
                .map_or(0.0, |c| c.capacity.get() as f64),
            L::powerNetIn => this
                .power()
                .as_ref()
                .map_or(0.0, |p| (p.graph().get_last_scaled_power_in() * 60.0) as f64),
            L::powerNetOut => this
                .power()
                .as_ref()
                .map_or(0.0, |p| (p.graph().get_last_scaled_power_out() * 60.0) as f64),
            L::powerNetStored => this
                .power()
                .as_ref()
                .map_or(0.0, |p| p.graph().get_last_power_stored() as f64),
            L::powerNetCapacity => this
                .power()
                .as_ref()
                .map_or(0.0, |p| p.graph().get_last_capacity() as f64),
            L::armor => block.armor.get() as f64,
            L::enabled => b(this.enabled()),
            L::controlled => match this.as_control_block() {
                Some(c) if c.is_controlled() => crate::logic::global_vars::GlobalVars::ctrlPlayer as f64,
                _ => 0.0,
            },
            L::payloadCount => (this.get_payloads().map_or(0, |p| p.total()) + i32::from(this.get_payload().is_some())) as f64,
            L::size => block.size.get() as f64,
            L::cameraX | L::cameraY | L::cameraWidth | L::cameraHeight => this.as_control_block().map_or(0.0, |c| c.unit().sense(sensor)),
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object<E: Buildingc + ?Sized>(
        this: &E,
        sensor: crate::logic::l_access::LAccess,
    ) -> crate::logic::senseable::Sensed {
        use crate::logic::l_access::LAccess as L;
        use crate::logic::l_var::LObj;
        use crate::logic::senseable::Sensed;
        match sensor {
            L::r#type => Sensed::Value(Some(LObj::Content(
                this.block() as &'static dyn crate::ctype::content::ContentT
            ))),
            L::firstItem => Sensed::Value(
                this.items()
                    .as_ref()
                    .and_then(|i| i.first())
                    .map(|i| LObj::Content(i as &'static dyn crate::ctype::content::ContentT)),
            ),
            L::config => Sensed::Value(if this.block().config_senseable() {
                this.config().map(|c| LObj::Other(Rc::new(c)))
            } else {
                None
            }),
            L::payloadType => Sensed::Value(match this.get_payload() {
                Some(p) => {
                    if let Some(u) = p.as_any().downcast_ref::<crate::world::blocks::payloads::unit_payload::UnitPayload>() {
                        Some(LObj::Content(u.unit.type_() as &'static dyn crate::ctype::content::ContentT))
                    } else {
                        p.as_any().downcast_ref::<crate::world::blocks::payloads::build_payload::BuildPayload>().map(|b| LObj::Content(b.block() as &'static dyn crate::ctype::content::ContentT))
                    }
                }
                None => None,
            }),
            _ => Sensed::NoSensed,
        }
    }

    /// `sense(Content content)`
    pub fn sense_content<E: Buildingc + ?Sized>(
        this: &E,
        content: &'static dyn crate::ctype::content::ContentT,
    ) -> f64 {
        if let Some(i) = content.find_class::<crate::type_::item::Item>() {
            if let Some(items) = this.items().as_ref() {
                return items.get(i) as f64;
            }
        }
        if let Some(l) = (content as &dyn crate::ctype::content::ContentT)
            .find_class::<crate::type_::liquid::Liquid>()
        {
            if let Some(liquids) = this.liquids().as_ref() {
                return liquids.get(l.this()) as f64;
            }
        }
        if let Some(payloads) = this.get_payloads() {
            if content.find_class::<crate::type_::unit_type::UnitType>().is_some() || content.find_class::<crate::world::block::Block>().is_some() {
                return payloads.get(content) as f64;
            }
        }
        f64::NAN // invalid sense
    }

    /// `control(LAccess type, double p1, double p2, double p3, double p4)`
    pub fn control<E: Buildingc + ?Sized>(
        this: &E,
        type_: crate::logic::l_access::LAccess,
        p1: f64,
        _p2: f64,
        _p3: f64,
        _p4: f64,
    ) {
        if type_ == crate::logic::l_access::LAccess::enabled {
            this.set_enabled(!Mathf::zero(p1 as f32));
        }
    }

    /// `control(LAccess type, Object p1, double p2, double p3, double p4)`
    pub fn control_obj<E: Buildingc + ?Sized>(
        this: &E,
        type_: crate::logic::l_access::LAccess,
        p1: Option<crate::logic::l_var::LObj>,
        _p2: f64,
        _p3: f64,
        _p4: f64,
    ) {
        use crate::logic::l_var::LObj;
        // don't execute configure instructions that copy logic building configures; this can cause extreme lag
        if type_ == crate::logic::l_access::LAccess::config && this.block().logic_configurable.get()
        {
            let is_logic_build = matches!(&p1, Some(LObj::Building(b)) if b.find_class::<crate::world::blocks::logic::logic_block::LogicBuild>().is_some());
            if !is_logic_build {
                // change config only if it's new
                this.configured(
                    None,
                    crate::logic::l_var::lobj_to_jobj(p1.as_ref()).as_ref(),
                );
            }
        }
    }

    /// `setProp(LAccess prop, double value)`
    pub fn set_prop<E: Buildingc + ?Sized>(
        this: &E,
        prop: crate::logic::l_access::LAccess,
        value: f64,
    ) {
        use crate::logic::l_access::LAccess as L;
        match prop {
            L::health => {
                this.set_health(Mathf::clamp_double(value, 0.0, this.max_health() as f64) as f32);
                if this.health() <= 0.0 {
                    if !this.dead() {
                        crate::gen_::call::Call::build_destroyed(this.rc_buildingc());
                    }
                } else {
                    this.health_changed();
                }
            }
            L::team => {
                let team = crate::game::team::Team::get(value as i32);
                if !std::ptr::eq(this.team(), team) {
                    this.change_team(team);
                }
            }
            L::totalPower => {
                if let Some(cp) = this.block().cons_power.get() {
                    if cp.buffered.get() {
                        if let Some(p) = this.power().as_mut() {
                            p.status.set(Mathf::clamp01((value / cp.capacity.get() as f64) as f32));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// `setProp(LAccess prop, Object value)`
    pub fn set_prop_obj<E: Buildingc + ?Sized>(
        this: &E,
        prop: crate::logic::l_access::LAccess,
        value: Option<crate::logic::l_var::LObj>,
    ) {
        if prop == crate::logic::l_access::LAccess::team {
            if let Some(crate::logic::l_var::LObj::Team(team)) = value {
                if !std::ptr::eq(this.team(), team) {
                    this.change_team(team);
                }
            }
        }
    }

    /// `setProp(UnlockableContent content, double value)`
    pub fn set_prop_content<E: Buildingc + ?Sized>(
        this: &E,
        content: &'static dyn crate::ctype::content::ContentT,
        value: f64,
    ) {
        if let Some(item) = content.find_class::<crate::type_::item::Item>() {
            // bound first: the guard of `this.items()` in an `if let` head would live over the whole block
            let items = this.items().clone();
            if let Some(items) = items {
                let amount = value as i32;
                if items.get(item) != amount {
                    if items.get(item) < amount {
                        let accepted = this.accept_stack(item, amount - items.get(item), None);
                        this.handle_stack(item, accepted, None);
                    } else if amount >= 0 {
                        this.remove_stack(item, items.get(item) - amount);
                    }
                }
            }
        } else if let Some(liquid) = content.find_class::<crate::type_::liquid::Liquid>() {
            let liquid = liquid.this();
            let cap = this.block().liquid_capacity.get();
            let amount = Mathf::clamp(value as f32, 0.0, cap);
            let (cur_is, cur_amount, has) = match this.liquids().as_ref() {
                Some(l) => (
                    std::ptr::addr_eq(
                        l.current() as *const dyn crate::type_::liquid::LiquidT,
                        liquid as *const dyn crate::type_::liquid::LiquidT,
                    ),
                    l.current_amount(),
                    true,
                ),
                None => (false, 0.0, false),
            };
            if has {
                let existing = this.liquids().as_ref().unwrap().get(liquid);
                // decreasing amount is always allowed
                let me = this.rc_buildingc();
                if amount < existing
                    || (me.is_some_and(|m| this.accept_liquid(&m, liquid))
                        && (cur_is || cur_amount <= 0.1 || this.block().consumes_liquid(liquid)))
                {
                    this.liquids().as_mut().unwrap().set(liquid, amount);
                }
            }
        }
    }

    /// Called every frame a unit is on this (a grounded unit, not hovering).
    /// `unitOn(Unit unit)`
    pub fn unit_on<E: Buildingc + ?Sized>(_this: &E, _unit: &Rc<dyn Unitc>) {}

    /// Called every frame a unit is on this. Applies to any unit.
    /// `unitOnAny(Unit unit)`
    pub fn unit_on_any<E: Buildingc + ?Sized>(_this: &E, _unit: &Rc<dyn Unitc>) {}

    /// `splashLiquid(Liquid liquid, float amount)`
    pub fn splash_liquid<E: Buildingc + ?Sized>(
        this: &E,
        liquid: &'static dyn crate::type_::liquid::LiquidT,
        amount: f32,
    ) {
        let splash = Mathf::clamp(amount / 4.0, 0.0, 10.0);

        let mut i = 0;
        while (i as f32) < Mathf::clamp(amount / 5.0, 0.0, 30.0) {
            let (x, y) = (this.x(), this.y());
            // (integers: `Mathf.range(int)`)
            let size = this.block().size.get() * Vars::tilesize / 2;
            Time::run(i as f32 / 2.0, move || {
                let other =
                    Vars::world().tile_world(x + Mathf::range_int(size) as f32, y + Mathf::range_int(size) as f32);
                if let Some(other) = other {
                    crate::entities::puddles::Puddles::deposit(&other, liquid, splash);
                }
            });
            i += 1;
        }
    }

    /// Called when the block is destroyed. The tile is still intact at this stage.
    /// `onDestroyed()`
    pub fn on_destroyed<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        let mut explosiveness = block.base_explosiveness.get();
        let mut flammability = 0.0;
        let mut power = 0.0;

        if block.has_items.get() {
            for item in Vars::content().items() {
                let amount = std::cmp::min(
                    this.items().as_ref().unwrap().get(item),
                    this.explosion_item_cap(),
                );
                explosiveness += item.explosiveness.get() * amount as f32;
                flammability += item.flammability.get() * amount as f32;
                power += item.charge.get() * Mathf::pow(amount as f32, 1.1) * 150.0;
            }
        }

        if block.has_liquids.get() {
            flammability += this
                .liquids()
                .as_ref()
                .unwrap()
                .sum(|liquid, amount| liquid.flammability.get() * amount / 2.0);
            explosiveness += this
                .liquids()
                .as_ref()
                .unwrap()
                .sum(|liquid, amount| liquid.explosiveness.get() * amount / 2.0);
        }

        if let Some(cp) = block.cons_power.get() {
            if cp.buffered.get() {
                power += this.power().as_ref().map_or(0.0, |p| p.status.get()) * cp.capacity.get();
            }
        }

        if block.has_liquids.get() && Vars::state().rules.damage_explosions {
            let mut entries: Vec<(&'static dyn crate::type_::liquid::LiquidT, f32)> = Vec::new();
            this.liquids()
                .as_ref()
                .unwrap()
                .each(|liquid, amount| entries.push((liquid, amount)));
            for (liquid, amount) in entries {
                this.splash_liquid(liquid, amount);
            }
        }

        // cap explosiveness so fluid tanks/vaults don't instakill units
        crate::entities::damage::Damage::dynamic_explosion_fx_shake(
            this.x(),
            this.y(),
            flammability * block.flammability_scale.get(),
            explosiveness * 3.5 * block.explosiveness_scale.get(),
            power,
            Vars::tilesize as f32 * block.size.get() as f32 / 2.0,
            Vars::state().rules.damage_explosions,
            block.destroy_effect.get(),
            block.base_shake.get(),
        );

        if block.create_rubble.get() && !this.floor().solid.get() && !this.floor().is_liquid.get() {
            crate::entities::effect_class::Effect::rubble(this.x(), this.y(), block.size.get());
        }

        if !Vars::headless() {
            let tile = this.tile();
            let (pmin, pmax, vol) = (block.destroy_pitch_min.get(), block.destroy_pitch_max.get(), block.destroy_sound_volume.get());
            let pitch = |_: ()| Mathf::random_range(pmin, pmax);
            this.play_destroy_sound();

            if explosiveness > 40.0 {
                (if Mathf::chance(0.5) { crate::gen_::Sounds::blockExplodeExplosive() } else { crate::gen_::Sounds::blockExplodeExplosiveAlt() }).at_pos_volume(&*tile, pitch(()), vol);
            } else if flammability > 5.0 {
                crate::gen_::Sounds::blockExplodeFlammable().at_pos_volume(&*tile, pitch(()), vol);
            }

            if power > 30000.0 {
                crate::gen_::Sounds::blockExplodeElectricBig().at_pos_volume(&*tile, pitch(()), vol);
            } else if power > 2000.0 {
                crate::gen_::Sounds::blockExplodeElectric().at_pos_volume(&*tile, pitch(()), vol);
            }
        }
    }

    /// Called *after* the tile has been removed.
    /// `afterDestroyed()`
    pub fn after_destroyed<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        if let Some(bullet) = block.destroy_bullet.get() {
            // I really do not like that the bullet will not destroy derelict
            // but I can't do anything about it without using a random team
            // which may or may not cause issues with servers and js
            if let Some(me) = this.rc_buildingc() {
                bullet.create_angle(
                    Some(me as Rc<dyn Entityc>),
                    if block.destroy_bullet_same_team.get() {
                        this.team()
                    } else {
                        Team::derelict()
                    },
                    this.x(),
                    this.y(),
                    Mathf::random_seed_max(this.id() as i64, 360.0),
                );
            }
        }
    }

    /// `killed()`
    pub fn killed<E: Buildingc + ?Sized>(this: &E) {
        this.set_dead(true);
        arc_core::events::Events::fire(&crate::game::event_type::BlockDestroyEvent {
            tile: this.tile(),
        });
        this.on_destroyed();
        if !Vars::empty_tile().is_some_and(|e| Rc::ptr_eq(&this.tile(), &e)) {
            this.tile().remove();
        }
        this.remove();
        this.after_destroyed();
    }

    /// `onRemoved()`
    pub fn on_removed<E: Buildingc + ?Sized>(_this: &E) {}

    /// Called when the block is tapped by the local player.
    pub fn tapped<E: Buildingc + ?Sized>(_this: &E) {}

    /// Draw the block overlay that is shown when a cursor is over the block.
    /// `drawSelect()`
    pub fn draw_select<E: Buildingc + ?Sized>(this: &E) {
        this.block().draw_overlay(this.x(), this.y(), this.rotation());
        if this.status() == crate::world::meta::block_status::BlockStatus::inactiveUnitFactory {
            let state = Vars::state();
            let delay = (state.rules.unit_activation_delay(this.team()) as f64 - state.tick).max(0.0) as f32;
            let text = arc_core::core::Core::bundle().format(
                "rules.unitfactoryactivation.objective",
                &[arc_core::rt::message_format::FmtArg::Str(crate::core::ui::UI::format_time(delay))],
            );
            let tile = this.tile();
            this.block().draw_place_text(&text, tile.xi(), tile.yi(), false);
        }
    }

    /// `displayable()` (`Displayable`): whether the info of this building is shown when it is hovered.
    pub fn displayable<E: Buildingc + ?Sized>(_this: &E) -> bool {
        true
    }

    /// Returns whether a hand cursor should be shown over this block.
    /// `getCursor()`
    pub fn get_cursor<E: Buildingc + ?Sized>(this: &E) -> arc_core::graphics_class::SystemCursor {
        use arc_core::graphics_class::SystemCursor;
        if this.block().configurable.get() && this.interactable(Vars::player().team()) {
            SystemCursor::hand
        } else {
            SystemCursor::arrow
        }
    }

    /// Called when another tile is tapped while this building is selected.
    /// @return whether this block should be deselected.
    /// `onConfigureBuildTapped(Building other)`
    pub fn on_configure_build_tapped<E: Buildingc + ?Sized>(this: &E, other: &Rc<dyn Buildingc>) -> bool {
        if this.block().clear_on_double_tap.get() {
            if std::ptr::addr_eq(this as *const E, &**other as *const dyn Buildingc) {
                this.deselect();
                this.configure(None);
                return false;
            }
            return true;
        }
        !std::ptr::addr_eq(this as *const E, &**other as *const dyn Buildingc)
    }

    /// Called when a position is tapped while this building is selected.
    /// @return whether the tap event is consumed - if true, the player will not start shooting or interact with things under the cursor.
    /// `onConfigureTapped(float x, float y)`
    pub fn on_configure_tapped<E: Buildingc + ?Sized>(_this: &E, _x: f32, _y: f32) -> bool {
        false
    }

    /// Builds the configuration UI of this block.
    /// `buildConfiguration(Table table)`
    pub fn build_configuration<E: Buildingc + ?Sized>(_this: &E, _table: &Rc<arc_core::scene::ui::layout::table::Table>) {}

    /// `updateTableAlign(Table table)`
    pub fn update_table_align<E: Buildingc + ?Sized>(this: &E, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::scene::element::ElementExt;
        let pos = arc_core::core::Core::input().mouse_screen(this.x(), this.y() - (this.block().size.get() * Vars::tilesize) as f32 / 2.0 - 1.0);
        table.set_position_align(pos.x, pos.y, arc_core::util::align::Align::top);
    }

    /// Called when this block's config menu is closed.
    /// `onConfigureClosed()`
    pub fn on_configure_closed<E: Buildingc + ?Sized>(_this: &E) {}

    /// Returns whether this config menu should show when the specified player taps it.
    /// `shouldShowConfigure(Player player)`
    pub fn should_show_configure<E: Buildingc + ?Sized>(_this: &E, _player: &Rc<dyn Playerc>) -> bool {
        true
    }

    /// Whether this configuration should be hidden now. Called every frame the config is open.
    /// `shouldHideConfigure(Player player)`
    pub fn should_hide_configure<E: Buildingc + ?Sized>(_this: &E, _player: &Rc<dyn Playerc>) -> bool {
        false
    }

    /// `drawConfigure()`
    pub fn draw_configure<E: Buildingc + ?Sized>(this: &E) {
        use arc_core::graphics::g2d::lines::Lines;
        Draw::color_c(&crate::graphics::pal::Pal::accent);
        Lines::stroke(1.0);
        Lines::square(this.x(), this.y(), this.block().size.get() as f32 * Vars::tilesize as f32 / 2.0 + 1.0);
        Draw::reset();
    }

    /// Deselects this building if it is the one whose configuration is open.
    /// `deselect()`
    pub fn deselect<E: Buildingc + ?Sized>(this: &E) {
        if Vars::headless() {
            return;
        }
        if let Some(input) = Vars::control().input_opt() {
            let selected = input.config.get_selected();
            if selected.is_some_and(|s| std::ptr::eq(&*s as *const dyn Buildingc as *const (), this as *const E as *const ())) {
                input.config.hide_config();
            }
        }
    }

    /// the cap for item amount calculations, used when this block explodes.
    pub fn explosion_item_cap<E: Buildingc + ?Sized>(this: &E) -> i32 {
        this.block().item_capacity.get()
    }

    /// `playDestroySound()`
    pub fn play_destroy_sound<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        let sound = block.destroy_sound.borrow().clone();
        sound.at_pos_volume(
            &*this.tile(),
            Mathf::random_range(block.destroy_pitch_min.get(), block.destroy_pitch_max.get()),
            block.destroy_sound_volume.get(),
        );
    }

    /// `getDisplayName()`
    pub fn get_display_name<E: Buildingc + ?Sized>(this: &E) -> String {
        // derelict team icon currently doesn't display
        let name = this.block().localized_name.borrow().clone();
        let team = this.team();
        if std::ptr::eq(team, Team::derelict()) {
            format!("{name}\n{}", arc_core::core::Core::bundle().get("block.derelict"))
        } else if Vars::player_opt().is_some_and(|p| std::ptr::eq(team, p.team())) || team.emoji.borrow().is_empty() {
            name
        } else {
            format!("{name} {}", team.emoji.borrow())
        }
    }

    /// @return the item module to use for flow rate calculations
    /// `flowItems()`
    pub fn flow_items<E: Buildingc + ?Sized>(this: &E) -> Option<crate::world::modules::item_module::ItemModule> {
        this.items().clone()
    }

    /// `display(Table table)`: the info panel of a hovered building.
    pub fn display<E: Buildingc + ?Sized>(this: &E, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::graphics::color::Color;
        use arc_core::scene::element::ElementExt;
        use arc_core::scene::ui::image::Image;
        use arc_core::util::scaling::Scaling;
        use arc_core::util::strings::Strings;

        let this_rc = Self::self_(this);
        let block = this.block();

        // display the block stuff
        // TODO duplicated code?
        let (icon, name) = (this.get_display_icon(), this.get_display_name());
        table
            .table_cons(move |t| {
                t.left();
                if let Some(icon) = &icon {
                    t.add(Image::new_region(icon)).scaling(Scaling::fit).size(8.0 * 4.0);
                }
                t.label_wrap(&name).left().width(190.0).pad_left(5.0);
            })
            .grow_x()
            .left();

        table.row();

        // only display everything else if the team is the same
        if std::ptr::eq(this.team(), crate::vars::Vars::player().team()) {
            let b = this_rc.clone();
            table
                .table_cons(move |bars| {
                    bars.defaults().grow_x().height(18.0).pad(4.0);

                    b.display_bars(bars);
                })
                .grow_x();
            table.row();
            let b = this_rc.clone();
            table.table_cons(move |t| b.display_consumption(t)).grow_x();

            let display_flow = (block.category.get() == crate::type_::category::Category::distribution || block.category.get() == crate::type_::category::Category::liquid) && block.display_flow.get();

            if display_flow {
                let ps = format!(" {}", crate::world::meta::stat_unit::StatUnit::perSecond().localized());

                let flow_items = this.flow_items();

                if let Some(flow_items) = flow_items {
                    table.row();
                    table.left();
                    let ps2 = ps.clone();
                    table
                        .table_cons(move |l| {
                            let current = Rc::new(std::cell::RefCell::new(arc_core::struct_::bits::Bits::new()));

                            let (lw, fi, ps) = (Rc::downgrade(l), flow_items.clone(), ps2.clone());
                            let rebuild: Rc<dyn Fn()> = Rc::new(move || {
                                let Some(l) = lw.upgrade() else { return };
                                l.clear_children();
                                l.left();
                                for item in crate::vars::Vars::content().items() {
                                    if fi.has_flow_item(item) {
                                        if let Some(icon) = item.ui_icon.borrow().clone() {
                                            l.image_region(&icon).scaling(Scaling::fit).pad_right(3.0);
                                        }
                                        let (fi2, ps2) = (fi.clone(), ps.clone());
                                        l.label(Rc::new(move || if fi2.get_flow_rate(item) < 0.0 { "...".to_string() } else { format!("{}{}", Strings::fixed(fi2.get_flow_rate(item), 1), ps2) })).color(&Color::lightGray);
                                        l.row();
                                    }
                                }
                            });

                            rebuild();
                            let (fi, rb) = (flow_items.clone(), rebuild.clone());
                            l.update(Rc::new(move || {
                                for item in crate::vars::Vars::content().items() {
                                    if fi.has_flow_item(item) && !current.borrow().get(item.id.get() as i32) {
                                        current.borrow_mut().set(item.id.get() as i32);
                                        rb();
                                    }
                                }
                            }));
                        })
                        .left();
                }

                if this.liquids().is_some() {
                    table.row();
                    table.left();
                    let b = this_rc.clone();
                    table
                        .table_cons(move |l| {
                            let current = Rc::new(std::cell::RefCell::new(arc_core::struct_::bits::Bits::new()));

                            let (lw, b2, ps) = (Rc::downgrade(l), b.clone(), ps.clone());
                            let rebuild: Rc<dyn Fn()> = Rc::new(move || {
                                let Some(l) = lw.upgrade() else { return };
                                l.clear_children();
                                l.left();
                                for liquid in crate::vars::Vars::content().liquids() {
                                    let has = b2.liquids().as_ref().is_some_and(|m| m.has_flow_liquid(liquid));
                                    if has {
                                        if let Some(icon) = liquid.ui_icon.borrow().clone() {
                                            l.image_region(&icon).scaling(Scaling::fit).size(32.0).pad_right(3.0);
                                        }
                                        let (b3, ps2) = (b2.clone(), ps.clone());
                                        l.label(Rc::new(move || {
                                            let rate = b3.liquids().as_ref().map(|m| m.get_flow_rate(liquid)).unwrap_or(-1.0);
                                            if rate < 0.0 { "...".to_string() } else { format!("{}{}", Strings::fixed(rate, 1), ps2) }
                                        }))
                                        .color(&Color::lightGray);
                                        l.row();
                                    }
                                }
                            });

                            rebuild();
                            let (b2, rb) = (b.clone(), rebuild.clone());
                            l.update(Rc::new(move || {
                                for liquid in crate::vars::Vars::content().liquids() {
                                    let has = b2.liquids().as_ref().is_some_and(|m| m.has_flow_liquid(liquid));
                                    let id = (liquid as &dyn crate::ctype::content::ContentT).content().id.get() as i32;
                                    if has && !current.borrow().get(id) {
                                        current.borrow_mut().set(id);
                                        rb();
                                    }
                                }
                            }));
                        })
                        .left();
                }
            }

            if crate::vars::Vars::net().active() {
                if let Some(last) = this.last_accessed() {
                    table.row();
                    table.add_str(&arc_core::core::Core::bundle().format("lastaccessed", &[arc_core::rt::message_format::FmtArg::Str(last)])).width(260.0).wrap().left();
                }
            }

            table.margin_bottom(-5.0);
        }
    }

    /// `displayConsumption(Table table)`
    pub fn display_consumption<E: Buildingc + ?Sized>(this: &E, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        table.left();
        let this_rc = Self::self_(this);
        for cons in this.block().consumers.borrow().iter() {
            if cons.consume().optional.get() && cons.consume().booster.get() {
                continue;
            }
            cons.build(&this_rc, table);
        }
    }

    /// `displayBars(Table table)`
    pub fn display_bars<E: Buildingc + ?Sized>(this: &E, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        let this_rc = Self::self_(this);
        // `block.listBars()`: the bar functions, in the order of `barMap`
        let bars = this.block().list_bars();
        for bar in bars {
            let Some(result) = bar(&this_rc) else { continue };
            table.add(result).grow_x();
            table.row();
        }
    }

    /// `getDisplayIcon()`
    pub fn get_display_icon<E: Buildingc + ?Sized>(this: &E) -> Option<TextureRegion> {
        this.block().ui_icon.borrow().clone()
    }

    /// `checkSolid()`
    pub fn check_solid<E: Buildingc + ?Sized>(_this: &E) -> bool {
        false
    }

    /// `handleDamage(float amount)`
    pub fn handle_damage<E: Buildingc + ?Sized>(_this: &E, amount: f32) -> f32 {
        amount
    }

    /// `collide(Bullet other)`
    pub fn collide<E: Buildingc + ?Sized>(_this: &E, _other: &Rc<dyn Bulletc>) -> bool {
        true
    }

    /// Handle a bullet collision.
    /// @return whether the bullet should be removed.
    /// `collision(Bullet other)`
    pub fn collision<E: Buildingc + ?Sized>(this: &E, other: &Rc<dyn Bulletc>) -> bool {
        let was_dead = this.health() <= 0.0;
        let t = other.type_();

        let mut damage =
            crate::entities::bullet::bullet_type::BulletType::building_damage(t, &**other);
        if !t.pierce_armor.get() {
            damage = crate::entities::damage::Damage::apply_armor(
                damage,
                this.block().armor.get()
                    * t.armor_multiplier.get()
                    * t.block_armor_multiplier.get(),
            );
        }

        this.damage_bullet(other, Some(other.team()), damage);

        if this.health() <= 0.0 && !was_dead {
            if let Some(me) = this.rc_buildingc() {
                arc_core::events::Events::fire(
                    &crate::game::event_type::BuildingBulletDestroyEvent {
                        build: me,
                        bullet: other.clone(),
                    },
                );
            }
        }

        true
    }

    /// `absorbLasers()`
    pub fn absorb_lasers<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().absorb_lasers.get()
    }

    /// `isInsulated()`
    pub fn is_insulated<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().insulated.get()
    }

    /// Handle a bullet collision.
    /// `damage(@Nullable Team source, float damage)`
    pub fn damage_team<E: Buildingc + ?Sized>(
        this: &E,
        _source: Option<&'static Team>,
        damage: f32,
    ) {
        this.damage(damage);
    }

    /// Handles splash damage with a bullet source.
    /// `damage(Bullet bullet, Team source, float damage)`
    pub fn damage_bullet<E: Buildingc + ?Sized>(
        this: &E,
        bullet: &Rc<dyn Bulletc>,
        source: Option<&'static Team>,
        damage: f32,
    ) {
        this.damage_team(source, damage);
        if let Some(me) = this.rc_buildingc() {
            arc_core::events::Events::fire(&crate::game::event_type::BuildDamageEvent {
                build: me,
                source: bullet.clone(),
            });
        }
    }

    /// Called when a unit that spawned at this tile is removed.
    /// `unitRemoved(Unit unit)`
    pub fn unit_removed<E: Buildingc + ?Sized>(_this: &E, _unit: &Rc<dyn Unitc>) {}

    /// `puddleOn(Puddle puddle)`
    pub fn puddle_on<E: Buildingc + ?Sized>(_this: &E, _puddle: &Rc<dyn Puddlec>) {}

    /// `canPickup()`
    pub fn can_pickup<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.block().allowed_in_payloads.get()
    }

    /// Called right before this building is picked up.
    pub fn picked_up<E: Buildingc + ?Sized>(_this: &E) {}

    /// `removeFromProximity()`
    pub fn remove_from_proximity<E: Buildingc + ?Sized>(this: &E) {
        this.on_proximity_removed();
        let mut tmp_tiles: Vec<Rc<dyn Buildingc>> = Vec::new();

        let tile = this.tile();
        for point in Edges::get_edges(this.block().size.get()) {
            // remove this tile from all nearby tile's proximities
            if let Some(other) =
                Vars::world().build(tile.x.get() as i32 + point.x, tile.y.get() as i32 + point.y)
            {
                set_add(&mut tmp_tiles, other);
            }
        }

        let self_ = Self::self_(this);
        for other in &tmp_tiles {
            other.proximity().remove_by(|b| same_build(b, &self_));
            other.on_proximity_update();
        }
        this.proximity().clear();
    }

    /// `updateProximity()`
    pub fn update_proximity<E: Buildingc + ?Sized>(this: &E) {
        let mut tmp_tiles: Vec<Rc<dyn Buildingc>> = Vec::new();
        this.proximity().clear();

        let tile = this.tile();
        let self_ = Self::self_(this);
        for point in Edges::get_edges(this.block().size.get()) {
            let other =
                Vars::world().build(tile.x.get() as i32 + point.x, tile.y.get() as i32 + point.y);

            let Some(other) = other else { continue };
            if !same_team(other.team(), this.team()) {
                continue;
            }

            {
                let mut prox = other.proximity();
                if !prox.iter().any(|b| same_build(b, &self_)) {
                    prox.add(self_.clone());
                }
            }

            set_add(&mut tmp_tiles, other);
        }

        // using a set to prevent duplicates
        for t in &tmp_tiles {
            this.proximity().add(t.clone());
        }

        this.on_proximity_added();
        this.on_proximity_update();

        for other in &tmp_tiles {
            other.on_proximity_update();
        }

        if !Vars::headless() && this.block().draw_cached.get() {
            this.recache();
        }
    }

    /// Called right after this building is picked up.
    pub fn after_picked_up<E: Buildingc + ?Sized>(this: &E) {
        if this.power().is_some() {
            // TODO can lead to ghost graphs?
            let buffered_none = this
                .block()
                .cons_power
                .get()
                .is_some_and(|c| !c.buffered.get());
            let p = this.power().unwrap();
            p.set_graph(PowerGraph::new());
            p.links.clear();
            if buffered_none {
                p.status.set(0.0);
            }
        }
    }

    /// `onNearbyBuildAdded(Building other)`
    pub fn on_nearby_build_added<E: Buildingc + ?Sized>(_this: &E, _other: &Rc<dyn Buildingc>) {}

    /// `consume()`
    pub fn consume<E: Buildingc + ?Sized>(this: &E) {
        let consumers = this.block().consumers.borrow().clone();
        for cons in consumers {
            cons.trigger(this.as_buildingc().unwrap());
        }
    }

    /// `canConsume()`
    pub fn can_consume<E: Buildingc + ?Sized>(this: &E) -> bool {
        this.potential_efficiency() > 0.0
    }

    /// Scaled delta.
    pub fn delta<E: Buildingc + ?Sized>(this: &E) -> f32 {
        Time::get().delta * this.time_scale()
    }

    /// Efficiency * delta.
    pub fn edelta<E: Buildingc + ?Sized>(this: &E) -> f32 {
        this.efficiency() * this.delta()
    }

    /// Called after efficiency is updated but before consumers are updated. Use to apply your own multiplier.
    pub fn update_efficiency_multiplier<E: Buildingc + ?Sized>(this: &E) {
        let scale = this.efficiency_scale();
        this.set_efficiency(this.efficiency() * scale);
        this.set_optional_efficiency(this.optional_efficiency() * scale);
    }

    /// @return whether the player can select (but not actually control) this building.
    /// `canControlSelect(Unit player)`
    pub fn can_control_select<E: Buildingc + ?Sized>(_this: &E, _player: &Rc<dyn Unitc>) -> bool {
        false
    }

    /// Called when a player control-selects this building - not called for ControlBlock subclasses.
    /// `onControlSelect(Unit player)`
    pub fn on_control_select<E: Buildingc + ?Sized>(_this: &E, _player: &Rc<dyn Unitc>) {}

    /// @return the position that this block points to for commands, or null.
    /// `getCommandPosition()`
    pub fn get_command_position<E: Buildingc + ?Sized>(
        _this: &E,
    ) -> Option<arc_core::math::geom::vec2::Vec2> {
        None
    }

    /// Called when this building receives a position command. Requires a commandable block.
    /// `onCommand(Vec2 target)`
    pub fn on_command<E: Buildingc + ?Sized>(_this: &E, _target: arc_core::math::geom::vec2::Vec2) {
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload<E: Buildingc + ?Sized>(
        _this: &E,
        _source: &Rc<dyn Buildingc>,
        _payload: &Rc<dyn crate::world::blocks::payloads::payload::Payload>,
    ) -> bool {
        false
    }

    /// `handlePayload(Building source, Payload payload)`
    pub fn handle_payload<E: Buildingc + ?Sized>(
        _this: &E,
        _source: &Rc<dyn Buildingc>,
        _payload: &Rc<dyn crate::world::blocks::payloads::payload::Payload>,
    ) {
    }

    /// Tries moving a payload forwards.
    /// @return whether the payload was moved successfully
    /// `movePayload(Payload todump)`
    pub fn move_payload<E: Buildingc + ?Sized>(
        this: &E,
        todump: &Rc<dyn crate::world::blocks::payloads::payload::Payload>,
    ) -> bool {
        let block = this.block();
        let trns = block.size.get() / 2 + 1;
        let rot = this.rotation();
        let next = this.tile().nearby(
            arc_core::math::geom::geometry::Geometry::d4x(rot) * trns,
            arc_core::math::geom::geometry::Geometry::d4y(rot) * trns,
        );

        if let Some(next) = next {
            if let Some(b) = next.build() {
                let me = Self::self_(this);
                if std::ptr::eq(b.team(), this.team()) && b.accept_payload(&me, todump) {
                    b.handle_payload(&me, todump);
                    return true;
                }
            }
        }

        false
    }

    /// Tries dumping a payload to any adjacent block.
    /// @return whether the payload was moved successfully
    /// `dumpPayload(Payload todump)`
    pub fn dump_payload<E: Buildingc + ?Sized>(
        this: &E,
        todump: &Rc<dyn crate::world::blocks::payloads::payload::Payload>,
    ) -> bool {
        let prox: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        if prox.is_empty() {
            return false;
        }

        let dump = this.cdump();
        let size = prox.len() as i32;
        let me = Self::self_(this);

        for i in 0..size {
            let other = &prox[((i + dump) % size) as usize];

            if other.accept_payload(&me, todump) {
                other.handle_payload(&me, todump);
                this.increment_dump(size);
                return true;
            }

            this.increment_dump(size);
        }

        false
    }

    /// `getPayload()`
    pub fn get_payload<E: Buildingc + ?Sized>(
        _this: &E,
    ) -> Option<Rc<dyn crate::world::blocks::payloads::payload::Payload>> {
        None
    }

    /// Tries to take the payload. Returns null if no payload is present.
    /// `takePayload()`
    pub fn take_payload<E: Buildingc + ?Sized>(
        _this: &E,
    ) -> Option<Rc<dyn crate::world::blocks::payloads::payload::Payload>> {
        None
    }

    /// `getPayloads()`
    pub fn get_payloads<E: Buildingc + ?Sized>(
        _this: &E,
    ) -> Option<Rc<crate::type_::payload_seq::PayloadSeq>> {
        None
    }

    /// `updatePayload(Unit unitHolder, Building buildingHolder)`
    pub fn update_payload<E: Buildingc + ?Sized>(
        this: &E,
        _unit_holder: Option<&Rc<dyn Unitc>>,
        _building_holder: Option<&Rc<dyn Buildingc>>,
    ) {
        this.update();
    }

    /// `handleUnitPayload(Unit unit, Cons<Payload> grabber)`
    pub fn handle_unit_payload<E: Buildingc + ?Sized>(
        this: &E,
        unit: &Rc<dyn Unitc>,
        grabber: &mut dyn FnMut(Rc<dyn crate::world::blocks::payloads::payload::Payload>),
    ) {
        let _ = this;
        Fx::spawn().at_pos(&**unit);

        if unit.is_player() {
            if let Some(p) = unit.get_player() {
                if let Some(pl) = (*p).controller_any().downcast_ref::<crate::gen_::Player>() {
                    pl.clear_unit();
                }
            }
        }

        unit.remove();

        // needs new ID as it is now a payload
        if Vars::net().client() {
            unit.set_id(crate::entities::entity_group::EntityGroup::<
                dyn crate::gen_::Entityc,
            >::next_id());
        } else {
            // server-side, this needs to be delayed until next frame because otherwise the packets sent out right after this event would have the wrong unit ID, leading to ghosts
            let u = unit.clone();
            arc_core::rt::main_post::post(move || {
                u.set_id(crate::entities::entity_group::EntityGroup::<
                    dyn crate::gen_::Entityc,
                >::next_id())
            });
        }

        grabber(Rc::new(
            crate::world::blocks::payloads::unit_payload::UnitPayload::new(unit.clone()),
        ));
        Fx::unit_drop().at_pos(&**unit);
    }

    /// `calculateHeat(float[] sideHeat)`
    pub fn calculate_heat<E: Buildingc + ?Sized>(this: &E, side_heat: &mut [f32]) -> f32 {
        Self::calculate_heat_came_from(this, side_heat, None)
    }

    /// `calculateHeat(float[] sideHeat, @Nullable IntSet cameFrom)`
    pub fn calculate_heat_came_from<E: Buildingc + ?Sized>(
        this: &E,
        side_heat: &mut [f32],
        came_from: Option<&std::cell::RefCell<arc_core::struct_::int_set::IntSet>>,
    ) -> f32 {
        use crate::world::blocks::heat::heat_conductor::{HeatConductor, HeatConductorBuild};
        for h in side_heat.iter_mut() {
            *h = 0.0;
        }
        if let Some(c) = came_from {
            c.borrow_mut().clear();
        }

        let mut heat = 0.0;
        let tilesize = Vars::tilesize as f32;
        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();

        for build in proximity.iter() {
            if !std::ptr::eq(build.team(), this.team()) {
                continue;
            }
            let Some(heater) = build.as_heat_block() else {
                continue;
            };

            let split = (build.block() as &dyn crate::ctype::content::ContentT)
                .find_class::<HeatConductor>()
                .is_some_and(|c| c.split_heat.get());
            // non-routers must face us, routers must face away - next to a redirector, they're forced to face away due to cycles anyway
            let rel = this.relative_to_build(&**build) as i32;
            if !build.block().rotate.get()
                || (!split && (rel + 2) % 4 == build.rotation())
                || (split && rel != build.rotation())
            {
                // if there's a cycle, ignore its heat
                let hc = build.find_class::<HeatConductorBuild>();
                if !hc.is_some_and(|hc| hc.came_from.borrow().contains(this.id())) {
                    // x/y coordinate difference across point of contact
                    let diff = (build.x() - this.x())
                        .abs()
                        .min((build.y() - this.y()).abs())
                        / tilesize;
                    // number of points that this block had contact with
                    let bsize = build.block().size.get();
                    let size = this.block().size.get();
                    let contact_points = ((size as f32 / 2.0 + bsize as f32 / 2.0 - diff) as i32)
                        .min(bsize.min(size));

                    // heat is distributed across building size
                    let mut add = heater.heat() / bsize as f32 * contact_points as f32;
                    if split {
                        // heat routers split heat across 3 surfaces
                        add /= 3.0;
                    }

                    side_heat[Mathf::mod_int(rel, 4) as usize] += add;
                    heat += add;
                }

                // register traversed cycles
                if let Some(c) = came_from {
                    c.borrow_mut().add(build.id());
                    if let Some(hc) = build.find_class::<HeatConductorBuild>() {
                        let other = hc.came_from.borrow().clone();
                        c.borrow_mut().add_all_set(&other);
                    }
                }

                // massive hack but I don't really care anymore
                if let Some(cond) = build.find_class::<HeatConductorBuild>() {
                    cond.update_heat(&**build);
                }
            }
        }
        heat
    }

    /// Called when this block is derelict repaired.
    /// `onRepaired()`
    pub fn on_repaired<E: Buildingc + ?Sized>(this: &E) {
        this.placed();
        if this
            .block()
            .flags
            .borrow()
            .contains(crate::world::meta::block_flag::BlockFlag::hasFogRadius)
        {
            Vars::fog_control().force_update(this.team(), &*Self::self_(this));
        }
    }

    /// Called when a block begins (not finishes!) deconstruction. The building is still present at this point.
    /// `onDeconstructed(Unit builder)`
    pub fn on_deconstructed<E: Buildingc + ?Sized>(this: &E, _builder: Option<&Rc<dyn Unitc>>) {
        // deposit non-incinerable liquid on ground
        let (amount, current) = match this.liquids().as_ref() {
            Some(l) => (l.current_amount(), l.current()),
            None => return,
        };
        let block = this.block();
        if amount > 0.0 && (!current.incinerable.get() || block.deconstruct_drop_all_liquid.get()) {
            let size = block.size.get();
            let per_cell = amount / (size * size) as f32 * 2.0;
            this.tile().get_linked_tiles(|other| {
                crate::entities::puddles::Puddles::deposit(&other, current, per_cell)
            });
        }
    }

    /// Calculate your own efficiency multiplier. By default, this is applied in updateEfficiencyMultiplier.
    pub fn efficiency_scale<E: Buildingc + ?Sized>(_this: &E) -> f32 {
        1.0
    }

    /// `updateConsumption()`
    pub fn update_consumption<E: Buildingc + ?Sized>(this: &E) {
        let block = this.block();
        let self_: &dyn Buildingc = this.as_buildingc().unwrap();
        // everything is valid when cheating
        if !block.has_consumers.get() || this.cheating() {
            this.set_potential_efficiency(if this.enabled() && this.production_valid() {
                1.0
            } else {
                0.0
            });
            let e = if this.should_consume() {
                this.potential_efficiency()
            } else {
                0.0
            };
            this.set_efficiency(e);
            this.set_optional_efficiency(e);
            this.set_should_consume_power(true);
            this.update_efficiency_multiplier();
            return;
        }

        // disabled -> nothing works
        if !this.enabled() {
            this.set_potential_efficiency(0.0);
            this.set_efficiency(0.0);
            this.set_optional_efficiency(0.0);
            this.set_should_consume_power(false);
            return;
        }

        let update = this.should_consume() && this.production_valid();

        let mut min_efficiency = 1.0f32;

        // assume efficiency is 1 for the calculations below
        this.set_efficiency(1.0);
        this.set_optional_efficiency(1.0);
        this.set_should_consume_power(true);

        // first pass: get the minimum efficiency of any consumer
        let non_optional = block.non_optional_consumers.borrow().clone();
        let cons_power = block.cons_power.get();
        for cons in non_optional {
            let result = cons.efficiency(self_);

            let is_power = cons_power.is_some_and(|p| {
                std::ptr::addr_eq(p as *const dyn ConsumePowerT, cons as *const dyn ConsumeT)
            });
            if !is_power && result <= 0.0000001 {
                this.set_should_consume_power(false);
            }

            min_efficiency = java_fmin(min_efficiency, result);
        }

        // same for optionals
        let optional = block.optional_consumers.borrow().clone();
        for cons in optional {
            this.set_optional_efficiency(java_fmin(
                this.optional_efficiency(),
                cons.efficiency(self_),
            ));
        }

        // efficiency is now this minimum value
        this.set_efficiency(min_efficiency);
        this.set_optional_efficiency(java_fmin(this.optional_efficiency(), min_efficiency));

        // assign "potential"
        this.set_potential_efficiency(this.efficiency());

        // no updating means zero efficiency
        if !update {
            this.set_efficiency(0.0);
            this.set_optional_efficiency(0.0);
        }

        this.update_efficiency_multiplier();

        // second pass: update every consumer based on efficiency
        if update && this.efficiency() > 0.0 {
            let update_consumers = block.update_consumers.borrow().clone();
            for cons in update_consumers {
                cons.update(self_);
            }
        }
    }

    /// `update()` (final)
    #[replace]
    pub fn update<E: Buildingc + ?Sized>(this: &E) {
        // TODO refactor to separate loop?
        this.set_time_scale_duration(this.time_scale_duration() - Time::get().delta);
        if this.time_scale_duration() <= 0.0 {
            this.set_time_scale(1.0);
        }

        this.update_consumption();

        if this.enabled() || !this.block().no_update_disabled.get() {
            this.update_tile();
        }
    }

    /// `updateTile()`
    pub fn update_tile<E: Buildingc + ?Sized>(_this: &E) {}

    /// ambient sound volume scale.
    pub fn ambient_volume<E: Buildingc + ?Sized>(this: &E) -> f32 {
        this.efficiency()
    }

    // endregion
    // region overrides

    /// Tile configuration. Defaults to null. Used for block rebuilding.
    pub fn config<E: Buildingc + ?Sized>(_this: &E) -> Option<crate::io::type_io::JObj> {
        None
    }

    /// Called when this building is placed.
    /// `placed()`
    pub fn placed<E: Buildingc + ?Sized>(this: &E) {
        if Vars::net().client() {
            return;
        }

        let block = this.block();
        if (block.consumes_power.get() || block.outputs_power.get()) && block.has_power.get() && block.connected_power.get() {
            let mut found: Vec<Rc<dyn Buildingc>> = Vec::new();
            crate::world::blocks::power::power_node::PowerNode::get_node_links(&this.tile(), block, this.team(), |other| found.push(other.clone()));
            let pos = this.pos();
            for other in found {
                if !other.power().as_ref().unwrap().links.contains(pos) {
                    other.configure_any(Some(crate::io::type_io::JObj::Int(pos)));
                }
            }
        }
    }

    /// Changes this building's team in a safe manner.
    /// `changeTeam(Team next)`
    pub fn change_team<E: Buildingc + ?Sized>(this: &E, next: &'static Team) {
        this.change_team_power(next, true);
    }

    /// Changes this building's team in a safe manner.
    /// `changeTeam(Team next, boolean updatePower)`
    pub fn change_team_power<E: Buildingc + ?Sized>(
        this: &E,
        next: &'static Team,
        update_power: bool,
    ) {
        if std::ptr::eq(this.team(), next) {
            return;
        }
        if let Some(force) = this.block().force_team.get() {
            this.set_team(force);
        }

        let last = this.team();
        if std::ptr::eq(last, next) {
            return;
        }

        let was = this.is_valid();
        let tile = this.tile();

        if was {
            Vars::indexer().remove_index(&tile);
        }

        this.set_team(next);

        if this.power().is_some() && update_power {
            let old_graph = this.power().as_ref().unwrap().graph();
            let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
            for other in proximity {
                if !std::ptr::eq(other.team(), this.team())
                    && other
                        .power()
                        .as_ref()
                        .is_some_and(|p| Rc::ptr_eq(&p.graph(), &old_graph))
                {
                    crate::world::blocks::power::power_graph::PowerGraph::new().reflow(&other);
                }
            }

            let mut i = 0;
            while i < this.power().as_ref().unwrap().links.size() {
                let pos = this.power().as_ref().unwrap().links.get(i);
                let other = Vars::world().build_pos(pos);

                // only reflow links that were connected to the old power graph; ones that have a new one were already covered.
                if let Some(other) = other {
                    if !std::ptr::eq(other.team(), this.team())
                        && other
                            .power()
                            .as_ref()
                            .is_some_and(|p| Rc::ptr_eq(&p.graph(), &old_graph))
                    {
                        this.power().as_mut().unwrap().links.remove_index(i);
                        other
                            .power()
                            .as_mut()
                            .unwrap()
                            .links
                            .remove_value(this.pos());

                        crate::world::blocks::power::power_graph::PowerGraph::new().reflow(&other);
                        i -= 1;
                    }
                }
                i += 1;
            }

            if let Some(me) = this.rc_buildingc() {
                crate::world::blocks::power::power_graph::PowerGraph::new().reflow(&me);
            }

            this.update_power_graph();
        }

        if was {
            Vars::indexer().add_index(&tile);
            if let Some(me) = this.rc_buildingc() {
                arc_core::events::Events::fire(&crate::game::event_type::BuildTeamChangeEvent {
                    previous: last,
                    build: me,
                });
            }
            Vars::pathfinder().update_tile(&tile);
            this.update_proximity();
        }

        this.check_allow_update();
    }

    /// Called when this building is placed by a player (`config`: the configuration it was placed with).
    /// `playerPlaced(Object config)`
    pub fn player_placed<E: Buildingc + ?Sized>(
        _this: &E,
        _config: Option<crate::io::type_io::JObj>,
    ) {
    }

    /// Configure with the current, local player.
    /// `configure(Object value)`
    pub fn configure<E: Buildingc + ?Sized>(this: &E, value: Option<crate::io::type_io::JObj>) {
        // save last used config
        *this.block().last_config.borrow_mut() = value.clone();
        crate::gen_::call::Call::tile_config(Vars::player_opt(), this.rc_buildingc(), value);
    }

    /// Configure from a server.
    /// `configureAny(Object value)`
    pub fn configure_any<E: Buildingc + ?Sized>(this: &E, value: Option<crate::io::type_io::JObj>) {
        crate::gen_::call::Call::tile_config(None, this.rc_buildingc(), value);
    }

    /// `configured(Unit builder, Object value)`
    pub fn configured<E: Buildingc + ?Sized>(
        this: &E,
        builder: Option<&Rc<dyn Unitc>>,
        value: Option<&crate::io::type_io::JObj>,
    ) {
        // null is of type void.class
        let kind = value.map_or(crate::world::block::ConfigKind::Void, |v| v.config_kind());

        if let Some(b) = builder {
            if b.is_player() {
                if let Some(p) = b.get_player() {
                    if let Some(pl) = (*p).controller_any().downcast_ref::<crate::gen_::Player>() {
                        // `updateLastAccess(Player player)`
                        this.set_last_accessed(Some(pl.colored_name()));
                    }
                }
            }
        }

        let handler = this
            .block()
            .configurations
            .borrow()
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, f)| f.clone());
        let Some(me) = this.rc_buildingc() else {
            return;
        };
        if let Some(f) = handler {
            f(
                &me,
                value.unwrap_or(&crate::io::type_io::JObj::WrittenAsNull),
            );
        } else if let Some(crate::io::type_io::JObj::Building(build)) = value {
            // copy config of another building
            let conf = build.config();
            if let Some(conf) = conf {
                if !matches!(conf, crate::io::type_io::JObj::Building(_)) {
                    this.configured(builder, Some(&conf));
                }
            }
        }
    }

    /// `isValid()`
    #[replace]
    pub fn is_valid<E: Buildingc + ?Sized>(this: &E) -> bool {
        let self_ = Self::self_(this);
        this.tile().build().is_some_and(|b| same_build(&b, &self_)) && !this.dead()
    }

    /// `inFogTo(Team viewer)`
    #[replace]
    pub fn in_fog_to<E: Buildingc + ?Sized>(this: &E, viewer: &'static Team) -> bool {
        let state = Vars::state();
        if std::ptr::eq(this.team(), viewer) || !state.rules.fog {
            return false;
        }

        let (size, of) = (this.block().size.get(), this.block().size_offset.get());
        let tile = this.tile();
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);

        if !Self::is_discovered(this, Some(viewer)) {
            return true;
        }

        let fc = Vars::fog_control();
        for x in 0..size {
            for y in 0..size {
                if fc.is_visible_tile(Some(viewer), tx + x + of, ty + y + of) {
                    return false;
                }
            }
        }

        true
    }

    /// `updateFogVisibility()`
    pub fn update_fog_visibility<E: Buildingc + ?Sized>(this: &E) {
        let team = Vars::player().team();
        if !this.was_visible() && !this.in_fog_to(team) {
            this.set_visible_flags(this.visible_flags() | (1i64 << team.id));
            this.set_was_visible(true);
            Vars::renderer().blocks.update_shadow(&*Self::self_(this));
            Vars::renderer().minimap.update_tile(&this.tile());
            if this.block().draw_cached.get() {
                this.recache();
            }
        }
    }

    /// `isDiscovered(Team viewer)`
    pub fn is_discovered<E: Buildingc + ?Sized>(this: &E, viewer: Option<&'static Team>) -> bool {
        let (limit_map_area, static_fog, fog) = match Vars::state_opt() {
            Some(s) => (s.rules.limit_map_area, s.rules.static_fog, s.rules.fog),
            None => (false, false, false),
        };
        let tile = this.tile();
        if limit_map_area
            && Vars::world_opt()
                .is_some_and(|w| w.get_darkness(tile.x.get() as i32, tile.y.get() as i32) >= 3.0)
        {
            return false;
        }
        if viewer.is_none() || !static_fog || !fog {
            return true;
        }
        let fc = Vars::fog_control();
        let size = this.block().size.get();
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        if size <= 2 {
            fc.is_discovered(viewer, tx, ty)
        } else {
            let s = size / 2;
            fc.is_discovered(viewer, tx, ty)
                || fc.is_discovered(viewer, tx - s, ty - s)
                || fc.is_discovered(viewer, tx - s, ty + s)
                || fc.is_discovered(viewer, tx + s, ty + s)
                || fc.is_discovered(viewer, tx + s, ty - s)
        }
    }

    /// `heal()`
    #[method_priority(100)]
    pub fn heal<E: Buildingc + ?Sized>(this: &E) {
        this.health_changed();
    }

    /// `heal(float amount)`
    #[method_priority(100)]
    pub fn heal_amount<E: Buildingc + ?Sized>(this: &E, _amount: f32) {
        this.health_changed();
    }

    /// `damage(float damage)`
    #[replace]
    pub fn damage<E: Buildingc + ?Sized>(this: &E, mut damage: f32) {
        if this.dead() {
            return;
        }

        let dm = Vars::state_opt()
            .map(|s| s.rules.block_health(this.team()))
            .unwrap_or(1.0);
        this.set_last_damage_time(Time::get().time);

        if Mathf::zero(dm) {
            damage = this.health() + 1.0;
        } else {
            damage /= dm;
        }

        if Vars::net_opt().is_none_or(|n| !n.client()) {
            let dealt = this.handle_damage(damage);
            this.set_health(this.health() - dealt);
        }

        this.health_changed();

        if this.health() <= 0.0 {
            this.kill();
        }
    }

    /// `healthChanged()`
    pub fn health_changed<E: Buildingc + ?Sized>(this: &E) {
        // server-side, health updates are batched.
        if Vars::net_opt().is_some_and(|n| n.server()) {
            if let Some(server) = Vars::net_server_opt() {
                server.build_health_update(&*Self::self_(this));
            }
        }

        if let Some(indexer) = Vars::indexer_opt() {
            indexer.notify_health_changed(Self::self_(this));
        }
    }

    /// `hitSize()`
    #[iface(crate::entities::sized::Sized_)]
    pub fn hit_size<E: Buildingc + ?Sized>(this: &E) -> f32 {
        (this.tile().block().size.get() * Vars::tilesize) as f32
    }

    /// `checkAllowUpdate()`
    pub fn check_allow_update<E: Buildingc + ?Sized>(this: &E) {
        if !this.allow_update() {
            this.set_enabled(false);
        }
    }

    /// `getAmbientVolume()`
    pub fn get_ambient_volume<E: Buildingc + ?Sized>(this: &E) -> f32 {
        this.block().ambient_sound_volume.get() * this.ambient_volume()
    }

    /// `hitbox(Rect out)`
    #[iface(arc_core::math::geom::quad_tree::QuadTreeObject)]
    pub fn hitbox<E: Buildingc + ?Sized>(this: &E, out: &mut Rect) {
        let s = (this.block().size.get() * Vars::tilesize) as f32;
        out.set_centered_wh(this.x(), this.y(), s, s);
    }

    /// `toString()`
    #[replace]
    pub fn java_to_string<E: Buildingc + ?Sized>(this: &E) -> String {
        format!(
            "Building#{}[{},{}]:{}",
            this.id(),
            this.tile_x(),
            this.tile_y(),
            this.block_opt()
                .map_or("null".to_string(), |b| b.to_string_())
        )
    }

    /// `getClass().getSimpleName()`: each building class overrides it in its class table.
    pub fn simple_class_name<E: Buildingc + ?Sized>(_this: &E) -> String {
        "Building".to_string()
    }

    // endregion
}

/// A building as an `AmbientSource` (`BuildingComp implements AmbientSource`): the idle sound of the block.
pub struct BuildingAmbient(pub Rc<dyn Buildingc>);

impl arc_core::math::geom::position::Position for BuildingAmbient {
    fn get_x(&self) -> f32 {
        self.0.x()
    }
    fn get_y(&self) -> f32 {
        self.0.y()
    }
}

impl crate::audio::ambient_source::AmbientSource for BuildingAmbient {
    fn is_valid(&self) -> bool {
        self.0.is_valid()
    }
    fn should_ambient_sound(&self) -> bool {
        self.0.should_ambient_sound()
    }
    fn get_ambient_volume(&self) -> f32 {
        self.0.get_ambient_volume()
    }
    fn get_ambient_sound(&self) -> std::sync::Arc<arc_core::audio::sound::Sound> {
        self.0.block().ambient_sound.borrow().clone()
    }
}
