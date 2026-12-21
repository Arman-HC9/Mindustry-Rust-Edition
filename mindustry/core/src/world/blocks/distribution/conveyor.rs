// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/Conveyor.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::rt::java::f2i;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::content::blocks::Blocks;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Teamc, Unitc};
use crate::logic::l_access::LAccess;
use crate::logic::senseable::Sensed;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
use crate::world::blocks::distribution::chained_building::ChainedBuilding;
use crate::world::edges::Edges;
use crate::world::tile::Tile;

/// `Conveyor`
#[mindustry_attrs::loads]
pub struct Conveyor {
    pub block: Block,
    pub speed: Cell<f32>,
    pub displayed_speed: Cell<f32>,
    pub push_units: Cell<bool>,
    pub junction_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    pub bridge_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    #[load("@-#1-#2", lengths = [7, 4])]
    pub regions: RefCell<Vec<Vec<TextureRegion>>>,
}

impl std::ops::Deref for Conveyor {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Conveyor, block, Conveyor::VT, unlockable);
crate::impl_block!(Conveyor, Conveyor::BVT);

impl Conveyor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.Conveyor", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::draw_plan_region_vt,
        handle_placement_line: Self::handle_placement_line_vt,
        get_replacement: Self::get_replacement_vt,
 build_type: Some(ConveyorBuild::create), can_replace: Self::can_replace, is_accessible: |_| true, blends: Self::blends_vt, icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Conveyor>().expect("ClassCastException: not a Conveyor");
        vec![b.regions.borrow()[0][0].clone()]
    }
    pub const itemSpace: f32 = 0.4;
    pub const capacity: i32 = 3;


    /// The fields and the constructor body of `Conveyor(String name)`.
    pub fn new_part(name: &str) -> Conveyor {
        let this = Conveyor {
            block: Block::new_part(name),
            speed: Cell::new(0.0),
            displayed_speed: Cell::new(0.0),
            push_units: Cell::new(true),
            junction_replacement: Cell::new(None),
            bridge_replacement: Cell::new(None),
            regions: RefCell::new(Default::default()),
        };
        this.rotate.set(true);
        this.update.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.has_items.set(true);
        this.item_capacity.set(Self::capacity);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.conveyor_placement.set(true);
        this.under_bullets.set(true);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopConveyor();
        this.ambient_sound_volume.set(0.0022);
        this.unloadable.set(false);
        this.no_update_disabled.set(false);
        this
    }

    /// `Conveyor(String name)`
    pub fn new(name: &str) -> &'static Conveyor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Conveyor {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        Block::init_block(c);
        let this = c.find_class::<Conveyor>().expect("ClassCastException: not a Conveyor");
        if this.junction_replacement.get().is_none() {
            this.junction_replacement.set(Blocks::junction_opt());
        }

        // `bridgeReplacement instanceof ItemBridge || instanceof DuctBridge`
        let ok = this.bridge_replacement.get().is_some_and(|b| {
            let c: &dyn ContentT = b;
            c.find_class::<crate::world::blocks::distribution::item_bridge::ItemBridge>().is_some()
                || c.find_class::<crate::world::blocks::distribution::duct_bridge::DuctBridge>().is_some()
        });
        if !ok {
            this.bridge_replacement.set(Blocks::item_bridge_opt());
        }
    }

    /// `canReplace(Block other)`
    pub fn can_replace(this: &dyn BlockT, other: &dyn BlockT) -> bool {
        Block::can_replace_base(this, other) && (other as &dyn ContentT).find_class::<crate::world::blocks::distribution::stack_conveyor::StackConveyor>().is_none()
    }
}

impl Conveyor {
    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_vt(this: &dyn BlockT, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let a = BlockAutotiler(this.this());
        (otherblock.outputs_items() || (a.looking_at(tile, rotation, otherx, othery, otherblock) && otherblock.has_items.get()))
            && a.looking_at_either(tile, rotation, otherx, othery, otherrot, otherblock)
    }
}

