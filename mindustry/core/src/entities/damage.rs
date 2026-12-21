// port of: Mindustry-160.8/core/src/mindustry/entities/Damage.java

//! Port notes: the static scratch objects (`rect`, `vec`, the `damages` map…) are locals, except `damages` which keeps
//! its map semantics (the iteration order of an `IntFloatMap` decides the order the buildings are damaged in).

use std::rc::Rc;

use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{java_fmax, java_fmin, Mathf};
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::util::time::Time;

use crate::core::world::World;
use crate::entities::units_class::Units;
use crate::game::event_type::{Trigger, UnitBulletDestroyEvent, UnitDamageEvent};
use crate::game::team::Team;
use crate::gen_::{Buildingc, Bulletc, Healthc, Unitc};
use crate::entities::comp::bullet_comp::BulletComp;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::intersector::Intersector;
use arc_core::rt::java::{float_compare, AnyObj};
use crate::content::fx::Fx;
use crate::world::tile::Tile;
use crate::type_::status_effect::StatusEffect;
use crate::vars::Vars;

/// Utility class for damaging in an area.
pub struct Damage;

impl Damage {
    /// `applySuppression(Team team, float x, float y, float range, float reload, float maxDelay, float applyParticleChance, Position source, Color effectColor)`
    /// (the source as the data of the effect; the color is `Pal.sapBullet` by default)
    #[allow(clippy::too_many_arguments)]
    pub fn apply_suppression(team: &'static Team, x: f32, y: f32, range: f32, reload: f32, max_delay: f32, apply_particle_chance: f32, source: Option<AnyObj>, effect_color: Color) {
        let mut builds: Vec<Rc<dyn Buildingc>> = Vec::new();
        Vars::indexer().each_block(
            None,
            x,
            y,
            range,
            |build| !std::ptr::eq(build.team(), team),
            |build| {
                let prev = build.heal_suppression_time();
                build.apply_heal_suppression_color(reload + 1.0, effect_color);

                // TODO maybe should be block field instead of instanceof check
                if build.was_recently_healed(60.0 * 12.0) || build.block().suppressable.get() {
                    // add prev check so ability spam doesn't lead to particle spam (essentially, recently suppressed blocks don't get new particles)
                    if !Vars::headless() && prev - Time::get().time <= reload / 2.0 {
                        builds.push(build.clone());
                    }
                }
            },
        );

        // to prevent particle spam, the amount of particles is to remain constant (scales with number of buildings)
        let scaled_chance = apply_particle_chance / builds.len() as f32;
        for build in builds {
            if Mathf::chance(scaled_chance as f64) {
                let source = source.clone();
                Time::run(Mathf::random_f(max_delay), move || {
                    let range = build.block().size.get() as f32 * Vars::tilesize as f32 / 2.0;
                    Fx::regen_suppress_seek().at_full(build.x() + Mathf::range(range), build.y() + Mathf::range(range), 0.0, effect_color, source.clone());
                });
            }
        }
    }

    /// `createIncend(float x, float y, float range, int amount)`
    pub fn create_incend(x: f32, y: f32, range: f32, amount: i32) {
        for _ in 0..amount {
            let cx = x + Mathf::range(range);
            let cy = y + Mathf::range(range);
            let tile = Vars::world().tile_world(cx, cy);
            if let Some(tile) = tile {
                crate::entities::fires::Fires::create(Some(&tile));
            }
        }
    }

    /// `findAbsorber(Team team, float x1, float y1, float x2, float y2)`
    pub fn find_absorber(team: &'static Team, x1: f32, y1: f32, x2: f32, y2: f32) -> Option<Rc<dyn Buildingc>> {
        let mut tmp_building: Option<Rc<dyn Buildingc>> = None;
        let found = World::raycast(World::to_tile(x1), World::to_tile(y1), World::to_tile(x2), World::to_tile(y2), |x, y| {
            tmp_building = Vars::world().build(x, y);
            tmp_building.as_ref().is_some_and(|b| !std::ptr::eq(b.team(), team) && b.block().absorb_lasers.get())
        });
        if found { tmp_building } else { None }
    }

