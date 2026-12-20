// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/Pump.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::game::team::Team;
use crate::type_::liquid::LiquidT;
use crate::world::blocks::liquid::liquid_block::LiquidBuild;
use crate::world::tile::Tile;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::liquid::liquid_block::LiquidBlock;

/// `Pump`
pub struct Pump {
    pub liquid_block: LiquidBlock,
    /// Pump amount per tile.
    pub pump_amount: Cell<f32>,
    /// Interval in-between item consumptions, if applicable.
    pub consume_time: Cell<f32>,
    pub warmup_speed: Cell<f32>,
    /// `canPump(Tile)`: overridden by `SolidPump`
    pub can_pump_fn: Cell<fn(&Pump, Option<&crate::world::tile::Tile>) -> bool>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
}

impl std::ops::Deref for Pump {
    type Target = LiquidBlock;

    fn deref(&self) -> &LiquidBlock {
        &self.liquid_block
    }
}

crate::impl_content!(Pump, liquid_block, Pump::VT, unlockable);
crate::impl_block!(Pump, Pump::BVT);

impl Pump {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.Pump", load: Self::load_drawer, ..LiquidBlock::VT };
    /// `load()`: the parent's, then `drawer.load(this)`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (LiquidBlock::VT.load)(this);
        let b = this.find_class::<Pump>().expect("ClassCastException: not a Pump");
        b.drawer.get().load(b.this());
    }

    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
 build_type: Some(PumpBuild::create), can_place_on: Self::can_place_on_vt, icons: Self::icons_vt, ..LiquidBlock::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Pump>().expect("ClassCastException: not a Pump");
        b.drawer.get().final_icons(this)
    }

    /// The fields and the constructor body of `Pump(String name)`.
    pub fn new_part(name: &str) -> Pump {
        let this = Pump {
            liquid_block: LiquidBlock::new_part(name),
            pump_amount: Cell::new(0.2),
            consume_time: Cell::new(60.0 * 5.0),
            warmup_speed: Cell::new(0.019),
            can_pump_fn: Cell::new(Pump::can_pump_base),
            drawer: Cell::new(crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![crate::world::draw::draw_default::DrawDefault::new(), crate::world::draw::draw_pump_liquid::DrawPumpLiquid::new()])),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        this.floating.set(true);
        this.env_enabled.set(crate::world::meta::env::Env::terrestrial);
        this
    }

    /// `Pump(String name)`
    pub fn new(name: &str) -> &'static Pump {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Pump {
    /// `canPump(Tile tile)`
    pub fn can_pump_base(_this: &Pump, tile: Option<&Tile>) -> bool {
        tile.is_some_and(|t| t.floor().liquid_drop.get().is_some())
    }

    /// `canPump(Tile tile)` (virtual)
    pub fn can_pump(&self, tile: Option<&Tile>) -> bool {
        (self.can_pump_fn.get())(self, tile)
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, _rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<Pump>().expect("Pump");
        if me.is_multiblock() {
            let mut last: Option<&'static dyn LiquidT> = None;
            let mut temp = arc_core::struct_::seq::Seq::new();
            let mut ok = true;
            tile.get_linked_tiles_as_seq(this, &mut temp).each(|other| {
                if !ok {
                    return;
                }
                let Some(drop) = other.floor().liquid_drop.get() else { return };
                if last.is_some_and(|l| !std::ptr::addr_eq(l as *const dyn LiquidT, drop as *const dyn LiquidT)) {
                    ok = false;
                    return;
                }
                last = Some(drop);
            });
            ok && last.is_some()
        } else {
            me.can_pump(Some(tile))
        }
    }
}

/// `Pump.PumpBuild`
pub struct PumpBuild {
    pub liquid_build: LiquidBuild,
    /// the outer block (`Pump.this`)
    pub outer: &'static Pump,
    pub warmup: Cell<f32>,
    pub total_progress: Cell<f32>,
    pub cons_timer: Cell<f32>,
    pub amount: Cell<f32>,
    pub liquid_drop: Cell<Option<&'static dyn LiquidT>>,
}

impl std::ops::Deref for PumpBuild {
    type Target = LiquidBuild;

    fn deref(&self) -> &LiquidBuild {
        &self.liquid_build
    }
}

crate::gen_::building::impl_building!(PumpBuild, liquid_build, PumpBuild::VT);

