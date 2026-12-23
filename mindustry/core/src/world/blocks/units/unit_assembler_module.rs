// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/UnitAssemblerModule.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::game::team::Team;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::payload_block::{PayloadBlock, PayloadBlockBuild};
use crate::world::blocks::units::unit_assembler::UnitAssemblerBuild;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::tile::Tile;

#[mindustry_attrs::loads]
pub struct UnitAssemblerModule {
    pub payload_block: PayloadBlock,
    #[load("@-side1")]
    pub side_region1: RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    #[load("@-side2")]
    pub side_region2: RefCell<arc_core::graphics::g2d::texture_region::TextureRegion>,
    pub tier: Cell<i32>,
}

impl std::ops::Deref for UnitAssemblerModule {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(UnitAssemblerModule, payload_block, UnitAssemblerModule::VT, unlockable);
crate::impl_block!(UnitAssemblerModule, UnitAssemblerModule::BVT);

impl UnitAssemblerModule {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.units.UnitAssemblerModule", ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
        draw_plan_region: Self::dpr,
        icons: |this| {
            let b = this.block();
            let m = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssemblerModule>().expect("ClassCastException: not a UnitAssemblerModule");
            vec![b.region.borrow().clone(), m.payload_block.top_region.borrow().clone()]
        },

        build_type: Some(UnitAssemblerModuleBuild::create),
        can_place_on: Self::can_place_on_module,
        ..PayloadBlock::BVT
    };

    /// The fields and the constructor body of `UnitAssemblerModule(String name)`.
    pub fn new_part(name: &str) -> UnitAssemblerModule {
        let this = UnitAssemblerModule {
            payload_block: PayloadBlock::new_part(name),
            side_region1: RefCell::new(Default::default()),
            side_region2: RefCell::new(Default::default()),
            tier: Cell::new(1),
        };
        this.rotate.set(true);
        this.rotate_draw.set(false);
        this.accepts_payload.set(true);
        this
    }

    /// `UnitAssemblerModule(String name)`
    pub fn new(name: &str) -> &'static UnitAssemblerModule {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_module(this: &dyn BlockT, tile: &Rc<Tile>, team: &'static Team, rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<UnitAssemblerModule>().expect("UnitAssemblerModule");
        me.get_link(team, tile.x.get() as i32, tile.y.get() as i32, rotation).is_some()
    }

    /// `getLink(Team team, int x, int y, int rotation)`
    pub fn get_link(&self, team: &'static Team, x: i32, y: i32, rotation: i32) -> Option<Rc<dyn Buildingc>> {
        let results = Vars::indexer().get_flagged(team, BlockFlag::unitAssembler);
        let ts = Vars::tilesize as f32;
        let me: &dyn BlockT = self.this();

        results.iter().find(|b| UnitAssemblerBuild::of(&***b).module_fits(&***b, me, x as f32 * ts + self.offset.get(), y as f32 * ts + self.offset.get(), rotation)).cloned()
    }
}

/// `UnitAssemblerModule.UnitAssemblerModuleBuild`
pub struct UnitAssemblerModuleBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`UnitAssemblerModule.this`)
    pub outer: &'static UnitAssemblerModule,
    pub link: RefCell<Option<Rc<dyn Buildingc>>>,
    pub last_change: Cell<i32>,
}

impl std::ops::Deref for UnitAssemblerModuleBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(UnitAssemblerModuleBuild, payload_block_build, UnitAssemblerModuleBuild::VT);

