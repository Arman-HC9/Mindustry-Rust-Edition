// port of: Mindustry-160.8/core/src/mindustry/world/blocks/liquid/Conduit.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::type_::liquid::LiquidT;
use arc_core::math::mathf::Mathf;
use crate::content::blocks::Blocks;
use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
use crate::world::blocks::distribution::chained_building::ChainedBuilding;
use crate::world::blocks::liquid::liquid_block::LiquidBuild;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::liquid::liquid_block::LiquidBlock;

/// `Conduit`
#[mindustry_attrs::loads]
pub struct Conduit {
    pub liquid_block: LiquidBlock,
    pub timer_flow: Cell<i32>,
    pub bot_color: Cell<Color>,
    #[load("@-cap")]
    pub cap_region: RefCell<TextureRegion>,
    /// If true, the liquid region is padded at corners, so it doesn't stick out.
    pub pad_corners: Cell<bool>,
    pub leaks: Cell<bool>,
    pub junction_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    pub bridge_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    pub rot_bridge_replacement: Cell<Option<&'static dyn crate::world::block::BlockT>>,
    #[load("@-top-#", length = 5)]
    pub top_regions: RefCell<Vec<TextureRegion>>,
    #[load("@-bottom-#", fallback = "conduit-bottom-#", length = 5)]
    pub bot_regions: RefCell<Vec<TextureRegion>>,
    /// indices: [rotation] [fluid type] [frame]
    pub rotate_regions: RefCell<Vec<Vec<Vec<TextureRegion>>>>,
}

impl std::ops::Deref for Conduit {
    type Target = LiquidBlock;

    fn deref(&self) -> &LiquidBlock {
        &self.liquid_block
    }
}

crate::impl_content!(Conduit, liquid_block, Conduit::VT, unlockable);
crate::impl_block!(Conduit, Conduit::BVT);

impl Conduit {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.liquid.Conduit", init: Self::init_content, load: Self::load_conduit, ..LiquidBlock::VT };
    const ROTATE_PAD: f32 = 6.0;

    /// `load()`
    pub fn load_conduit(this: &dyn crate::ctype::content::ContentT) {
        (LiquidBlock::VT.load)(this);
        let c = this.find_class::<Conduit>().expect("ClassCastException: not a Conduit");
        let pad = Self::ROTATE_PAD as i32;
        let mut rotate_regions = vec![vec![Vec::new(); 2]; 4];
        if let Some(renderer) = Vars::renderer_opt() {
            let frames = renderer.get_fluid_frames();
            for (rot, per_rot) in rotate_regions.iter_mut().enumerate() {
                for (fluid, per_fluid) in per_rot.iter_mut().enumerate() {
                    for frame in 0..crate::type_::liquid::Liquid::animationFrames as usize {
                        let mut result = frames[fluid][frame].clone();
                        match rot {
                            0 => {
                                result.set_x(result.get_x() + pad);
                                result.set_height(result.height - pad);
                            }
                            1 => {
                                result.set_width(result.width - pad);
                                result.set_height(result.height - pad);
                            }
                            2 => {
                                result.set_width(result.width - pad);
                                result.set_y(result.get_y() + pad);
                            }
                            _ => {
                                result.set_x(result.get_x() + pad);
                                result.set_y(result.get_y() + pad);
                            }
                        }
                        per_fluid.push(result);
                    }
                }
            }
        }
        *c.rotate_regions.borrow_mut() = rotate_regions;
    }

    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
        get_replacement: Self::get_replacement_vt,
        handle_placement_line: Self::hpl,
 build_type: Some(ConduitBuild::create), blends: Self::blends_vt, icons: Self::icons_vt, ..LiquidBlock::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Conduit>().expect("ClassCastException: not a Conduit");
        vec![arc_core::core::Core::atlas().find("conduit-bottom"), b.top_regions.borrow()[0].clone()]
    }

    /// The fields and the constructor body of `Conduit(String name)`.
    pub fn new_part(name: &str) -> Conduit {
        let this = Conduit {
            liquid_block: LiquidBlock::new_part(name),
            timer_flow: Cell::new(0),
            bot_color: Cell::new(Color::value_of("565656")),
            cap_region: RefCell::new(Default::default()),
            pad_corners: Cell::new(true),
            leaks: Cell::new(true),
            junction_replacement: Cell::new(None),
            bridge_replacement: Cell::new(None),
            rot_bridge_replacement: Cell::new(None),
            top_regions: RefCell::new(Default::default()),
            bot_regions: RefCell::new(Default::default()),
            rotate_regions: RefCell::new(Vec::new()),
        };
        this.timer_flow.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.rotate.set(true);
        this.solid.set(false);
        this.floating.set(true);
        this.under_bullets.set(true);
        this.conveyor_placement.set(true);
        this.no_update_disabled.set(true);
        this.can_overdrive.set(false);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.draw_cached.set(true);
        this.building_cache_layer.set(crate::graphics::building_cache_layer::BuildingCacheLayer::under);
        this
    }

    /// `Conduit(String name)`
    pub fn new(name: &str) -> &'static Conduit {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Conduit {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<Conduit>().expect("ClassCastException: not a Conduit");
        if this.junction_replacement.get().is_none() {
            this.junction_replacement.set(Blocks::liquid_junction_opt());
        }
        let ok = this.bridge_replacement.get().is_some_and(|b| (b as &dyn ContentT).find_class::<crate::world::blocks::distribution::item_bridge::ItemBridge>().is_some());
        if !ok {
            this.bridge_replacement.set(Blocks::bridge_conduit_opt());
        }
    }

    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_vt(this: &dyn BlockT, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let a = BlockAutotiler(this.this());
        otherblock.has_liquids.get()
            && (otherblock.outputs_liquid.get() || a.looking_at(tile, rotation, otherx, othery, otherblock))
            && a.looking_at_either(tile, rotation, otherx, othery, otherrot, otherblock)
    }
}

