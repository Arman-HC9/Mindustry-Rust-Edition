// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/DuctJunction.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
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
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::io::type_io::TypeIO;
use crate::type_::item::Item;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `DuctJunction`
#[mindustry_attrs::loads]
pub struct DuctJunction {
    pub block: Block,
    pub transparent_color: Cell<Color>,
    #[load("@-bottom")]
    pub bottom_region: RefCell<TextureRegion>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    pub speed: Cell<f32>,
}

impl std::ops::Deref for DuctJunction {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(DuctJunction, block, DuctJunction::VT, unlockable);
crate::impl_block!(DuctJunction, DuctJunction::BVT);

impl DuctJunction {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.DuctJunction", init: Self::init_content, load: Self::load_vt, ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(DuctJunctionBuild::create), outputs_items: |_| true, ..Block::BVT };

    /// `load()`
    pub fn load_vt(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        this.find_class::<DuctJunction>().expect("ClassCastException: not a DuctJunction").square_sprite.set(true);
    }

    /// The fields and the constructor body of `DuctJunction(String name)`.
    pub fn new_part(name: &str) -> DuctJunction {
        let this = DuctJunction {
            block: Block::new_part(name),
            transparent_color: Cell::new(Color::rgbaf(0.4, 0.4, 0.4, 0.1)),
            bottom_region: RefCell::new(Default::default()),
            top_region: RefCell::new(Default::default()),
            speed: Cell::new(5.0),
        };
        this.update.set(true);
        this.solid.set(false);
        this.under_bullets.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.unloadable.set(false);
        this.floating.set(true);
        this.no_update_disabled.set(true);
        this.has_items.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.env_enabled.set(crate::world::meta::env::Env::space | crate::world::meta::env::Env::terrestrial | crate::world::meta::env::Env::underwater);
        this
    }

    /// `DuctJunction(String name)`
    pub fn new(name: &str) -> &'static DuctJunction {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl DuctJunction {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<DuctJunction>().expect("ClassCastException: not a DuctJunction");
        this.item_capacity.set(4);
        crate::world::block::Block::init_block(c);
    }
}

/// `DuctJunction.DuctJunctionBuild`
pub struct DuctJunctionBuild {
    pub building: Building,
    /// the outer block (`DuctJunction.this`)
    pub outer: &'static DuctJunction,
    pub itemdata: RefCell<[Option<&'static Item>; 4]>,
    pub times: Cell<[f32; 4]>,
}

impl std::ops::Deref for DuctJunctionBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(DuctJunctionBuild, building, DuctJunctionBuild::VT);

impl DuctJunctionBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        handle_item: Self::handle_item,
        accept_item: Self::accept_item,
        accept_stack: |_, _, _, _| 0,
        remove_stack: Self::remove_stack,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "DuctJunctionBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let tilesize = Vars::tilesize as f32;
        Draw::z(Layer::blockUnder);
        Draw::rect_region(&o.bottom_region.borrow(), this.x(), this.y());

        Draw::z(Layer::blockUnder + 0.1);

        let (itemdata, times) = (me.itemdata.borrow(), me.times.get());
        for i in 0..4 {
            if let Some(current) = itemdata[i] {
                let progress = (Mathf::clamp01((times[i] + 1.0) / (2.0 - 1.0 / o.speed.get())) - 0.5) * 2.0;

                let icon = current.full_icon.borrow().clone().expect("fullIcon");
                Draw::rect_wh(
                    &icon,
                    this.x() + Geometry::d4x(i as i32) as f32 * tilesize / 2.0 * progress,
                    this.y() + Geometry::d4y(i as i32) as f32 * tilesize / 2.0 * progress,
                    Vars::itemSize,
                    Vars::itemSize,
                );
            }
        }

        Draw::color_c(&o.transparent_color.get());
        Draw::rect_region(&o.bottom_region.borrow(), this.x(), this.y());
        Draw::color();

        Draw::z(Layer::blockUnder + 0.2);

        Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `DuctJunctionBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DuctJunctionBuild {
        let c: &'static dyn ContentT = outer;
        DuctJunctionBuild {
            building: Building::new_part(),
            outer: c.find_class::<DuctJunction>().expect("ClassCastException: not a DuctJunction"),
            itemdata: RefCell::new([None; 4]),
            times: Cell::new([0.0; 4]),
        }
    }

    /// `new DuctJunctionBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DuctJunctionBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DuctJunctionBuild {
        this.find_class::<DuctJunctionBuild>().expect("ClassCastException: not a DuctJunctionBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let speed = me.outer.speed.get();
        let inc = this.edelta() / speed * 2.0;
        let Some(me_rc) = this.rc_buildingc() else { return };

        for i in 0..4usize {
            let item = me.itemdata.borrow()[i];
            let mut times = me.times.get();
            if let Some(item) = item {
                times[i] += inc;
                me.times.set(times);
                if times[i] >= (1.0 - 1.0 / speed) {
                    let next = this.nearby(i as i32);
                    if let Some(next) = next {
                        if std::ptr::eq(next.team(), this.team()) && next.accept_item(&me_rc, item) {
                            next.handle_item(&me_rc, item);
                            me.itemdata.borrow_mut()[i] = None;
                            this.items().as_mut().expect("NullPointerException: items").remove(item, 1);
                            let mut times = me.times.get();
                            times[i] %= 1.0 - 1.0 / speed;
                            me.times.set(times);
                        }
                    }
                }
            } else {
                times[i] = 0.0;
                me.times.set(times);
            }
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        let relative = source.relative_to_tile(&this.tile()) as i32;
        if relative == -1 {
            return;
        }
        me.itemdata.borrow_mut()[relative as usize] = Some(item);
        let mut times = me.times.get();
        times[relative as usize] = -1.0;
        me.times.set(times);
        this.items().as_mut().expect("NullPointerException: items").add(item, 1);
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, _item: &'static Item) -> bool {
        let relative = source.relative_to_tile(&this.tile()) as i32;
        if relative == -1 || Self::of(this).itemdata.borrow()[relative as usize].is_some() {
            return false;
        }
        this.nearby(relative).is_some_and(|to| std::ptr::eq(to.team(), this.team()))
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, mut amount: i32) -> i32 {
        let me = Self::of(this);
        let mut removed = 0;
        let mut i = 0;
        while i < 4 && amount > 0 {
            if me.itemdata.borrow()[i].is_some_and(|x| std::ptr::eq(x, item)) {
                amount -= 1;
                removed += 1;
                me.itemdata.borrow_mut()[i] = None;
                this.items().as_mut().expect("NullPointerException: items").remove(item, 1);
            }
            i += 1;
        }
        removed
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        for i in 0..4 {
            write.f(me.times.get()[i]);
            TypeIO::write_item(write, me.itemdata.borrow()[i]);
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        for i in 0..4 {
            let mut times = me.times.get();
            times[i] = read.f();
            me.times.set(times);
            me.itemdata.borrow_mut()[i] = TypeIO::read_item(read);
        }
    }
}

#[allow(unused_variables)]
impl DuctJunction {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<DuctJunction>().expect("ClassCastException: not a DuctJunction");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.remove(Stat::itemCapacity());
    }

}
