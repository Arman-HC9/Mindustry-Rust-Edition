// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/OverflowDuct.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::gen_::Teamc;
use crate::type_::item::Item;
use crate::world::edges::Edges;
use arc_core::math::mathf::Mathf;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `OverflowDuct`
#[mindustry_attrs::loads]
pub struct OverflowDuct {
    pub block: Block,
    pub speed: Cell<f32>,
    pub invert: Cell<bool>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for OverflowDuct {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(OverflowDuct, block, OverflowDuct::VT, unlockable);
crate::impl_block!(OverflowDuct, OverflowDuct::BVT);

impl OverflowDuct {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.OverflowDuct", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::draw_plan_region_vt,
 build_type: Some(OverflowDuctBuild::create), rotated_output: |_, _, _| false, icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<OverflowDuct>().expect("ClassCastException: not a OverflowDuct");
        vec![this.block().region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `OverflowDuct(String name)`.
    pub fn new_part(name: &str) -> OverflowDuct {
        let this = OverflowDuct {
            block: Block::new_part(name),
            speed: Cell::new(5.0),
            invert: Cell::new(false),
            top_region: RefCell::new(Default::default()),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.update.set(true);
        this.solid.set(false);
        this.has_items.set(true);
        this.conveyor_placement.set(true);
        this.unloadable.set(false);
        this.item_capacity.set(1);
        this.no_update_disabled.set(true);
        this.rotate.set(true);
        this.under_bullets.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.env_enabled.set(crate::world::meta::env::Env::space | crate::world::meta::env::Env::terrestrial | crate::world::meta::env::Env::underwater);
        this.region_rotated1.set(1);
        this.draw_cached.set(true);
        this.draw_dynamic.set(false);
        this
    }

    /// `OverflowDuct(String name)`
    pub fn new(name: &str) -> &'static OverflowDuct {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `OverflowDuct.OverflowDuctBuild`
pub struct OverflowDuctBuild {
    pub building: Building,
    /// the outer block (`OverflowDuct.this`)
    pub outer: &'static OverflowDuct,
    pub progress: Cell<f32>,
    pub current: Cell<Option<&'static Item>>,
}

impl std::ops::Deref for OverflowDuctBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(OverflowDuctBuild, building, OverflowDuctBuild::VT);

impl OverflowDuctBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        accept_item: Self::accept_item,
        remove_stack: Self::remove_stack,
        handle_stack: Self::handle_stack,
        handle_item: Self::handle_item,
        simple_class_name: |_| "OverflowDuctBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&Self::of(this).outer.top_region.borrow(), this.x(), this.y(), this.rotdeg());
    }

    /// The fields of a new `OverflowDuctBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> OverflowDuctBuild {
        let c: &'static dyn ContentT = outer;
        OverflowDuctBuild {
            building: Building::new_part(),
            outer: c.find_class::<OverflowDuct>().expect("ClassCastException: not a OverflowDuct"),
            progress: Cell::new(0.0),
            current: Cell::new(None),
        }
    }

    /// `new OverflowDuctBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(OverflowDuctBuild)build`
    pub fn of(this: &dyn Buildingc) -> &OverflowDuctBuild {
        this.find_class::<OverflowDuctBuild>().expect("ClassCastException: not a OverflowDuctBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let speed = me.outer.speed.get();
        me.progress.set(me.progress.get() + this.edelta() / speed * 2.0);

        if let Some(cur) = me.current.get() {
            if me.progress.get() >= (1.0 - 1.0 / speed) {
                if let (Some(target), Some(_)) = (me.target(this), this.rc_buildingc()) {
                    if let Some(me_rc) = this.rc_buildingc() {
                        target.handle_item(&me_rc, cur);
                    }
                    this.set_cdump(if this.cdump() == 0 { 2 } else { 0 });
                    this.items().as_mut().expect("NullPointerException: items").remove(cur, 1);
                    me.current.set(None);
                    me.progress.set(me.progress.get() % (1.0 - 1.0 / speed));
                }
            }
        } else {
            me.progress.set(0.0);
        }

        if me.current.get().is_none() && this.items().as_ref().is_some_and(|i| i.total() > 0) {
            me.current.set(this.items().as_ref().and_then(|i| i.first()));
        }
    }

    /// `target()`
    pub fn target(&self, this: &dyn Buildingc) -> Option<Rc<dyn Buildingc>> {
        let current = self.current.get()?;
        let me_rc = this.rc_buildingc()?;
        let team = this.team();
        let rotation = this.rotation();
        if self.outer.invert.get() {
            // Lots of extra code. Make separate UnderflowDuct class?
            let l = this.left();
            let r = this.right();
            let lc = l.as_ref().is_some_and(|l| std::ptr::eq(l.team(), team) && l.accept_item(&me_rc, current));
            let rc = r.as_ref().is_some_and(|r| std::ptr::eq(r.team(), team) && r.accept_item(&me_rc, current));

            if lc && !rc {
                return l;
            } else if rc && !lc {
                return r;
            } else if lc && rc {
                return if this.cdump() == 0 { l } else { r };
            }
        }

        let front = this.front();
        if let Some(front) = front {
            if std::ptr::eq(front.team(), team) && front.accept_item(&me_rc, current) {
                return Some(front);
            }
        }

        if self.outer.invert.get() {
            return None;
        }

        for i in -1..=1 {
            let dir = Mathf::mod_int(rotation + (((i + this.cdump() + 1) % 3) - 1), 4);
            if dir == rotation {
                continue;
            }
            let other = this.nearby(dir);
            if let Some(other) = other {
                if std::ptr::eq(other.team(), team) && other.accept_item(&me_rc, current) {
                    return Some(other);
                }
            }
        }

        None
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let tile = this.tile();
        Self::of(this).current.get().is_none()
            && this.items().as_ref().is_some_and(|i| i.total() == 0)
            && Edges::get_facing_edge(&source.tile(), &tile).relative_to_tile(&tile) as i32 == this.rotation()
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let removed = (Building::VT.remove_stack)(this, item, amount);
        let me = Self::of(this);
        if me.current.get().is_some_and(|c| std::ptr::eq(c, item)) {
            me.current.set(None);
        }
        removed
    }

    /// `handleStack(Item item, int amount, Teamc source)`
    pub fn handle_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, source: Option<&dyn Teamc>) {
        (Building::VT.handle_stack)(this, item, amount, source);
        Self::of(this).current.set(Some(item));
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        me.current.set(Some(item));
        me.progress.set(-1.0);
        this.items().as_mut().expect("NullPointerException: items").add(item, 1);
        this.no_sleep();
    }
}

#[allow(unused_variables)]
impl OverflowDuct {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<OverflowDuct>().expect("ClassCastException: not a OverflowDuct");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.top_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }

}

#[allow(unused_variables)]
impl OverflowDuct {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<OverflowDuct>().expect("ClassCastException: not a OverflowDuct");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), 60.0 / a.speed.get(), StatUnit::itemsSecond());
    }

}
