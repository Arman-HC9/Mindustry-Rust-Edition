// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/StackConveyor.java


#[allow(unused_imports)]
use arc_core::math::geom::vector::Vector;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use std::ops::Deref;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use crate::gen_::Teamc;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
use crate::world::blocks::distribution::conveyor::ConveyorBuild;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `StackConveyor`
#[mindustry_attrs::loads]
pub struct StackConveyor {
    pub block: Block,
    #[load("@-edge")]
    pub edge_region: RefCell<TextureRegion>,
    #[load("@-stack")]
    pub stack_region: RefCell<TextureRegion>,
    /// requires power to work properly
    #[load("@-glow")]
    pub glow_region: RefCell<TextureRegion>,
    #[load("@-edge-glow", fallback = "@-glow")]
    pub edge_glow_region: RefCell<TextureRegion>,
    pub glow_alpha: Cell<f32>,
    pub glow_color: Cell<Color>,
    pub base_efficiency: Cell<f32>,
    pub speed: Cell<f32>,
    pub output_router: Cell<bool>,
    /// (minimum) amount of loading docks needed to fill a line.
    pub recharge: Cell<f32>,
    pub load_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub unload_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    #[load("@-#", length = 3)]
    pub regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for StackConveyor {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(StackConveyor, block, StackConveyor::VT, unlockable);
crate::impl_block!(StackConveyor, StackConveyor::BVT);

impl StackConveyor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.distribution.StackConveyor", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::draw_plan_region_vt,
 build_type: Some(StackConveyorBuild::create), blends: Self::blends_vt, rotated_output: Self::rotated_output, ..Block::BVT };

    /// The fields and the constructor body of `StackConveyor(String name)`.
    pub fn new_part(name: &str) -> StackConveyor {
        let this = StackConveyor {
            block: Block::new_part(name),
            edge_region: RefCell::new(Default::default()),
            stack_region: RefCell::new(Default::default()),
            glow_region: RefCell::new(Default::default()),
            edge_glow_region: RefCell::new(Default::default()),
            glow_alpha: Cell::new(1.0),
            glow_color: Cell::new(crate::graphics::pal::Pal::redLight),
            base_efficiency: Cell::new(0.0),
            speed: Cell::new(0.0),
            output_router: Cell::new(true),
            recharge: Cell::new(2.0),
            load_effect: Cell::new(crate::content::fx::Fx::conveyor_poof().this()),
            unload_effect: Cell::new(crate::content::fx::Fx::conveyor_poof().this()),
            regions: RefCell::new(Default::default()),
        };
        this.rotate.set(true);
        this.update.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        this.has_items.set(true);
        this.item_capacity.set(10);
        this.conveyor_placement.set(true);
        this.under_bullets.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.draw_cached.set(true);
        this.building_cache_layer.set(crate::graphics::building_cache_layer::BuildingCacheLayer::under);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopConveyor();
        this.ambient_sound_volume.set(0.004);
        this
    }

    /// `StackConveyor(String name)`
    pub fn new(name: &str) -> &'static StackConveyor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl StackConveyor {
    pub const stateMove: i32 = 0;
    pub const stateLoad: i32 = 1;
    pub const stateUnload: i32 = 2;

    /// `blends(Tile tile, int rotation, int otherx, int othery, int otherrot, Block otherblock)`
    pub fn blends_vt(this: &dyn BlockT, tile: &Rc<Tile>, rotation: i32, otherx: i32, othery: i32, otherrot: i32, otherblock: &'static dyn BlockT) -> bool {
        let a = BlockAutotiler(this.this());
        let outer = (this as &dyn ContentT).find_class::<StackConveyor>().expect("StackConveyor");
        if let Some(b) = tile.build().and_then(|b| b.find_class::<StackConveyorBuild>().map(|_| b.clone())) {
            let state = StackConveyorBuild::of(&*b).state.get();
            if state == Self::stateLoad {
                // standard conveyor mode
                return otherblock.outputs_items() && a.looking_at_either(tile, rotation, otherx, othery, otherrot, otherblock);
            } else if state == Self::stateUnload && !outer.output_router.get() {
                // router mode
                let other_build = Vars::world().build(otherx, othery).and_then(|b| b.find_class::<StackConveyorBuild>().map(|s| s.state.get()));
                return otherblock.accepts_items.get()
                    && (!otherblock.no_side_blend.get() || a.looking_at_either(tile, rotation, otherx, othery, otherrot, otherblock))
                    && (a.not_looking_at(tile, rotation, otherx, othery, otherrot, otherblock)
                        || ((otherblock as &dyn ContentT).find_class::<StackConveyor>().is_some() && a.facing(otherx, othery, otherrot, tile.x.get() as i32, tile.y.get() as i32)))
                    && !(other_build == Some(Self::stateUnload))
                    && !(other_build == Some(Self::stateMove) && !a.facing(otherx, othery, otherrot, tile.x.get() as i32, tile.y.get() as i32));
            }
        }

        otherblock.outputs_items() && a.blends_armored(tile, rotation, otherx, othery, otherrot, otherblock) && (otherblock as &dyn ContentT).find_class::<StackConveyor>().is_some()
    }

