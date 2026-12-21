// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/Constructor.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::world::blocks::payloads::block_producer::BlockProducerBuild;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::storage::core_block::CoreBlock;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::block_producer::BlockProducer;

/// `Constructor`
pub struct Constructor {
    pub block_producer: BlockProducer,
    pub min_block_size: Cell<i32>,
    pub max_block_size: Cell<i32>,
    pub filter: RefCell<Vec<&'static dyn crate::world::block::BlockT>>,
}

impl std::ops::Deref for Constructor {
    type Target = BlockProducer;

    fn deref(&self) -> &BlockProducer {
        &self.block_producer
    }
}

crate::impl_content!(Constructor, block_producer, Constructor::VT, unlockable);
crate::impl_block!(Constructor, Constructor::BVT);

impl Constructor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.payloads.Constructor", ..BlockProducer::VT };
    pub const BVT: BlockVt = BlockVt {
        build_type: Some(ConstructorBuild::create),
        get_plan_configs: |this, options| {
            let c = (this as &dyn ContentT).find_class::<Constructor>().expect("ClassCastException: not a Constructor");
            options.extend(Vars::content().blocks().into_iter().map(|b| Block::of(b).this()).filter(|b| c.can_produce(*b)).map(|b| b as &'static dyn crate::ctype::unlockable_content::UnlockableT));
        },
        ..BlockProducer::BVT
    };

    /// The fields and the constructor body of `Constructor(String name)`.
    pub fn new_part(name: &str) -> Constructor {
        let this = Constructor {
            block_producer: BlockProducer::new_part(name),
            min_block_size: Cell::new(1),
            max_block_size: Cell::new(2),
            filter: RefCell::new(Vec::new()),
        };
        this.size.set(3);
        this.configurable.set(true);
        this.clear_on_double_tap.set(true);
        this.config_clear(|tile| ConstructorBuild::of(&**tile).recipe.set(None));
        this.config(ConfigKind::Block, |tile, value| {
            if let JObj::Content(c) = value {
                let block = Vars::content().block_by_id(c.id.get() as i32).expect("block");
                let o = (tile.block() as &dyn ContentT).find_class::<Constructor>().expect("Constructor");
                let build = ConstructorBuild::of(&**tile);
                if !build.recipe.get().is_some_and(|r| std::ptr::addr_eq(r as *const dyn BlockT, block as *const dyn BlockT)) {
                    BlockProducerBuild::of(&**tile).progress.set(0.0);
                }
                if o.can_produce(block) {
                    build.recipe.set(Some(block));
                }
            }
        });
        this.config_clear(|tile| ConstructorBuild::of(&**tile).recipe.set(None));
        this
    }

    /// `Constructor(String name)`
    pub fn new(name: &str) -> &'static Constructor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Constructor {
    /// `canProduce(Block b)`
    pub fn can_produce(&self, b: &'static dyn BlockT) -> bool {
        b.is_visible()
            && b.size.get() >= self.min_block_size.get()
            && b.size.get() <= self.max_block_size.get()
            && (b as &dyn ContentT).find_class::<CoreBlock>().is_none()
            && !Vars::state().rules.is_banned_block(b)
            && b.environment_buildable()
            && (self.filter.borrow().is_empty() || self.filter.borrow().iter().any(|f| std::ptr::addr_eq(*f as *const dyn BlockT, b as *const dyn BlockT)))
    }
}

/// `Constructor.ConstructorBuild`
pub struct ConstructorBuild {
    pub block_producer_build: BlockProducerBuild,
    /// the outer block (`Constructor.this`)
    pub outer: &'static Constructor,
    pub recipe: Cell<Option<&'static dyn BlockT>>,
}

impl std::ops::Deref for ConstructorBuild {
    type Target = BlockProducerBuild;

    fn deref(&self) -> &BlockProducerBuild {
        &self.block_producer_build
    }
}

crate::gen_::building::impl_building!(ConstructorBuild, block_producer_build, ConstructorBuild::VT);

impl ConstructorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        config: |this| Self::of(this).recipe.get().map(|r| JObj::Content(r as &'static dyn ContentT)),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ConstructorBuild".to_string(),
        ..BlockProducerBuild::VT
    };

    /// The fields of a new `ConstructorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ConstructorBuild {
        let c: &'static dyn ContentT = outer;
        ConstructorBuild {
            block_producer_build: { let b = BlockProducerBuild::new_part(outer); b.recipe_fn.set(|this| ConstructorBuild::of(this).recipe.get()); b },
            outer: c.find_class::<Constructor>().expect("ClassCastException: not a Constructor"),
            recipe: Cell::new(None),
        }
    }

    /// `new ConstructorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ConstructorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ConstructorBuild {
        this.find_class::<ConstructorBuild>().expect("ClassCastException: not a ConstructorBuild")
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (BlockProducerBuild::VT.write)(this, write);
        write.s(Self::of(this).recipe.get().map_or(-1, |r| r.id.get() as i32));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (BlockProducerBuild::VT.read_revision)(this, read, revision);
        Self::of(this).recipe.set(Vars::content().block_by_id(read.s() as i32));
    }
}