/// `Conduit.ConduitBuild`
pub struct ConduitBuild {
    pub liquid_build: LiquidBuild,
    /// the outer block (`Conduit.this`)
    pub outer: &'static Conduit,
    pub smooth_liquid: Cell<f32>,
    pub blendbits: Cell<i32>,
    pub xscl: Cell<i32>,
    pub yscl: Cell<i32>,
    pub blending: Cell<i32>,
    pub capped: Cell<bool>,
    pub back_capped: Cell<bool>,
}

impl std::ops::Deref for ConduitBuild {
    type Target = LiquidBuild;

    fn deref(&self) -> &LiquidBuild {
        &self.liquid_build
    }
}

crate::gen_::building::impl_building!(ConduitBuild, liquid_build, ConduitBuild::VT);

impl ConduitBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        on_proximity_update: Self::on_proximity_update,
        accept_liquid: Self::accept_liquid,
        update_tile: Self::update_tile,
        as_chained_building: |this| Some(Self::of(this)),
        simple_class_name: |_| "ConduitBuild".to_string(),
        ..LiquidBuild::VT
    };

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        Self::draw_under(this, true);
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        Self::draw_under(this, false);
    }

    /// `draw(boolean under)`
    pub fn draw_under(this: &dyn Buildingc, under: bool) {
        use crate::world::blocks::autotiler::SliceMode;
        let me = Self::of(this);
        let o = me.outer;
        let r = this.rotation();
        let tilesize = Vars::tilesize as f32;

        if under {
            Draw::color_c(&o.bot_color.get());
        }

        // draw extra conduits facing this one for tiling purposes
        Draw::z(Layer::blockUnder);
        for i in 0..4 {
            if (me.blending.get() & (1 << i)) != 0 {
                let dir = r - i;
                Self::draw_at(this, this.x() + Geometry::d4x(dir) as f32 * tilesize * 0.75, this.y() + Geometry::d4y(dir) as f32 * tilesize * 0.75, 0, if i == 0 { r } else { dir }, if i != 0 { SliceMode::bottom } else { SliceMode::top }, under);
            }
        }

        Draw::z(Layer::block);

        Draw::scl_xy(me.xscl.get() as f32, me.yscl.get() as f32);
        Self::draw_at(this, this.x(), this.y(), me.blendbits.get(), r, SliceMode::none, under);
        Draw::reset();

        if !under {
            return;
        }

        let cap = o.cap_region.borrow();
        if me.capped.get() && cap.found() {
            Draw::rect_rot(&cap, this.x(), this.y(), this.rotdeg());
        }
        if me.back_capped.get() && cap.found() {
            Draw::rect_rot(&cap, this.x(), this.y(), this.rotdeg() + 180.0);
        }
    }

    /// `drawAt(float x, float y, int bits, int rotation, SliceMode slice, boolean under)`
    fn draw_at(this: &dyn Buildingc, x: f32, y: f32, bits: i32, rotation: i32, slice: crate::world::blocks::autotiler::SliceMode, under: bool) {
        use crate::world::blocks::autotiler::sliced;
        let me = Self::of(this);
        let o = me.outer;
        let angle = rotation as f32 * 90.0;
        if under {
            Draw::rect_rot(&sliced(&o.bot_regions.borrow()[bits as usize], slice), x, y, angle);
        } else {
            let offset = if me.yscl.get() == -1 { 3 } else { 0 };

            let (liq, smooth) = {
                let liquids = this.liquids();
                (liquids.as_ref().expect("liquids").current(), me.smooth_liquid.get())
            };
            let frame = liq.get_animation_frame() as usize;
            let gas = if liq.gas.get() { 1 } else { 0 };
            let (mut ox, mut oy) = (0.0, 0.0);
            let wrap_rot = ((rotation + offset) % 4) as usize;
            let liquidr = if bits == 1 && o.pad_corners.get() {
                o.rotate_regions.borrow()[wrap_rot][gas][frame].clone()
            } else {
                Vars::renderer().get_fluid_frames()[gas][frame].clone()
            };

            if bits == 1 && o.pad_corners.get() {
                let hpad = Conduit::ROTATE_PAD / 2.0 / 4.0;
                let offsets = [[hpad, hpad], [-hpad, hpad], [-hpad, -hpad], [hpad, -hpad]];
                ox = offsets[wrap_rot][0];
                oy = offsets[wrap_rot][1];
            }

            // the drawing state machine sure was a great design choice with no downsides or hidden behavior!!!
            let (xscl, yscl) = (Draw::xscl(), Draw::yscl());
            Draw::scl_xy(1.0, 1.0);
            let mut c = liq.color.get();
            c.a = 1.0;
            Drawf::liquid(&sliced(&liquidr, slice), x + ox, y + oy, smooth, c);
            Draw::scl_xy(xscl, yscl);

            Draw::rect_rot(&sliced(&o.top_regions.borrow()[bits as usize], slice), x, y, angle);
        }
    }

    /// The fields of a new `ConduitBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ConduitBuild {
        let c: &'static dyn ContentT = outer;
        ConduitBuild {
            liquid_build: LiquidBuild::new_part(outer),
            outer: c.find_class::<Conduit>().expect("ClassCastException: not a Conduit"),
            smooth_liquid: Cell::new(0.0),
            blendbits: Cell::new(0),
            xscl: Cell::new(1),
            yscl: Cell::new(1),
            blending: Cell::new(0),
            capped: Cell::new(false),
            back_capped: Cell::new(false),
        }
    }

    /// `new ConduitBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ConduitBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ConduitBuild {
        this.find_class::<ConduitBuild>().expect("ClassCastException: not a ConduitBuild")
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
        let prev = this.back();
        me.capped.set(next.as_ref().is_none_or(|n| !std::ptr::eq(n.team(), this.team()) || !n.block().has_liquids.get()));
        me.back_capped.set(me.blendbits.get() == 0 && prev.as_ref().is_none_or(|p| !std::ptr::eq(p.team(), this.team()) || !p.block().has_liquids.get()));
    }

    /// `acceptLiquid(Building source, Liquid liquid)`
    pub fn accept_liquid(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, liquid: &'static dyn LiquidT) -> bool {
        this.no_sleep();
        let ok = {
            let l = this.liquids();
            let l = l.as_ref().unwrap();
            std::ptr::addr_eq(l.current() as *const dyn LiquidT, liquid as *const dyn LiquidT) || l.current_amount() < 0.2
        };
        let t = this.tile();
        let same = std::ptr::addr_eq(Rc::as_ptr(source), this as *const dyn Buildingc);
        ok && (same || (source.relative_to(t.x.get() as i32, t.y.get() as i32) as i32 + 2) % 4 != this.rotation())
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let (amount, current) = {
            let l = this.liquids();
            let l = l.as_ref().unwrap();
            (l.current_amount(), l.current())
        };
        me.smooth_liquid.set(Mathf::lerp_delta(me.smooth_liquid.get(), amount / this.block().liquid_capacity.get(), 0.05));

        if amount > 0.0001 && this.timer_index(me.outer.timer_flow.get(), 1.0) {
            this.move_liquid_forward(me.outer.leaks.get(), current);
            this.no_sleep();
        } else {
            this.sleep();
        }
    }
}

