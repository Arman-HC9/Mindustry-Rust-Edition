// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/WallCrafter.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::mathf::Mathf;
use crate::game::team::Team;
use crate::vars::Vars;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `WallCrafter`
#[mindustry_attrs::loads]
pub struct WallCrafter {
    pub block: Block,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-rotator-bottom")]
    pub rotator_bottom_region: RefCell<TextureRegion>,
    #[load("@-rotator")]
    pub rotator_region: RefCell<TextureRegion>,
    /// Time to produce one item at 100% efficiency.
    pub drill_time: Cell<f32>,
    /// How many times faster the drill will progress when boosted by liquid.
    pub liquid_boost_intensity: Cell<f32>,
    /// Effect randomly played while drilling.
    pub update_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub update_effect_chance: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub output: Cell<Option<&'static crate::type_::item::Item>>,
    pub boost_item_use_time: Cell<f32>,
    /// How many times faster the drill will progress when boosted by items. Note: Using item and liquid boosters at once is not supported.
    pub item_boost_intensity: Cell<f32>,
    pub has_liquid_booster: Cell<bool>,
    pub timer_use: Cell<i32>,
    pub attribute: Cell<&'static crate::world::meta::attribute::Attribute>,
    pub item_consumer: Cell<Option<&'static dyn crate::world::consumers::consume::ConsumeT>>,
}

impl std::ops::Deref for WallCrafter {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(WallCrafter, block, WallCrafter::VT, unlockable);
crate::impl_block!(WallCrafter, WallCrafter::BVT);

impl WallCrafter {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.WallCrafter", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
        draw_place: Self::draw_place_vt,
 build_type: Some(WallCrafterBuild::create), can_place_on: Self::can_place_on_vt, outputs_items: |_| true, rotated_output: |_, _, _| false,  icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter");
        vec![this.block().region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `WallCrafter(String name)`.
    pub fn new_part(name: &str) -> WallCrafter {
        let this = WallCrafter {
            block: Block::new_part(name),
            top_region: RefCell::new(Default::default()),
            rotator_bottom_region: RefCell::new(Default::default()),
            rotator_region: RefCell::new(Default::default()),
            drill_time: Cell::new(150.0),
            liquid_boost_intensity: Cell::new(1.6),
            update_effect: Cell::new(crate::content::fx::Fx::mine_wall_small().this()),
            update_effect_chance: Cell::new(0.02),
            rotate_speed: Cell::new(2.0),
            output: Cell::new(crate::content::items::Items::sand_opt()),
            boost_item_use_time: Cell::new(120.0),
            item_boost_intensity: Cell::new(1.6),
            has_liquid_booster: Cell::new(false),
            timer_use: Cell::new(0),
            attribute: Cell::new(crate::world::meta::attribute::Attribute::sand()),
            item_consumer: Cell::new(None),
        };
        this.timer_use.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.has_items.set(true);
        this.rotate.set(true);
        this.update.set(true);
        this.solid.set(true);
        this.ignore_line_rotation.set(true);
        this.region_rotated1.set(1);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::drill]);
        this
    }

    /// `WallCrafter(String name)`
    pub fn new(name: &str) -> &'static WallCrafter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl WallCrafter {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter");
        this.has_liquid_booster.set(this.find_consumer(|f| f.as_liquid_base().is_some() && f.consume().booster.get()).is_some());
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<WallCrafter>().expect("WallCrafter");
        me.get_efficiency(tile.x.get() as i32, tile.y.get() as i32, rotation, None, None) > 0.0
    }

    /// `getEfficiency(int tx, int ty, int rotation, Cons<Tile> ctile, Intc2 cpos)`
    pub fn get_efficiency(&self, tx: i32, ty: i32, rotation: i32, mut ctile: Option<&mut dyn FnMut(&Rc<Tile>)>, mut cpos: Option<&mut dyn FnMut(i32, i32)>) -> f32 {
        let mut eff = 0.0;
        let size = self.size.get();
        let corner_x = tx - (size - 1) / 2;
        let corner_y = ty - (size - 1) / 2;
        let s = size;

        for i in 0..size {
            let (mut rx, mut ry) = (0, 0);

            match rotation {
                0 => {
                    rx = corner_x + s;
                    ry = corner_y + i;
                }
                1 => {
                    rx = corner_x + i;
                    ry = corner_y + s;
                }
                2 => {
                    rx = corner_x - 1;
                    ry = corner_y + i;
                }
                3 => {
                    rx = corner_x + i;
                    ry = corner_y - 1;
                }
                _ => {}
            }

            if let Some(cp) = cpos.as_mut() {
                cp(rx, ry);
            }

            if let Some(other) = Vars::world().tile(rx, ry) {
                if other.solid() {
                    let at = other.block().attributes.borrow_mut().get(self.attribute.get());
                    eff += at;

                    if at > 0.0 {
                        if let Some(ct) = ctile.as_mut() {
                            ct(&other);
                        }
                    }
                }
            }
        }

        eff
    }
}

