// port of: Mindustry-160.8/core/src/mindustry/world/blocks/storage/Unloader.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use std::cmp::Ordering;
use arc_core::rt::java::float_compare;
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::storage::core_block::CoreBuild;
use crate::world::blocks::storage::storage_block::StorageBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Unloader`
#[mindustry_attrs::loads]
pub struct Unloader {
    pub block: Block,
    #[load("@-center", fallback = "unloader-center")]
    pub center_region: RefCell<TextureRegion>,
    pub speed: Cell<f32>,
    pub allow_core_unload: Cell<bool>,
}

impl std::ops::Deref for Unloader {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Unloader, block, Unloader::VT, unlockable);
crate::impl_block!(Unloader, Unloader::BVT);

impl Unloader {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.storage.Unloader", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_config: Self::dpc,
 build_type: Some(UnloaderBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `Unloader(String name)`.
    pub fn new_part(name: &str) -> Unloader {
        let this = Unloader {
            block: Block::new_part(name),
            center_region: RefCell::new(Default::default()),
            speed: Cell::new(1.0),
            allow_core_unload: Cell::new(true),
        };
        this.update.set(true);
        this.solid.set(true);
        this.health.set(70);
        this.has_items.set(true);
        this.configurable.set(true);
        this.save_config.set(true);
        this.item_capacity.set(0);
        this.no_update_disabled.set(true);
        this.clear_on_double_tap.set(true);
        this.unloadable.set(false);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this.config(ConfigKind::Item, |tile, value| {
            if let JObj::Content(c) = value {
                UnloaderBuild::of(&**tile).sort_item.set(c.find_class::<Item>());
            }
        });
        this.config_clear(|tile| UnloaderBuild::of(&**tile).sort_item.set(None));
        this
    }

    /// `Unloader(String name)`
    pub fn new(name: &str) -> &'static Unloader {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Unloader.ContainerStat` (pooled)
#[derive(Default)]
pub struct ContainerStat {
    pub building: Option<Rc<dyn Buildingc>>,
    pub load_factor: f32,
    pub can_load: bool,
    pub can_unload: bool,
    /// Cached !(building instanceof StorageBuild)
    pub not_storage: bool,
    pub last_used: i32,
}

thread_local! {
    /// `Pools.get(ContainerStat.class)`: the free objects keep their stale fields (`reset()` only clears the building)
    static POOL: RefCell<Vec<ContainerStat>> = const { RefCell::new(Vec::new()) };
}

fn cmp_bool(a: bool, b: bool) -> Ordering {
    a.cmp(&b)
}

/// The `comparator` of `UnloaderBuild`.
fn comparator(x: &ContainerStat, y: &ContainerStat) -> Ordering {
    // priority to core and core containers always
    let unload_core = cmp_bool(!x.not_storage, !y.not_storage);
    if unload_core != Ordering::Equal {
        return unload_core;
    }

    // priority to receive if it cannot give
    let unload_priority = cmp_bool(x.can_unload && !x.can_load, y.can_unload && !y.can_load);
    if unload_priority != Ordering::Equal {
        return unload_priority;
    }

    // priority to give if it cannot receive
    let load_priority = cmp_bool(x.can_unload || !x.can_load, y.can_unload || !y.can_load);
    if load_priority != Ordering::Equal {
        return load_priority;
    }

    let load_factor = float_compare(x.load_factor, y.load_factor);
    if load_factor != 0 {
        return load_factor.cmp(&0);
    }

    y.last_used.cmp(&x.last_used) // inverted
}

/// `Unloader.UnloaderBuild`
pub struct UnloaderBuild {
    pub building: Building,
    /// the outer block (`Unloader.this`)
    pub outer: &'static Unloader,
    pub unload_timer: Cell<f32>,
    pub rotations: Cell<i32>,
    pub sort_item: Cell<Option<&'static Item>>,
    pub dumping_from: Cell<i32>,
    pub dumping_to: Cell<i32>,
    pub possible_blocks: RefCell<Vec<ContainerStat>>,
}

impl std::ops::Deref for UnloaderBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(UnloaderBuild, building, UnloaderBuild::VT);