impl ChainedBuilding for ConduitBuild {
    /// `next()`
    fn next(&self) -> Option<Rc<dyn Buildingc>> {
        // the building in front of this one when it is a conduit
        let rot = self.rotation();
        let next = self.tile().nearby(arc_core::math::geom::geometry::Geometry::d4x(rot), arc_core::math::geom::geometry::Geometry::d4y(rot))?;
        next.build().filter(|b| b.find_class::<ConduitBuild>().is_some())
    }
}

#[allow(unused_variables)]
impl Conduit {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Conduit>().expect("ClassCastException: not a Conduit");
        use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
        use arc_core::graphics::g2d::draw::Draw;
        let Some(bits) = BlockAutotiler(this.this()).get_tiling(plan, list) else { return };

        let pa = Draw::get_color_alpha();

        Draw::scl_xy(bits[1] as f32, bits[2] as f32);
        let bc = this_.bot_color.get();
        Draw::color_ca(&bc, pa * bc.a);
        Draw::rect_rot(&this_.bot_regions.borrow()[bits[0] as usize], plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::color_ca(&arc_core::graphics::color::Color::white, pa);
        Draw::rect_rot(&this_.top_regions.borrow()[bits[0] as usize], plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::scl_reset();
    }

    fn get_replacement_vt(this: &dyn BlockT, req: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, plans: &arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) -> &'static dyn BlockT {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Conduit>().expect("ClassCastException: not a Conduit");
        let Some(junction) = this_.junction_replacement.get() else { return this.this() };
        let cont = |p: arc_core::math::geom::point2::Point2| {
            plans.contains_by(|o| {
                o.x.get() == req.x.get() + p.x
                    && o.y.get() == req.y.get() + p.y
                    && req.block.get().is_some_and(|b| {
                        let c: &dyn crate::ctype::content::ContentT = b;
                        c.find_class::<Conduit>().is_some() || c.find_class::<crate::world::blocks::liquid::liquid_junction::LiquidJunction>().is_some()
                    })
            })
        };
        let rot = req.rotation.get();
        let straight = cont(arc_core::math::geom::geometry::Geometry::d4(rot))
            && cont(arc_core::math::geom::geometry::Geometry::d4(rot - 2))
            && req.tile().is_some_and(|t| {
                let c: &dyn crate::ctype::content::ContentT = t.block();
                c.find_class::<Conduit>().is_some()
            })
            && req.build().is_some_and(|b| arc_core::math::mathf::Mathf::mod_int(b.rotation() - rot, 2) == 1);
        if straight { junction } else { this.this() }
    }

    fn hpl(this: &dyn BlockT, plans: &mut arc_core::struct_::seq::Seq<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Conduit>().expect("ClassCastException: not a Conduit");
        use crate::ctype::content::ContentT;
        use crate::world::blocks::distribution::{direction_bridge::DirectionBridge, item_bridge::ItemBridge};
        let Some(bridge) = this_.bridge_replacement.get() else { return };
        let avoid = |b: &'static dyn BlockT| { let c: &dyn ContentT = b; c.find_class::<Conduit>().is_some() };

        let rot = this_.rot_bridge_replacement.get().and_then(|r| { let c: &dyn ContentT = r; c.find_class::<DirectionBridge>() });
        if let Some(duct) = rot {
            crate::input::placement::Placement::calculate_bridges_direction(plans, duct, true, &avoid);
        } else {
            let c: &dyn ContentT = bridge;
            let b = c.find_class::<ItemBridge>().expect("ClassCastException: not an ItemBridge");
            crate::input::placement::Placement::calculate_bridges_avoid(plans, b, true, &avoid);
        }
    }

}