    /// Damages all entities and blocks in a radius that are enemies of the team.
    /// `damageUnits(Team team, float x, float y, float size, float damage, Boolf<Unit> predicate, Cons<Unit> acceptor)`
    pub fn damage_units(
        team: Option<&'static Team>,
        x: f32,
        y: f32,
        size: f32,
        damage: f32,
        mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool,
        mut acceptor: impl FnMut(&Rc<dyn Unitc>),
    ) {
        let mut rect = Rect::default();
        let mut hitrect = Rect::default();
        rect.set_size_xy(size * 2.0).set_center(x, y);
        let mut cons = |entity: &Rc<dyn Unitc>| {
            if !predicate(entity) || !entity.hittable() {
                return;
            }

            entity.hitbox(&mut hitrect);
            if !hitrect.overlaps(&rect) {
                return;
            }

            entity.damage(damage);
            acceptor(entity);
        };

        match team {
            Some(team) => Units::nearby_enemies_rect_obj(team, &rect, &mut cons),
            None => Units::nearby_rect_obj(&rect, &mut cons),
        }
    }

    /// Damages everything in a radius.
    /// `damage(float x, float y, float radius, float damage)`
    pub fn damage_all(x: f32, y: f32, radius: f32, damage: f32) {
        Self::damage_complete(None, x, y, radius, damage, false);
    }

    /// Damages all entities and blocks in a radius that are enemies of the team.
    /// `damage(Team team, float x, float y, float radius, float damage)`
    pub fn damage_team(team: Option<&'static Team>, x: f32, y: f32, radius: f32, damage: f32) {
        Self::damage_complete(team, x, y, radius, damage, false);
    }

    /// Damages all entities and blocks in a radius that are enemies of the team.
    /// `damage(Team team, float x, float y, float radius, float damage, boolean air, boolean ground)`
    pub fn damage_air_ground(team: Option<&'static Team>, x: f32, y: f32, radius: f32, damage: f32, air: bool, ground: bool) {
        Self::damage_full(team, x, y, radius, damage, false, air, ground);
    }

    /// `status(Team team, float x, float y, float radius, StatusEffect effect, float duration, boolean air, boolean ground)`
    #[allow(clippy::too_many_arguments)]
    pub fn status(team: Option<&'static Team>, x: f32, y: f32, radius: f32, effect: &'static StatusEffect, duration: f32, air: bool, ground: bool) {
        Self::status_chance(team, x, y, radius, effect, duration, air, ground, 1.0);
    }

    /// `status(Team team, float x, float y, float radius, StatusEffect effect, float duration, boolean air, boolean ground, float chance)`
    #[allow(clippy::too_many_arguments)]
    pub fn status_chance(team: Option<&'static Team>, x: f32, y: f32, radius: f32, effect: &'static StatusEffect, duration: f32, air: bool, ground: bool, chance: f32) {
        let mut rect = Rect::default();
        rect.set_size_xy(radius * 2.0).set_center(x, y);
        let mut cons = |entity: &Rc<dyn Unitc>| {
            if team.is_some_and(|t| std::ptr::eq(entity.team(), t)) || !entity.check_target(air, ground) || !entity.hittable() || !entity.within_xy(x, y, radius) {
                return;
            }

            if Mathf::chance(chance as f64) {
                entity.apply_duration(effect, duration);
            }
        };

        match team {
            Some(team) => Units::nearby_enemies_rect_obj(team, &rect, &mut cons),
            None => Units::nearby_rect_obj(&rect, &mut cons),
        }
    }

    /// Damages all entities and blocks in a radius that are enemies of the team.
    /// `damage(Team team, float x, float y, float radius, float damage, boolean complete)`
    pub fn damage_complete(team: Option<&'static Team>, x: f32, y: f32, radius: f32, damage: f32, complete: bool) {
        Self::damage_full(team, x, y, radius, damage, complete, true, true);
    }

    /// Damages all entities and blocks in a radius that are enemies of the team.
    /// `damage(Team team, float x, float y, float radius, float damage, boolean complete, boolean air, boolean ground)`
    #[allow(clippy::too_many_arguments)]
    pub fn damage_full(team: Option<&'static Team>, x: f32, y: f32, radius: f32, damage: f32, complete: bool, air: bool, ground: bool) {
        Self::damage_source(team, x, y, radius, damage, complete, air, ground, false, None);
    }

    /// `damage(Team team, float x, float y, float radius, float damage, boolean complete, boolean air, boolean ground, boolean scaled, Bullet source)`
    #[allow(clippy::too_many_arguments)]
    pub fn damage_source(
        team: Option<&'static Team>,
        x: f32,
        y: f32,
        radius: f32,
        damage: f32,
        complete: bool,
        air: bool,
        ground: bool,
        scaled: bool,
        source: Option<&Rc<dyn Bulletc>>,
    ) {
        Self::damage_armor(team, x, y, radius, damage, complete, air, ground, scaled, source, 1.0);
    }