impl UnitAssemblerModuleBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_select: Self::draw_select_vt,
        accept_payload: Self::accept_payload,
        on_removed: Self::on_removed,
        update_tile: Self::update_tile,
        simple_class_name: |_| "UnitAssemblerModuleBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// The fields of a new `UnitAssemblerModuleBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnitAssemblerModuleBuild {
        let c: &'static dyn ContentT = outer;
        UnitAssemblerModuleBuild {
            payload_block_build: PayloadBlockBuild::new_part(outer),
            outer: c.find_class::<UnitAssemblerModule>().expect("ClassCastException: not a UnitAssemblerModule"),
            link: RefCell::new(None),
            last_change: Cell::new(-2),
        }
    }

    /// `new UnitAssemblerModuleBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnitAssemblerModuleBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnitAssemblerModuleBuild {
        this.find_class::<UnitAssemblerModuleBuild>().expect("ClassCastException: not a UnitAssemblerModuleBuild")
    }

    /// `findLink()`
    pub fn find_link(&self, this: &dyn Buildingc) {
        let me_rc = this.rc_buildingc().unwrap();
        if let Some(link) = self.link.borrow().as_ref() {
            UnitAssemblerBuild::of(&**link).remove_module(&me_rc);
        }
        let tile = this.tile();
        let new_link = self.outer.get_link(this.team(), tile.x.get() as i32, tile.y.get() as i32, this.rotation());
        *self.link.borrow_mut() = new_link.clone();
        if let Some(link) = new_link {
            UnitAssemblerBuild::of(&*link).update_modules(&me_rc);
        }
    }

    /// `tier()`
    pub fn tier(&self) -> i32 {
        self.outer.tier.get()
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        let me = Self::of(this);
        let link = me.link.borrow().clone();
        match link {
            Some(l) => PayloadBlockBuild::of(this).payload.borrow().is_none() && UnitAssemblerBuild::accept_payload(&*l, &this.rc_buildingc().unwrap(), payload),
            None => false,
        }
    }

    /// `onRemoved()`
    pub fn on_removed(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.on_removed)(this);

        if let Some(link) = Self::of(this).link.borrow().as_ref() {
            UnitAssemblerBuild::of(&**link).remove_module(&this.rc_buildingc().unwrap());
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let pb = PayloadBlockBuild::of(this);
        let world = Vars::world();
        if me.last_change.get() != world.tile_changes.get() {
            me.last_change.set(world.tile_changes.get());
            me.find_link(this);
        }

        let link = me.link.borrow().clone();
        if PayloadBlockBuild::move_in_payload(this) {
            if let Some(link) = link {
                let l = UnitAssemblerBuild::of(&*link);
                let payload = pb.payload.borrow().clone();
                if let Some(payload) = payload {
                    if l.module_fits(&*link, this.block(), this.x(), this.y(), this.rotation())
                        && !l.was_occupied.get()
                        && UnitAssemblerBuild::accept_payload(&*link, &this.rc_buildingc().unwrap(), &payload)
                        && this.efficiency() > 0.0
                    {
                        l.yeet_payload(&*link, &payload);
                        *pb.payload.borrow_mut() = None;
                    }
                }
            }
        }
    }
}

#[allow(unused_variables)]
impl UnitAssemblerModule {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (PayloadBlock::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssemblerModule>().expect("ClassCastException: not a UnitAssemblerModule");
        if let Some(link) = this_.get_link(crate::vars::Vars::player().team(), x, y, rotation) {
            let t = link.tile();
            link.block().draw_place(t.xi(), t.yi(), link.rotation(), true);
        }
    }

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitAssemblerModule>().expect("ClassCastException: not a UnitAssemblerModule");
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        this.block().draw_side_region(&(if plan.rotation.get() >= 2 { this_.side_region2.borrow().clone() } else { this_.side_region1.borrow().clone() }), plan.drawx(), plan.drawy(), plan.rotation.get());
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

#[allow(unused_variables)]
impl UnitAssemblerModule {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<UnitAssemblerModule>().expect("ClassCastException: not a UnitAssemblerModule");
        (PayloadBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_float(Stat::moduleTier(), a.tier.get() as f32);
    }

}

#[allow(unused_variables, unused_imports)]
impl UnitAssemblerModuleBuild {
    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::gen_::Posc;
        use crate::graphics::layer::Layer;
        use arc_core::graphics::g2d::draw::Draw;
        let o = Self::of(this).outer;
        let (x, y, rotation) = (Posc::x(this), Posc::y(this), this.rotation());
        Draw::rect_region(&this.block().region.borrow(), x, y);

        // draw input conveyors
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) && i != rotation {
                this.block().draw_side_region(&o.payload_block.in_region.borrow(), x, y, i - 2);
            }
        }

        this.block().draw_side_region(&if rotation >= 2 { &o.side_region2 } else { &o.side_region1 }.borrow(), x, y, rotation);

        Draw::z(Layer::blockOver);
        PayloadBlockBuild::of(this).pay_rotation.set(this.rotdeg());
        PayloadBlockBuild::draw_payload(this);
        Draw::z(Layer::blockOver + 0.1);
        Draw::rect_region(&o.payload_block.top_region.borrow(), x, y);
    }

    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        // TODO draw area?
        if let Some(link) = me.link.borrow().as_ref() {
            Drawf::selected_tile(&link.tile(), Pal::accent);
        }
    }
}