/// `Conveyor.ConveyorBuild`
pub struct ConveyorBuild {
    pub building: Building,
    /// the outer block (`Conveyor.this`)
    pub outer: &'static Conveyor,
    pub ids: RefCell<[Option<&'static Item>; 3]>,
    pub xs: Cell<[f32; 3]>,
    pub ys: Cell<[f32; 3]>,
    pub len: Cell<i32>,
    pub next: RefCell<Option<Rc<dyn Buildingc>>>,
    /// the next building when it is a conveyor of the same team (`nextc`)
    pub nextc: RefCell<Option<Rc<dyn Buildingc>>>,
    pub aligned: Cell<bool>,
    pub last_inserted: Cell<i32>,
    pub mid: Cell<i32>,
    pub minitem: Cell<f32>,
    pub blendbits: Cell<i32>,
    pub blending: Cell<i32>,
    pub blendsclx: Cell<i32>,
    pub blendscly: Cell<i32>,
    pub clog_heat: Cell<f32>,
}

impl std::ops::Deref for ConveyorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ConveyorBuild, building, ConveyorBuild::VT);

impl ChainedBuilding for ConveyorBuild {
    /// `next()`
    fn next(&self) -> Option<Rc<dyn Buildingc>> {
        self.nextc.borrow().clone()
    }
}