impl PumpBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        draw_light: |this| { (Building::VT.draw_light)(this); Self::of(this).outer.drawer.get().draw_light(this); },
        picked_up: |this| Self::of(this).amount.set(0.0),
        sense: Self::sense,
        on_proximity_update: Self::on_proximity_update,
        should_consume: Self::should_consume,
        update_tile: Self::update_tile,
        warmup: |this| Self::of(this).warmup.get(),
        progress: |this| Mathf::clamp01(Self::of(this).cons_timer.get() / Self::of(this).outer.consume_time.get()),
        total_progress: |this| Self::of(this).total_progress.get(),
        simple_class_name: |_| "PumpBuild".to_string(),
        ..LiquidBuild::VT
    };

    /// The fields of a new `PumpBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PumpBuild {
        let c: &'static dyn ContentT = outer;
        PumpBuild {
            liquid_build: LiquidBuild::new_part(outer),
            outer: c.find_class::<Pump>().expect("ClassCastException: not a Pump"),
            warmup: Cell::new(0.0),
            total_progress: Cell::new(0.0),
            cons_timer: Cell::new(0.0),
            amount: Cell::new(0.0),
            liquid_drop: Cell::new(None),
        }
    }

    /// `new PumpBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PumpBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PumpBuild {
        this.find_class::<PumpBuild>().expect("ClassCastException: not a PumpBuild")
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::efficiency {
            return if this.should_consume() { this.efficiency() as f64 } else { 0.0 };
        }
        if sensor == LAccess::totalLiquids {
            return me.liquid_drop.get().map_or(0.0, |d| this.liquids().as_ref().unwrap().get(d) as f64);
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);
        me.amount.set(0.0);
        me.liquid_drop.set(None);

        let mut temp = arc_core::struct_::seq::Seq::new();
        this.tile().get_linked_tiles_seq(&mut temp).each(|other| {
            if me.outer.can_pump(Some(other)) {
                me.liquid_drop.set(other.floor().liquid_drop.get());
                me.amount.set(me.amount.get() + other.floor().liquid_multiplier.get());
            }
        });
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        me.liquid_drop.get().is_some_and(|d| this.liquids().as_ref().unwrap().get(d) < this.block().liquid_capacity.get() - 0.01) && this.enabled()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if this.efficiency() > 0.0 && me.liquid_drop.get().is_some() {
            let drop = me.liquid_drop.get().unwrap();
            let max_pump = (this.block().liquid_capacity.get() - this.liquids().as_ref().unwrap().get(drop)).min(me.amount.get() * o.pump_amount.get() * this.edelta());
            this.liquids().as_mut().unwrap().add(drop, max_pump);

            me.cons_timer.set(me.cons_timer.get() + this.delta());
            if me.cons_timer.get() >= o.consume_time.get() {
                this.consume();
                me.cons_timer.set(me.cons_timer.get() % 1.0);
            }

            me.warmup.set(Mathf::approach_delta(me.warmup.get(), if max_pump > 0.001 { 1.0 } else { 0.0 }, o.warmup_speed.get()));
        } else {
            me.warmup.set(Mathf::approach_delta(me.warmup.get(), 0.0, o.warmup_speed.get()));
        }

        me.total_progress.set(me.total_progress.get() + me.warmup.get() * Time::get().delta);

        if let Some(d) = me.liquid_drop.get() {
            this.dump_liquid(d);
        }
    }
}

#[allow(unused_variables)]
impl Pump {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (LiquidBlock::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Pump>().expect("ClassCastException: not a Pump");
        use arc_core::graphics::g2d::draw::Draw;
        let ts = crate::vars::Vars::tilesize as f32;
        let tile = crate::vars::Vars::world().tile(x, y);

        if let (true, Some(tile)) = (valid, tile) {
            let mut amount = 0.0f32;
            let mut liquid_drop: Option<&'static dyn crate::type_::liquid::LiquidT> = None;

            let mut stop = false;
            tile.get_linked_tiles_as(this.this(), |other| {
                if stop {
                    return;
                }
                if this_.can_pump(Some(&other)) {
                    let drop = other.floor().liquid_drop.get();
                    if liquid_drop.is_some() && !drop.is_some_and(|d| std::ptr::addr_eq(d as *const dyn crate::type_::liquid::LiquidT, liquid_drop.unwrap() as *const dyn crate::type_::liquid::LiquidT)) {
                        liquid_drop = None;
                        stop = true;
                        return;
                    }
                    liquid_drop = drop;
                    amount += other.floor().liquid_multiplier.get();
                }
            });

            if let Some(liquid_drop) = liquid_drop {
                let text = arc_core::core::Core::bundle().format_float("bar.pumpspeed", amount * this_.pump_amount.get() * 60.0, 0);
                let width = this_.draw_place_text(&text, x, y, valid);
                let dx = x as f32 * ts + this_.offset.get() - width / 2.0 - 4.0;
                let dy = y as f32 * ts + this_.offset.get() + this_.size.get() as f32 * ts / 2.0 + 5.0;
                let s = crate::vars::Vars::iconSmall / 4.0;
                let icon = { use crate::ctype::unlockable_content::UnlockableExt; let u: &dyn crate::ctype::unlockable_content::UnlockableT = liquid_drop; u.unlockable_part().full_icon.borrow().clone() }.unwrap_or_default();
                let ratio = icon.width as f32 / icon.height as f32;
                Draw::mixcol_a(&arc_core::graphics::color::Color::darkGray, 1.0);
                Draw::rect_wh(&icon, dx, dy - 1.0, s * ratio, s);
                Draw::reset();
                Draw::rect_wh(&icon, dx, dy, s * ratio, s);
            }
        }
    }

}

#[allow(unused_variables)]
impl Pump {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Pump>().expect("ClassCastException: not a Pump");
        (LiquidBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::output(), 60.0 * a.pump_amount.get() * a.size.get() as f32 * a.size.get() as f32, StatUnit::liquidSecond());
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (LiquidBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Pump>().expect("ClassCastException: not a Pump");
        // replace dynamic output bar with own custom bar
        a.add_liquid_bar_dynamic(std::rc::Rc::new(|build| PumpBuild::of(&**build).liquid_drop.get()));
    }

}
