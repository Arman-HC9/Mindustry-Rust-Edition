// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/ItemBridge.java


#[allow(unused_imports)]
use arc_core::math::geom::vector::Vector;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use arc_core::struct_::int_seq::IntSeq;
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::edges::Edges;
use crate::world::tile::Tile;

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ItemBridge`
#[mindustry_attrs::loads]
pub struct ItemBridge {
    pub block: Block,
    pub timer_check_moved: Cell<i32>,
    pub range: Cell<i32>,
    pub transport_time: Cell<f32>,
    #[load("@-end")]
    pub end_region: RefCell<TextureRegion>,
    #[load("@-bridge")]
    pub bridge_region: RefCell<TextureRegion>,
    #[load("@-arrow")]
    pub arrow_region: RefCell<TextureRegion>,
    pub fade_in: Cell<bool>,
    pub move_arrows: Cell<bool>,
    pub pulse: Cell<bool>,
    /// If true, only allows this bridge to link with the same block type. Otherwise this can link with any ItemBridge.
    pub link_same_type: Cell<bool>,
    pub arrow_spacing: Cell<f32>,
    pub arrow_offset: Cell<f32>,
    pub arrow_period: Cell<f32>,
    pub arrow_time_scl: Cell<f32>,
    pub bridge_width: Cell<f32>,
    /// If true, this bridge will not accept items or liquids when disabled.
    pub no_accept_disabled: Cell<bool>,
    /// the last bridge placed (`lastBuild`)
    pub last_build: std::cell::RefCell<Option<Rc<dyn Buildingc>>>,
}

impl std::ops::Deref for ItemBridge {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ItemBridge, block, ItemBridge::VT, unlockable);
crate::impl_block!(ItemBridge, ItemBridge::BVT);

impl ItemBridge {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.ItemBridge", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_config_top: Self::draw_plan_config_top_vt,
        draw_place: Self::draw_place_vt,
        handle_placement_line: Self::handle_placement_line_vt,
        change_placement_path: Self::change_placement_path_vt,
 build_type: Some(ItemBridgeBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `ItemBridge(String name)`.
    pub fn new_part(name: &str) -> ItemBridge {
        let this = ItemBridge {
            block: Block::new_part(name),
            timer_check_moved: Cell::new(0),
            range: Cell::new(0),
            transport_time: Cell::new(0.0),
            end_region: RefCell::new(Default::default()),
            bridge_region: RefCell::new(Default::default()),
            arrow_region: RefCell::new(Default::default()),
            fade_in: Cell::new(true),
            move_arrows: Cell::new(true),
            pulse: Cell::new(false),
            link_same_type: Cell::new(true),
            arrow_spacing: Cell::new(4.0),
            arrow_offset: Cell::new(2.0),
            arrow_period: Cell::new(0.4),
            arrow_time_scl: Cell::new(6.2),
            bridge_width: Cell::new(6.5),
            no_accept_disabled: Cell::new(false),
            last_build: std::cell::RefCell::new(None),
        };
        this.timer_check_moved.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.update.set(true);
        this.solid.set(true);
        this.under_bullets.set(true);
        this.has_power.set(true);
        this.item_capacity.set(10);
        this.configurable.set(true);
        this.has_items.set(true);
        this.unloadable.set(false);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.no_update_disabled.set(true);
        this.allow_diagonal.set(false);
        this.copy_config.set(false);
        this.ignore_resize_config.set(true);
        this.diagonal_config_inventory.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.delay_landing_config.set(true);
        this.config(ConfigKind::Point2, |tile, value| {
            if let JObj::Point2(i) = value {
                ItemBridgeBuild::of(&**tile).link.set(Point2::pack(i.x + tile.tile_x(), i.y + tile.tile_y()));
            }
        });
        this.config(ConfigKind::Int, |tile, value| {
            if let JObj::Int(i) = value {
                ItemBridgeBuild::of(&**tile).link.set(*i);
            }
        });
        this
    }

    /// `ItemBridge(String name)`
    pub fn new(name: &str) -> &'static ItemBridge {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ItemBridge {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<ItemBridge>().expect("ClassCastException: not an ItemBridge");
        this.update_clip_radius((this.range.get() as f32 + 0.5) * Vars::tilesize as f32);
    }

    /// `linkValid(Tile tile, Tile other)`
    pub fn link_valid(&self, tile: Option<&Rc<Tile>>, other: Option<&Rc<Tile>>) -> bool {
        self.link_valid_check(tile, other, true)
    }

    /// `linkValid(Tile tile, Tile other, boolean checkDouble)`
    pub fn link_valid_check(&self, tile: Option<&Rc<Tile>>, other: Option<&Rc<Tile>>, check_double: bool) -> bool {
        let (Some(tile), Some(other)) = (tile, other) else { return false };
        let class_of = |t: &Rc<Tile>| (t.block() as &dyn ContentT).find_class::<ItemBridge>();
        let tile_bridge = class_of(tile);
        let other_bridge = class_of(other);
        let base_range = if self.link_same_type.get() {
            self.range.get()
        } else {
            std::cmp::max(tile_bridge.map_or(self.range.get(), |b| b.range.get()), other_bridge.map_or(self.range.get(), |b| b.range.get()))
        };
        if !self.positions_valid_range(tile.x.get() as i32, tile.y.get() as i32, other.x.get() as i32, other.y.get() as i32, base_range) {
            return false;
        }

        if !self.link_same_type.get() && !(tile.block().has_items.get() && other.block().has_items.get()) && !(tile.block().has_liquids.get() && other.block().has_liquids.get()) {
            return false;
        }

        let me: &dyn BlockT = self.this();
        let same = |a: &dyn BlockT, b: &dyn BlockT| std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT);
        ((if self.link_same_type.get() {
            same(other.block(), tile.block()) && same(tile.block(), me)
        } else {
            other_bridge.is_some() && tile_bridge.is_some()
        }) || (tile_bridge.is_none() && same(other.block(), me)))
            && (std::ptr::eq(other.team(), tile.team()) || !same(tile.block(), me))
            && (!check_double || other.build().is_some_and(|b| ItemBridgeBuild::of(&*b).link.get() != tile.pos()))
    }

    /// `positionsValid(int x1, int y1, int x2, int y2)`
    pub fn positions_valid(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        self.positions_valid_range(x1, y1, x2, y2, self.range.get())
    }

    /// `positionsValid(int x1, int y1, int x2, int y2, int baseRange)`
    pub fn positions_valid_range(&self, x1: i32, y1: i32, x2: i32, y2: i32, base_range: i32) -> bool {
        if x1 == x2 {
            (y1 - y2).abs() <= base_range
        } else if y1 == y2 {
            (x1 - x2).abs() <= base_range
        } else {
            false
        }
    }

    /// `findLink(int x, int y)`
    pub fn find_link(&self, x: i32, y: i32) -> Option<Rc<Tile>> {
        let tile = Vars::world().tile(x, y)?;
        let last = self.last_build.borrow().clone()?;
        let lt = last.tile();
        if self.link_valid(Some(&tile), Some(&lt)) && !Rc::ptr_eq(&lt, &tile) && ItemBridgeBuild::of(&*last).link.get() == -1 {
            return Some(lt);
        }
        None
    }
}

/// The methods of `ItemBridgeBuild` that its subclasses override (the secondary class table).
pub struct ItemBridgeBuildVt {
    /// `updateTransport(Building other)`
    pub update_transport: fn(&dyn Buildingc, &Rc<dyn Buildingc>),
    /// `doDump()`
    pub do_dump: fn(&dyn Buildingc),
}

/// `ItemBridge.ItemBridgeBuild`
pub struct ItemBridgeBuild {
    pub building: Building,
    /// the outer block (`ItemBridge.this`)
    pub outer: &'static ItemBridge,
    pub link: Cell<i32>,
    pub incoming: RefCell<IntSeq>,
    pub warmup: Cell<f32>,
    pub time: Cell<f32>,
    pub time_speed: Cell<f32>,
    pub was_moved: Cell<bool>,
    pub moved: Cell<bool>,
    pub had_valid_link: Cell<bool>,
    pub transport_counter: Cell<f32>,
    pub ivt: Cell<&'static ItemBridgeBuildVt>,
}

impl std::ops::Deref for ItemBridgeBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ItemBridgeBuild, building, ItemBridgeBuild::VT);

impl ItemBridgeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_select: Self::draw_select,
        draw_configure: Self::draw_configure,
        on_configure_build_tapped: Self::on_configure_build_tapped,
        picked_up: |this| Self::of(this).link.set(-1),
        player_placed: Self::player_placed,
        update_tile: Self::update_tile,
        accept_item: Self::accept_item,
        can_dump_liquid: |this, to, _| Self::check_dump(this, to),
        accept_liquid: Self::accept_liquid,
        can_dump: |this, to, _| Self::check_dump(this, to),
        should_consume: |this| Self::of(this).had_valid_link.get() && this.enabled(),
        config: Self::config,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ItemBridgeBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);

        let me = Self::of(this);
        let o = me.outer;
        let tilesize = Vars::tilesize as f32;
        Draw::z(Layer::power);

        let other = Vars::world().tile_pos(me.link.get());
        if !o.link_valid(this.tile_opt().as_ref(), other.as_ref()) {
            return;
        }
        let other = other.unwrap();

        if Mathf::zero(crate::core::renderer::Renderer::bridge_opacity()) {
            return;
        }

        let i = this.relative_to(other.xi(), other.yi()) as i32;

        if o.pulse.get() {
            Draw::color_lerp(&Color::white, &Color::black, Mathf::absin_time(6.0, 0.07));
        }

        let warmup = if this.block().has_power.get() { me.warmup.get() } else { 1.0 };

        Draw::alpha((if o.fade_in.get() { warmup.max(0.25) } else { 1.0 }) * crate::core::renderer::Renderer::bridge_opacity());

        Draw::rect_rot(&o.end_region.borrow(), this.x(), this.y(), (i * 90 + 90) as f32);
        Draw::rect_rot(&o.end_region.borrow(), other.drawx(), other.drawy(), (i * 90 + 270) as f32);

        Lines::stroke(o.bridge_width.get());

        let mut v1 = arc_core::math::geom::vec2::Vec2::new(this.x(), this.y());
        v1.sub_xy(other.worldx(), other.worldy());
        v1.set_length(tilesize / 2.0);
        v1.scl(-1.0);

        Lines::line_region(&o.bridge_region.borrow(), this.x() + v1.x, this.y() + v1.y, other.worldx() - v1.x, other.worldy() - v1.y, false);

        let dist = (other.xi() - this.tile().xi()).abs().max((other.yi() - this.tile().yi()).abs()) - 1;

        Draw::color();

        let lod = crate::graphics::lod::STATE.get();
        if lod.l1 {
            let arrows = (dist as f32 * tilesize / o.arrow_spacing.get()) as i32;
            let (dx, dy) = (Geometry::d4x(i), Geometry::d4y(i));

            for a in 0..arrows {
                Draw::alpha(Mathf::absin(a as f32 - me.time.get() / o.arrow_time_scl.get(), o.arrow_period.get(), 1.0) * warmup * crate::core::renderer::Renderer::bridge_opacity() * lod.alpha1);
                Draw::rect_rot(
                    &o.arrow_region.borrow(),
                    this.x() + dx as f32 * (tilesize / 2.0 + a as f32 * o.arrow_spacing.get() + o.arrow_offset.get()),
                    this.y() + dy as f32 * (tilesize / 2.0 + a as f32 * o.arrow_spacing.get() + o.arrow_offset.get()),
                    i as f32 * 90.0,
                );
            }
        }

        Draw::reset();
    }

    /// The fields of a new `ItemBridgeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ItemBridgeBuild {
        let c: &'static dyn ContentT = outer;
        ItemBridgeBuild {
            building: Building::new_part(),
            outer: c.find_class::<ItemBridge>().expect("ClassCastException: not a ItemBridge"),
            link: Cell::new(-1),
            incoming: RefCell::new(IntSeq::with_ordered_capacity(false, 4)),
            warmup: Cell::new(0.0),
            time: Cell::new(-8.0),
            time_speed: Cell::new(0.0),
            was_moved: Cell::new(false),
            moved: Cell::new(false),
            had_valid_link: Cell::new(false),
            transport_counter: Cell::new(0.0),
            ivt: Cell::new(&ItemBridgeBuild::IVT),
        }
    }

    /// `new ItemBridgeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ItemBridgeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ItemBridgeBuild {
        this.find_class::<ItemBridgeBuild>().expect("ClassCastException: not a ItemBridgeBuild")
    }

    pub const IVT: ItemBridgeBuildVt = ItemBridgeBuildVt { update_transport: Self::update_transport_base, do_dump: Self::do_dump_base };

    fn link_tile(&self) -> Option<Rc<Tile>> {
        Vars::world().tile_pos(self.link.get())
    }

    /// `playerPlaced(Object config)`
    pub fn player_placed(this: &dyn Buildingc, config: Option<JObj>) {
        (Building::VT.player_placed)(this, config);
        let me = Self::of(this);
        let tile = this.tile();
        let link = me.outer.find_link(tile.x.get() as i32, tile.y.get() as i32);
        if me.outer.link_valid(Some(&tile), link.as_ref()) {
            let link = link.unwrap();
            if me.link.get() != link.pos() {
                if let Some(lb) = link.build() {
                    let in_proximity = this.proximity().iter().any(|p| Rc::ptr_eq(p, &lb));
                    if !in_proximity {
                        lb.configure(Some(JObj::Int(tile.pos())));
                    }
                }
            }
        }
        *me.outer.last_build.borrow_mut() = this.rc_buildingc();
    }

    /// `checkIncoming()`
    pub fn check_incoming(&self, this: &dyn Buildingc) {
        let tile = this.tile();
        let mut idx = 0;
        while idx < self.incoming.borrow().size {
            let i = self.incoming.borrow().items[idx as usize];
            let other = Vars::world().tile_pos(i);
            let ok = self.outer.link_valid_check(Some(&tile), other.as_ref(), false)
                && other.as_ref().and_then(|o| o.build()).is_some_and(|b| ItemBridgeBuild::of(&*b).link.get() == tile.pos());
            if !ok {
                self.incoming.borrow_mut().remove_index(idx);
                idx -= 1;
            }
            idx += 1;
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        if this.timer_index(me.outer.timer_check_moved.get(), 30.0) {
            me.was_moved.set(me.moved.get());
            me.moved.set(false);
        }

        me.time_speed.set(Mathf::approach_delta(me.time_speed.get(), if me.was_moved.get() { 1.0 } else { 0.0 }, 1.0 / 60.0));
        me.time.set(me.time.get() + me.time_speed.get() * this.delta());

        me.check_incoming(this);

        let tile = this.tile();
        let other = me.link_tile();
        me.had_valid_link.set(me.outer.link_valid(Some(&tile), other.as_ref()));

        if !me.had_valid_link.get() {
            (me.ivt.get().do_dump)(this);
            me.warmup.set(0.0);
        } else {
            let other_build = other.as_ref().and_then(|o| o.build()).expect("NullPointerException: bridge build");
            {
                let ob = ItemBridgeBuild::of(&*other_build);
                let pos = tile.pos();
                let mut inc = ob.incoming.borrow_mut();
                if !inc.contains(pos) {
                    inc.add(pos);
                }
            }
            me.warmup.set(Mathf::approach_delta(me.warmup.get(), this.efficiency(), 1.0 / 30.0));
            (me.ivt.get().update_transport)(this, &other_build);
        }
    }

    /// `doDump()`
    pub fn do_dump_base(this: &dyn Buildingc) {
        this.dump_accumulate();
    }

    /// `updateTransport(Building other)`
    pub fn update_transport_base(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) {
        let me = Self::of(this);
        me.transport_counter.set(me.transport_counter.get() + this.edelta());
        let transport_time = me.outer.transport_time.get();
        let Some(me_rc) = this.rc_buildingc() else { return };
        while me.transport_counter.get() >= transport_time {
            let item = this.items().as_mut().expect("NullPointerException: items").take();
            if let Some(item) = item.filter(|i| other.accept_item(&me_rc, i)) {
                other.handle_item(&me_rc, item);
                me.moved.set(true);
            } else if let Some(item) = item {
                let mut items = this.items();
                let items = items.as_mut().expect("NullPointerException: items");
                items.add(item, 1);
                items.undo_flow(item);
            }

            me.transport_counter.set(me.transport_counter.get() - transport_time);
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let me = Self::of(this);
        this.block().has_items.get()
            && std::ptr::eq(this.team(), source.team())
            && this.items().as_ref().is_some_and(|i| i.total() < this.block().item_capacity.get())
            && me.check_accept(this, source, me.link_tile().as_ref())
            && (!me.outer.no_accept_disabled.get() || this.enabled())
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> bool {
        let me = Self::of(this);
        let ok = {
            let l = this.liquids();
            match l.as_ref() {
                Some(l) => std::ptr::addr_eq(l.current() as *const dyn LiquidT, liquid as *const dyn LiquidT) || l.get(l.current()) < 0.2,
                None => false,
            }
        };
        this.block().has_liquids.get() && std::ptr::eq(this.team(), source.team()) && (!me.outer.no_accept_disabled.get() || this.enabled()) && ok && me.check_accept(this, source, me.link_tile().as_ref())
    }

    /// `checkAccept(Building source, Tile link)`
    pub fn check_accept(&self, this: &dyn Buildingc, source: &Rc<dyn Buildingc>, link: Option<&Rc<Tile>>) -> bool {
        if self.linked(this, source) {
            return true;
        }

        let tile = this.tile();
        if self.outer.link_valid(Some(&tile), link) {
            let link = link.unwrap();
            let rel = this.relative_to(link.x.get() as i32, link.y.get() as i32) as i32;
            let facing = Edges::get_facing_edge_build(&**source, this);
            let rel2 = this.relative_to(facing.x.get() as i32, facing.y.get() as i32) as i32;

            return rel != rel2;
        }

        false
    }

    /// `linked(Building source)`
    pub fn linked(&self, this: &dyn Buildingc, source: &Rc<dyn Buildingc>) -> bool {
        source.find_class::<ItemBridgeBuild>().is_some_and(|sb| self.outer.link_valid(Some(&source.tile()), Some(&this.tile())) && sb.link.get() == this.pos())
    }

    /// `checkDump(Building to)`
    pub fn check_dump(this: &dyn Buildingc, to: &Rc<dyn Buildingc>) -> bool {
        let me = Self::of(this);
        let tile = this.tile();
        let other = me.link_tile();
        if !me.outer.link_valid(Some(&tile), other.as_ref()) {
            let edge = Edges::get_facing_edge(&to.tile(), &tile);
            let i = this.relative_to(edge.x.get() as i32, edge.y.get() as i32) as i32;

            let incoming = me.incoming.borrow();
            for j in 0..incoming.size {
                let v = incoming.items[j as usize];
                let p = Point2::unpack(v);
                if this.relative_to(p.x, p.y) as i32 == i {
                    return false;
                }
            }
            return true;
        }

        let other = other.unwrap();
        let rel = this.relative_to(other.x.get() as i32, other.y.get() as i32) as i32;
        let rel2 = this.relative_to(to.tile_x(), to.tile_y()) as i32;

        rel != rel2
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        let tile = this.tile();
        let mut p = Point2::unpack(Self::of(this).link.get());
        p.sub_xy(tile.x.get() as i32, tile.y.get() as i32);
        Some(JObj::Point2(p))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.i(me.link.get());
        write.f(me.warmup.get());
        let incoming = me.incoming.borrow();
        write.b(incoming.size);
        for i in 0..incoming.size {
            write.i(incoming.items[i as usize]);
        }
        write.bool(me.was_moved.get() || me.moved.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.link.set(read.i());
        me.warmup.set(read.f());
        let links = read.b();
        for _ in 0..links {
            me.incoming.borrow_mut().add(read.i());
        }

        if revision >= 1 {
            let v = read.bool();
            me.was_moved.set(v);
            me.moved.set(v);
        }
    }
}

#[allow(unused_variables)]
impl ItemBridge {

    fn draw_plan_config_top_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemBridge>().expect("ClassCastException: not a ItemBridge");
        if let Some(crate::io::type_io::JObj::Point2(p)) = &*plan.config.borrow() {
            if p.x.abs() <= this_.range.get() && p.y.abs() <= this_.range.get() && (p.x == 0 || p.y == 0) {
                let (fx, fy) = (plan.x.get() + p.x, plan.y.get() + p.y);
                let block = plan.block.get();
                let other_req = crate::world::block::Block::find_plan_size(list, fx, fy, 1, &mut |other| {
                    other.block.get().zip(block).is_some_and(|(a, b)| std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)) && !std::rc::Rc::ptr_eq(plan, other) && fx == other.x.get() && fy == other.y.get()
                });

                if let Some(other_req) = other_req {
                    this_.draw_bridge_plan(plan, other_req.drawx(), other_req.drawy(), 0.0);
                }
            }
        }
    }

    /// `drawBridge(BuildPlan req, float ox, float oy, float flip)`
    pub fn draw_bridge_plan(&self, req: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, ox: f32, oy: f32, flip: f32) {
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        if Mathf::zero(crate::core::renderer::Renderer::bridge_opacity()) {
            return;
        }
        Draw::alpha(crate::core::renderer::Renderer::bridge_opacity());

        Lines::stroke(self.bridge_width.get());

        let mut v1 = arc_core::math::geom::vec2::Vec2::new(ox, oy);
        v1.sub_xy(req.drawx(), req.drawy());
        v1.set_length(Vars::tilesize as f32 / 2.0);

        Lines::line_region(&self.bridge_region.borrow(), req.drawx() + v1.x, req.drawy() + v1.y, ox - v1.x, oy - v1.y, false);

        Draw::rect_rot(&self.arrow_region.borrow(), (req.drawx() + ox) / 2.0, (req.drawy() + oy) / 2.0, arc_core::math::angles::Angles::angle(req.drawx(), req.drawy(), ox, oy) + flip);

        Draw::reset();
    }
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemBridge>().expect("ClassCastException: not a ItemBridge");
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        use arc_core::math::geom::geometry::Geometry;
        let ts = Vars::tilesize as f32;
        let link = this_.find_link(x, y);

        for i in 0..4 {
            crate::graphics::drawf::Drawf::dash_line(
                crate::graphics::pal::Pal::placing,
                x as f32 * ts + Geometry::d4(i).x as f32 * (ts / 2.0 + 2.0),
                y as f32 * ts + Geometry::d4(i).y as f32 * (ts / 2.0 + 2.0),
                x as f32 * ts + Geometry::d4(i).x as f32 * this_.range.get() as f32 * ts,
                y as f32 * ts + Geometry::d4(i).y as f32 * this_.range.get() as f32 * ts,
            );
        }

        Draw::reset();
        Draw::color_c(&crate::graphics::pal::Pal::placing);
        Lines::stroke(1.0);
        if let Some(link) = link {
            let (lx, ly) = (link.xi(), link.yi());
            if (lx - x).abs() + (ly - y).abs() > 1 {
                let rot = link.absolute_relative_to(x, y) as i32;
                let w = if lx == x { ts } else { (lx - x).abs() as f32 * ts - ts };
                let h = if ly == y { ts } else { (ly - y).abs() as f32 * ts - ts };
                Lines::rect((x + lx) as f32 / 2.0 * ts - w / 2.0, (y + ly) as f32 / 2.0 * ts - h / 2.0, w, h);

                Draw::rect_name_rot("bridge-arrow", lx as f32 * ts + Geometry::d4(rot).x as f32 * ts, ly as f32 * ts + Geometry::d4(rot).y as f32 * ts, (link.absolute_relative_to(x, y) as i32 * 90) as f32);
            }
        }
        Draw::reset();
    }

    fn handle_placement_line_vt(this: &dyn BlockT, plans: &mut arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemBridge>().expect("ClassCastException: not a ItemBridge");
        for i in 0..plans.size() - 1 {
            let (cur, next) = (plans.get(i).clone(), plans.get(i + 1).clone());
            if this_.positions_valid(cur.x.get(), cur.y.get(), next.x.get(), next.y.get()) {
                *cur.config.borrow_mut() = Some(crate::io::type_io::JObj::Point2(arc_core::math::geom::point2::Point2::new(next.x.get() - cur.x.get(), next.y.get() - cur.y.get())));
            }
        }
    }

    fn change_placement_path_vt(this: &dyn BlockT, points: &mut arc_core::struct_::seq::Seq<arc_core::math::geom::point2::Point2>, rotation: i32) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ItemBridge>().expect("ClassCastException: not a ItemBridge");
        let range = this_.range.get();
        crate::input::placement::Placement::calculate_nodes(points, this.this(), rotation, |point, other| (point.x - other.x).abs().max((point.y - other.y).abs()) <= range);
    }

}