    /// Damages all entities and blocks in a radius that are enemies of the team.
    /// `damage(Team team, float x, float y, float radius, float damage, boolean complete, boolean air, boolean ground, boolean scaled, Bullet source, float armorMult)`
    #[allow(clippy::too_many_arguments)]
    pub fn damage_armor(
        team: Option<&'static Team>,
        x: f32,
        y: f32,
        radius: f32,
        damage: f32,
        complete: bool,
        air: bool,
        ground: bool,
        scaled: bool,
        source: Option<&Rc<dyn Bulletc>>,
        armor_mult: f32,
    ) {
        let mut cons = |unit: &Rc<dyn Unitc>| {
            if team.is_some_and(|t| std::ptr::eq(unit.team(), t))
                || !unit.check_target(air, ground)
                || !unit.hittable()
                || !unit.within_xy(x, y, radius + if scaled { unit.hit_size_field() / 2.0 } else { 0.0 })
            {
                return;
            }

            let dead = unit.dead();
            let amount = Self::calculate_damage(
                if scaled { java_fmax(0.0, unit.dst_xy(x, y) - unit.type_().hit_size.get() / 2.0) } else { unit.dst_xy(x, y) },
                radius,
                damage,
            );
            if armor_mult != 1.0 {
                unit.damage_armor_mult(amount, armor_mult);
            } else {
                unit.damage(amount);
            }

            if let Some(source) = source {
                Events::fire(&UnitDamageEvent { unit: unit.clone(), bullet: source.clone() });
                unit.controller().hit(&**source);
                if !dead && unit.dead() {
                    Events::fire(&UnitBulletDestroyEvent { unit: unit.clone(), bullet: source.clone() });
                }
            }

            // TODO better velocity displacement
            let mut vec = Vec2::new(unit.x() - x, unit.y() - y);
            let dst = vec.len();
            vec.set_length((if radius > 0.0 { 1.0 - dst / radius } else { 1.0 }) * 2.0 / unit.mass());
            unit.vel().add(&vec);

            if complete && damage >= 9999999.0 && unit.is_player() {
                Events::fire_enum(Trigger::exclusionDeath);
            }
        };

        let mut rect = Rect::default();
        rect.set_size_xy(radius * 2.0).set_center(x, y);
        match team {
            Some(team) => Units::nearby_enemies_rect_obj(team, &rect, &mut cons),
            None => Units::nearby_rect_obj(&rect, &mut cons),
        }

        if ground {
            let building_mult = source.map_or(1.0, |s| s.type_().building_damage_multiplier.get());
            if !complete {
                Self::tile_damage_source(team, World::to_tile(x), World::to_tile(y), radius / Vars::tilesize as f32, damage * building_mult, source.cloned());
            } else {
                Self::complete_damage(team, x, y, radius, damage * building_mult);
            }
        }
    }

    /// `tileDamage(Team team, int x, int y, float baseRadius, float damage)`
    pub fn tile_damage(team: Option<&'static Team>, x: i32, y: i32, base_radius: f32, damage: f32) {
        Self::tile_damage_source(team, x, y, base_radius, damage, None);
    }

