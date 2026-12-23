// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/Duct.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::gen_::Teamc;
use crate::type_::item::Item;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use crate::content::blocks::Blocks;
use crate::logic::l_access::LAccess;
use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
use crate::world::edges::Edges;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Duct`
#[mindustry_attrs::loads]
pub struct Duct {
    pub block: Block,
    pub speed: Cell<f32>,
    pub armored: Cell<bool>,
    #[load("@-cap")]
    pub cap_region: RefCell<TextureRegion>,
    pub bridge_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    pub junction_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    #[load("@-top-#", length = 5)]
    pub top_regions: RefCell<Vec<TextureRegion>>,
    #[load("@-bottom-#", fallback = "duct-bottom-#", length = 5)]
    pub bot_regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for Duct {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Duct, block, Duct::VT, unlockable);
crate::impl_block!(Duct, Duct::BVT);

impl Duct {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.Duct", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::draw_plan_region_vt,
        handle_placement_line: Self::handle_placement_line_vt,
        get_replacement: Self::get_replacement_vt,
 build_type: Some(DuctBuild::create), blends: Self::blends_vt, icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Duct>().expect("ClassCastException: not a Duct");
        vec![arc_core::core::Core::atlas().find("duct-bottom"), b.top_regions.borrow()[0].clone()]
    }

    /// The fields and the constructor body of `Duct(String name)`.
    pub fn new_part(name: &str) -> Duct {
        let this = Duct {
            block: Block::new_part(name),
            speed: Cell::new(5.0),
            armored: Cell::new(false),
            cap_region: RefCell::new(Default::default()),
            bridge_replacement: Cell::new(None),
            junction_replacement: Cell::new(None),
            top_regions: RefCell::new(Default::default()),
            bot_regions: RefCell::new(Default::default()),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.update.set(true);
        this.solid.set(false);
        this.has_items.set(true);
        this.conveyor_placement.set(true);
        this.unloadable.set(false);
        this.item_capacity.set(1);
        this.no_update_disabled.set(true);
        this.under_bullets.set(true);
        this.rotate.set(true);
        this.no_side_blend.set(true);
        this.is_duct.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.env_enabled.set(crate::world::meta::env::Env::space | crate::world::meta::env::Env::terrestrial | crate::world::meta::env::Env::underwater);
        this.draw_cached.set(true);
        this.building_cache_layer.set(crate::graphics::building_cache_layer::BuildingCacheLayer::under);
        this
    }

    /// `Duct(String name)`
    pub fn new(name: &str) -> &'static Duct {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Duct {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<Duct>().expect("ClassCastException: not a Duct");
        let ok = this.bridge_replacement.get().is_some_and(|b| {
            let c: &dyn ContentT = b;
            c.find_class::<crate::world::blocks::distribution::duct_bridge::DuctBridge>().is_some()
                || c.find_class::<crate::world::blocks::distribution::item_bridge::ItemBridge>().is_some()
        });
        if !ok {
            this.bridge_replacement.set(Blocks::duct_bridge_opt());
        }
    }

    /// `blendsArmored(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_armored(tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        let d = Geometry::d4(rotation);
        let od = Geometry::d4(otherrot);
        Point2::equals4(tx + d.x, ty + d.y, otherx, othery)
            || ((!otherblock.rotated_output_dest(otherx, othery, tile)
                && Edges::get_facing_edge_block(otherblock, otherx, othery, tile).is_some_and(|e| e.relative_to_tile(tile) as i32 == rotation))
                || (otherblock.rotated_output_dest(otherx, othery, tile) && otherblock.is_duct.get() && Point2::equals4(otherx + od.x, othery + od.y, tx, ty)))
    }

    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_vt(this: &dyn BlockT, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let a = BlockAutotiler(this.this());
        let outer = (this as &dyn ContentT).find_class::<Duct>().expect("Duct");
        if !outer.armored.get() {
            (otherblock.outputs_items() || (a.looking_at(tile, rotation, otherx, othery, otherblock) && otherblock.has_items.get()))
                && a.looking_at_either(tile, rotation, otherx, othery, otherrot, otherblock)
        } else {
            (otherblock.outputs_items() && Self::blends_armored(tile, rotation, otherx, othery, otherrot, otherblock))
                || (a.looking_at(tile, rotation, otherx, othery, otherblock) && otherblock.has_items.get())
        }
    }
}

