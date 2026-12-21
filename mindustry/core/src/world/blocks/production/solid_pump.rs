// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/SolidPump.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::game::team::Team;
use crate::world::blocks::production::pump::PumpBuild;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::production::pump::Pump;

/// `SolidPump`
#[mindustry_attrs::loads]
pub struct SolidPump {
    pub pump: Pump,
    pub result: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub update_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub update_effect_chance: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub base_efficiency: Cell<f32>,
    #[load("@-rotator")]
    pub rotator_region: RefCell<TextureRegion>,
    pub attribute: Cell<Option<&'static crate::world::meta::attribute::Attribute>>,
}

impl std::ops::Deref for SolidPump {
    type Target = Pump;

    fn deref(&self) -> &Pump {
        &self.pump
    }
}

crate::impl_content!(SolidPump, pump, SolidPump::VT, unlockable);
crate::impl_block!(SolidPump, SolidPump::BVT);

impl SolidPump {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.SolidPump", ..Pump::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
 build_type: Some(SolidPumpBuild::create), can_place_on: Self::can_place_on_vt, outputs_items: |_| false, icons: Self::icons_vt, ..Pump::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<SolidPump>().expect("ClassCastException: not a SolidPump");
        vec![this.block().region.borrow().clone(), b.rotator_region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `SolidPump(String name)`.
    pub fn new_part(name: &str) -> SolidPump {
        let this = SolidPump {
            pump: Pump::new_part(name),
            result: Cell::new(crate::content::liquids::Liquids::water_opt()),
            update_effect: Cell::new(crate::content::fx::Fx::none().this()),
            update_effect_chance: Cell::new(0.02),
            rotate_speed: Cell::new(1.0),
            base_efficiency: Cell::new(1.0),
            rotator_region: RefCell::new(Default::default()),
            attribute: Cell::new(None),
        };
        this.has_power.set(true);
        this.can_pump_fn.set(SolidPump::can_pump_solid);
        this.env_enabled.set(crate::world::meta::env::Env::terrestrial);
        this
    }

    /// `SolidPump(String name)`
    pub fn new(name: &str) -> &'static SolidPump {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl SolidPump {
    /// `canPump(Tile tile)`
    pub fn can_pump_solid(_this: &crate::world::blocks::production::pump::Pump, tile: Option<&Tile>) -> bool {
        tile.is_some_and(|t| !t.floor().is_liquid.get())
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, _rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<SolidPump>().expect("SolidPump");
        let mut temp = arc_core::struct_::seq::Seq::new();
        let mut sum = 0.0;
        tile.get_linked_tiles_as_seq(this, &mut temp).each(|t| {
            if me.can_pump(Some(t)) {
                sum += me.base_efficiency.get() + me.attribute.get().map_or(0.0, |a| t.floor().attributes.borrow_mut().get(a));
            }
        });
        sum > 0.00001
    }
}

/// `SolidPump.SolidPumpBuild`
pub struct SolidPumpBuild {
    pub pump_build: PumpBuild,
    /// the outer block (`SolidPump.this`)
    pub outer: &'static SolidPump,
    pub warmup: Cell<f32>,
    pub pump_time: Cell<f32>,
    pub boost: Cell<f32>,
    pub valid_tiles: Cell<f32>,
    pub last_pump: Cell<f32>,
}

impl std::ops::Deref for SolidPumpBuild {
    type Target = PumpBuild;

    fn deref(&self) -> &PumpBuild {
        &self.pump_build
    }
}

crate::gen_::building::impl_building!(SolidPumpBuild, pump_build, SolidPumpBuild::VT);

impl SolidPumpBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        // (`draw` draws them under the rotator)
        draw_cracks: |_| {},
        picked_up: |this| { let me = Self::of(this); me.valid_tiles.set(0.0); me.boost.set(0.0); },
        should_consume: |this| this.liquids().as_ref().unwrap().get(Self::of(this).outer.result.get().unwrap()) < this.block().liquid_capacity.get() - 0.01,
        update_tile: Self::update_tile,
        sense: Self::sense,
        on_proximity_update: Self::on_proximity_update,
        simple_class_name: |_| "SolidPumpBuild".to_string(),
        ..PumpBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::z(Layer::blockCracks);
        (Building::VT.draw_cracks)(this);
        Draw::z(Layer::blockAfterCracks);