    /// `tileDamage(Team team, int tx, int ty, float baseRadius, float damage, Bullet source)`
    pub fn tile_damage_source(team: Option<&'static Team>, tx: i32, ty: i32, base_radius: f32, damage: f32, source: Option<Rc<dyn Bulletc>>) {
        Time::run(0.0, move || {
            let world = Vars::world();
            let x = Mathf::clamp_int(tx, -100, world.width() + 100);
            let y = Mathf::clamp_int(ty, -100, world.height() + 100);

            let in_ = world.build(x, y);

            // spawned inside a multiblock. this means that damage needs to be dealt directly.
            // why? because otherwise the building would absorb everything in one cell, which means much less damage than
            // a nearby explosion. this needs to be compensated
            if let Some(b) = &in_ {
                if !team.is_some_and(|t| std::ptr::eq(b.team(), t)) && b.block().size.get() > 1 && b.health() > damage {
                    // deal the damage of an entire side, to be equivalent with maximum 'standard' damage
                    let d = damage * java_fmin(b.block().size.get() as f32, base_radius * 0.4);

                    match &source {
                        Some(s) => b.damage_bullet(s, team, d),
                        None => b.damage_team(team, d),
                    }

                    // no need to continue with the explosion
                    return;
                }
            }

            // cap radius to prevent lag
            let radius = java_fmin(base_radius, 100.0);
            let rad2 = radius * radius;
            let rays = Mathf::ceil(radius * 2.0 * arc_core::math::mathf::pi);
            let spacing = std::f64::consts::PI * 2.0 / rays as f64;
            let mut damages = IntFloatMap::new();

            // raycast from each angle
            for i in 0..=rays {
                let mut dealt = 0.0f32;
                let mut start_x = x;
                let mut start_y = y;
                let end_x = x + arc_core::rt::java::d2i(arc_core::rt::fdlibm::cos(spacing * i as f64) * radius as f64);
                let end_y = y + arc_core::rt::java::d2i(arc_core::rt::fdlibm::sin(spacing * i as f64) * radius as f64);

                let x_dist = (end_x - start_x).abs();
                let y_dist = -(end_y - start_y).abs();
                let x_step = if start_x < end_x { 1 } else { -1 };
                let y_step = if start_y < end_y { 1 } else { -1 };
                let mut error = x_dist + y_dist;

                while start_x != end_x || start_y != end_y {
                    if let Some(build) = world.build(start_x, start_y) {
                        if !team.is_some_and(|t| std::ptr::eq(build.team(), t)) {
                            // damage dealt at circle edge
                            let edge_scale = 0.6f32;
                            let mult = (1.0 - (Mathf::dst2(start_x as f32, start_y as f32, x as f32, y as f32) / rad2) + edge_scale) / (1.0 + edge_scale);
                            let next = damage * mult - dealt;

                            // register damage dealt
                            let p = Point2::pack(start_x, start_y);
                            let old = damages.get(p);
                            damages.put(p, java_fmax(old, next));

                            // register as hit
                            dealt += build.health();

                            if next - dealt <= 0.0 {
                                break;
                            }
                        }
                    }

                    if 2 * error - y_dist > x_dist - 2 * error {
                        error += y_dist;
                        start_x += x_step;
                    } else {
                        error += x_dist;
                        start_y += y_step;
                    }
                }
            }

            // apply damage
            for (key, value) in damages.entries() {
                let cx = Point2::x_of(key) as i32;
                let cy = Point2::y_of(key) as i32;
                if let Some(build) = world.build(cx, cy) {
                    match &source {
                        Some(s) => build.damage_bullet(s, team, *value),
                        None => build.damage_team(team, *value),
                    }
                }
            }
        });
    }

    /// `completeDamage(Team team, float x, float y, float radius, float damage)` (private)
    fn complete_damage(team: Option<&'static Team>, x: f32, y: f32, radius: f32, damage: f32) {
        let ts = Vars::tilesize as f32;
        let trad = arc_core::rt::java::f2i(radius / ts);
        for dx in -trad..=trad {
            for dy in -trad..=trad {
                let tile = Vars::world().tile(Mathf::round(x / ts) + dx, Mathf::round(y / ts) + dy);
                if let Some(tile) = tile {
                    if let Some(build) = tile.build() {
                        if team.is_none_or(|t| !std::ptr::eq(t, tile.team())) && dx * dx + dy * dy <= trad * trad {
                            build.damage_team(team, damage);
                        }
                    }
                }
            }
        }
    }

    /// `calculateDamage(float dist, float radius, float damage)` (private)
    fn calculate_damage(dist: f32, radius: f32, damage: f32) -> f32 {
        let falloff = 0.4f32;
        let scaled = if radius <= 0.00001 { 1.0 } else { Mathf::lerp(1.0 - dist / radius, 1.0, falloff) };
        damage * scaled
    }

    /// @return resulting armor calculated based off of damage
    /// `applyArmor(float damage, float armor)`
    pub fn apply_armor(damage: f32, armor: f32) -> f32 {
        java_fmax(damage - armor, Vars::minArmorDamage * damage)
    }
}

/// `Damage.Collided`
struct Collided {
    x: f32,
    y: f32,
    target: CollidedTarget,
}

enum CollidedTarget {
    Unit(Rc<dyn Unitc>),
    Building(Rc<dyn Buildingc>),
}

impl Damage {
    /// `dynamicExplosion(float x, float y, float flammability, float explosiveness, float power, float radius, boolean damage)`
    pub fn dynamic_explosion(x: f32, y: f32, flammability: f32, explosiveness: f32, power: f32, radius: f32, damage: bool) {
        Self::dynamic_explosion_base_shake(x, y, flammability, explosiveness, power, radius, damage, true, None, crate::content::fx::Fx::dynamic_explosion().this(), 3.0);
    }

