// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/BurstDrill.java

#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use crate::entities::effect_class::Effect;
use crate::type_::item::Item;
use crate::world::blocks::production::drill::DrillBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::production::drill::Drill;

/// `BurstDrill`
#[mindustry_attrs::loads]
pub struct BurstDrill {
    pub drill: Drill,
    pub shake: Cell<f32>,
    pub speed_curve: Cell<&'static dyn arc_core::math::interp::Interp>,
    #[load("@-top-invert")]
    pub top_invert_region: RefCell<TextureRegion>,
    #[load("@-glow")]
    pub glow_region: RefCell<TextureRegion>,
    #[load("@-arrow")]
    pub arrow_region: RefCell<TextureRegion>,
    #[load("@-arrow-blur")]
    pub arrow_blur_region: RefCell<TextureRegion>,
    pub inverted_time: Cell<f32>,
    pub arrow_spacing: Cell<f32>,
    pub arrow_offset: Cell<f32>,
    pub arrows: Cell<i32>,
    pub arrow_color: Cell<Color>,
    pub base_arrow_color: Cell<Color>,
    pub glow_color: Cell<Color>,
    pub drill_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub drill_sound_volume: Cell<f32>,
    pub drill_sound_pitch_rand: Cell<f32>,
}

impl std::ops::Deref for BurstDrill {
    type Target = Drill;

    fn deref(&self) -> &Drill {
        &self.drill
    }
}

crate::impl_content!(BurstDrill, drill, BurstDrill::VT, unlockable);
crate::impl_block!(BurstDrill, BurstDrill::BVT);

impl BurstDrill {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.BurstDrill", ..Drill::VT };
    pub const BVT: BlockVt = BlockVt {        icons: Self::icons_vt,
 build_type: Some(BurstDrillBuild::create), ..Drill::BVT };

    /// The fields and the constructor body of `BurstDrill(String name)`.
    pub fn new_part(name: &str) -> BurstDrill {
        let this = BurstDrill {
            drill: Drill::new_part(name),
            shake: Cell::new(2.0),
            speed_curve: Cell::new(&arc_core::math::interp::pow2In),
            top_invert_region: RefCell::new(Default::default()),
            glow_region: RefCell::new(Default::default()),
            arrow_region: RefCell::new(Default::default()),
            arrow_blur_region: RefCell::new(Default::default()),
            inverted_time: Cell::new(200.0),
            arrow_spacing: Cell::new(4.0),
            arrow_offset: Cell::new(0.0),
            arrows: Cell::new(3),
            arrow_color: Cell::new(Color::value_of("feb380")),
            base_arrow_color: Cell::new(Color::value_of("6e7080")),
            glow_color: Cell::new(Color::new()),
            drill_sound: RefCell::new(crate::gen_::Sounds::drillImpact()),
            drill_sound_volume: Cell::new(0.6),
            drill_sound_pitch_rand: Cell::new(0.1),
        };
        this.glow_color.set(this.arrow_color.get().cpy());
        this.hardness_drill_multiplier.set(0.0);
        this.drill_time_fn.set(BurstDrill::get_drill_time_burst);
        this.drill_effect_rnd.set(0.0);
        this.drill_effect.set(crate::content::fx::Fx::shockwave().this());
        this.ambient_sound_volume.set(0.18);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::drillCharge();
        this
    }

    /// `BurstDrill(String name)`
    pub fn new(name: &str) -> &'static BurstDrill {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl BurstDrill {
    /// `getDrillTime(Item item)`
    pub fn get_drill_time_burst(this: &Drill, item: &'static Item) -> f32 {
        this.drill_time.get() / this.drill_multipliers.borrow().get_or(&item, 1.0)
    }
}

/// `BurstDrill.BurstDrillBuild`
pub struct BurstDrillBuild {
    pub drill_build: DrillBuild,
    /// the outer block (`BurstDrill.this`)
    pub outer: &'static BurstDrill,
    pub smooth_progress: Cell<f32>,
    pub invert_time: Cell<f32>,
}

impl std::ops::Deref for BurstDrillBuild {
    type Target = DrillBuild;

    fn deref(&self) -> &DrillBuild {
        &self.drill_build
    }
}

crate::gen_::building::impl_building!(BurstDrillBuild, drill_build, BurstDrillBuild::VT);

