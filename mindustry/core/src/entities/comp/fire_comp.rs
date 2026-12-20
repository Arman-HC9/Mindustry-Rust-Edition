// port of: Mindustry-160.8/core/src/mindustry/entities/comp/FireComp.java

// Java's `genInterface = false` (no accessors in `Firec`) is not kept: the generated trait has the accessors.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::math::geom::geometry::d4;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::fx::Fx;
use crate::content::status_effects::StatusEffects;
use crate::entities::damage::Damage;
use crate::entities::fires::Fires;
use crate::entities::puddles::Puddles;
use crate::game::team::Team;
use crate::gen_::*;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::vars::Vars;
use crate::world::meta::attribute::Attribute;
use crate::world::tile::Tile;

const FRAMES: i32 = 40;
const DURATION: i32 = 90;
const SPREAD_DELAY: f32 = 22.0;
const FIREBALL_DELAY: f32 = 40.0;
const TICKS_PER_FRAME: f32 = DURATION as f32 / FRAMES as f32;
const WARMUP_DURATION: f32 = 20.0;
const DAMAGE_DELAY: f32 = 40.0;
const TILE_DAMAGE: f32 = 1.8;
const UNIT_DAMAGE: f32 = 3.0;

#[implements(Timedc, Posc, Syncc, Drawc)]
#[entity_def(Firec; pooled = true)]
#[component(base = true)]
pub struct FireComp {
    tile: Option<Rc<Tile>>,
    #[transient]
    puddle_flammability: f32,
    #[transient]
    #[init(Mathf::random_f(40.0))]
    damage_timer: f32,
    #[transient]
    #[init(Mathf::random_f(22.0))]
    spread_timer: f32,
    #[transient]
    #[init(Mathf::random_f(40.0))]
    fireball_timer: f32,
    #[transient]
    warmup: f32,
    #[transient]
    #[init(Mathf::random_int(39) as f32)]
    animation: f32,
}

impl FireComp {
    pub const frames: i32 = FRAMES;
    pub const duration: i32 = DURATION;

    /// `update()`
    pub fn update<E: Firec + ?Sized>(this: &E) {
        let d = Time::get().delta;
        this.set_animation(this.animation() + d / TICKS_PER_FRAME);
        this.set_warmup(this.warmup() + d);
        this.set_animation(this.animation() % FRAMES as f32);

        if !Vars::headless() {
            Vars::control().sound.loop_pos(&crate::gen_::Sounds::loopFire(), this.as_posc().expect("Posc"), 0.07);
        }

        // faster updates -> disappears more quickly
        let speed_multiplier = 1.0 + java_fmax(Vars::state().env_attrs.get(Attribute::water()) * 10.0, 0.0);
        this.set_time(Mathf::clamp(this.time() + d * speed_multiplier, 0.0, this.lifetime()));

        if Vars::net().client() {
            return;
        }

        let Some(tile) = this.tile() else {
            this.remove();
            return;
        };
        if this.time() >= this.lifetime() || this.lifetime().is_nan() {
            this.remove();
            return;
        }

        let entity = tile.build();
        let damage = entity.is_some();
        let flammability = tile.get_flammability() + this.puddle_flammability();

        if !damage && flammability <= 0.0 {
            this.set_time(this.time() + d * 8.0);
        }

        if damage {
            this.set_lifetime(this.lifetime() + Mathf::clamp(flammability / 8.0, 0.0, 0.6) * d);
        }

        if flammability > 1.0 {
            this.set_spread_timer(this.spread_timer() + d * Mathf::clamp(flammability / 5.0, 0.3, 2.0));
            if this.spread_timer() >= SPREAD_DELAY {
                this.set_spread_timer(0.0);
                let p = d4[Mathf::random_int(3) as usize];
                let other = Vars::world().tile(tile.x.get() as i32 + p.x, tile.y.get() as i32 + p.y);
                Fires::create(other.as_ref());
            }
        }

        if flammability > 0.0 {
            this.set_fireball_timer(this.fireball_timer() + d * Mathf::clamp(flammability / 10.0, 0.0, 0.5));
            if this.fireball_timer() >= FIREBALL_DELAY {
                this.set_fireball_timer(0.0);
                crate::content::bullets::Bullets::fireball().create_net(Team::derelict(), this.x(), this.y(), Mathf::random_f(360.0), -1.0, 1.0, 1.0);
            }
        }

        // apply damage to nearby units & building
        this.set_damage_timer(this.damage_timer() + d);
        if this.damage_timer() >= DAMAGE_DELAY {
            this.set_damage_timer(0.0);
            let p = Puddles::get(Some(&tile));
            this.set_puddle_flammability(p.map_or(0.0, |p| p.get_flammability() / 3.0));

            if let Some(entity) = &entity {
                entity.damage(TILE_DAMAGE);
            }

            Damage::damage_units(
                None,
                tile.worldx(),
                tile.worldy(),
                Vars::tilesize as f32,
                UNIT_DAMAGE,
                |unit| !unit.is_flying() && !unit.is_immune(StatusEffects::burning()),
                |unit| unit.apply_duration(StatusEffects::burning(), 60.0 * 5.0),
            );
        }
    }

    /// `draw()`
    pub fn draw<E: Firec + ?Sized>(this: &E) {
        let regions = Self::regions();
        if regions.borrow()[0].is_none() {
            for (i, r) in regions.borrow_mut().iter_mut().enumerate() {
                *r = Some(Core::atlas().find(&format!("fire{i}")));
            }
        }

        Draw::color_rgba(1.0, 1.0, 1.0, Mathf::clamp(this.warmup() / WARMUP_DURATION, 0.0, 1.0));
        Draw::z(Layer::effect);
        let region = regions.borrow()[(this.animation() as i32).min(FRAMES - 1) as usize].clone().unwrap();
        Draw::rect_region(&region, this.x() + Mathf::random_seed_range_sym(this.y() as i32 as i64, 2.0), this.y() + Mathf::random_seed_range_sym(this.x() as i32 as i64, 2.0));
        Draw::reset();

        Drawf::light(this.x(), this.y(), 50.0 + Mathf::absin_time(5.0, 5.0), &Pal::lightFlame, 0.6 * Mathf::clamp(this.warmup() / WARMUP_DURATION, 0.0, 1.0));
    }

    /// `regions`
    pub fn regions() -> &'static std::cell::RefCell<Vec<Option<arc_core::graphics::g2d::texture_region::TextureRegion>>> {
        thread_local! {
            static REGIONS: &'static std::cell::RefCell<Vec<Option<arc_core::graphics::g2d::texture_region::TextureRegion>>> = Box::leak(Box::new(std::cell::RefCell::new(vec![None; FRAMES as usize])));
        }
        REGIONS.with(|r| *r)
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: Firec + ?Sized>(_this: &E) -> f32 {
        25.0
    }

    /// `remove()`
    pub fn remove<E: Firec + ?Sized>(this: &E) {
        Fx::fire_remove().at_rot(this.x(), this.y(), this.animation());
        Fires::remove(this.tile().as_ref());
    }

    /// `afterRead()`
    pub fn after_read<E: Firec + ?Sized>(this: &E) {
        if let Some(me) = this.rc_firec() {
            Fires::register(&me);
        }
    }

    /// `afterSync()`
    pub fn after_sync<E: Firec + ?Sized>(this: &E) {
        if let Some(me) = this.rc_firec() {
            Fires::register(&me);
        }
    }
}