    /// `dynamicExplosion(float x, float y, float flammability, float explosiveness, float power, float radius, boolean damage, Effect explosionFx, float baseShake)`
    #[allow(clippy::too_many_arguments)]
    pub fn dynamic_explosion_fx_shake(x: f32, y: f32, flammability: f32, explosiveness: f32, power: f32, radius: f32, damage: bool, explosion_fx: &'static dyn crate::entities::effect_class::EffectT, base_shake: f32) {
        Self::dynamic_explosion_base_shake(x, y, flammability, explosiveness, power, radius, damage, true, None, explosion_fx, base_shake);
    }

    /// `dynamicExplosion(float x, float y, float flammability, float explosiveness, float power, float radius, boolean damage, boolean fire, Team ignoreTeam, Effect explosionFx, float baseShake)`
    #[allow(clippy::too_many_arguments)]
    pub fn dynamic_explosion_base_shake(
        x: f32,
        y: f32,
        flammability: f32,
        explosiveness: f32,
        power: f32,
        radius: f32,
        damage: bool,
        fire: bool,
        ignore_team: Option<&'static Team>,
        explosion_fx: &'static dyn crate::entities::effect_class::EffectT,
        base_shake: f32,
    ) {
        use crate::content::bullets::Bullets;
        use crate::content::fx::Fx;
        use crate::entities::lightning::Lightning;

        if damage {
            let mut i = 0;
            while (i as f32) < Mathf::clamp(power / 700.0, 0.0, 8.0) {
                let length = 5 + Mathf::clamp_int((Mathf::pow(power, 0.98) / 500.0) as i32, 1, 18);
                Time::run(i as f32 * 0.8 + Mathf::random_f(4.0), move || {
                    Lightning::create(Team::derelict(), crate::graphics::pal::Pal::power, 3.0 + Mathf::pow(power, 0.35), x, y, Mathf::random_f(360.0), length + Mathf::range_int(2))
                });
                i += 1;
            }

            if fire {
                let mut i = 0;
                while (i as f32) < Mathf::clamp(flammability / 4.0, 0.0, 30.0) {
                    Time::run(i as f32 / 2.0, move || {
                        crate::gen_::call::Call::create_bullet(
                            Some(Bullets::fireball()),
                            Some(Team::derelict()),
                            x,
                            y,
                            Mathf::random_f(360.0),
                            Bullets::fireball().damage.get(),
                            1.0,
                            1.0,
                        )
                    });
                    i += 1;
                }
            }

            let waves = if explosiveness <= 2.0 { 0 } else { Mathf::clamp_int((explosiveness / 11.0) as i32, 1, 25) };
            let damage_per_wave = explosiveness / 2.0;

            for i in 0..waves {
                let f = i;
                Time::run(i as f32 * 2.0, move || {
                    let shields = ignore_team.map(|t| crate::vars::Vars::indexer().get_enemy(t, crate::world::meta::block_flag::BlockFlag::shield));
                    let absorbed = shields.as_ref().is_some_and(|s| s.size() > 0 && s.iter().any(|b| b.as_explosion_shield().is_some_and(|sh| sh.absorb_explosion(x, y, damage_per_wave))));
                    if !absorbed {
                        Damage::damage_complete(ignore_team, x, y, Mathf::clamp(radius + explosiveness, 0.0, 50.0) * ((f as f32 + 1.0) / waves as f32), damage_per_wave, false);
                    }

                    Fx::block_explosion_smoke().at(x + Mathf::range(radius), y + Mathf::range(radius));
                });
            }
        }

        if explosiveness > 15.0 {
            crate::content::fx::Fx::shockwave().at(x, y);
        }

        if explosiveness > 30.0 {
            crate::content::fx::Fx::big_shockwave().at(x, y);
        }

        let shake = java_fmin(explosiveness / 4.0 + base_shake, 9.0);
        crate::entities::effect_class::Effect::shake_xy(shake, shake, x, y);
        explosion_fx.at_rot(x, y, radius / 8.0);
    }

    /// `findLength(Bullet b, float length, boolean laser, int pierceCap)`
    pub fn find_length(b: &Rc<dyn Bulletc>, mut length: f32, laser: bool, pierce_cap: i32) -> f32 {
        if pierce_cap > 0 {
            length = Self::find_pierce_length_laser(b, pierce_cap, laser, length);
        } else if laser {
            length = Self::find_laser_length(b, length);
        }

        length
    }

