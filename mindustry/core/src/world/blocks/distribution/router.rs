// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/Router.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use std::cell::RefCell;
use crate::content::blocks::Blocks;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::tile::Tile;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Router`
pub struct Router {
    pub block: Block,
    pub speed: Cell<f32>,
}

impl std::ops::Deref for Router {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Router, block, Router::VT, unlockable);
crate::impl_block!(Router, Router::BVT);

impl Router {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.Router", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(RouterBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `Router(String name)`.
    pub fn new_part(name: &str) -> Router {
        let this = Router {
            block: Block::new_part(name),
            speed: Cell::new(8.0),
        };
        this.solid.set(false);
        this.under_bullets.set(true);
        this.update.set(true);
        this.has_items.set(true);
        this.item_capacity.set(1);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.unloadable.set(false);
        this.no_update_disabled.set(true);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this
    }

    /// `Router(String name)`
    pub fn new(name: &str) -> &'static Router {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Router.RouterBuild`
pub struct RouterBuild {
    pub building: Building,
    /// the outer block (`Router.this`)
    pub outer: &'static Router,
    pub cycles: RefCell<Vec<i8>>,
    pub last_item: Cell<Option<&'static Item>>,
    pub last_input: RefCell<Option<Rc<Tile>>>,
    pub time: Cell<f32>,
    /// `unit` (created by `unit()` on first use)
    pub unit: RefCell<Option<Rc<dyn crate::gen_::Unitc>>>,
}

impl std::ops::Deref for RouterBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(RouterBuild, building, RouterBuild::VT);

impl RouterBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        accept_stack: |_, _, _, _| 0,
        accept_item: Self::accept_item,
        handle_item: Self::handle_item,
        remove_stack: Self::remove_stack,
        as_control_block: |this| Some(Self::of(this)),
        simple_class_name: |_| "RouterBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `RouterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> RouterBuild {
        let c: &'static dyn ContentT = outer;
        RouterBuild {
            building: Building::new_part(),
            outer: c.find_class::<Router>().expect("ClassCastException: not a Router"),
            cycles: RefCell::new(vec![0; Vars::content().items().len()]),
            last_item: Cell::new(None),
            last_input: RefCell::new(None),
            time: Cell::new(0.0),
            unit: RefCell::new(None),
        }
    }

    /// `new RouterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(RouterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &RouterBuild {
        this.find_class::<RouterBuild>().expect("ClassCastException: not a RouterBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        if me.last_item.get().is_none() && this.items().as_ref().is_some_and(|i| i.any()) {
            me.last_item.set(this.items().as_ref().and_then(|i| i.first()));
        }

        if let Some(last_item) = me.last_item.get() {
            me.time.set(me.time.get() + 1.0 / me.outer.speed.get() * this.delta());
            let last_input = me.last_input.borrow().clone();
            let target = me.get_tile_target(this, last_item, last_input.as_ref(), false);

            if let Some(target) = target {
                let is_router = (target.block() as &dyn ContentT).find_class::<crate::world::blocks::distribution::router::Router>().is_some();
                if me.time.get() >= 1.0 || !(is_router || target.block().instant_transfer.get()) {
                    me.get_tile_target(this, last_item, last_input.as_ref(), true);
                    if let Some(me_rc) = this.rc_buildingc() {
                        target.handle_item(&me_rc, last_item);
                    }
                    this.items().as_mut().expect("NullPointerException: items").remove(last_item, 1);
                    me.last_item.set(None);
                }
            }
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        std::ptr::eq(this.team(), source.team()) && Self::of(this).last_item.get().is_none() && this.items().as_ref().is_some_and(|i| i.total() == 0)
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        this.items().as_mut().expect("NullPointerException: items").add(item, 1);
        me.last_item.set(Some(item));
        me.time.set(0.0);
        *me.last_input.borrow_mut() = Some(source.tile());
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let result = (Building::VT.remove_stack)(this, item, amount);
        let me = Self::of(this);
        if result != 0 && me.last_item.get().is_some_and(|l| std::ptr::eq(l, item)) {
            me.last_item.set(None);
        }
        result
    }

    /// `getTileTarget(Item item, Tile from, boolean set)`
    pub fn get_tile_target(&self, this: &dyn Buildingc, item: &'static Item, from: Option<&Rc<Tile>>, set: bool) -> Option<Rc<dyn Buildingc>> {
        let unit = self.unit.borrow().clone();
        if let Some(unit) = unit {
            if unit.is_player() {
                use crate::gen_::Posc;
                unit.set_health(this.health());
                if let Some(bu) = unit.as_block_unitc() {
                    bu.set_ammo(if this.items().as_ref().is_some_and(|i| i.total() > 0) { 1.0 } else { 0.0 });
                }
                unit.set_team(this.team());
                Posc::set(&*unit, this.x(), this.y());

                let angle = arc_core::math::mathf::Mathf::mod_int(((this.angle_to_xy(unit.aim_x(), unit.aim_y()) + 45.0) / 90.0) as i32, 4);

                if unit.is_shooting() {
                    if let Some(other) = this.nearby(angle) {
                        if let Some(me_rc) = this.rc_buildingc() {
                            if other.accept_item(&me_rc, item) {
                                return Some(other);
                            }
                        }
                    }
                }

                return None;
            }
        }

        let id = item.id.get() as usize;
        let counter = self.cycles.borrow()[id] as i32;
        let proximity: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        let size = proximity.len() as i32;
        let me_rc = this.rc_buildingc()?;
        for i in 0..size {
            let other = proximity[((i + counter) % size) as usize].clone();
            if set {
                let c = self.cycles.borrow()[id] as i32;
                self.cycles.borrow_mut()[id] = ((c + 1) % size) as i8;
            }
            if let Some(from) = from {
                if Rc::ptr_eq(&other.tile(), from) && std::ptr::addr_eq(from.block() as *const dyn BlockT, Blocks::overflow_gate() as *const dyn BlockT) {
                    continue;
                }
            }
            if other.accept_item(&me_rc, item) {
                return Some(other);
            }
        }
        None
    }
}

impl crate::world::blocks::control_block::ControlBlock for RouterBuild {
    /// `unit()`
    fn unit(&self) -> Rc<dyn crate::gen_::Unitc> {
        let mut u = self.unit.borrow_mut();
        if u.is_none() {
            let created = crate::content::unit_types::UnitTypes::block().create(crate::gen_::Teamc::team(self));
            if let (Some(bu), Some(rc)) = (created.as_block_unitc(), crate::gen_::Entityc::rc_buildingc(self)) {
                crate::entities::comp::block_unit_comp::BlockUnitComp::tile_building(bu, &rc);
            }
            *u = Some(created);
        }
        u.clone().unwrap()
    }

    /// `canControl()`
    fn can_control(&self) -> bool {
        self.block().size.get() == 1
    }

    /// `shouldAutoTarget()`
    fn should_auto_target(&self) -> bool {
        false
    }
}