#[allow(unused_variables)]
impl ItemBridgeBuild {
    /// `drawSelect()`
    pub fn draw_select(this: &dyn Buildingc) {
        let me = Self::of(this);
        let tile = this.tile();
        let link = Vars::world().tile_pos(me.link.get());
        if me.outer.link_valid(Some(&tile), link.as_ref()) {
            me.draw_input(this, link.as_ref());
        }

        let incoming: Vec<i32> = { let inc = me.incoming.borrow(); (0..inc.size).map(|i| inc.items[i as usize]).collect() };
        for pos in incoming {
            me.draw_input(this, Vars::world().tile_pos(pos).as_ref());
        }

        Draw::reset();
    }

    /// `drawInput(Tile other)`
    fn draw_input(&self, this: &dyn Buildingc, other: Option<&Rc<Tile>>) {
        use arc_core::math::geom::vec2::Vec2;
        let tile = this.tile();
        if !self.outer.link_valid_check(Some(&tile), other, false) {
            return;
        }
        let other = other.expect("tile");
        let linked = other.pos() == self.link.get();

        let mut v2 = Vec2::new(0.0, 0.0);
        v2.trns(arc_core::math::geom::position::Position::angle_to(&*tile, &**other), 2.0);
        let (tx, ty) = (tile.drawx(), tile.drawy());
        let (ox, oy) = (other.drawx(), other.drawy());
        let alpha = ((if linked { 100.0 } else { 0.0 }) - (Time::get().time * 2.0) % 100.0).abs() / 100.0;
        let x = Mathf::lerp(ox, tx, alpha);
        let y = Mathf::lerp(oy, ty, alpha);

        let other_link = if linked { other.clone() } else { tile.clone() };
        let rel = (if linked { &tile } else { other }).absolute_relative_to(other_link.xi(), other_link.yi()) as i32;

        // draw "background"
        Draw::color_c(&crate::graphics::pal::Pal::gray);
        Lines::stroke(2.5);
        Lines::square_rot(ox, oy, 2.0, 45.0);
        Lines::stroke(2.5);
        Lines::line(tx + v2.x, ty + v2.y, ox - v2.x, oy - v2.y);

        let color = (if linked { crate::graphics::pal::Pal::place } else { crate::graphics::pal::Pal::accent }).to_float_bits();

        // draw foreground colors
        Draw::color_packed(color);
        Lines::stroke(1.0);
        Lines::line(tx + v2.x, ty + v2.y, ox - v2.x, oy - v2.y);

        Lines::square_rot(ox, oy, 2.0, 45.0);
        Draw::mixcol_packed(color);
        Draw::color();
        Draw::rect_rot(&self.outer.arrow_region.borrow(), x, y, (rel * 90) as f32);
        Draw::mixcol();
    }