impl ConveyorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cracks: Self::draw_cracks,
        overwrote: Self::overwrote,
        should_ambient_sound: Self::should_ambient_sound,
        on_proximity_update: Self::on_proximity_update,
        unit_on: Self::unit_on,
        update_tile: Self::update_tile,
        remove_stack: Self::remove_stack,
        get_stack_offset: Self::get_stack_offset,
        accept_stack: Self::accept_stack,
        handle_stack: Self::handle_stack,
        accept_item: Self::accept_item,
        handle_item: Self::handle_item,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        sense: Self::sense,
        sense_object: Self::sense_object,
        as_chained_building: |this| Some(Self::of(this)),
        set_prop_content: |this, content, value| {
            let items = this.items().clone();
            match (content.find_class::<Item>(), items) {
                (Some(item), Some(items)) => {
                    let amount = std::cmp::min(value as i32, Conveyor::capacity);
                    let current = items.get(item);
                    if current != amount {
                        if current < amount {
                            this.handle_stack(item, amount - current, None);
                        } else if amount >= 0 {
                            this.remove_stack(item, current - amount);
                        }
                    }
                }
                _ => (Building::VT.set_prop_content)(this, content, value),
            }
        },
        payload_draw: |this| Draw::rect_region(&this.block().full_icon.borrow().clone().unwrap_or_default(), this.x(), this.y()),
        simple_class_name: |_| "ConveyorBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::world::blocks::autotiler::{sliced, SliceMode};
        let me = Self::of(this);
        let o = me.outer;
        let tilesize = Vars::tilesize as f32;
        let rotation = this.rotation();
        let regions = o.regions.borrow();
        let frame = if this.enabled() && me.clog_heat.get() <= 0.5 && !Vars::state().rules.editor {
            ((Time::get().time * o.speed.get() * 8.0 * this.time_scale() * this.efficiency()) % 4.0) as usize
        } else {
            0
        };

        // draw extra conveyors facing this one for non-square tiling purposes
        Draw::z(Layer::blockUnder);
        for i in 0..4 {
            if (me.blending.get() & (1 << i)) != 0 {
                let dir = rotation - i;
                let rot = if i == 0 { (rotation * 90) as f32 } else { (dir * 90) as f32 };
                Draw::rect_rot(
                    &sliced(&regions[0][frame], if i != 0 { SliceMode::bottom } else { SliceMode::top }),
                    this.x() + Geometry::d4x(dir) as f32 * tilesize * 0.75,
                    this.y() + Geometry::d4y(dir) as f32 * tilesize * 0.75,
                    rot,
                );
            }
        }

        Draw::z(Layer::block - 0.2);

        Draw::rect_rot_wh(&regions[me.blendbits.get() as usize][frame], this.x(), this.y(), tilesize * me.blendsclx.get() as f32, tilesize * me.blendscly.get() as f32, (rotation * 90) as f32);

        Draw::z(Layer::block - 0.1);
        let layer = Layer::block - 0.1;
        let world = Vars::world();
        let (wwidth, wheight) = (world.unit_width() as f32, world.unit_height() as f32);
        let scaling = 0.01;

        let ids = me.ids.borrow();
        let (xs, ys) = (me.xs.get(), me.ys.get());
        for i in 0..me.len.get() as usize {
            let item = ids[i].expect("NullPointerException: item");
            let mut v1 = arc_core::math::geom::vec2::Vec2::default();
            v1.trns((rotation * 90) as f32, tilesize);
            let mut v2 = arc_core::math::geom::vec2::Vec2::default();
            v2.trns_xy((rotation * 90) as f32, -tilesize / 2.0, xs[i] * tilesize / 2.0);

            let ix = this.x() + v1.x * ys[i] + v2.x;
            let iy = this.y() + v1.y * ys[i] + v2.y;

            // keep draw position deterministic.
            Draw::z(layer + (ix / wwidth + iy / wheight) * scaling);
            let icon = item.full_icon.borrow().clone().expect("NullPointerException: fullIcon");
            Draw::rect_wh(&icon, ix, iy, Vars::itemSize, Vars::itemSize);
        }
    }

    /// `drawCracks()`
    pub fn draw_cracks(this: &dyn Buildingc) {
        Draw::z(Layer::block - 0.15);
        (Building::VT.draw_cracks)(this);
    }

    /// The fields of a new `ConveyorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ConveyorBuild {
        let c: &'static dyn ContentT = outer;
        ConveyorBuild {
            building: Building::new_part(),
            outer: c.find_class::<Conveyor>().expect("ClassCastException: not a Conveyor"),
            ids: RefCell::new([None; 3]),
            xs: Cell::new([0.0; 3]),
            ys: Cell::new([0.0; 3]),
            len: Cell::new(0),
            next: RefCell::new(None),
            nextc: RefCell::new(None),
            aligned: Cell::new(false),
            last_inserted: Cell::new(0),
            mid: Cell::new(0),
            minitem: Cell::new(1.0),
            blendbits: Cell::new(0),
            blending: Cell::new(0),
            blendsclx: Cell::new(1),
            blendscly: Cell::new(1),
            clog_heat: Cell::new(0.0),
        }
    }

    /// `new ConveyorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ConveyorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ConveyorBuild {
        this.find_class::<ConveyorBuild>().expect("ClassCastException: not a ConveyorBuild")
    }

    fn xs_at(&self, i: usize) -> f32 {
        self.xs.get()[i]
    }

    fn ys_at(&self, i: usize) -> f32 {
        self.ys.get()[i]
    }

    fn set_xs(&self, i: usize, v: f32) {
        let mut a = self.xs.get();
        a[i] = v;
        self.xs.set(a);
    }

    fn set_ys(&self, i: usize, v: f32) {
        let mut a = self.ys.get();
        a[i] = v;
        self.ys.set(a);
    }

    /// `overwrote(Seq<Building> builds)`
    pub fn overwrote(this: &dyn Buildingc, builds: &arc_core::struct_::seq::Seq<Rc<dyn Buildingc>>) {
        let me = Self::of(this);
        if builds.size() > 0 {
            let first = builds.get(0);
            if let Some(build) = first.find_class::<ConveyorBuild>() {
                *me.ids.borrow_mut() = *build.ids.borrow();
                me.xs.set(build.xs.get());
                me.ys.set(build.ys.get());
                me.len.set(build.len.get());
                me.clog_heat.set(build.clog_heat.get());
                me.last_inserted.set(build.last_inserted.get());
                me.mid.set(build.mid.get());
                me.minitem.set(build.minitem.get());
                let other_items = first.items();
                if let (Some(mine), Some(theirs)) = (this.items().as_mut(), other_items.as_ref()) {
                    mine.add_module(theirs);
                }
            }
        }
    }

    /// `shouldAmbientSound()`
    pub fn should_ambient_sound(this: &dyn Buildingc) -> bool {
        Self::of(this).clog_heat.get() <= 0.5
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);
        let bits = BlockAutotiler(me.outer.this()).build_blending(Some(&this.tile()), this.rotation(), None, true);
        me.blendbits.set(bits[0]);
        me.blendsclx.set(bits[1]);
        me.blendscly.set(bits[2]);
        me.blending.set(bits[4]);
        let next = this.front();
        let nextc = next.as_ref().filter(|n| n.find_class::<ConveyorBuild>().is_some() && std::ptr::eq(n.team(), this.team())).cloned();
        me.aligned.set(nextc.as_ref().is_some_and(|n| this.rotation() == n.rotation()));
        *me.next.borrow_mut() = next;
        *me.nextc.borrow_mut() = nextc;
    }

    /// `unitOn(Unit unit)`
    pub fn unit_on(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) {
        let me = Self::of(this);
        if !me.outer.push_units.get() || me.clog_heat.get() > 0.5 || !this.enabled() {
            return;
        }

        this.no_sleep();

        let tilesize = Vars::tilesize as f32;
        let mspeed = me.outer.speed.get() * tilesize * 55.0;
        let center_speed = 0.1;
        let center_dst_scl = 3.0;
        let tx = Geometry::d4x(this.rotation()) as f32;
        let ty = Geometry::d4y(this.rotation()) as f32;

        let mut centerx = 0.0;
        let mut centery = 0.0;

        if tx.abs() > ty.abs() {
            centery = Mathf::clamp((this.y() - unit.y()) / center_dst_scl, -center_speed, center_speed);
            if (this.y() - unit.y()).abs() < 1.0 {
                centery = 0.0;
            }
        } else {
            centerx = Mathf::clamp((this.x() - unit.x()) / center_dst_scl, -center_speed, center_speed);
            if (this.x() - unit.x()).abs() < 1.0 {
                centerx = 0.0;
            }
        }

        if me.len.get() as f32 * Conveyor::itemSpace < 0.9 {
            unit.impulse((tx * mspeed + centerx) * this.delta(), (ty * mspeed + centery) * this.delta());
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let space = Conveyor::itemSpace;
        me.minitem.set(1.0);
        me.mid.set(0);

        // skip updates if possible
        if me.len.get() == 0 && Mathf::equal(this.time_scale(), 1.0) {
            me.clog_heat.set(0.0);
            this.sleep();
            return;
        }

        let nextc = me.nextc.borrow().clone();
        let next_max = if me.aligned.get() {
            1.0 - java_fmax(space - nextc.as_ref().map_or(0.0, |n| ConveyorBuild::of(&**n).minitem.get()), 0.0)
        } else {
            1.0
        };
        let moved = me.outer.speed.get() * this.edelta();

        let mut i = me.len.get() - 1;
        while i >= 0 {
            let iu = i as usize;
            let nextpos = (if i == me.len.get() - 1 { 100.0 } else { me.ys_at(iu + 1) }) - space;
            let maxmove = Mathf::clamp(nextpos - me.ys_at(iu), 0.0, moved);

            me.set_ys(iu, me.ys_at(iu) + maxmove);

            if me.ys_at(iu) > next_max {
                me.set_ys(iu, next_max);
            }
            if me.ys_at(iu) > 0.5 && i > 0 {
                me.mid.set(i - 1);
            }
            me.set_xs(iu, Mathf::approach(me.xs_at(iu), 0.0, moved * 2.0));

            let id = me.ids.borrow()[iu];
            if me.ys_at(iu) >= 1.0 && me.pass(this, id) {
                // align X position if passing forwards
                if me.aligned.get() {
                    if let Some(n) = &nextc {
                        let nc = ConveyorBuild::of(&**n);
                        nc.set_xs(nc.last_inserted.get() as usize, me.xs_at(iu));
                    }
                }
                // remove last item
                if let Some(item) = id {
                    this.items().as_mut().expect("NullPointerException: items").remove(item, me.len.get() - i);
                }
                me.len.set(std::cmp::min(i, me.len.get()));
            } else if me.ys_at(iu) < me.minitem.get() {
                me.minitem.set(me.ys_at(iu));
            }

            i -= 1;
        }

        if me.minitem.get() < space + if me.blendbits.get() == 1 { 0.3 } else { 0.0 } {
            me.clog_heat.set(Mathf::approach_delta(me.clog_heat.get(), 1.0, 1.0 / 60.0));
        } else {
            me.clog_heat.set(0.0);
        }

        this.no_sleep();
    }

    /// `pass(Item item)`
    pub fn pass(&self, this: &dyn Buildingc, item: Option<&'static Item>) -> bool {
        let next = self.next.borrow().clone();
        if let (Some(item), Some(next)) = (item, next) {
            if std::ptr::eq(next.team(), this.team()) {
                if let Some(me) = this.rc_buildingc() {
                    if next.accept_item(&me, item) {
                        next.handle_item(&me, item);
                        return true;
                    }
                }
            }
        }
        false
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let me = Self::of(this);
        this.no_sleep();
        let mut removed = 0;

        for _ in 0..amount {
            for i in 0..me.len.get() {
                let found = me.ids.borrow()[i as usize].is_some_and(|x| std::ptr::eq(x, item));
                if found {
                    me.remove(i);
                    removed += 1;
                    break;
                }
            }
        }

        this.items().as_mut().expect("NullPointerException: items").remove(item, removed);
        removed
    }

    /// `getStackOffset(Item item, Vec2 trns)`
    pub fn get_stack_offset(this: &dyn Buildingc, _item: &'static Item, trns: &mut Vec2) {
        trns.trns(this.rotdeg() + 180.0, Vars::tilesize as f32 / 2.0);
    }

    /// `acceptStack(Item item, int amount, Teamc source)`
    pub fn accept_stack(this: &dyn Buildingc, _item: &'static Item, amount: i32, _source: Option<&dyn Teamc>) -> i32 {
        std::cmp::min((Self::of(this).minitem.get() / Conveyor::itemSpace) as i32, amount)
    }

    /// `handleStack(Item item, int amount, Teamc source)`
    pub fn handle_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, _source: Option<&dyn Teamc>) {
        let me = Self::of(this);
        let amount = std::cmp::min(amount, Conveyor::capacity - me.len.get());

        for i in (0..amount).rev() {
            me.add(0);
            me.set_xs(0, 0.0);
            me.set_ys(0, i as f32 * Conveyor::itemSpace);
            me.ids.borrow_mut()[0] = Some(item);
            this.items().as_mut().expect("NullPointerException: items").add(item, 1);
        }

        this.no_sleep();
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let me = Self::of(this);
        if me.len.get() >= Conveyor::capacity {
            return false;
        }

        let facing = Edges::get_facing_edge(&source.tile(), &this.tile());
        let t = this.tile();
        let direction = (facing.relative_to(t.x.get() as i32, t.y.get() as i32) as i32 - this.rotation()).abs();
        let next_is_source = me.next.borrow().as_ref().is_some_and(|n| Rc::ptr_eq(n, source));
        (((direction == 0) && me.minitem.get() >= Conveyor::itemSpace) || ((direction % 2 == 1) && me.minitem.get() > 0.7)) && !(source.block().rotate.get() && next_is_source)
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        if me.len.get() >= Conveyor::capacity {
            return;
        }

        let r = this.rotation();
        let t = this.tile();
        let facing = Edges::get_facing_edge(&source.tile(), &t);
        let rel = facing.relative_to(t.x.get() as i32, t.y.get() as i32) as i32;
        let ang = rel - r;
        let x = if ang == -1 || ang == 3 {
            1.0
        } else if ang == 1 || ang == -3 {
            -1.0
        } else {
            0.0
        };

        this.no_sleep();
        this.items().as_mut().expect("NullPointerException: items").add(item, 1);

        if (rel - r).abs() == 0 {
            // idx = 0
            me.add(0);
            me.set_xs(0, x);
            me.set_ys(0, 0.0);
            me.ids.borrow_mut()[0] = Some(item);
        } else {
            // idx = mid
            let mid = me.mid.get();
            me.add(mid);
            me.set_xs(mid as usize, x);
            me.set_ys(mid as usize, 0.5);
            me.ids.borrow_mut()[mid as usize] = Some(item);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.i(me.len.get());
        for i in 0..me.len.get() as usize {
            write.s(me.ids.borrow()[i].expect("NullPointerException: ids").id.get() as i32);
            write.b(f2i(me.xs_at(i) * 127.0) as i8 as i32);
            write.b(f2i(me.ys_at(i) * 255.0 - 128.0) as i8 as i32);
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        let amount = read.i();
        me.len.set(std::cmp::min(amount, Conveyor::capacity));

        for i in 0..amount {
            let id: i16;
            let x: f32;
            let y: f32;
            if revision == 0 {
                let val = read.i();
                id = ((val >> 24) as i8 as i32 & 0xff) as i16;
                x = (val >> 16) as i8 as f32 / 127.0;
                y = ((val >> 8) as i8 as f32 + 128.0) / 255.0;
            } else {
                id = read.s();
                x = read.b() as f32 / 127.0;
                y = (read.b() as f32 + 128.0) / 255.0;
            }

            if i < Conveyor::capacity {
                me.ids.borrow_mut()[i as usize] = Vars::content().item(id as i32);
                me.set_xs(i as usize, x);
                me.set_ys(i as usize, y);
            }
        }

        Self::update_tile(this);
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::progress {
            if me.len.get() == 0 {
                return 0.0;
            }
            return me.ys_at(me.len.get() as usize - 1) as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> Sensed {
        let me = Self::of(this);
        if sensor == LAccess::firstItem && me.len.get() > 0 {
            return Sensed::Value(me.ids.borrow()[me.len.get() as usize - 1].map(|i| crate::logic::l_var::LObj::Content(i as &'static dyn ContentT)));
        }
        (Building::VT.sense_object)(this, sensor)
    }

    /// `add(int o)`
    pub fn add(&self, o: i32) {
        let mut ids = self.ids.borrow_mut();
        let mut xs = self.xs.get();
        let mut ys = self.ys.get();
        let mut i = std::cmp::max(o + 1, self.len.get());
        while i > o {
            let iu = i as usize;
            ids[iu] = ids[iu - 1];
            xs[iu] = xs[iu - 1];
            ys[iu] = ys[iu - 1];
            i -= 1;
        }
        self.xs.set(xs);
        self.ys.set(ys);
        self.len.set(self.len.get() + 1);
    }

    /// `remove(int o)`
    pub fn remove(&self, o: i32) {
        let mut ids = self.ids.borrow_mut();
        let mut xs = self.xs.get();
        let mut ys = self.ys.get();
        for i in o..self.len.get() - 1 {
            let iu = i as usize;
            ids[iu] = ids[iu + 1];
            xs[iu] = xs[iu + 1];
            ys[iu] = ys[iu + 1];
        }
        self.xs.set(xs);
        self.ys.set(ys);
        self.len.set(self.len.get() - 1);
    }
}

#[allow(unused_variables)]
impl Conveyor {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Conveyor>().expect("ClassCastException: not a Conveyor");
        use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
        let Some(bits) = BlockAutotiler(this.this()).get_tiling(plan, list) else { return };

        let region = this_.regions.borrow()[bits[0] as usize][0].clone();
        arc_core::graphics::g2d::draw::Draw::rect_rot_wh(&region, plan.drawx(), plan.drawy(), region.width as f32 * bits[1] as f32 * region.scl(), region.height as f32 * bits[2] as f32 * region.scl(), (plan.rotation.get() * 90) as f32);
    }

    fn handle_placement_line_vt(this: &dyn BlockT, plans: &mut arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Conveyor>().expect("ClassCastException: not a Conveyor");
        use crate::ctype::content::ContentT;
        use crate::world::blocks::distribution::{duct::Duct, duct_bridge::DuctBridge, item_bridge::ItemBridge, direction_bridge::DirectionBridge, conveyor::Conveyor};
        let Some(bridge) = this_.bridge_replacement.get() else { return };
        let has_junction_replacement = this_.junction_replacement.get().is_some();
        let c: &dyn ContentT = bridge;
        if c.find_class::<DuctBridge>().is_some() {
            let b = c.find_class::<DirectionBridge>().expect("DirectionBridge");
            crate::input::placement::Placement::calculate_bridges_direction(plans, b, has_junction_replacement, &|b| { let c: &dyn ContentT = b; c.find_class::<Duct>().is_some() || c.find_class::<Conveyor>().is_some() });
        }
        if let Some(b) = c.find_class::<ItemBridge>() {
            crate::input::placement::Placement::calculate_bridges_avoid(plans, b, has_junction_replacement, &|b| { let c: &dyn ContentT = b; c.find_class::<Conveyor>().is_some() });
        }
    }

    fn get_replacement_vt(this: &dyn BlockT, req: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, plans: &arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) -> &'static dyn BlockT {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Conveyor>().expect("ClassCastException: not a Conveyor");
        let Some(junction) = this_.junction_replacement.get() else { return this.this() };
        let cont = |p: arc_core::math::geom::point2::Point2| {
            plans.contains_by(|o| {
                o.x.get() == req.x.get() + p.x
                    && o.y.get() == req.y.get() + p.y
                    && req.block.get().is_some_and(|b| {
                        let c: &dyn crate::ctype::content::ContentT = b;
                        c.find_class::<crate::world::blocks::distribution::conveyor::Conveyor>().is_some() || c.find_class::<crate::world::blocks::distribution::junction::Junction>().is_some()
                    })
            })
        };
        let rot = req.rotation.get();
        let straight = cont(arc_core::math::geom::geometry::Geometry::d4(rot))
            && cont(arc_core::math::geom::geometry::Geometry::d4(rot - 2))
            && req.tile().is_some_and(|t| {
                let c: &dyn crate::ctype::content::ContentT = t.block();
                c.find_class::<crate::world::blocks::distribution::conveyor::Conveyor>().is_some() && t.build().is_some_and(|b| arc_core::math::mathf::Mathf::mod_int(b.rotation() - rot, 2) == 1)
            });
        if straight { junction } else { this.this() }
    }

}

#[allow(unused_variables)]
impl Conveyor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Conveyor>().expect("ClassCastException: not a Conveyor");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), a.displayed_speed.get(), StatUnit::itemsSecond());
    }

}