impl UnloaderBuild {
    pub const VT: BuildingVt = BuildingVt {
        configured: |this, player, value| {
            (Building::VT.configured)(this, player, value);

            if !crate::vars::Vars::headless() {
                this.recache();
            }
        },
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        on_proximity_update: Self::on_proximity_update,
        update_tile: Self::update_tile,
        config: Self::config,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "UnloaderBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        (Building::VT.draw)(this);

        match me.sort_item.get() {
            None => Draw::color_c(&Color::clear),
            Some(i) => Draw::color_c(&i.color.get()),
        }
        Draw::rect_region(&me.outer.center_region.borrow(), this.x(), this.y());
        Draw::color();
    }

    /// The fields of a new `UnloaderBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnloaderBuild {
        let c: &'static dyn ContentT = outer;
        UnloaderBuild {
            building: Building::new_part(),
            outer: c.find_class::<Unloader>().expect("ClassCastException: not a Unloader"),
            unload_timer: Cell::new(0.0),
            rotations: Cell::new(0),
            sort_item: Cell::new(None),
            dumping_from: Cell::new(-1),
            dumping_to: Cell::new(-1),
            possible_blocks: RefCell::new(Vec::new()),
        }
    }

    /// `new UnloaderBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnloaderBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnloaderBuild {
        this.find_class::<UnloaderBuild>().expect("ClassCastException: not a UnloaderBuild")
    }

    fn is_possible_item(&self, this: &dyn Buildingc, item: &'static Item) -> bool {
        let mut has_provider = false;
        let mut has_receiver = false;
        let mut is_distinct = false;

        let Some(me) = this.rc_buildingc() else { return false };
        let mut pbs = self.possible_blocks.borrow_mut();
        for pb in pbs.iter_mut() {
            let other = pb.building.clone().expect("NullPointerException: building");

            pb.can_load = pb.not_storage && other.accept_item(&me, item);
            pb.can_unload = other.can_unload() && other.items().as_ref().is_some_and(|i| i.has(item));

            is_distinct |= (has_provider && pb.can_load) || (has_receiver && pb.can_unload);
            has_provider |= pb.can_unload;
            has_receiver |= pb.can_load;
        }
        is_distinct
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);

        // `Pools.freeAll(possibleBlocks, true)`
        {
            let mut pbs = me.possible_blocks.borrow_mut();
            POOL.with(|p| {
                let mut p = p.borrow_mut();
                for mut pb in pbs.drain(..) {
                    pb.building = None; // reset()
                    if p.len() < 5000 {
                        p.push(pb);
                    }
                }
            });
        }

        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        for other in proximity {
            if !other.interactable(this.team()) {
                continue; // avoid blocks of the wrong team
            }

            // partial check
            let storage = other.find_class::<CoreBuild>().is_some() || other.find_class::<StorageBuild>().is_some();
            let can_load = !storage;
            let linked_none = other.find_class::<StorageBuild>().is_some_and(|b| b.linked_core.borrow().is_none());
            let can_unload = other.can_unload() && (me.outer.allow_core_unload.get() || can_load || linked_none) && other.items().is_some();

            if can_load || can_unload {
                // avoid blocks that can neither give nor receive items
                let mut pb = POOL.with(|p| p.borrow_mut().pop()).unwrap_or_default();
                pb.building = Some(other);
                // partial check
                pb.not_storage = can_load;
                me.possible_blocks.borrow_mut().push(pb);
            }
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let speed = me.outer.speed.get();
        me.unload_timer.set(me.unload_timer.get() + this.delta());
        if me.unload_timer.get() < speed || me.possible_blocks.borrow().len() < 2 {
            return;
        }
        let mut item: Option<&'static Item> = None;

        if let Some(sort) = me.sort_item.get() {
            if me.is_possible_item(this, sort) {
                item = Some(sort);
            }
        } else {
            // selects the next item that is possible to transfer
            let l = Vars::content().items_size();
            for i in 0..l {
                let id = (me.rotations.get() + i + 1) % l;
                let possible = Vars::content().item(id).expect("NullPointerException: item");
                if me.is_possible_item(this, possible) {
                    item = Some(possible);
                    break;
                }
            }
        }

        if let Some(item) = item {
            // only compute the load factor if a transfer is possible
            me.rotations.set(item.id.get() as i32);

            {
                let mut pbs = me.possible_blocks.borrow_mut();
                for pb in pbs.iter_mut() {
                    let other = pb.building.clone().unwrap();
                    let max_accepted = other.get_maximum_accepted(item);
                    pb.load_factor = if max_accepted == 0 || other.items().is_none() { 0.0 } else { other.items().as_ref().unwrap().get(item) as f32 / max_accepted as f32 };
                    pb.last_used = (pb.last_used.wrapping_add(1)).rem_euclid(i32::MAX); // increment the priority if not used
                }

                // sort so it gives priority for blocks that can only either receive or give (not both), and then by load, and then by last use
                pbs.sort_by(comparator);
            }

            me.unload_accumulate(this, item);
        } else {
            me.unload_timer.set(me.unload_timer.get().min(speed));
        }
    }

    /// `unloadAccumulate(Item item)`
    pub fn unload_accumulate(&self, this: &dyn Buildingc, item: &'static Item) {
        let speed = self.outer.speed.get();
        let mut any = false;
        let Some(me_rc) = this.rc_buildingc() else { return };

        while self.unload_timer.get() >= speed {
            let (mut to_idx, mut from_idx) = (-1i32, -1i32);
            {
                let pbs = self.possible_blocks.borrow();
                for (i, pb) in pbs.iter().enumerate() {
                    if pb.can_load && pb.building.as_ref().unwrap().accept_item(&me_rc, item) {
                        to_idx = i as i32;
                        break;
                    }
                }

                for i in (0..pbs.len()).rev() {
                    let pb = &pbs[i];
                    let b = pb.building.as_ref().unwrap();
                    if pb.can_unload && b.can_unload() && b.items().as_ref().is_some_and(|it| it.has(item)) {
                        from_idx = i as i32;
                        break;
                    }
                }
            }
            self.dumping_to.set(to_idx);
            self.dumping_from.set(from_idx);

            // trade the items
            if from_idx < 0 || to_idx < 0 {
                break;
            }

            let (from, to) = {
                let pbs = self.possible_blocks.borrow();
                (pbs[from_idx as usize].building.clone().unwrap(), pbs[to_idx as usize].building.clone().unwrap())
            };
            let from_max = from.get_maximum_accepted(item);
            let to_max = to.get_maximum_accepted(item);
            let from_lf = if from_max == 0 || from.items().is_none() { 0.0 } else { from.items().as_ref().unwrap().get(item) as f32 / from_max as f32 };
            let to_lf = if to_max == 0 || to.items().is_none() { 0.0 } else { to.items().as_ref().unwrap().get(item) as f32 / to_max as f32 };
            let from_can_load = {
                let mut pbs = self.possible_blocks.borrow_mut();
                pbs[from_idx as usize].load_factor = from_lf;
                pbs[to_idx as usize].load_factor = to_lf;
                pbs[from_idx as usize].can_load
            };

            if from_lf != to_lf || !from_can_load {
                to.handle_item(&me_rc, item);
                from.remove_stack(item, 1);
                {
                    let mut pbs = self.possible_blocks.borrow_mut();
                    pbs[to_idx as usize].last_used = 0;
                    pbs[from_idx as usize].last_used = 0;
                }
                self.unload_timer.set(self.unload_timer.get() - speed);
                any = true;
            } else {
                break;
            }
        }

        if !any {
            self.unload_timer.set(self.unload_timer.get().min(speed));
        }
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        Self::of(this).sort_item.get().map(|i| JObj::Content(i as &'static dyn ContentT))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.s(Self::of(this).sort_item.get().map_or(-1, |i| i.id.get() as i32));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let id = if revision == 1 { read.s() as i32 } else { read.b() as i32 };
        Self::of(this).sort_item.set(if id == -1 { None } else { Vars::content().item(id) });
    }
}

#[allow(unused_variables)]
impl Unloader {

    fn dpc(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        this.block().draw_plan_config_center(plan, plan.config.borrow().as_ref(), "unloader-center");
    }

}

#[allow(unused_variables)]
impl Unloader {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Unloader>().expect("ClassCastException: not a Unloader");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::speed(), 60.0 / a.speed.get(), StatUnit::itemsSecond());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Unloader>().expect("ClassCastException: not a Unloader");
        this.block().remove_bar("items");
    }

}

impl UnloaderBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            std::rc::Rc::new(move || weak.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).sort_item.get())),
            this.block().selection_rows.get(), this.block().selection_columns.get(),
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl UnloaderBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);
        this.draw_item_selection(me.sort_item.get().map(|i| i.unlockable_part()));
    }
}
