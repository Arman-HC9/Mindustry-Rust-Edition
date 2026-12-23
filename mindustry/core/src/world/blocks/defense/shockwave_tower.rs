// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/ShockwaveTower.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::logic::l_access::LAccess;
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::entities::effect_class::Effect;
use crate::game::event_type::Trigger;
use crate::gen_::{Bulletc, Groups};
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ShockwaveTower`
#[mindustry_attrs::loads]
pub struct ShockwaveTower {
    pub block: Block,
    pub timer_check: Cell<i32>,
    pub range: Cell<f32>,
    pub reload: Cell<f32>,
    pub bullet_damage: Cell<f32>,
    pub falloff_count: Cell<f32>,
    pub shake: Cell<f32>,
    pub check_interval: Cell<f32>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub wave_color: Cell<Color>,
    pub heat_color: Cell<Color>,
    pub shape_color: Cell<Color>,
    pub cooldown_multiplier: Cell<f32>,
    pub hit_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub wave_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub shape_rotate_speed: Cell<f32>,
    pub shape_radius: Cell<f32>,
    pub shape_sides: Cell<i32>,
    #[load("@-heat")]
    pub heat_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for ShockwaveTower {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ShockwaveTower, block, ShockwaveTower::VT, unlockable);
crate::impl_block!(ShockwaveTower, ShockwaveTower::BVT);

impl ShockwaveTower {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.ShockwaveTower", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
 build_type: Some(ShockwaveTowerBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `ShockwaveTower(String name)`.
    pub fn new_part(name: &str) -> ShockwaveTower {
        let this = ShockwaveTower {
            block: Block::new_part(name),
            timer_check: Cell::new(0),
            range: Cell::new(110.0),
            reload: Cell::new(60.0 * 1.5),
            bullet_damage: Cell::new(160.0),
            falloff_count: Cell::new(20.0),
            shake: Cell::new(2.0),
            check_interval: Cell::new(8.0),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shockwaveTower()),
            wave_color: Cell::new(crate::graphics::pal::Pal::accent),
            heat_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            shape_color: Cell::new(Color::value_of("f29c83")),
            cooldown_multiplier: Cell::new(1.0),
            hit_effect: Cell::new(crate::content::fx::Fx::hit_squares_color().this()),
            wave_effect: Cell::new(crate::content::fx::Fx::point_shockwave().this()),
            shape_rotate_speed: Cell::new(1.0),
            shape_radius: Cell::new(6.0),
            shape_sides: Cell::new(4),
            heat_region: RefCell::new(Default::default()),
        };
        this.timer_check.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.update.set(true);
        this.solid.set(true);
        this
    }

    /// `ShockwaveTower(String name)`
    pub fn new(name: &str) -> &'static ShockwaveTower {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ShockwaveTower.ShockwaveTowerBuild`
pub struct ShockwaveTowerBuild {
    pub building: Building,
    /// the outer block (`ShockwaveTower.this`)
    pub outer: &'static ShockwaveTower,
    pub reload_counter: Cell<f32>,
    pub heat: Cell<f32>,
    pub targets: RefCell<Vec<Rc<dyn Bulletc>>>,
}

impl std::ops::Deref for ShockwaveTowerBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ShockwaveTowerBuild, building, ShockwaveTowerBuild::VT);