    /// `findLaserLength(Bullet b, float length)`
    pub fn find_laser_length(b: &Rc<dyn Bulletc>, length: f32) -> f32 {
        let mut vec = Vec2::default();
        vec.trns_exact(b.rotation(), length);

        let mut furthest: Option<Rc<Tile>> = None;
        let team = b.team();

        let found = World::raycast(b.tile_x(), b.tile_y(), World::to_tile(b.x() + vec.x), World::to_tile(b.y() + vec.y), |x, y| {
            furthest = Vars::world().tile(x, y);
            furthest.as_ref().is_some_and(|f| !std::ptr::eq(f.team(), team) && f.build().is_some_and(|bd| bd.absorb_lasers()))
        });

        match (found, furthest) {
            (true, Some(f)) => java_fmax(6.0, Mathf::dst(b.x(), b.y(), f.worldx(), f.worldy())),
            _ => length,
        }
    }

    /// `findPierceLength(Bullet b, int pierceCap, float length)`
    pub fn find_pierce_length(b: &Rc<dyn Bulletc>, pierce_cap: i32, length: f32) -> f32 {
        Self::find_pierce_length_laser(b, pierce_cap, b.type_().laser_absorb.get(), length)
    }

    /// `findPierceLength(Bullet b, int pierceCap, boolean laser, float length)`
    pub fn find_pierce_length_laser(b: &Rc<dyn Bulletc>, pierce_cap: i32, laser: bool, length: f32) -> f32 {
        let mut vec = Vec2::default();
        vec.trns_exact(b.rotation(), length);
        let mut rect = Rect::default();
        rect.set_position(b.x(), b.y()).set_size(vec.x, vec.y).normalize().grow(3.0);

        let mut max_dst = f32::INFINITY;
        let mut distances: Vec<f32> = Vec::new();
        let ty = b.type_();
        let team = b.team();
        let tilesize = Vars::tilesize as f32;

        if ty.collides_ground.get() && ty.collides_tiles.get() {
            World::raycast(b.tile_x(), b.tile_y(), World::to_tile(b.x() + vec.x), World::to_tile(b.y() + vec.y), |x, y| {
                // add distance to list so it can be processed
                let build = Vars::world().build(x, y);

                if let Some(build) = build {
                    if !std::ptr::eq(build.team(), team) && build.collide(b) && BulletComp::check_under_build(&**b, &build, x as f32 * tilesize, y as f32 * tilesize) {
                        distances.push(Mathf::dst(b.x(), b.y(), build.x(), build.y()));

                        if laser && build.absorb_lasers() {
                            max_dst = java_fmin(max_dst, Mathf::dst(b.x(), b.y(), build.x(), build.y()));
                            return true;
                        }
                    }
                }

                false
            });
        }

        let mut hitrect = Rect::default();
        Units::nearby_enemies_rect_obj(team, &rect, &mut |u| {
            u.hitbox(&mut hitrect);

            if u.check_target(ty.collides_air.get(), ty.collides_ground.get())
                && u.hittable()
                && Intersector::intersect_segment_rectangle(b.x(), b.y(), b.x() + vec.x, b.y() + vec.y, &hitrect)
            {
                distances.push(Mathf::dst(u.x(), u.y(), b.x(), b.y()));
            }
        });

        distances.sort_by(|a, b| float_compare(*a, *b).cmp(&0));

        // return either the length when not enough things were pierced,
        // or the last pierced object if there were enough blockages
        java_fmin(if (distances.len() as i32) < pierce_cap || pierce_cap <= 0 { length } else { java_fmax(6.0, distances[(pierce_cap - 1) as usize]) }, max_dst)
    }

    /// Collides a bullet with blocks in a laser, taking into account absorption blocks. Resulting length is stored in the bullet's fdata.
    /// `collideLaser(Bullet b, float length, boolean large, boolean laser, int pierceCap)`
    pub fn collide_laser(b: &Rc<dyn Bulletc>, length: f32, large: bool, laser: bool, pierce_cap: i32) -> f32 {
        let result_length = Self::find_pierce_length_laser(b, pierce_cap, laser, length);

        Self::collide_line_cap(b, b.team(), b.x(), b.y(), b.rotation(), result_length, large, laser, pierce_cap);

        b.set_fdata(result_length);

        result_length
    }

    /// `collideLine(Bullet hitter, Team team, float x, float y, float angle, float length)`
    pub fn collide_line(hitter: &Rc<dyn Bulletc>, team: &'static Team, x: f32, y: f32, angle: f32, length: f32) {
        Self::collide_line_large(hitter, team, x, y, angle, length, false);
    }

    /// Damages entities in a line. Only enemies of the specified team are damaged.
    /// `collideLine(Bullet hitter, Team team, float x, float y, float angle, float length, boolean large)`
    pub fn collide_line_large(hitter: &Rc<dyn Bulletc>, team: &'static Team, x: f32, y: f32, angle: f32, length: f32, large: bool) {
        Self::collide_line_laser(hitter, team, x, y, angle, length, large, true);
    }

