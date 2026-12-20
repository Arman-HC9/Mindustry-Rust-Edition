// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/DirectionBridge.java

#[allow(unused_imports)]
use arc_core::math::mathf::java_fmax;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `DirectionBridge`
#[mindustry_attrs::loads]
pub struct DirectionBridge {
    pub block: Block,
    pub other_dst: Cell<i32>,
    #[load("@-bridge")]
    pub bridge_region: RefCell<TextureRegion>,
    #[load("@-bridge-bottom")]
    pub bridge_bot_region: RefCell<TextureRegion>,
    #[load("@-bridge-liquid")]
    pub bridge_liquid_region: RefCell<TextureRegion>,
    #[load("@-arrow")]
    pub arrow_region: RefCell<TextureRegion>,
    #[load("@-dir")]
    pub dir_region: RefCell<TextureRegion>,
    pub range: Cell<i32>,
}

impl std::ops::Deref for DirectionBridge {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(DirectionBridge, block, DirectionBridge::VT, unlockable);
crate::impl_block!(DirectionBridge, DirectionBridge::BVT);

impl DirectionBridge {
    /// `drawBridge(int rotation, float x1, float y1, float x2, float y2, Color liquidColor)`
    pub fn draw_bridge(&self, rotation: i32, x1: f32, y1: f32, x2: f32, y2: f32, liquid_color: Option<Color>) {
        use crate::core::renderer::Renderer;
        let ts = Vars::tilesize as f32;
        let bo = Renderer::bridge_opacity();
        Draw::alpha(bo);
        let angle = Angles::angle(x1, y1, x2, y2);
        let (cx, cy) = ((x1 + x2) / 2.0, (y1 + y2) / 2.0);
        let len = java_fmax((x1 - x2).abs(), (y1 - y2).abs()) - self.size.get() as f32 * ts;

        let bridge = self.bridge_region.borrow();
        Draw::rect_rot_wh(&bridge, cx, cy, len, bridge.height as f32 * bridge.scl(), angle);
        if let Some(c) = liquid_color {
            Draw::color_ca(&c, c.a * bo);
            let lr = self.bridge_liquid_region.borrow();
            Draw::rect_rot_wh(&lr, cx, cy, len, lr.height as f32 * lr.scl(), angle);
            Draw::color();
            Draw::alpha(bo);
        }
        let bot = self.bridge_bot_region.borrow();
        if bot.found() {
            Draw::color_rgba(0.4, 0.4, 0.4, 0.4 * bo);
            Draw::rect_rot_wh(&bot, cx, cy, len, bot.height as f32 * bot.scl(), angle);
            Draw::reset();
        }
        Draw::alpha(bo);

        let lod = crate::graphics::lod::STATE.get();
        if lod.l1 {
            Draw::alpha(lod.alpha1);
            let mut i = 6.0;
            while i <= len + self.size.get() as f32 * ts - 5.0 {
                Draw::rect_rot(&self.arrow_region.borrow(), x1 + Geometry::d4x(rotation) as f32 * i, y1 + Geometry::d4y(rotation) as f32 * i, angle);
                i += 5.0;
            }
        }

        Draw::reset();
    }

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.distribution.DirectionBridge", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        draw_plan_region: Self::draw_plan_region_vt,
        draw_plan_config_top: Self::draw_plan_config_top_vt,
        change_placement_path: Self::change_placement_path_vt,
        draw_place: Self::draw_place_vt,
 build_type: Some(DirectionBridgeBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `DirectionBridge(String name)`.
    pub fn new_part(name: &str) -> DirectionBridge {
        let this = DirectionBridge {
            block: Block::new_part(name),
            other_dst: Cell::new(0),
            bridge_region: RefCell::new(Default::default()),
            bridge_bot_region: RefCell::new(Default::default()),
            bridge_liquid_region: RefCell::new(Default::default()),
            arrow_region: RefCell::new(Default::default()),
            dir_region: RefCell::new(Default::default()),
            range: Cell::new(4),
        };
        this.update.set(true);
        this.solid.set(true);
        this.rotate.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.no_update_disabled.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.env_enabled.set(crate::world::meta::env::Env::space | crate::world::meta::env::Env::terrestrial | crate::world::meta::env::Env::underwater);
        this.draw_arrow.set(false);
        this.allow_diagonal.set(false);
        this.region_rotated1.set(1);
        this.draw_cached.set(true);
        this
    }

    /// `DirectionBridge(String name)`
    pub fn new(name: &str) -> &'static DirectionBridge {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl DirectionBridge {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge");
        this.update_clip_radius((this.range.get() as f32 + 0.5) * Vars::tilesize as f32);
        crate::world::block::Block::init_block(c);
    }