impl BurstDrillBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        ambient_volume: |this| (DrillBuild::VT.ambient_volume)(this) * Mathf::pow(this.progress(), 4.0),
        should_consume: |this| this.items().as_ref().unwrap().total() <= this.block().item_capacity.get() - DrillBuild::of(this).dominant_items.get() && this.enabled(),
        simple_class_name: |_| "BurstDrillBuild".to_string(),
        ..DrillBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let d = &o.drill;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        DrillBuild::draw_default_cracks(this);

        Draw::rect_region(&d.top_region.borrow(), this.x(), this.y());
        if me.invert_time.get() > 0.0 && o.top_invert_region.borrow().found() {
            Draw::alpha(arc_core::math::interp::pow3Out.apply(me.invert_time.get()));
            Draw::rect_region(&o.top_invert_region.borrow(), this.x(), this.y());
            Draw::color();
        }

        let dominant = me.drill_build.dominant_item.get();
        if let Some(item) = dominant {
            if d.draw_mine_item.get() {
                Draw::color_c(&item.color.get());
                Draw::rect_region(&d.item_region.borrow(), this.x(), this.y());
                Draw::color();
            }
        }

        let fract = me.smooth_progress.get();
        Draw::color_c(&o.arrow_color.get());
        for i in 0..4 {
            for j in 0..o.arrows.get() {
                let arrow_fract = (o.arrows.get() - 1 - j) as f32;
                let a = Mathf::clamp01(fract * o.arrows.get() as f32 - arrow_fract);
                let mut v1 = arc_core::math::geom::vec2::Vec2::default();
                v1.trns((i * 90 + 45) as f32, j as f32 * o.arrow_spacing.get() + o.arrow_offset.get());

                // TODO maybe just use arrow alpha and draw gray on the base?
                Draw::z(Layer::block);
                Draw::color_lerp(&o.base_arrow_color.get(), &o.arrow_color.get(), a);
                Draw::rect_rot(&o.arrow_region.borrow(), this.x() + v1.x, this.y() + v1.y, (i * 90) as f32);

                Draw::color_c(&o.arrow_color.get());

                if o.arrow_blur_region.borrow().found() {
                    Draw::z(Layer::blockAdditive);
                    Draw::blend(Blending::additive);
                    Draw::alpha(Mathf::pow(a, 10.0));
                    Draw::rect_rot(&o.arrow_blur_region.borrow(), this.x() + v1.x, this.y() + v1.y, (i * 90) as f32);
                    Draw::blend_reset();
                }
            }
        }
        Draw::color();

        if o.glow_region.borrow().found() {
            let mut c = o.glow_color.get();
            c.a *= Mathf::pow(fract, 3.0);
            Drawf::additive(&o.glow_region.borrow(), c, this.x(), this.y());
        }
    }

    /// The fields of a new `BurstDrillBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BurstDrillBuild {
        let c: &'static dyn ContentT = outer;
        BurstDrillBuild {
            drill_build: DrillBuild::new_part(outer),
            outer: c.find_class::<BurstDrill>().expect("ClassCastException: not a BurstDrill"),
            smooth_progress: Cell::new(0.0),
            invert_time: Cell::new(0.0),
        }
    }

    /// `new BurstDrillBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BurstDrillBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BurstDrillBuild {
        this.find_class::<BurstDrillBuild>().expect("ClassCastException: not a BurstDrillBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let d = DrillBuild::of(this);
        let Some(dominant) = d.dominant_item.get() else { return };

        if me.invert_time.get() > 0.0 {
            me.invert_time.set(me.invert_time.get() - this.delta() / o.inverted_time.get());
        }

        if this.timer_index(this.block().timer_dump.get(), this.block().dump_time.get() as f32 / this.time_scale()) {
            let item = if this.items().as_ref().unwrap().has(dominant) { Some(dominant) } else { None };
            this.dump_item(item);
        }

        let drill_time = o.get_drill_time(dominant);

        me.smooth_progress.set(Mathf::lerp_delta(me.smooth_progress.get(), d.progress.get() / (drill_time - 20.0), 0.1));

        if this.items().as_ref().unwrap().total() <= this.block().item_capacity.get() - d.dominant_items.get() && d.dominant_items.get() > 0 && this.efficiency() > 0.0 {
            d.warmup.set(Mathf::approach_delta(d.warmup.get(), d.progress.get() / drill_time, 0.01));

            let speed = Mathf::lerp(1.0, o.liquid_boost_intensity.get(), this.optional_efficiency()) * this.efficiency();

            d.time_drilled.set(d.time_drilled.get() + o.speed_curve.get().apply(d.progress.get() / drill_time) * speed);
            d.last_drill_speed.set(1.0 / drill_time * speed * d.dominant_items.get() as f32);
            d.progress.set(d.progress.get() + this.delta() * speed);
        } else {
            d.warmup.set(Mathf::approach_delta(d.warmup.get(), 0.0, 0.01));
            d.last_drill_speed.set(0.0);
            return;
        }

        if d.dominant_items.get() > 0 && d.progress.get() >= drill_time && this.items().as_ref().unwrap().total() < this.block().item_capacity.get() {
            for _ in 0..d.dominant_items.get() {
                this.offload(dominant);
            }

            me.invert_time.set(1.0);
            d.progress.set(d.progress.get() % drill_time);

            if this.was_visible() {
                Effect::shake(o.shake.get(), o.shake.get(), this);
                o.drill_sound.borrow().at_volume(this.x(), this.y(), 1.0 + Mathf::range(o.drill_sound_pitch_rand.get()), o.drill_sound_volume.get());
                o.drill_effect.get().at_color(this.x() + Mathf::range(o.drill_effect_rnd.get()), this.y() + Mathf::range(o.drill_effect_rnd.get()), dominant.color.get());
            }
        }
    }
}

#[allow(unused_variables)]
impl BurstDrill {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<BurstDrill>().expect("ClassCastException: not a BurstDrill");
        (Drill::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if a.liquid_boost_intensity.get() != 1.0 {
            if let Some(cb) = a.find_consumer(|f| f.as_liquid_base().is_some() && f.consume().booster.get()).and_then(|f| f.as_liquid_base()) {
                let amount = cb.liquid_base().amount.get();
                stats.remove(Stat::booster());
                stats.add(Stat::booster(), StatValues::speed_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), amount, a.liquid_boost_intensity.get(), false, std::rc::Rc::new(move |l| cb.consumes(l))));
            }
        }
    }

}

impl BurstDrill {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BurstDrill>().expect("BurstDrill");
        vec![a.region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
