// port of: Mindustry-160.8/core/src/mindustry/entities/comp/PuddleComp.java

use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::math::geom::geometry::d4;
use arc_core::math::geom::vector::Vector;
use crate::graphics::layer::Layer;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::{java_fmin, Mathf};
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::entities::fires::Fires;
use crate::entities::puddles::Puddles;
use crate::entities::units_class::Units;
use crate::gen_::*;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::tile::Tile;

#[implements(Posc, Drawc, Syncc)]
#[entity_def(Puddlec; pooled = true)]
#[component(base = true)]
pub struct PuddleComp {
    #[transient]
    accepting: f32,
    #[transient]
    update_time: f32,
    #[transient]
    #[init(Time::get().time + Mathf::random_f(40.0))]
    last_ripple: f32,
    #[transient]
    #[init(Mathf::random_f(50.0))]
    effect_time: f32,
    amount: f32,
    tile: Option<Rc<Tile>>,
    liquid: Option<&'static dyn LiquidT>,
}

impl PuddleComp {
    /// `getFlammability()`
    pub fn get_flammability<E: Puddlec + ?Sized>(this: &E) -> f32 {
        this.liquid().unwrap_or_else(|| panic!("NullPointerException: Puddle.liquid")).flammability.get() * this.amount()
    }

    /// `update()`
    pub fn update<E: Puddlec + ?Sized>(this: &E) {
        let (Some(liquid), Some(tile)) = (this.liquid(), this.tile()) else {
            this.remove();
            return;
        };
        let d = Time::get().delta;
        let max_liquid = Puddles::maxLiquid;

        let add_speed = if this.accepting() > 0.0 { 3.0 } else { 0.0 };

        this.set_amount(this.amount() - d * (1.0 - liquid.viscosity.get()) / (5.0 + add_speed));
        this.set_amount(this.amount() + this.accepting());
        this.set_amount(java_fmin(this.amount(), max_liquid));
        this.set_accepting(0.0);

        if this.amount() >= max_liquid / 1.5 {
            let deposited = java_fmin((this.amount() - max_liquid / 1.5) / 4.0, 0.3 * d);
            let mut targets = 0;
            for point in d4.iter() {
                let other = Vars::world().tile(tile.x.get() as i32 + point.x, tile.y.get() as i32 + point.y);
                if let Some(other) = other {
                    let is_air = std::ptr::addr_eq(other.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT);
                    if is_air || liquid.move_through_blocks.get() {
                        targets += 1;
                        Puddles::deposit_initial(Some(&other), &tile, liquid, deposited, false);
                    }
                }
            }
            this.set_amount(this.amount() - deposited * targets as f32);
        }

        if liquid.cap_puddles.get() {
            this.set_amount(Mathf::clamp(this.amount(), 0.0, max_liquid));
        }

        if this.amount() <= 0.0 {
            this.remove();
            return;
        }

        let me = this.rc_puddlec();
        let registered = Puddles::get(Some(&tile));
        let same = match (&registered, &me) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        if !same && this.added() {
            // force removal without pool free
            if let Some(e) = this.rc_entityc() {
                Groups::all().remove(&e);
            }
            if let Some(d) = this.rc_drawc() {
                Groups::draw().remove(&d);
            }
            this.set_added(false);
            return;
        }

        // effects-only code
        if this.amount() >= max_liquid / 2.0 && this.update_time() <= 0.0 {
            let mut rect = Rect::default();
            rect.set_size_xy(Mathf::clamp(this.amount() / (max_liquid / 1.5), 0.0, 1.0) * 10.0).set_center(this.x(), this.y());
            let mut rect2 = Rect::default();
            Units::nearby_rect_obj(&rect, &mut |unit| {
                if unit.is_grounded() && !unit.type_().hovering.get() {
                    unit.hitbox(&mut rect2);
                    if rect.overlaps(&rect2) {
                        if let Some(effect) = liquid.effect.get() {
                            unit.apply_duration(effect, 60.0 * 2.0);
                        }
                        if unit.vel().len2() > 0.1 * 0.1 {
                            crate::content::fx::Fx::ripple().at_full(unit.x(), unit.y(), unit.type_().ripple_scale.get(), liquid.color.get(), None);
                        }
                    }
                }
            });

            if liquid.temperature.get() > 0.7 && tile.build().is_some() && Mathf::chance(0.5) {
                Fires::create(Some(&tile));
            }

            this.set_update_time(40.0);

            if let (Some(build), Some(me)) = (tile.build(), &me) {
                build.puddle_on(me);
            }
        }

        if !Vars::headless() && !std::ptr::addr_eq(liquid.particle_effect.get() as *const dyn crate::entities::effect_class::EffectT, crate::content::fx::Fx::none() as *const _ as *const dyn crate::entities::effect_class::EffectT) {
            this.set_effect_time(this.effect_time() + d);
            if this.effect_time() >= liquid.particle_spacing.get() {
                let size = Mathf::clamp(this.amount() / (max_liquid / 1.5), 0.0, 1.0) * 4.0;
                liquid.particle_effect.get().at(this.x() + Mathf::range(size), this.y() + Mathf::range(size));
                this.set_effect_time(0.0);
            }
        }

        this.set_update_time(this.update_time() - d);

        if let Some(me) = &me {
            liquid.update_puddle(me);
        }
    }

    /// `draw()`
    pub fn draw<E: Puddlec + ?Sized>(this: &E) {
        Draw::z(Layer::debris - 1.0);

        if let (Some(liquid), Some(me)) = (this.liquid(), this.rc_puddlec()) {
            liquid.draw_puddle(&me);
        }
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: Puddlec + ?Sized>(_this: &E) -> f32 {
        // high for light drawing
        50.0
    }

    /// `remove()`
    pub fn remove<E: Puddlec + ?Sized>(this: &E) {
        Puddles::remove(this.tile().as_ref());
    }

    /// `afterRead()`
    pub fn after_read<E: Puddlec + ?Sized>(this: &E) {
        if let Some(me) = this.rc_puddlec() {
            Puddles::register(&me);
        }
    }

    /// `afterSync()`
    pub fn after_sync<E: Puddlec + ?Sized>(this: &E) {
        if this.liquid().is_some() {
            if let Some(me) = this.rc_puddlec() {
                Puddles::register(&me);
            }
        }
    }
}
