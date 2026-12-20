// port of: Mindustry-160.8/core/src/mindustry/entities/comp/CrawlComp.java

use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::rt::fdlibm;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::content::blocks::Blocks;
use crate::entities::entity_collisions::{EntityCollisions, SolidPred};
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;

#[implements(Posc, Rotc, Hitboxc, Unitc)]
#[component]
pub struct CrawlComp {
    #[transient]
    last_deep_floor: Option<&'static Floor>,
    #[transient]
    #[init(1.0)]
    last_crawl_slowdown: f32,
    #[transient]
    segment_rot: f32,
    #[transient]
    #[init(arc_core::math::mathf::Mathf::random_f(100.0))]
    crawl_time: f32,
}

impl CrawlComp {
    /// `solidity()`
    #[replace]
    pub fn solidity<E: Unitc + ?Sized>(this: &E) -> Option<SolidPred> {
        if this.ignore_solids() { None } else { Some(Rc::new(EntityCollisions::legs_solid)) }
    }

    /// `floorSpeedMultiplier()`
    #[replace]
    pub fn floor_speed_multiplier<E: Unitc + Crawlc + ?Sized>(this: &E) -> f32 {
        let on = if this.is_flying() { Floor::of_block(Blocks::air()) } else { this.floor_on() };
        // TODO take into account extra blocks
        let base = if on.is_deep() { 0.45f32 } else { on.speed_multiplier.get() };
        (fdlibm::pow(base as f64, this.type_().floor_multiplier.get() as f64) as f32) * this.speed_multiplier() * this.last_crawl_slowdown()
    }

    /// `add()`
    pub fn add<E: Unitc + Crawlc + ?Sized>(this: &E) {
        // reset segment rotation on add
        this.set_segment_rot(this.rotation());
    }

    /// `drownFloor()`
    #[replace]
    pub fn drown_floor<E: Crawlc + ?Sized>(this: &E) -> Option<&'static Floor> {
        this.last_deep_floor()
    }

    /// `update()`
    pub fn update<E: Unitc + Crawlc + ?Sized>(this: &E) {
        let ty = this.type_();
        if this.moving() {
            let d = Time::get().delta;
            this.set_segment_rot(Angles::move_toward(this.segment_rot(), this.rotation(), ty.segment_rot_speed.get() * d));

            let ts = Vars::tilesize;
            let radius = arc_core::rt::java::f2i(java_fmax(0.0, this.hit_size_field() / ts as f32 * 2.0));
            let (mut count, mut solids, mut deeps) = (0, 0, 0);
            this.set_last_deep_floor(None);
            let team = this.team();

            // calculate tiles under this unit, and apply slowdown + particle effects
            for cx in -radius..=radius {
                for cy in -radius..=radius {
                    if cx * cx + cy * cy <= radius {
                        count += 1;
                        let t = Vars::world().tile_world(this.x() + (cx * ts) as f32, this.y() + (cy * ts) as f32);
                        match t {
                            Some(t) => {
                                if t.solid() {
                                    solids += 1;
                                }

                                if t.floor().is_deep() {
                                    deeps += 1;
                                    this.set_last_deep_floor(Some(t.floor()));
                                }

                                // TODO area damage to units
                                if let Some(build) = t.build() {
                                    if !std::ptr::eq(build.team(), team) {
                                        build.damage_team(Some(team), ty.crush_damage.get() * d * Vars::state().rules.unit_damage(team));
                                    }
                                }

                                if Mathf::chance_delta(0.025) {
                                    crate::content::fx::Fx::crawl_dust().at_rot_color(t.worldx(), t.worldy(), 0.0, t.get_floor_color());
                                }
                            }
                            None => solids += 1,
                        }
                    }
                }
            }

            // when most blocks under this unit cannot be drowned in, do not drown
            if (deeps as f32) / (count as f32) < 0.75 {
                this.set_last_deep_floor(None);
            }

            this.set_last_crawl_slowdown(Mathf::lerp_delta(
                1.0,
                ty.crawl_slowdown.get(),
                Mathf::clamp(solids as f32 / count as f32 / ty.crawl_slowdown_frac.get(), 0.0, 1.0),
            ));
        }
        this.set_segment_rot(Angles::clamp_range(this.segment_rot(), this.rotation(), ty.segment_max_rot.get()));
        this.set_crawl_time(this.crawl_time() + this.delta_len());
    }
}