/// `Duct.DuctBuild`
pub struct DuctBuild {
    pub building: Building,
    /// the outer block (`Duct.this`)
    pub outer: &'static Duct,
    pub progress: Cell<f32>,
    pub current: Cell<Option<&'static Item>>,
    pub rec_dir: Cell<i32>,
    pub blendbits: Cell<i32>,
    pub xscl: Cell<i32>,
    pub yscl: Cell<i32>,
    pub blending: Cell<i32>,
    pub next: RefCell<Option<Rc<dyn Buildingc>>>,
    pub prev: RefCell<Option<Rc<dyn Buildingc>>>,
    pub nextc: RefCell<Option<Rc<dyn Buildingc>>>,
    pub capped: Cell<bool>,
    pub back_capped: Cell<bool>,
}

impl std::ops::Deref for DuctBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(DuctBuild, building, DuctBuild::VT);

impl DuctBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        payload_draw: Self::payload_draw,
        update_tile: Self::update_tile,
        accept_item: Self::accept_item,
        remove_stack: Self::remove_stack,
        handle_stack: Self::handle_stack,
        handle_item: Self::handle_item,
        on_proximity_update: Self::on_proximity_update,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        sense: Self::sense,
        simple_class_name: |_| "DuctBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        Self::draw_under(this, false);
    }

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        Self::draw_under(this, true);
    }

    /// `payloadDraw()`
    pub fn payload_draw(this: &dyn Buildingc) {
        Draw::rect_region(&this.block().full_icon.borrow().clone().expect("fullIcon"), this.x(), this.y());
    }

    /// `draw(boolean under)`
    pub fn draw_under(this: &dyn Buildingc, under: bool) {
        use crate::world::blocks::autotiler::SliceMode;
        let me = Self::of(this);
        let tilesize = Vars::tilesize as f32;
        let rotation = this.rotdeg();
        let r = this.rotation();

        Draw::z(Layer::blockUnder + 0.2);

        // draw extra ducts facing this one for tiling purposes
        for i in 0..4 {
            if (me.blending.get() & (1 << i)) != 0 {
                let dir = r - i;
                let rot = if i == 0 { rotation } else { (dir * 90) as f32 };
                Self::draw_at(me, this.x() + Geometry::d4x(dir) as f32 * tilesize * 0.75, this.y() + Geometry::d4y(dir) as f32 * tilesize * 0.75, 0, rot, if i != 0 { SliceMode::bottom } else { SliceMode::top }, under);
            }
        }

        // draw item
        if !under {
            if let Some(current) = me.current.get() {
                Draw::z(Layer::blockUnder + 0.1);
                let rec = me.rec_dir.get();
                let mut v1 = arc_core::math::geom::vec2::Vec2::new(Geometry::d4x(rec) as f32 * tilesize / 2.0, Geometry::d4y(rec) as f32 * tilesize / 2.0);
                v1.lerp_xy(Geometry::d4x(r) as f32 * tilesize / 2.0, Geometry::d4y(r) as f32 * tilesize / 2.0, Mathf::clamp01((me.progress.get() + 1.0) / (2.0 - 1.0 / me.outer.speed.get())));

                let icon = current.full_icon.borrow().clone().expect("fullIcon");
                Draw::rect_wh(&icon, this.x() + v1.x, this.y() + v1.y, Vars::itemSize, Vars::itemSize);
            }
        }

        Draw::scl_xy(me.xscl.get() as f32, me.yscl.get() as f32);
        Draw::z(Layer::blockUnder + 0.2);
        Self::draw_at(me, this.x(), this.y(), me.blendbits.get(), rotation, SliceMode::none, under);
        Draw::reset();

        if !under {
            return;
        }

        let cap = me.outer.cap_region.borrow();
        if me.capped.get() && cap.found() {
            Draw::rect_rot(&cap, this.x(), this.y(), this.rotdeg());
        }
        if me.back_capped.get() && cap.found() {
            Draw::rect_rot(&cap, this.x(), this.y(), this.rotdeg() + 180.0);
        }
    }

    /// `drawAt(float x, float y, int bits, float rotation, SliceMode slice, boolean under)`
    fn draw_at(me: &DuctBuild, x: f32, y: f32, bits: i32, rotation: f32, slice: crate::world::blocks::autotiler::SliceMode, under: bool) {
        use crate::world::blocks::autotiler::sliced;
        if under {
            Draw::rect_rot(&sliced(&me.outer.bot_regions.borrow()[bits as usize], slice), x, y, rotation);
        } else {
            Draw::rect_rot(&sliced(&me.outer.top_regions.borrow()[bits as usize], slice), x, y, rotation);
        }
    }

    /// The fields of a new `DuctBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DuctBuild {
        let c: &'static dyn ContentT = outer;
        DuctBuild {
            building: Building::new_part(),
            outer: c.find_class::<Duct>().expect("ClassCastException: not a Duct"),
            progress: Cell::new(0.0),
            current: Cell::new(None),
            rec_dir: Cell::new(0),
            blendbits: Cell::new(0),
            xscl: Cell::new(0),
            yscl: Cell::new(0),
            blending: Cell::new(0),
            next: RefCell::new(None),
            prev: RefCell::new(None),
            nextc: RefCell::new(None),
            capped: Cell::new(false),
            back_capped: Cell::new(false),
        }
    }

    /// `new DuctBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DuctBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DuctBuild {
        this.find_class::<DuctBuild>().expect("ClassCastException: not a DuctBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let speed = me.outer.speed.get();
        me.progress.set(me.progress.get() + this.edelta() / speed * 2.0);

        if me.current.get().is_some() && me.next.borrow().is_some() {
            let cur = me.current.get().unwrap();
            if me.progress.get() >= (1.0 - 1.0 / speed) && this.move_forward(cur) {
                this.items().as_mut().expect("NullPointerException: items").remove(cur, 1);
                me.current.set(None);
                me.progress.set(me.progress.get() % (1.0 - 1.0 / speed));
            }
        } else {
            me.progress.set(0.0);
        }

        if me.current.get().is_none() && this.items().as_ref().is_some_and(|i| i.total() > 0) {
            me.current.set(this.items().as_ref().and_then(|i| i.first()));
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let me = Self::of(this);
        let tile = this.tile();
        let facing = Edges::get_facing_edge(&source.tile(), &tile);
        let this_ptr = this as *const dyn Buildingc as *const ();
        me.current.get().is_none()
            && this.items().as_ref().is_some_and(|i| i.total() == 0)
            && (if me.outer.armored.get() {
                (source.block().rotate.get() && source.front().is_some_and(|f| Rc::as_ptr(&f) as *const () == this_ptr) && source.block().has_items.get() && source.block().is_duct.get())
                    || facing.relative_to_tile(&tile) as i32 == this.rotation()
            } else {
                let next_is_source = me.next.borrow().as_ref().is_some_and(|n| Rc::ptr_eq(n, source));
                !(source.block().rotate.get() && next_is_source) && (facing.relative_to(tile.x.get() as i32, tile.y.get() as i32) as i32 - this.rotation()).abs() != 2
            })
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
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        me.current.set(Some(item));
        me.progress.set(-1.0);
        me.rec_dir.set(this.relative_to_edge(&source.tile()) as i32);
        this.items().as_mut().expect("NullPointerException: items").add(item, 1);
        this.no_sleep();
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        this.recache();

        let me = Self::of(this);
        let bits = BlockAutotiler(me.outer.this()).build_blending(Some(&this.tile()), this.rotation(), None, true);
        me.blendbits.set(bits[0]);
        me.xscl.set(bits[1]);
        me.yscl.set(bits[2]);
        me.blending.set(bits[4]);
        let next = this.front();
        let nextc = next.as_ref().filter(|n| n.find_class::<DuctBuild>().is_some()).cloned();
        let prev = this.back();
        me.capped.set(next.as_ref().is_none_or(|n| !std::ptr::eq(n.team(), this.team()) || !n.block().has_items.get()));
        me.back_capped.set(me.blendbits.get() == 0 && prev.as_ref().is_none_or(|p| !std::ptr::eq(p.team(), this.team()) || !p.block().has_items.get()));
        *me.next.borrow_mut() = next;
        *me.nextc.borrow_mut() = nextc;
        *me.prev.borrow_mut() = prev;
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.b(Self::of(this).rec_dir.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        if revision >= 1 {
            me.rec_dir.set(read.b() as i32);
        }
        me.current.set(this.items().as_ref().and_then(|i| i.first()));
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Self::of(this).progress.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }
}

#[allow(unused_variables)]
impl Duct {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Duct>().expect("ClassCastException: not a Duct");
        use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
        let Some(bits) = BlockAutotiler(this.this()).get_tiling(plan, list) else { return };
        use arc_core::graphics::g2d::draw::Draw;
        Draw::scl_xy(bits[1] as f32, bits[2] as f32);
        Draw::alpha(0.5);
        Draw::rect_rot(&this_.bot_regions.borrow()[bits[0] as usize], plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::color();
        Draw::rect_rot(&this_.top_regions.borrow()[bits[0] as usize], plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::scl_reset();
    }

    fn handle_placement_line_vt(this: &dyn BlockT, plans: &mut arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Duct>().expect("ClassCastException: not a Duct");
        use crate::ctype::content::ContentT;
        use crate::world::blocks::distribution::{duct::Duct, duct_bridge::DuctBridge, item_bridge::ItemBridge, direction_bridge::DirectionBridge, conveyor::Conveyor, stack_conveyor::StackConveyor};
        use crate::ctype::unlockable_content::UnlockableExt;
        let Some(bridge) = this_.bridge_replacement.get() else { return };
        let has_junction = this_.junction_replacement.get().is_some_and(|j| j.unlocked_now() && !j.is_hidden());
        let c: &dyn ContentT = bridge;
        let avoid = |b: &'static dyn BlockT| { let c: &dyn ContentT = b; c.find_class::<Duct>().is_some() || c.find_class::<StackConveyor>().is_some() || c.find_class::<Conveyor>().is_some() };
        if let Some(b) = c.find_class::<ItemBridge>() {
            crate::input::placement::Placement::calculate_bridges_avoid(plans, b, has_junction, &avoid);
        }
        if c.find_class::<DuctBridge>().is_some() {
            let b = c.find_class::<DirectionBridge>().expect("DirectionBridge");
            crate::input::placement::Placement::calculate_bridges_direction(plans, b, has_junction, &avoid);
        }
    }

    fn get_replacement_vt(this: &dyn BlockT, req: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, plans: &arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) -> &'static dyn BlockT {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Duct>().expect("ClassCastException: not a Duct");
        use crate::ctype::unlockable_content::UnlockableExt;
        let Some(junction) = this_.junction_replacement.get() else { return this.this() };
        if !junction.unlocked_now() || junction.is_hidden() {
            return this.this();
        }
        let cont = |p: arc_core::math::geom::point2::Point2| {
            plans.contains_by(|o| {
                o.x.get() == req.x.get() + p.x
                    && o.y.get() == req.y.get() + p.y
                    && req.block.get().is_some_and(|b| {
                        let c: &dyn crate::ctype::content::ContentT = b;
                        c.find_class::<crate::world::blocks::distribution::duct::Duct>().is_some() || c.find_class::<crate::world::blocks::distribution::duct_junction::DuctJunction>().is_some()
                    })
            })
        };
        let rot = req.rotation.get();
        let straight = cont(arc_core::math::geom::geometry::Geometry::d4(rot))
            && cont(arc_core::math::geom::geometry::Geometry::d4(rot - 2))
            && req.tile().is_some_and(|t| {
                let c: &dyn crate::ctype::content::ContentT = t.block();
                c.find_class::<crate::world::blocks::distribution::duct::Duct>().is_some() && t.build().is_some_and(|b| arc_core::math::mathf::Mathf::mod_int(b.rotation() - rot, 2) == 1)
            });
        if straight { junction } else { this.this() }
    }

}

#[allow(unused_variables)]
impl Duct {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Duct>().expect("ClassCastException: not a Duct");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), 60.0 / a.speed.get(), StatUnit::itemsSecond());
    }

}