        let result = o.result.get().expect("NullPointerException: result");
        let amount = this.liquids().as_ref().expect("liquids").get(result);
        Drawf::liquid(&o.liquid_region.borrow(), this.x(), this.y(), amount / this.block().liquid_capacity.get(), result.color.get());
        Drawf::spin_sprite(&o.rotator_region.borrow(), this.x(), this.y(), me.pump_time.get() * o.rotate_speed.get());
        Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `SolidPumpBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> SolidPumpBuild {
        let c: &'static dyn ContentT = outer;
        SolidPumpBuild {
            pump_build: PumpBuild::new_part(outer),
            outer: c.find_class::<SolidPump>().expect("ClassCastException: not a SolidPump"),
            warmup: Cell::new(0.0),
            pump_time: Cell::new(0.0),
            boost: Cell::new(0.0),
            valid_tiles: Cell::new(0.0),
            last_pump: Cell::new(0.0),
        }
    }

    /// `new SolidPumpBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(SolidPumpBuild)build`
    pub fn of(this: &dyn Buildingc) -> &SolidPumpBuild {
        this.find_class::<SolidPumpBuild>().expect("ClassCastException: not a SolidPumpBuild")
    }

    /// `typeLiquid()`
    pub fn type_liquid(this: &dyn Buildingc) -> f32 {
        this.liquids().as_ref().unwrap().get(Self::of(this).outer.result.get().unwrap())
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let result = o.result.get().expect("NullPointerException: result");
        PumpBuild::of(this).liquid_drop.set(Some(result));

        let fraction = (me.valid_tiles.get() + me.boost.get() + o.attribute.get().map_or(0.0, |a| a.env())).max(0.0);
        let cap = this.block().liquid_capacity.get();

        if this.efficiency() > 0.0 && Self::type_liquid(this) < cap - 0.001 {
            let max_pump = (cap - Self::type_liquid(this)).min(o.pump.pump_amount.get() * this.delta() * fraction * this.efficiency());
            this.liquids().as_mut().unwrap().add(result, max_pump);
            me.last_pump.set(max_pump / Time::get().delta);
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 1.0, 0.02));
            if Mathf::chance((this.delta() * o.update_effect_chance.get()) as f64) {
                o.update_effect.get().at(this.x() + Mathf::range(o.size.get() as f32 * 2.0), this.y() + Mathf::range(o.size.get() as f32 * 2.0));
            }
        } else {
            me.warmup.set(Mathf::lerp_delta(me.warmup.get(), 0.0, 0.02));
            me.last_pump.set(0.0);
        }

        me.pump_time.set(me.pump_time.get() + me.warmup.get() * this.edelta());

        this.dump_liquid(result);
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::efficiency {
            return ((me.valid_tiles.get() + me.boost.get()) * this.efficiency()) as f64;
        }
        (PumpBuild::VT.sense)(this, sensor)
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        // `super.onProximityAdded()` (sic): the Java source calls onProximityAdded here
        (Building::VT.on_proximity_added)(this);

        let me = Self::of(this);
        let o = me.outer;
        let t = this.tile();
        let size = o.size.get();
        me.boost.set(o.sum_attribute(o.attribute.get(), t.x.get() as i32, t.y.get() as i32) / size as f32 / size as f32);

        me.valid_tiles.set(0.0);
        let mut temp = arc_core::struct_::seq::Seq::new();
        t.get_linked_tiles_seq(&mut temp).each(|other| {
            if o.can_pump(Some(other)) {
                me.valid_tiles.set(me.valid_tiles.get() + o.base_efficiency.get() / (size * size) as f32);
            }
        });
    }
}

#[allow(unused_variables)]
impl SolidPump {

    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<SolidPump>().expect("ClassCastException: not a SolidPump");
        this.block().draw_potential_links(x, y);

        if let Some(attr) = this_.attribute.get() {
            let sz = this_.size.get() as f32;
            let eff = ((this_.sum_attribute(Some(attr), x, y) / sz / sz + this_.percent_solid(x, y) * this_.base_efficiency.get()).max(0.0) * 100.0).round() as i64;
            let text = arc_core::core::Core::bundle().format("bar.efficiency", &[arc_core::rt::message_format::FmtArg::Long(eff)]);
            this_.draw_place_text(&text, x, y, valid);
        }
    }

}

#[allow(unused_variables)]
impl SolidPump {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<SolidPump>().expect("ClassCastException: not a SolidPump");
        (Pump::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let pump = this.find_class::<crate::world::blocks::production::pump::Pump>().expect("Pump");
        stats.remove(Stat::output());
        stats.add(Stat::output(), StatValues::liquid(a.result.get().expect("result"), 60.0 * pump.pump_amount.get(), true));
        if let Some(attr) = a.attribute.get() {
            stats.add(if a.base_efficiency.get() > 0.0001 { Stat::affinities() } else { Stat::tiles() }, StatValues::blocks_attr(attr, a.floating.get(), 1.0, a.base_efficiency.get() <= 0.001));
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Pump::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<SolidPump>().expect("ClassCastException: not a SolidPump");
        a.add_bar("efficiency", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format_float("bar.pumpspeed", SolidPumpBuild::of(&*e1).last_pump.get() * 60.0, 1)),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || SolidPumpBuild::of(&*e2).warmup.get() * e2.efficiency()),
            ))
        }));
    }

}