    /// `positionsValid(int x1, int y1, int x2, int y2)`
    pub fn positions_valid(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
        if x1 == x2 {
            (y1 - y2).abs() <= self.range.get()
        } else if y1 == y2 {
            (x1 - x2).abs() <= self.range.get()
        } else {
            false
        }
    }
}

/// `DirectionBridge.DirectionBridgeBuild`
pub struct DirectionBridgeBuild {
    pub building: Building,
    /// the outer block (`DirectionBridge.this`)
    pub outer: &'static DirectionBridge,
    pub occupied: RefCell<[Option<Rc<dyn Buildingc>>; 4]>,
    pub last_link: RefCell<Option<Rc<dyn Buildingc>>>,
}

impl std::ops::Deref for DirectionBridgeBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(DirectionBridgeBuild, building, DirectionBridgeBuild::VT);

impl DirectionBridgeBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        draw_select: Self::draw_select,
        simple_class_name: |_| "DirectionBridgeBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        if let Some(link) = Self::find_link(this) {
            Draw::z(Layer::power - 1.0);
            me.outer.draw_bridge(this.rotation(), this.x(), this.y(), link.x(), link.y(), None);
        }
    }

    /// The fields of a new `DirectionBridgeBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DirectionBridgeBuild {
        let c: &'static dyn ContentT = outer;
        DirectionBridgeBuild {
            building: Building::new_part(),
            outer: c.find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge"),
            occupied: RefCell::new([None, None, None, None]),
            last_link: RefCell::new(None),
        }
    }

    /// `new DirectionBridgeBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DirectionBridgeBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DirectionBridgeBuild {
        this.find_class::<DirectionBridgeBuild>().expect("ClassCastException: not a DirectionBridgeBuild")
    }

    /// `findLink()`
    pub fn find_link(this: &dyn Buildingc) -> Option<Rc<dyn Buildingc>> {
        let me = Self::of(this);
        let tile = this.tile();
        let d = (arc_core::math::geom::geometry::Geometry::d4x(this.rotation()), arc_core::math::geom::geometry::Geometry::d4y(this.rotation()));
        for i in 1..=me.outer.range.get() {
            if let Some(other) = tile.nearby(d.0 * i, d.1 * i) {
                if let Some(build) = other.build() {
                    if build.find_class::<DirectionBridgeBuild>().is_some() && std::ptr::addr_eq(build.block() as *const dyn BlockT, me.outer.this() as *const dyn BlockT) && std::ptr::eq(build.team(), this.team()) {
                        return Some(build);
                    }
                }
            }
        }
        None
    }
}