/// `WallCrafter.WallCrafterBuild`
pub struct WallCrafterBuild {
    pub building: Building,
    /// the outer block (`WallCrafter.this`)
    pub outer: &'static WallCrafter,
    pub time: Cell<f32>,
    pub warmup: Cell<f32>,
    pub total_time: Cell<f32>,
    pub last_efficiency: Cell<f32>,
}

impl std::ops::Deref for WallCrafterBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(WallCrafterBuild, building, WallCrafterBuild::VT);

impl WallCrafterBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        should_consume: |this| this.items().as_ref().unwrap().get(Self::of(this).outer.output.get().unwrap()) < this.block().item_capacity.get(),
        simple_class_name: |_| "WallCrafterBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        // TODO draw spinner drill thingies
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&o.top_region.borrow(), this.x(), this.y(), this.rotdeg());
        let rotation = this.rotation();
        let ds = 0.6;
        let (dx, dy) = (Geometry::d4x(rotation) as f32 * ds, Geometry::d4y(rotation) as f32 * ds);

        let bs = if rotation == 0 || rotation == 3 { 1.0 } else { -1.0 };
        let mut idx = 0;
        let size = this.block().size.get();
        let ts = Vars::tilesize as f32;
        let tile = this.tile();
        let total_time = me.total_time.get();
        o.get_efficiency(tile.x.get() as i32, tile.y.get() as i32, rotation, None, Some(&mut |cx, cy| {
            let flip = idx >= size / 2 && size % 2 == 0;
            idx += 1;
            let sign = if flip { -1.0 } else { 1.0 };
            let (vx, vy) = ((cx as f32 - dx) * ts, (cy as f32 - dy) * ts);
            Draw::z(Layer::blockOver);
            Draw::rect_rot(&o.rotator_bottom_region.borrow(), vx, vy, total_time * o.rotate_speed.get() * sign * bs);
            Draw::rect_region(&o.rotator_region.borrow(), vx, vy);
        }));
    }

    /// The fields of a new `WallCrafterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> WallCrafterBuild {
        let c: &'static dyn ContentT = outer;
        WallCrafterBuild {
            building: Building::new_part(),
            outer: c.find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter"),
            time: Cell::new(0.0),
            warmup: Cell::new(0.0),
            total_time: Cell::new(0.0),
            last_efficiency: Cell::new(0.0),
        }
    }

    /// `new WallCrafterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(WallCrafterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &WallCrafterBuild {
        this.find_class::<WallCrafterBuild>().expect("ClassCastException: not a WallCrafterBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (Building::VT.update_tile)(this);
        let me = Self::of(this);
        let o = me.outer;
        let output = o.output.get().expect("NullPointerException: output");

        let cons = this.should_consume();
        let item_valid = o.item_consumer.get().is_some_and(|c| c.efficiency(this) > 0.0);

        me.warmup.set(Mathf::approach_delta(me.warmup.get(), Mathf::num(this.efficiency() > 0.0) as f32, 1.0 / 40.0));
        let rotation = this.rotation();
        let dx = Geometry::d4x(rotation) as f32 * 0.5;
        let dy = Geometry::d4y(rotation) as f32 * 0.5;
        let ts = Vars::tilesize as f32;
        let t = this.tile();
        let warmup = me.warmup.get();
        let visible = this.was_visible();

        let mut on_tile = |dest: &Rc<Tile>| {
            if visible && cons && Mathf::chance_delta((o.update_effect_chance.get() * warmup) as f64) {
                o.update_effect.get().at_color(
                    dest.worldx() + Mathf::range(3.0) - dx * ts,
                    dest.worldy() + Mathf::range(3.0) - dy * ts,
                    dest.block().map_color.get(),
                );
            }
        };

        let eff = o.get_efficiency(t.x.get() as i32, t.y.get() as i32, rotation, Some(&mut on_tile), None)
            * Mathf::lerp(1.0, o.liquid_boost_intensity.get(), if o.has_liquid_booster.get() { this.optional_efficiency() } else { 0.0 })
            * (if item_valid { o.item_boost_intensity.get() } else { 1.0 });

        if item_valid && eff * this.efficiency() > 0.0 && this.timer_index(o.timer_use.get(), o.boost_item_use_time.get() / this.time_scale()) {
            this.consume();
        }

        me.last_efficiency.set(eff * this.time_scale() * this.efficiency());

        let mut produce = false;
        if cons {
            me.time.set(me.time.get() + this.edelta() * eff);
            if me.time.get() >= o.drill_time.get() {
                produce = true;
            }
        }
        if produce {
            this.offload(output);
            me.time.set(me.time.get() % o.drill_time.get());
        }

        me.total_time.set(me.total_time.get() + this.edelta() * me.warmup.get() * (if eff <= 0.0 { 0.0 } else { 1.0 }));

        if this.timer_index(this.block().timer_dump.get(), this.block().dump_time.get() as f32 / this.time_scale()) {
            this.dump_item(Some(output));
        }
    }
}