    /// `drawConfigure()`
    pub fn draw_configure(this: &dyn Buildingc) {
        let me = Self::of(this);
        let tile = this.tile();
        let ts = Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::select(this.x(), this.y(), tile.block().size.get() as f32 * ts / 2.0 + 2.0, crate::graphics::pal::Pal::accent);

        for i in 1..=me.outer.range.get() {
            for j in 0..4 {
                let other = tile.nearby(Geometry::d4(j).x * i, Geometry::d4(j).y * i);
                if me.outer.link_valid(Some(&tile), other.as_ref()) {
                    let other = other.expect("tile");
                    let linked = other.pos() == me.link.get();

                    crate::graphics::drawf::Drawf::select(
                        other.drawx(),
                        other.drawy(),
                        other.block().size.get() as f32 * ts / 2.0 + 2.0 + (if linked { 0.0 } else { Mathf::absin(Time::get().time, 4.0, 1.0) }),
                        if linked { crate::graphics::pal::Pal::place } else { crate::graphics::pal::Pal::breakInvalid },
                    );
                }
            }
        }
    }

    /// `onConfigureBuildTapped(Building other)`
    pub fn on_configure_build_tapped(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) -> bool {
        let me = Self::of(this);
        // reverse connection
        if let Some(b) = other.find_class::<ItemBridgeBuild>() {
            if b.link.get() == this.pos() {
                this.configure(Some(JObj::Int(other.pos())));
                other.configure(Some(JObj::Int(-1)));
                return true;
            }
        }

        if me.outer.link_valid(Some(&this.tile()), Some(&other.tile())) {
            if me.link.get() == other.pos() {
                this.configure(Some(JObj::Int(-1)));
            } else {
                this.configure(Some(JObj::Int(other.pos())));
            }
            return false;
        }
        true
    }
}

#[allow(unused_variables)]
impl ItemBridge {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ItemBridge>().expect("ClassCastException: not a ItemBridge");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if a.transport_time.get() != 0.0 {
            stats.add_num(Stat::itemsMoved(), 60.0 / a.transport_time.get(), StatUnit::itemsSecond());
        }
    }

}