#[allow(unused_variables)]
impl Constructor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Constructor>().expect("ClassCastException: not a Constructor");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_string(Stat::output(), "@x@ ~ @x@", &[&a.min_block_size.get(), &a.min_block_size.get(), &a.max_block_size.get(), &a.max_block_size.get()]);
        stats.add_percent(Stat::buildSpeed(), a.build_speed.get());
    }

}

impl ConstructorBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ctype::unlockable_content::UnlockableT;
        let me = Self::of(this);
        let outer = me.outer;
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        let b2 = weak.clone();
        let list: Vec<&'static dyn UnlockableT> = if outer.filter.borrow().is_empty() {
            crate::vars::Vars::content().blocks().into_iter().filter(|b| outer.can_produce(*b)).map(|b| b as &'static dyn UnlockableT).collect()
        } else {
            outer.filter.borrow().iter().map(|b| *b as &'static dyn UnlockableT).collect()
        };
        crate::world::blocks::item_selection::ItemSelection::build_table_full(
            Some(this.block().this()),
            table,
            list,
            std::rc::Rc::new(move || {
                let b = weak.as_ref()?.upgrade()?;
                Self::of(&*b).recipe.get().map(|r| r as &'static dyn UnlockableT)
            }),
            std::rc::Rc::new(move |c| {
                if let Some(b) = b2.as_ref().and_then(|w| w.upgrade()) {
                    b.configure(c.map(|c| crate::io::type_io::JObj::Content(c.content())));
                }
            }),
            true,
            outer.selection_rows.get(),
            outer.selection_columns.get(),
        );
    }
}

#[allow(unused_variables, unused_imports)]
impl ConstructorBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        if let Some(recipe) = me.recipe.get() {
            use arc_core::graphics::g2d::draw::Draw;
            let ts = crate::vars::Vars::tilesize as f32;
            let size = this.block().size.get() as f32;
            let (dx, dy) = (x - size * ts / 2.0, y + size * ts / 2.0);
            let icon = recipe.unlockable_part().ui_icon.borrow().clone().unwrap_or_default();
            Draw::mixcol_a(&arc_core::graphics::color::Color::darkGray, 1.0);
            // fixes size because modded content icons are not scaled
            Draw::rect_wh(&icon, dx - 0.7, dy - 1.0, Draw::scl() * Draw::xscl() * 24.0, Draw::scl() * Draw::yscl() * 24.0);
            Draw::reset();
            Draw::rect_wh(&icon, dx, dy, Draw::scl() * Draw::xscl() * 24.0, Draw::scl() * Draw::yscl() * 24.0);
        }
    }
}