    /// `collideLine(Bullet hitter, Team team, float x, float y, float angle, float length, boolean large, boolean laser)`
    #[allow(clippy::too_many_arguments)]
    pub fn collide_line_laser(hitter: &Rc<dyn Bulletc>, team: &'static Team, x: f32, y: f32, angle: f32, length: f32, large: bool, laser: bool) {
        Self::collide_line_cap(hitter, team, x, y, angle, length, large, laser, -1);
    }

    /// Damages entities in a line. Only enemies of the specified team are damaged.
    /// `collideLine(Bullet hitter, Team team, float x, float y, float angle, float length, boolean large, boolean laser, int pierceCap)`
    #[allow(clippy::too_many_arguments)]
    pub fn collide_line_cap(hitter: &Rc<dyn Bulletc>, team: &'static Team, x: f32, y: f32, angle: f32, length: f32, large: bool, laser: bool, pierce_cap: i32) {
        let length = Self::find_length(hitter, length, laser, pierce_cap);
        hitter.set_fdata(length);

        let mut collided_blocks = arc_core::struct_::int_set::IntSet::new();
        let mut vec = Vec2::default();
        vec.trns_exact(angle, length);
        let ty = hitter.type_();
        let tilesize = Vars::tilesize as f32;
        let mut collided: Vec<Collided> = Vec::new();

        let mut seg1 = Vec2::default();
        let mut seg2 = Vec2::default();
        if ty.collides_ground.get() && ty.collides_tiles.get() {
            seg1.set_xy(x, y);
            seg2.set(&seg1).add(&vec);
            World::raycast_each_no_diagonal_world(x, y, seg2.x, seg2.y, |cx, cy| {
                let tile = Vars::world().build(cx, cy);
                let collide = match &tile {
                    Some(tile) => {
                        tile.collide(hitter)
                            && BulletComp::check_under_build(&**hitter, tile, cx as f32 * tilesize, cy as f32 * tilesize)
                            && ((!std::ptr::eq(tile.team(), team) && tile.collide(hitter)) || ty.test_collision(hitter, tile))
                            && collided_blocks.add(tile.pos())
                    }
                    None => false,
                };
                if collide {
                    let tile = tile.unwrap();
                    collided.push(Collided { x: cx as f32 * tilesize, y: cy as f32 * tilesize, target: CollidedTarget::Building(tile) });

                    for p in arc_core::math::geom::geometry::d4.iter() {
                        let other = Vars::world().tile(p.x + cx, p.y + cy);
                        if let Some(other) = other {
                            let mut r1 = Rect::default();
                            if large || Intersector::intersect_segment_rectangle_v(&seg1, &seg2, other.get_bounds(&mut r1)) {
                                if let Some(build) = other.build() {
                                    if BulletComp::check_under_build(&**hitter, &build, cx as f32 * tilesize, cy as f32 * tilesize) && collided_blocks.add(build.pos()) {
                                        collided.push(Collided { x: (p.x as f32 + cx as f32 * tilesize), y: (p.y + cy) as f32 * tilesize, target: CollidedTarget::Building(build) });
                                    }
                                }
                            }
                        }
                    }
                }
                false
            });
        }

        let expand = 3.0;

        let mut rect = Rect::default();
        rect.set_position(x, y).set_size(vec.x, vec.y).normalize().grow(expand * 2.0);
        let x2 = vec.x + x;
        let y2 = vec.y + y;

        let mut hitrect = Rect::default();
        Units::nearby_enemies_rect_obj(team, &rect, &mut |u| {
            if u.check_target(ty.collides_air.get(), ty.collides_ground.get()) && u.hittable() {
                u.hitbox(&mut hitrect);

                let v = Geometry::raycast_rect(x, y, x2, y2, hitrect.grow(expand * 2.0));

                if let Some(v) = v {
                    collided.push(Collided { x: v.x, y: v.y, target: CollidedTarget::Unit(u.clone()) });
                }
            }
        });

        let mut collide_count = 0;
        collided.sort_by(|a, b| float_compare(Mathf::dst2(hitter.x(), hitter.y(), a.x, a.y), Mathf::dst2(hitter.x(), hitter.y(), b.x, b.y)).cmp(&0));
        for c in &collided {
            if hitter.damage() > 0.0 && (pierce_cap <= 0 || collide_count < pierce_cap) {
                match &c.target {
                    CollidedTarget::Unit(u) => {
                        u.collision(&**hitter, c.x, c.y);
                        hitter.collision(&**u, c.x, c.y);
                        collide_count += 1;
                    }
                    CollidedTarget::Building(tile) => {
                        let health = tile.health();

                        if !std::ptr::eq(tile.team(), team) && tile.collide(hitter) {
                            tile.collision(hitter);
                            ty.hit_xy(hitter, c.x, c.y);
                            collide_count += 1;
                        }

                        // try to heal the tile
                        if ty.test_collision(hitter, tile) {
                            ty.hit_tile(hitter, tile, c.x, c.y, health, false);
                        }
                    }
                }
            }
        }
    }