#[allow(unused_variables)]
impl DirectionBridge {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.dir_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }

    fn draw_plan_config_top_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge");
        use arc_core::math::geom::geometry::Geometry;
        let other_dst = std::cell::Cell::new(this_.range.get());
        let other_plan: std::cell::RefCell<Option<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>> = std::cell::RefCell::new(None);
        let me = this.this();
        crate::world::block::Block::find_plan_size(list, plan.x.get(), plan.y.get(), this_.range.get() * 2 + 1, &mut |other| {
            if other.block.get().is_some_and(|b| std::ptr::addr_eq(b as *const dyn BlockT, me as *const dyn BlockT))
                && !std::rc::Rc::ptr_eq(plan, other)
                && arc_core::math::mathf::Mathf::clamp_int(other.x.get() - plan.x.get(), -1, 1) == Geometry::d4x(plan.rotation.get())
                && arc_core::math::mathf::Mathf::clamp_int(other.y.get() - plan.y.get(), -1, 1) == Geometry::d4y(plan.rotation.get())
            {
                let dst = (other.x.get() - plan.x.get()).abs().max((other.y.get() - plan.y.get()).abs());
                if dst <= other_dst.get() {
                    *other_plan.borrow_mut() = Some(other.clone());
                    other_dst.set(dst);
                }
            }
            false
        });

        if let Some(other) = other_plan.borrow().as_ref() {
            this_.draw_bridge(plan.rotation.get(), plan.drawx(), plan.drawy(), other.drawx(), other.drawy(), None);
        }
    }

    fn change_placement_path_vt(this: &dyn BlockT, points: &mut arc_core::struct_::seq::Seq<arc_core::math::geom::point2::Point2>, rotation: i32) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge");
        let range = this_.range.get();
        crate::input::placement::Placement::calculate_nodes(points, this.this(), rotation, |point, other| (point.x - other.x).abs().max((point.y - other.y).abs()) <= range);
    }

    /// `drawPlace(int x, int y, int rotation, boolean valid, boolean line)`
    pub fn draw_place_line(&self, x: i32, y: i32, rotation: i32, _valid: bool, line: bool) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use arc_core::math::geom::geometry::Geometry;
        let ts = Vars::tilesize as f32;
        let mut length = self.range.get();
        let this_block: &'static dyn BlockT = self.this();
        let is_this = |b: &Rc<dyn Buildingc>| std::ptr::addr_eq(b.block() as *const dyn BlockT, this_block as *const dyn BlockT) && std::ptr::eq(b.team(), Vars::player().team());

        if line {
            // find input links
            for d in 0..4 {
                if d == (rotation + 2) % 4 {
                    continue;
                }

                let (dx, dy) = (Geometry::d4x(d), Geometry::d4y(d));

                for i in 1..=self.range.get() {
                    let other = Vars::world().tile(x - dx * i, y - dy * i);

                    if let Some(build) = other.as_ref().and_then(|o| o.build()) {
                        if build.find_class::<DirectionBridgeBuild>().is_some() && is_this(&build) {
                            if build.rotation() == d {
                                Drawf::dash_line(
                                    Pal::place,
                                    build.x() + dx as f32 * (ts / 2.0 + 2.0),
                                    build.y() + dy as f32 * (ts / 2.0 + 2.0),
                                    build.x() + dx as f32 * i as f32 * ts,
                                    build.y() + dy as f32 * i as f32 * ts,
                                );

                                Drawf::square_rotation_color(build.x(), build.y(), build.block().size.get() as f32 * ts / 2.0 + 2.5, 0.0, Pal::place);
                            }
                            // always stop when a bridge is encountered, as it blocks incoming bridges from this side
                            break;
                        }
                    }
                }
            }
        }

        let mut found: Option<Rc<dyn Buildingc>> = None;
        let (dx, dy) = (Geometry::d4x(rotation), Geometry::d4y(rotation));

        // find the output link
        for i in 1..=self.range.get() {
            let other = Vars::world().tile(x + dx * i, y + dy * i);

            if let Some(build) = other.as_ref().and_then(|o| o.build()) {
                if build.find_class::<DirectionBridgeBuild>().is_some() && is_this(&build) {
                    length = i;
                    found = Some(build);
                    break;
                }
            }
        }

        if line || found.is_some() {
            Drawf::dash_line(
                Pal::placing,
                x as f32 * ts + dx as f32 * (ts / 2.0 + 2.0),
                y as f32 * ts + dy as f32 * (ts / 2.0 + 2.0),
                x as f32 * ts + dx as f32 * length as f32 * ts,
                y as f32 * ts + dy as f32 * length as f32 * ts,
            );
        }

        if let Some(found) = found {
            if line {
                Drawf::square_rotation(found.x(), found.y(), found.block().size.get() as f32 * ts / 2.0 + 2.5, 0.0);
            } else {
                Drawf::square(found.x(), found.y(), 2.0);
            }
        }
    }
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge");
        this_.draw_place_line(x, y, rotation, valid, true);
    }

}

#[allow(unused_variables)]
impl DirectionBridgeBuild {
    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        let me = Self::of(this);
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&me.outer.dir_region.borrow(), this.x(), this.y(), this.rotdeg());
    }

    /// `drawSelect()`
    pub fn draw_select(this: &dyn Buildingc) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let ts = Vars::tilesize as f32;
        let tile = this.tile();
        me.outer.draw_place_line(tile.xi(), tile.yi(), this.rotation(), true, false);
        // draw incoming bridges
        for dir in 0..4 {
            if dir != this.rotation() {
                let (dx, dy) = (Geometry::d4x(dir), Geometry::d4y(dir));
                let found = me.occupied.borrow()[((dir + 2) % 4) as usize].clone();

                if let Some(found) = found {
                    let length = (found.tile_x() - this.tile_x()).abs().max((found.tile_y() - this.tile_y()).abs());
                    Drawf::dash_line(
                        Pal::place,
                        found.x() - dx as f32 * (ts / 2.0 + 2.0),
                        found.y() - dy as f32 * (ts / 2.0 + 2.0),
                        found.x() - dx as f32 * length as f32 * ts,
                        found.y() - dy as f32 * length as f32 * ts,
                    );

                    Drawf::square_rotation_color(found.x(), found.y(), 2.0, 45.0, Pal::place);
                }
            }
        }
    }
}

impl DirectionBridge {
    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<DirectionBridge>().expect("ClassCastException: not a DirectionBridge");
        vec![this.block().region.borrow().clone(), b.dir_region.borrow().clone()]
    }
}