    /// `rotatedOutput(int x, int y)`
    pub fn rotated_output(this: &dyn BlockT, x: i32, y: i32) -> bool {
        if let Some(b) = Vars::world().build(x, y) {
            if let Some(s) = b.find_class::<StackConveyorBuild>() {
                return s.state.get() != Self::stateUnload;
            }
        }
        this.rotate.get()
    }
}

/// `StackConveyor.StackConveyorBuild`
pub struct StackConveyorBuild {
    pub building: Building,
    /// the outer block (`StackConveyor.this`)
    pub outer: &'static StackConveyor,
    pub state: Cell<i32>,
    pub blendprox: Cell<i32>,
    pub link: Cell<i32>,
    pub cooldown: Cell<f32>,
    pub last_item: Cell<Option<&'static Item>>,
    pub prox_updating: Cell<bool>,
}

impl std::ops::Deref for StackConveyorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(StackConveyorBuild, building, StackConveyorBuild::VT);

impl StackConveyorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        dropped: Self::dropped,
        on_proximity_update: Self::on_proximity_update,
        can_unload: |this| Self::of(this).state.get() != StackConveyor::stateLoad,
        update_tile: Self::update_tile,
        overwrote: Self::overwrote,
        should_ambient_sound: |_| false,
        accept_stack: Self::accept_stack,
        handle_item: Self::handle_item,
        handle_stack: Self::handle_stack,
        remove_stack: Self::remove_stack,
        item_taken: Self::item_taken,
        accept_item: Self::accept_item,
        write: Self::write,
        read_revision: Self::read_revision,
        draw_cracks: |this| {
            Draw::z(Layer::block - 0.15);
            (Building::VT.draw_cracks)(this);
        },
        payload_draw: |this| Draw::rect_region(&this.block().full_icon.borrow().clone().unwrap_or_default(), this.x(), this.y()),
        simple_class_name: |_| "StackConveyorBuild".to_string(),
        ..Building::VT
    };

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        use crate::world::blocks::autotiler::{sliced, SliceMode};
        let me = Self::of(this);
        let o = me.outer;
        let tilesize = Vars::tilesize as f32;
        let rotation = this.rotation();
        let state = me.state.get();
        let regions = o.regions.borrow();
        Draw::rect_rot(&regions[state as usize], this.x(), this.y(), this.rotdeg());

        for i in 0..4 {
            if (me.blendprox.get() & (1 << i)) == 0 {
                Draw::rect_rot(&o.edge_region.borrow(), this.x(), this.y(), ((rotation - i) * 90) as f32);
            }
        }

        // draw inputs
        if state == StackConveyor::stateLoad {
            for i in 0..4 {
                let dir = Mathf::mod_int(rotation - i, 4);
                let near = this.nearby(dir);
                if (me.blendprox.get() & (1 << i)) != 0 && i != 0 && near.is_some_and(|n| !n.block().square_sprite.get()) {
                    Draw::rect_rot(&sliced(&regions[0], SliceMode::bottom), this.x() + Geometry::d4x(dir) as f32 * tilesize * 0.75, this.y() + Geometry::d4y(dir) as f32 * tilesize * 0.75, (dir * 90) as f32);
                }
            }
        } else if state == StackConveyor::stateUnload {
            // front unload
            // TOOD hacky front check
            if (me.blendprox.get() & 1) != 0 && this.front().is_some_and(|f| !f.block().square_sprite.get()) {
                Draw::rect_rot(&sliced(&regions[0], SliceMode::top), this.x() + Geometry::d4x(rotation) as f32 * tilesize * 0.75, this.y() + Geometry::d4y(rotation) as f32 * tilesize * 0.75, (rotation * 90) as f32);
            }
        }
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::z(Layer::block - 0.1);

        let from = Vars::world().tile_pos(me.link.get());

        let status = this.power().as_ref().map_or(0.0, |p| p.status.get());
        if o.glow_region.borrow().found() && this.power().is_some() && status > 0.0 {
            Draw::z(Layer::blockAdditive);
            Draw::color_ca(&o.glow_color.get(), o.glow_alpha.get() * status);
            Draw::blend(Blending::additive);
            Draw::rect_rot(if me.state.get() == StackConveyor::stateLoad { &o.edge_glow_region } else { &o.glow_region }.borrow().deref(), this.x(), this.y(), (this.rotation() * 90) as f32);
            Draw::blend_reset();
            Draw::color();
            Draw::z(Layer::block - 0.1);
        }

        let (Some(from), Some(last_item)) = (from, me.last_item.get()) else { return };
        if me.link.get() == -1 {
            return;
        }

        let rotation = this.rotation();
        let from_rot = from.build().map_or(rotation, |b| b.rotation());

        // offset
        let mut v1 = arc_core::math::geom::vec2::Vec2::new(from.worldx(), from.worldy());
        let v2 = arc_core::math::geom::vec2::Vec2::new(this.x(), this.y());
        v1.interpolate(&v2, 1.0 - me.cooldown.get(), &arc_core::math::interp::linear);

        // rotation
        let mut a = ((from_rot % 4) * 90) as f32;
        let b = ((rotation % 4) * 90) as f32;
        if (from_rot % 4) == 3 && (rotation % 4) == 0 {
            a = -90.0;
        }
        if (from_rot % 4) == 0 && (rotation % 4) == 3 {
            a = 360.0;
        }

        if o.glow_region.borrow().found() {
            Draw::z(Layer::blockAdditive + 0.01);
        }

        // stack
        Draw::rect_rot(&o.stack_region.borrow(), v1.x, v1.y, Mathf::lerp(a, b, arc_core::math::interp::smooth.apply(1.0 - Mathf::clamp(me.cooldown.get() * 2.0, 0.0, 1.0))));

        // item
        let items = this.items();
        let total = items.as_ref().map_or(0, |i| i.total());
        let size = Vars::itemSize * Mathf::lerp((total as f32 / this.block().item_capacity.get() as f32).min(1.0), 1.0, 0.4);
        let icon = last_item.full_icon.borrow().clone().expect("fullIcon");
        Draw::rect_rot_wh(&icon, v1.x, v1.y, size, size, 0.0);
    }

    /// The fields of a new `StackConveyorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> StackConveyorBuild {
        let c: &'static dyn ContentT = outer;
        StackConveyorBuild {
            building: Building::new_part(),
            outer: c.find_class::<StackConveyor>().expect("ClassCastException: not a StackConveyor"),
            state: Cell::new(0),
            blendprox: Cell::new(0),
            link: Cell::new(-1),
            cooldown: Cell::new(0.0),
            last_item: Cell::new(None),
            prox_updating: Cell::new(false),
        }
    }

    /// `new StackConveyorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(StackConveyorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &StackConveyorBuild {
        this.find_class::<StackConveyorBuild>().expect("ClassCastException: not a StackConveyorBuild")
    }

    /// `dropped()`
    pub fn dropped(this: &dyn Buildingc) {
        (Building::VT.dropped)(this);
        let me = Self::of(this);
        let prev = Geometry::d4((this.rotation() + 2) % 4);
        if this.items().as_ref().is_some_and(|i| i.any()) {
            let t = this.tile();
            me.link.set(Point2::pack(t.x.get() as i32 + prev.x, t.y.get() as i32 + prev.y));
            me.cooldown.set(0.0);
        } else {
            me.link.set(-1);
        }
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        this.recache();

        let me = Self::of(this);
        let tile = this.tile();
        let rotation = this.rotation();
        let a = BlockAutotiler(me.outer.this());
        let output_router = me.outer.output_router.get();

        let last_state = me.state.get();
        me.state.set(StackConveyor::stateMove);

        let bits = a.build_blending(Some(&tile), rotation, None, true);
        let back_unload = this.back().is_some_and(|b| b.find_class::<StackConveyorBuild>().is_some_and(|s| s.state.get() == StackConveyor::stateUnload));
        if bits[0] == 0 && a.blends_dir(&tile, rotation, 0) && (!a.blends_dir(&tile, rotation, 2) || back_unload) {
            me.state.set(StackConveyor::stateLoad); // a 0 that faces into a conveyor with none behind it
        }

        if output_router && bits[0] == 0 && !a.blends_dir(&tile, rotation, 0) && a.blends_dir(&tile, rotation, 2) {
            me.state.set(StackConveyor::stateUnload); // a 0 that faces into none with a conveyor behind it
        }

        if !output_router && !this.front().is_some_and(|f| f.find_class::<StackConveyorBuild>().is_some()) {
            me.state.set(StackConveyor::stateUnload); // a 0 that faces into none with a conveyor behind it
        }

        if !Vars::headless() {
            let mut blendprox = 0;
            for i in 0..4 {
                if a.blends_dir(&tile, rotation, i)
                    && (me.state.get() != StackConveyor::stateUnload || output_router || i == 0 || this.nearby(Mathf::mod_int(rotation - i, 4)).is_some_and(|n| n.find_class::<StackConveyorBuild>().is_some()))
                {
                    blendprox |= 1 << i;
                }
            }
            me.blendprox.set(blendprox);
        }

        if me.state.get() == StackConveyor::stateLoad {
            let near: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
            let me_ptr = this as *const dyn Buildingc as *const ();
            for n in near {
                if n.find_class::<StackConveyorBuild>().is_some() && n.front().is_some_and(|f| Rc::as_ptr(&f) as *const () == me_ptr) {
                    me.state.set(StackConveyor::stateMove);
                    break;
                }
            }
        }

        if me.state.get() != last_state {
            me.prox_updating.set(true);
            let near: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
            for n in near {
                let skip = n.find_class::<StackConveyorBuild>().is_some_and(|b| b.prox_updating.get() && b.state.get() != StackConveyor::stateUnload);
                if !skip {
                    n.on_proximity_update();
                }
            }
            me.prox_updating.set(false);
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let outer = me.outer;
        let eff = if this.enabled() { this.efficiency() + outer.base_efficiency.get() } else { 1.0 };
        if me.cooldown.get() > 0.0 {
            me.cooldown.set(Mathf::clamp(me.cooldown.get() - outer.speed.get() * eff * this.delta(), 0.0, outer.recharge.get()));
        }

        if me.link.get() == -1 {
            return;
        }
        if me.cooldown.get() > 0.0 {
            return;
        }

        if me.last_item.get().is_none() || !this.items().as_ref().unwrap().has(me.last_item.get().unwrap()) {
            me.last_item.set(this.items().as_ref().and_then(|i| i.first()));
        }

        if !this.enabled() {
            return;
        }

        if me.state.get() == StackConveyor::stateUnload {
            // unload
            // `while(lastItem != null && !outputRouter ? moveForward(lastItem) : dump(lastItem))`
            loop {
                let last = me.last_item.get();
                let cond = match last {
                    Some(l) if !outer.output_router.get() => this.move_forward(l),
                    _ => this.dump_item(last),
                };
                if !cond {
                    break;
                }
                let last = last.expect("NullPointerException: lastItem");
                if !outer.output_router.get() {
                    this.items().as_mut().unwrap().remove(last, 1);
                }
                if !this.items().as_ref().unwrap().has(last) {
                    me.poof_out(this);
                    me.last_item.set(None);
                    break;
                }
            }
        } else {
            // transfer
            let max_accepted = me.last_item.get().map_or(0, |i| this.get_maximum_accepted(i));
            if me.state.get() != StackConveyor::stateLoad || this.items().as_ref().unwrap().total() >= max_accepted {
                if let Some(front) = this.front() {
                    if let Some(e) = front.find_class::<StackConveyorBuild>() {
                        if std::ptr::eq(front.team(), this.team()) && e.link.get() == -1 {
                            {
                                let mine = this.items();
                                let mut theirs = front.items();
                                theirs.as_mut().unwrap().add_module(mine.as_ref().unwrap());
                            }
                            e.last_item.set(me.last_item.get());
                            e.link.set(this.tile().pos());
                            me.link.set(-1);
                            this.items().as_mut().unwrap().clear();
                            me.cooldown.set(outer.recharge.get());
                            e.cooldown.set(1.0);
                        }
                    }
                }
            }
        }
    }

    /// `overwrote(Seq<Building> builds)`
    pub fn overwrote(this: &dyn Buildingc, builds: &arc_core::struct_::seq::Seq<Rc<dyn Buildingc>>) {
        if builds.size() > 0 {
            let first = builds.get(0);
            if first.find_class::<ConveyorBuild>().is_some() {
                let item = first.items().as_ref().and_then(|i| i.first());
                if let Some(item) = item {
                    let amount = first.items().as_ref().unwrap().get(item);
                    this.handle_stack(item, amount, None);
                }
            }
        }
    }

    fn poof_in(&self, this: &dyn Buildingc) {
        self.link.set(this.tile().pos());
        self.outer.load_effect.get().at_pos(this);
    }

    fn poof_out(&self, this: &dyn Buildingc) {
        self.outer.unload_effect.get().at_pos(this);
        self.link.set(-1);
    }

    /// `acceptStack(Item item, int amount, Teamc source)`
    pub fn accept_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, source: Option<&dyn Teamc>) -> i32 {
        if this.items().as_ref().is_some_and(|i| i.any() && !i.has(item)) {
            return 0;
        }
        (Building::VT.accept_stack)(this, item, amount, source)
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) {
        let me = Self::of(this);
        if this.items().as_ref().is_some_and(|i| i.empty()) {
            me.poof_in(this);
        }
        (Building::VT.handle_item)(this, source, item);
        me.last_item.set(Some(item));
    }

    /// `handleStack(Item item, int amount, Teamc source)`
    pub fn handle_stack(this: &dyn Buildingc, item: &'static Item, amount: i32, source: Option<&dyn Teamc>) {
        if amount <= 0 {
            return;
        }
        let me = Self::of(this);
        if this.items().as_ref().is_some_and(|i| i.empty()) {
            me.poof_in(this);
        }
        (Building::VT.handle_stack)(this, item, amount, source);
        me.last_item.set(Some(item));
    }

    /// `removeStack(Item item, int amount)`
    pub fn remove_stack(this: &dyn Buildingc, item: &'static Item, amount: i32) -> i32 {
        let r = (Building::VT.remove_stack)(this, item, amount);
        if this.items().as_ref().is_some_and(|i| i.empty()) {
            Self::of(this).poof_out(this);
        }
        r
    }

    /// `itemTaken(Item item)`
    pub fn item_taken(this: &dyn Buildingc, _item: &'static Item) {
        if this.items().as_ref().is_some_and(|i| i.empty()) {
            Self::of(this).poof_out(this);
        }
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let me = Self::of(this);
        let cap = this.block().item_capacity.get();
        let same = std::ptr::addr_eq(Rc::as_ptr(source), this as *const dyn Buildingc);
        if same {
            // player threw items
            let items = this.items();
            let items = items.as_ref().unwrap();
            return items.total() < cap && (!items.any() || items.has(item));
        }
        if me.cooldown.get() > me.outer.recharge.get() - 1.0 {
            return false; // still cooling down
        }
        let front_is_source = this.front().is_some_and(|f| Rc::ptr_eq(&f, source));
        let items = this.items();
        let items = items.as_ref().unwrap();
        !((me.state.get() != StackConveyor::stateLoad) // not a loading dock
            || (items.any() && !items.has(item)) // incompatible items
            || (items.total() >= this.get_maximum_accepted(item)) // filled to capacity
            || front_is_source)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.i(me.link.get());
        write.f(me.cooldown.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.link.set(read.i());
        me.cooldown.set(read.f());
        me.last_item.set(this.items().as_ref().and_then(|i| i.first()));
    }
}

#[allow(unused_variables)]
impl StackConveyor {

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<StackConveyor>().expect("ClassCastException: not a StackConveyor");
        use crate::world::blocks::autotiler::{Autotiler, BlockAutotiler};
        let Some(bits) = BlockAutotiler(this.this()).get_tiling(plan, list) else { return };
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_rot(&this_.regions.borrow()[0], plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);

        for i in 0..4 {
            if (bits[3] & (1 << i)) == 0 {
                Draw::rect_rot(&this_.edge_region.borrow(), plan.drawx(), plan.drawy(), ((plan.rotation.get() - i) * 90) as f32);
            }
        }
    }

}

#[allow(unused_variables)]
impl StackConveyor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<StackConveyor>().expect("ClassCastException: not a StackConveyor");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::itemsMoved(), arc_core::math::mathf::Mathf::round(a.item_capacity.get() as f32 * a.speed.get() * 60.0), StatUnit::itemsSecond());
    }

}