    /// Damages entities on a point. Only enemies of the specified team are damaged.
    /// `collidePoint(Bullet hitter, Team team, Effect effect, float x, float y)`
    pub fn collide_point(hitter: &Rc<dyn Bulletc>, team: &'static Team, _effect: &dyn crate::entities::effect_class::EffectT, x: f32, y: f32) {
        let ty = hitter.type_();
        if ty.collides_ground.get() {
            let build = Vars::world().build(World::to_tile(x), World::to_tile(y));

            if let Some(build) = build {
                if hitter.damage() > 0.0 {
                    let health = build.health();

                    if !std::ptr::eq(build.team(), team) && build.collide(hitter) {
                        build.collision(hitter);
                        ty.hit_xy(hitter, x, y);
                    }

                    // try to heal the tile
                    if ty.test_collision(hitter, &build) {
                        ty.hit_tile(hitter, &build, x, y, health, false);
                    }
                }
            }
        }

        let mut rect = Rect::default();
        rect.set_centered(x, y, 1.0);
        Units::nearby_enemies_rect_obj(team, &rect, &mut |u| {
            if u.check_target(ty.collides_air.get(), ty.collides_ground.get()) && u.hittable() {
                u.collision(&**hitter, x, y);
                hitter.collision(&**u, x, y);
            }
        });
    }

    /// Casts forward in a line.
    /// @return the first encountered object.
    /// `linecast(Bullet hitter, float x, float y, float angle, float length)`
    pub fn linecast(hitter: &Rc<dyn Bulletc>, x: f32, y: f32, angle: f32, length: f32) -> Option<Rc<dyn Healthc>> {
        let mut vec = Vec2::default();
        vec.trns(angle, length);

        let mut tmp_building: Option<Rc<dyn Buildingc>> = None;
        let team = hitter.team();
        let ty = hitter.type_();

        if ty.collides_ground.get() {
            World::raycast_each_world(x, y, x + vec.x, y + vec.y, |cx, cy| {
                let tile = Vars::world().build(cx, cy);
                if let Some(tile) = tile {
                    if !std::ptr::eq(tile.team(), team) {
                        tmp_building = Some(tile);
                        return true;
                    }
                }
                false
            });
        }

        let mut rect = Rect::default();
        rect.set_position(x, y).set_size(vec.x, vec.y);
        let x2 = vec.x + x;
        let y2 = vec.y + y;

        if rect.width < 0.0 {
            rect.x += rect.width;
            rect.width *= -1.0;
        }

        if rect.height < 0.0 {
            rect.y += rect.height;
            rect.height *= -1.0;
        }

        let expand = 3.0;

        rect.y -= expand;
        rect.x -= expand;
        rect.width += expand * 2.0;
        rect.height += expand * 2.0;

        let mut tmp_unit: Option<Rc<dyn Unitc>> = None;
        let mut hitrect = Rect::default();

        Units::nearby_enemies_rect_obj(team, &rect, &mut |e| {
            if tmp_unit.as_ref().is_some_and(|t| Mathf::dst2(e.x(), e.y(), x, y) > Mathf::dst2(t.x(), t.y(), x, y)) || !e.check_target(ty.collides_air.get(), ty.collides_ground.get()) || !e.targetable(team) {
                return;
            }

            e.hitbox(&mut hitrect);
            let other = &mut hitrect;
            other.y -= expand;
            other.x -= expand;
            other.width += expand * 2.0;
            other.height += expand * 2.0;

            let v = Geometry::raycast_rect(x, y, x2, y2, other);

            if v.is_some() {
                tmp_unit = Some(e.clone());
            }
        });

        if let (Some(b), Some(u)) = (&tmp_building, &tmp_unit) {
            if Mathf::dst2(x, y, b.x(), b.y()) <= Mathf::dst2(x, y, u.x(), u.y()) {
                return Some(b.clone() as Rc<dyn Healthc>);
            }
        } else if let Some(b) = tmp_building {
            return Some(b as Rc<dyn Healthc>);
        }

        tmp_unit.map(|u| u as Rc<dyn Healthc>)
    }
}