impl ShockwaveTowerBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        update_tile: Self::update_tile,
        sense: Self::sense,
        warmup: |this| Self::of(this).heat.get(),
        should_consume: |this| Self::of(this).reload_counter.get() < Self::of(this).outer.reload.get(),
        simple_class_name: |_| "ShockwaveTowerBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        (Building::VT.draw)(this);
        Drawf::additive_alpha_rotation_layer(&o.heat_region.borrow(), o.heat_color.get(), me.heat.get(), this.x(), this.y(), 0.0, Layer::blockAdditive);

        Draw::z(Layer::effect);
        Draw::color_lerp(&o.shape_color.get(), &o.wave_color.get(), Mathf::pow(me.heat.get(), 2.0));
        Fill::poly_rot(this.x(), this.y(), o.shape_sides.get(), o.shape_radius.get() * this.potential_efficiency(), Time::get().time * o.shape_rotate_speed.get());
        Draw::color();
    }

    /// The fields of a new `ShockwaveTowerBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ShockwaveTowerBuild {
        let c: &'static dyn ContentT = outer;
        ShockwaveTowerBuild {
            building: Building::new_part(),
            outer: c.find_class::<ShockwaveTower>().expect("ClassCastException: not a ShockwaveTower"),
            reload_counter: Cell::new(Mathf::random_f(c.find_class::<ShockwaveTower>().expect("block").reload.get())),
            heat: Cell::new(0.0),
            targets: RefCell::new(Vec::new()),
        }
    }

    /// `new ShockwaveTowerBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ShockwaveTowerBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ShockwaveTowerBuild {
        this.find_class::<ShockwaveTowerBuild>().expect("ClassCastException: not a ShockwaveTowerBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;

        if this.potential_efficiency() > 0.0 && {
            me.reload_counter.set(me.reload_counter.get() + this.edelta());
            me.reload_counter.get() >= o.reload.get()
        } && this.timer_index(o.timer_check.get(), o.check_interval.get()) {
            let (x, y, range) = (this.x(), this.y(), o.range.get());
            let mut targets: Vec<Rc<dyn Bulletc>> = Vec::new();
            let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(x - range, y - range, range * 2.0, range * 2.0).iter().cloned().collect();
            for b in found {
                if !std::ptr::eq(b.team(), this.team()) && b.type_().hittable.get() && b.within_xy(x, y, range + 1.0) {
                    targets.push(b);
                }
            }

            if !targets.is_empty() {
                me.heat.set(1.0);
                me.reload_counter.set(0.0);
                o.wave_effect.get().at_rot_color(x, y, range, o.wave_color.get());
                o.shoot_sound.borrow().at_volume(x, y, 1.0 + Mathf::range(0.15), 1.0);
                Effect::shake(o.shake.get(), o.shake.get(), this);

                // takes damage equal to damage of bullet, up to a falloff count
                let wave_damage = o.bullet_damage.get().min(o.bullet_damage.get() * o.falloff_count.get() / targets.len() as f32);

                for target in targets.iter() {
                    if target.damage() > wave_damage {
                        target.set_damage(target.damage() - wave_damage);
                    } else {
                        target.remove();
                    }

                    o.hit_effect.get().at_color(target.x(), target.y(), o.wave_color.get());
                }

                if std::ptr::eq(this.team(), Vars::state().rules.default_team) {
                    Events::fire_enum(Trigger::shockwaveTowerUse);
                }
            }
            *me.targets.borrow_mut() = targets;
        }

        me.heat.set(Mathf::clamp01(me.heat.get() - Time::get().delta / o.reload.get() * o.cooldown_multiplier.get()));
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        match sensor {
            LAccess::progress => (me.reload_counter.get() / me.outer.reload.get()) as f64,
            LAccess::heat => me.heat.get() as f64,
            _ => (Building::VT.sense)(this, sensor),
        }
    }
}

impl ShockwaveTower {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ShockwaveTower>().expect("ClassCastException: not a ShockwaveTower");
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.range.get(), this_.wave_color.get());
    }

}

#[allow(unused_variables)]
impl ShockwaveTower {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ShockwaveTower>().expect("ClassCastException: not a ShockwaveTower");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_float_unit(Stat::damage(), a.bullet_damage.get(), StatUnit::none());
        stats.add_float_unit(Stat::range(), a.range.get() / ts, StatUnit::blocks());
        stats.add_float_unit(Stat::reload(), 60.0 / a.reload.get(), StatUnit::perSecond());
    }

}

#[allow(unused_variables, unused_imports)]
impl ShockwaveTowerBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::dash_circle(x, y, me.outer.range.get(), me.outer.wave_color.get());
    }
}