#[allow(unused_variables)]
impl WallCrafter {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.top_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter");
        let eff = this_.get_efficiency(x, y, rotation, None, None);
        let text = arc_core::core::Core::bundle().format_float("bar.drillspeed", 60.0 / this_.drill_time.get() * eff, 2);
        this_.draw_place_text(&text, x, y, valid);
    }

}

#[allow(unused_variables)]
impl WallCrafter {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add(Stat::output(), StatValues::items(true, vec![crate::type_::item_stack::ItemStack::new(a.output.get().expect("output"), 1)]));
        stats.add(Stat::tiles(), StatValues::blocks_attr_floors(a.attribute.get(), a.floating.get(), 1.0, true, false));
        stats.add_num(Stat::drillSpeed(), 60.0 / a.drill_time.get() * a.size.get() as f32, StatUnit::itemsSecond());
        let cons_items = a.item_consumer.get().is_some();
        if cons_items {
            stats.time_period = a.boost_item_use_time.get();
        }
        if let Some(coni) = a.item_consumer.get().and_then(|c| c.as_any().downcast_ref::<crate::world::consumers::consume_items::ConsumeItems>()) {
            stats.remove(Stat::booster());
            let period = stats.time_period;
            stats.add(Stat::booster(), StatValues::item_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), period, a.item_boost_intensity.get(), 0.0, coni.items.borrow().clone()));
        }
        if a.liquid_boost_intensity.get() != 1.0 {
            if let Some(cb) = a.find_consumer(|f| f.as_liquid_base().is_some() && f.consume().booster.get()).and_then(|f| f.as_liquid_base()) {
                let amount = cb.liquid_base().amount.get();
                stats.remove(Stat::booster());
                stats.add(Stat::booster(), StatValues::speed_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), amount, a.liquid_boost_intensity.get(), false, std::rc::Rc::new(move |l| cb.consumes(l))));
            }
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<WallCrafter>().expect("ClassCastException: not a WallCrafter");
        let dt = a.drill_time.get();
        a.add_bar("drillspeed", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.drillspeed", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::fixed(WallCrafterBuild::of(&*e1).last_efficiency.get() * 60.0 / dt, 2))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || WallCrafterBuild::of(&*e2).warmup.get()),
            ))
        }));
    }

}
