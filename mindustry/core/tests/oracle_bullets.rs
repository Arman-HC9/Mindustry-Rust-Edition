//! Oracle for Bullets.load() and the default values of every bullet class (golden: oracle/golden/BulletsOracle.txt;
//! field lists generated from it): the primitive and Color fields of each class of a bullet type's hierarchy.
use arc_core::graphics::color::Color;
use arc_core::rt::java::float_to_string;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentT;
use mindustry::ctype::content_type::ContentType;
use mindustry::entities::bullet::bullet_type::BulletType;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/BulletsOracle.txt");

trait JStr {
    fn js(&self) -> String;
}
impl JStr for f32 {
    fn js(&self) -> String {
        float_to_string(*self)
    }
}
impl JStr for i32 {
    fn js(&self) -> String {
        self.to_string()
    }
}
impl JStr for bool {
    fn js(&self) -> String {
        self.to_string()
    }
}
impl JStr for Color {
    fn js(&self) -> String {
        self.to_string()
    }
}

fn dump(c: &dyn ContentT, out: &mut Vec<String>) {
        if let Some(p) = c.find_class::<mindustry::entities::bullet::bullet_type::BulletType>() {
            out.push(format!("BulletType.lifetime {}", p.lifetime.get().js()));
            out.push(format!("BulletType.lifeScaleRandMin {}", p.life_scale_rand_min.get().js()));
            out.push(format!("BulletType.lifeScaleRandMax {}", p.life_scale_rand_max.get().js()));
            out.push(format!("BulletType.speed {}", p.speed.get().js()));
            out.push(format!("BulletType.velocityScaleRandMin {}", p.velocity_scale_rand_min.get().js()));
            out.push(format!("BulletType.velocityScaleRandMax {}", p.velocity_scale_rand_max.get().js()));
            out.push(format!("BulletType.damage {}", p.damage.get().js()));
            out.push(format!("BulletType.hitSize {}", p.hit_size.get().js()));
            out.push(format!("BulletType.drawSize {}", p.draw_size.get().js()));
            out.push(format!("BulletType.angleOffset {}", p.angle_offset.get().js()));
            out.push(format!("BulletType.randomAngleOffset {}", p.random_angle_offset.get().js()));
            out.push(format!("BulletType.drag {}", p.drag.get().js()));
            out.push(format!("BulletType.accel {}", p.accel.get().js()));
            out.push(format!("BulletType.pierce {}", p.pierce.get().js()));
            out.push(format!("BulletType.pierceBuilding {}", p.pierce_building.get().js()));
            out.push(format!("BulletType.pierceCap {}", p.pierce_cap.get().js()));
            out.push(format!("BulletType.pierceDamageFactor {}", p.pierce_damage_factor.get().js()));
            out.push(format!("BulletType.maxDamageFraction {}", p.max_damage_fraction.get().js()));
            out.push(format!("BulletType.removeAfterPierce {}", p.remove_after_pierce.get().js()));
            out.push(format!("BulletType.laserAbsorb {}", p.laser_absorb.get().js()));
            out.push(format!("BulletType.laserBullet {}", p.laser_bullet.get().js()));
            out.push(format!("BulletType.optimalLifeFract {}", p.optimal_life_fract.get().js()));
            out.push(format!("BulletType.layer {}", p.layer.get().js()));
            out.push(format!("BulletType.hitSoundPitch {}", p.hit_sound_pitch.get().js()));
            out.push(format!("BulletType.hitSoundPitchRange {}", p.hit_sound_pitch_range.get().js()));
            out.push(format!("BulletType.hitSoundVolume {}", p.hit_sound_volume.get().js()));
            out.push(format!("BulletType.inaccuracy {}", p.inaccuracy.get().js()));
            out.push(format!("BulletType.ammoMultiplier {}", p.ammo_multiplier.get().js()));
            out.push(format!("BulletType.reloadMultiplier {}", p.reload_multiplier.get().js()));
            out.push(format!("BulletType.buildingDamageMultiplier {}", p.building_damage_multiplier.get().js()));
            out.push(format!("BulletType.shieldDamageMultiplier {}", p.shield_damage_multiplier.get().js()));
            out.push(format!("BulletType.recoil {}", p.recoil.get().js()));
            out.push(format!("BulletType.killShooter {}", p.kill_shooter.get().js()));
            out.push(format!("BulletType.instantDisappear {}", p.instant_disappear.get().js()));
            out.push(format!("BulletType.splashDamage {}", p.splash_damage.get().js()));
            out.push(format!("BulletType.scaledSplashDamage {}", p.scaled_splash_damage.get().js()));
            out.push(format!("BulletType.knockback {}", p.knockback.get().js()));
            out.push(format!("BulletType.impact {}", p.impact.get().js()));
            out.push(format!("BulletType.statusDuration {}", p.status_duration.get().js()));
            out.push(format!("BulletType.statusChance {}", p.status_chance.get().js()));
            out.push(format!("BulletType.targetBlocks {}", p.target_blocks.get().js()));
            out.push(format!("BulletType.targetMissiles {}", p.target_missiles.get().js()));
            out.push(format!("BulletType.collidesTiles {}", p.collides_tiles.get().js()));
            out.push(format!("BulletType.collidesTeam {}", p.collides_team.get().js()));
            out.push(format!("BulletType.collidesAir {}", p.collides_air.get().js()));
            out.push(format!("BulletType.collidesGround {}", p.collides_ground.get().js()));
            out.push(format!("BulletType.collides {}", p.collides.get().js()));
            out.push(format!("BulletType.collideFloor {}", p.collide_floor.get().js()));
            out.push(format!("BulletType.collideTerrain {}", p.collide_terrain.get().js()));
            out.push(format!("BulletType.keepVelocity {}", p.keep_velocity.get().js()));
            out.push(format!("BulletType.scaleKeepVelocity {}", p.scale_keep_velocity.get().js()));
            out.push(format!("BulletType.scaleLife {}", p.scale_life.get().js()));
            out.push(format!("BulletType.hittable {}", p.hittable.get().js()));
            out.push(format!("BulletType.reflectable {}", p.reflectable.get().js()));
            out.push(format!("BulletType.absorbable {}", p.absorbable.get().js()));
            out.push(format!("BulletType.ignoreSpawnAngle {}", p.ignore_spawn_angle.get().js()));
            out.push(format!("BulletType.createChance {}", p.create_chance.get().js()));
            out.push(format!("BulletType.maxRange {}", p.max_range.get().js()));
            out.push(format!("BulletType.rangeOverride {}", p.range_override.get().js()));
            out.push(format!("BulletType.rangeChange {}", p.range_change.get().js()));
            out.push(format!("BulletType.extraRangeMargin {}", p.extra_range_margin.get().js()));
            out.push(format!("BulletType.range {}", p.range.get().js()));
            out.push(format!("BulletType.minRangeChange {}", p.min_range_change.get().js()));
            out.push(format!("BulletType.healPercent {}", p.heal_percent.get().js()));
            out.push(format!("BulletType.healAmount {}", p.heal_amount.get().js()));
            out.push(format!("BulletType.healSoundVolume {}", p.heal_sound_volume.get().js()));
            out.push(format!("BulletType.lifesteal {}", p.lifesteal.get().js()));
            out.push(format!("BulletType.makeFire {}", p.make_fire.get().js()));
            out.push(format!("BulletType.hitUnder {}", p.hit_under.get().js()));
            out.push(format!("BulletType.despawnHit {}", p.despawn_hit.get().js()));
            out.push(format!("BulletType.fragOnHit {}", p.frag_on_hit.get().js()));
            out.push(format!("BulletType.fragOnDespawn {}", p.frag_on_despawn.get().js()));
            out.push(format!("BulletType.fragOnAbsorb {}", p.frag_on_absorb.get().js()));
            out.push(format!("BulletType.pierceArmor {}", p.pierce_armor.get().js()));
            out.push(format!("BulletType.armorMultiplier {}", p.armor_multiplier.get().js()));
            out.push(format!("BulletType.blockArmorMultiplier {}", p.block_armor_multiplier.get().js()));
            out.push(format!("BulletType.sticky {}", p.sticky.get().js()));
            out.push(format!("BulletType.stickyExtraLifetime {}", p.sticky_extra_lifetime.get().js()));
            out.push(format!("BulletType.setDefaults {}", p.set_defaults.get().js()));
            out.push(format!("BulletType.hitShake {}", p.hit_shake.get().js()));
            out.push(format!("BulletType.despawnShake {}", p.despawn_shake.get().js()));
            out.push(format!("BulletType.delayFrags {}", p.delay_frags.get().js()));
            out.push(format!("BulletType.fragRandomSpread {}", p.frag_random_spread.get().js()));
            out.push(format!("BulletType.fragSpread {}", p.frag_spread.get().js()));
            out.push(format!("BulletType.fragAngle {}", p.frag_angle.get().js()));
            out.push(format!("BulletType.fragBullets {}", p.frag_bullets.get().js()));
            out.push(format!("BulletType.fragVelocityMin {}", p.frag_velocity_min.get().js()));
            out.push(format!("BulletType.fragVelocityMax {}", p.frag_velocity_max.get().js()));
            out.push(format!("BulletType.fragLifeMin {}", p.frag_life_min.get().js()));
            out.push(format!("BulletType.fragLifeMax {}", p.frag_life_max.get().js()));
            out.push(format!("BulletType.fragOffsetMin {}", p.frag_offset_min.get().js()));
            out.push(format!("BulletType.fragOffsetMax {}", p.frag_offset_max.get().js()));
            out.push(format!("BulletType.pierceFragCap {}", p.pierce_frag_cap.get().js()));
            out.push(format!("BulletType.bulletInterval {}", p.bullet_interval.get().js()));
            out.push(format!("BulletType.intervalBullets {}", p.interval_bullets.get().js()));
            out.push(format!("BulletType.intervalRandomSpread {}", p.interval_random_spread.get().js()));
            out.push(format!("BulletType.intervalSpread {}", p.interval_spread.get().js()));
            out.push(format!("BulletType.intervalAngle {}", p.interval_angle.get().js()));
            out.push(format!("BulletType.intervalDelay {}", p.interval_delay.get().js()));
            out.push(format!("BulletType.underwater {}", p.underwater.get().js()));
            out.push(format!("BulletType.hitColor {}", p.hit_color.get().js()));
            out.push(format!("BulletType.healColor {}", p.heal_color.get().js()));
            out.push(format!("BulletType.showStats {}", p.show_stats.get().js()));
            out.push(format!("BulletType.spawnBulletRandomSpread {}", p.spawn_bullet_random_spread.get().js()));
            out.push(format!("BulletType.despawnUnitChance {}", p.despawn_unit_chance.get().js()));
            out.push(format!("BulletType.despawnUnitCount {}", p.despawn_unit_count.get().js()));
            out.push(format!("BulletType.despawnUnitRadius {}", p.despawn_unit_radius.get().js()));
            out.push(format!("BulletType.faceOutwards {}", p.face_outwards.get().js()));
            out.push(format!("BulletType.trailColor {}", p.trail_color.get().js()));
            out.push(format!("BulletType.trailChance {}", p.trail_chance.get().js()));
            out.push(format!("BulletType.trailInterval {}", p.trail_interval.get().js()));
            out.push(format!("BulletType.trailMinVelocity {}", p.trail_min_velocity.get().js()));
            out.push(format!("BulletType.trailSpread {}", p.trail_spread.get().js()));
            out.push(format!("BulletType.trailParam {}", p.trail_param.get().js()));
            out.push(format!("BulletType.trailRotation {}", p.trail_rotation.get().js()));
            out.push(format!("BulletType.trailLength {}", p.trail_length.get().js()));
            out.push(format!("BulletType.trailWidth {}", p.trail_width.get().js()));
            out.push(format!("BulletType.trailSinMag {}", p.trail_sin_mag.get().js()));
            out.push(format!("BulletType.trailSinScl {}", p.trail_sin_scl.get().js()));
            out.push(format!("BulletType.circleShooter {}", p.circle_shooter.get().js()));
            out.push(format!("BulletType.circleShooterRadius {}", p.circle_shooter_radius.get().js()));
            out.push(format!("BulletType.circleShooterRadiusSmooth {}", p.circle_shooter_radius_smooth.get().js()));
            out.push(format!("BulletType.circleShooterRotateSpeed {}", p.circle_shooter_rotate_speed.get().js()));
            out.push(format!("BulletType.splashDamageRadius {}", p.splash_damage_radius.get().js()));
            out.push(format!("BulletType.splashDamagePierce {}", p.splash_damage_pierce.get().js()));
            out.push(format!("BulletType.incendAmount {}", p.incend_amount.get().js()));
            out.push(format!("BulletType.incendSpread {}", p.incend_spread.get().js()));
            out.push(format!("BulletType.incendChance {}", p.incend_chance.get().js()));
            out.push(format!("BulletType.homingPower {}", p.homing_power.get().js()));
            out.push(format!("BulletType.homingRange {}", p.homing_range.get().js()));
            out.push(format!("BulletType.homingDelay {}", p.homing_delay.get().js()));
            out.push(format!("BulletType.followAimSpeed {}", p.follow_aim_speed.get().js()));
            out.push(format!("BulletType.suppressionRange {}", p.suppression_range.get().js()));
            out.push(format!("BulletType.suppressionDuration {}", p.suppression_duration.get().js()));
            out.push(format!("BulletType.suppressionEffectChance {}", p.suppression_effect_chance.get().js()));
            out.push(format!("BulletType.suppressColor {}", p.suppress_color.get().js()));
            out.push(format!("BulletType.lightningColor {}", p.lightning_color.get().js()));
            out.push(format!("BulletType.lightning {}", p.lightning.get().js()));
            out.push(format!("BulletType.lightningLength {}", p.lightning_length.get().js()));
            out.push(format!("BulletType.lightningLengthRand {}", p.lightning_length_rand.get().js()));
            out.push(format!("BulletType.lightningDamage {}", p.lightning_damage.get().js()));
            out.push(format!("BulletType.lightningCone {}", p.lightning_cone.get().js()));
            out.push(format!("BulletType.lightningAngle {}", p.lightning_angle.get().js()));
            out.push(format!("BulletType.weaveScale {}", p.weave_scale.get().js()));
            out.push(format!("BulletType.weaveMag {}", p.weave_mag.get().js()));
            out.push(format!("BulletType.weaveRandom {}", p.weave_random.get().js()));
            out.push(format!("BulletType.rotateSpeed {}", p.rotate_speed.get().js()));
            out.push(format!("BulletType.puddles {}", p.puddles.get().js()));
            out.push(format!("BulletType.puddleRange {}", p.puddle_range.get().js()));
            out.push(format!("BulletType.puddleAmount {}", p.puddle_amount.get().js()));
            out.push(format!("BulletType.displayAmmoMultiplier {}", p.display_ammo_multiplier.get().js()));
            out.push(format!("BulletType.statLiquidConsumed {}", p.stat_liquid_consumed.get().js()));
            out.push(format!("BulletType.lightRadius {}", p.light_radius.get().js()));
            out.push(format!("BulletType.lightOpacity {}", p.light_opacity.get().js()));
            out.push(format!("BulletType.lightColor {}", p.light_color.get().js()));
            out.push(format!("BulletType.cachedDps {}", p.cached_dps.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::basic_bullet_type::BasicBulletType>() {
            out.push(format!("BasicBulletType.backColor {}", p.back_color.get().js()));
            out.push(format!("BasicBulletType.frontColor {}", p.front_color.get().js()));
            out.push(format!("BasicBulletType.mixColorFrom {}", p.mix_color_from.get().js()));
            out.push(format!("BasicBulletType.mixColorTo {}", p.mix_color_to.get().js()));
            out.push(format!("BasicBulletType.width {}", p.width.get().js()));
            out.push(format!("BasicBulletType.height {}", p.height.get().js()));
            out.push(format!("BasicBulletType.shrinkX {}", p.shrink_x.get().js()));
            out.push(format!("BasicBulletType.shrinkY {}", p.shrink_y.get().js()));
            out.push(format!("BasicBulletType.spin {}", p.spin.get().js()));
            out.push(format!("BasicBulletType.rotationOffset {}", p.rotation_offset.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::continuous_bullet_type::ContinuousBulletType>() {
            out.push(format!("ContinuousBulletType.length {}", p.length.get().js()));
            out.push(format!("ContinuousBulletType.shake {}", p.shake.get().js()));
            out.push(format!("ContinuousBulletType.damageInterval {}", p.damage_interval.get().js()));
            out.push(format!("ContinuousBulletType.largeHit {}", p.large_hit.get().js()));
            out.push(format!("ContinuousBulletType.continuous {}", p.continuous.get().js()));
            out.push(format!("ContinuousBulletType.timescaleDamage {}", p.timescale_damage.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::fire_bullet_type::FireBulletType>() {
            out.push(format!("FireBulletType.colorFrom {}", p.color_from.get().js()));
            out.push(format!("FireBulletType.colorMid {}", p.color_mid.get().js()));
            out.push(format!("FireBulletType.colorTo {}", p.color_to.get().js()));
            out.push(format!("FireBulletType.radius {}", p.radius.get().js()));
            out.push(format!("FireBulletType.velMin {}", p.vel_min.get().js()));
            out.push(format!("FireBulletType.velMax {}", p.vel_max.get().js()));
            out.push(format!("FireBulletType.fireTrailChance {}", p.fire_trail_chance.get().js()));
            out.push(format!("FireBulletType.fireEffectChance {}", p.fire_effect_chance.get().js()));
            out.push(format!("FireBulletType.fireEffectChance2 {}", p.fire_effect_chance2.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::laser_bullet_type::LaserBulletType>() {
            out.push(format!("LaserBulletType.length {}", p.length.get().js()));
            out.push(format!("LaserBulletType.width {}", p.width.get().js()));
            out.push(format!("LaserBulletType.lengthFalloff {}", p.length_falloff.get().js()));
            out.push(format!("LaserBulletType.sideLength {}", p.side_length.get().js()));
            out.push(format!("LaserBulletType.sideWidth {}", p.side_width.get().js()));
            out.push(format!("LaserBulletType.sideAngle {}", p.side_angle.get().js()));
            out.push(format!("LaserBulletType.lightningSpacing {}", p.lightning_spacing.get().js()));
            out.push(format!("LaserBulletType.lightningDelay {}", p.lightning_delay.get().js()));
            out.push(format!("LaserBulletType.lightningAngleRand {}", p.lightning_angle_rand.get().js()));
            out.push(format!("LaserBulletType.largeHit {}", p.large_hit.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::liquid_bullet_type::LiquidBulletType>() {
            out.push(format!("LiquidBulletType.puddleSize {}", p.puddle_size.get().js()));
            out.push(format!("LiquidBulletType.orbSize {}", p.orb_size.get().js()));
            out.push(format!("LiquidBulletType.boilTime {}", p.boil_time.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::multi_bullet_type::MultiBulletType>() {
            out.push(format!("MultiBulletType.repeat {}", p.repeat.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::point_bullet_type::PointBulletType>() {
            out.push(format!("PointBulletType.trailSpacing {}", p.trail_spacing.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::point_laser_bullet_type::PointLaserBulletType>() {
            out.push(format!("PointLaserBulletType.color {}", p.color.get().js()));
            out.push(format!("PointLaserBulletType.beamEffectInterval {}", p.beam_effect_interval.get().js()));
            out.push(format!("PointLaserBulletType.beamEffectSize {}", p.beam_effect_size.get().js()));
            out.push(format!("PointLaserBulletType.oscScl {}", p.osc_scl.get().js()));
            out.push(format!("PointLaserBulletType.oscMag {}", p.osc_mag.get().js()));
            out.push(format!("PointLaserBulletType.damageInterval {}", p.damage_interval.get().js()));
            out.push(format!("PointLaserBulletType.shake {}", p.shake.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::rail_bullet_type::RailBulletType>() {
            out.push(format!("RailBulletType.length {}", p.length.get().js()));
            out.push(format!("RailBulletType.pointEffectSpace {}", p.point_effect_space.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::sap_bullet_type::SapBulletType>() {
            out.push(format!("SapBulletType.length {}", p.length.get().js()));
            out.push(format!("SapBulletType.lengthRand {}", p.length_rand.get().js()));
            out.push(format!("SapBulletType.sapStrength {}", p.sap_strength.get().js()));
            out.push(format!("SapBulletType.color {}", p.color.get().js()));
            out.push(format!("SapBulletType.width {}", p.width.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::shrapnel_bullet_type::ShrapnelBulletType>() {
            out.push(format!("ShrapnelBulletType.length {}", p.length.get().js()));
            out.push(format!("ShrapnelBulletType.width {}", p.width.get().js()));
            out.push(format!("ShrapnelBulletType.fromColor {}", p.from_color.get().js()));
            out.push(format!("ShrapnelBulletType.toColor {}", p.to_color.get().js()));
            out.push(format!("ShrapnelBulletType.hitLarge {}", p.hit_large.get().js()));
            out.push(format!("ShrapnelBulletType.serrations {}", p.serrations.get().js()));
            out.push(format!("ShrapnelBulletType.serrationLenScl {}", p.serration_len_scl.get().js()));
            out.push(format!("ShrapnelBulletType.serrationWidth {}", p.serration_width.get().js()));
            out.push(format!("ShrapnelBulletType.serrationSpacing {}", p.serration_spacing.get().js()));
            out.push(format!("ShrapnelBulletType.serrationSpaceOffset {}", p.serration_space_offset.get().js()));
            out.push(format!("ShrapnelBulletType.serrationFadeOffset {}", p.serration_fade_offset.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::space_liquid_bullet_type::SpaceLiquidBulletType>() {
            out.push(format!("SpaceLiquidBulletType.orbSize {}", p.orb_size.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::artillery_bullet_type::ArtilleryBulletType>() {
            out.push(format!("ArtilleryBulletType.trailMult {}", p.trail_mult.get().js()));
            out.push(format!("ArtilleryBulletType.trailSize {}", p.trail_size.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::continuous_flame_bullet_type::ContinuousFlameBulletType>() {
            out.push(format!("ContinuousFlameBulletType.lightStroke {}", p.light_stroke.get().js()));
            out.push(format!("ContinuousFlameBulletType.width {}", p.width.get().js()));
            out.push(format!("ContinuousFlameBulletType.oscScl {}", p.osc_scl.get().js()));
            out.push(format!("ContinuousFlameBulletType.oscMag {}", p.osc_mag.get().js()));
            out.push(format!("ContinuousFlameBulletType.divisions {}", p.divisions.get().js()));
            out.push(format!("ContinuousFlameBulletType.drawFlare {}", p.draw_flare.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareColor {}", p.flare_color.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareWidth {}", p.flare_width.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareInnerScl {}", p.flare_inner_scl.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareLength {}", p.flare_length.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareInnerLenScl {}", p.flare_inner_len_scl.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareLayer {}", p.flare_layer.get().js()));
            out.push(format!("ContinuousFlameBulletType.flareRotSpeed {}", p.flare_rot_speed.get().js()));
            out.push(format!("ContinuousFlameBulletType.rotateFlare {}", p.rotate_flare.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::continuous_laser_bullet_type::ContinuousLaserBulletType>() {
            out.push(format!("ContinuousLaserBulletType.fadeTime {}", p.fade_time.get().js()));
            out.push(format!("ContinuousLaserBulletType.lightStroke {}", p.light_stroke.get().js()));
            out.push(format!("ContinuousLaserBulletType.divisions {}", p.divisions.get().js()));
            out.push(format!("ContinuousLaserBulletType.strokeFrom {}", p.stroke_from.get().js()));
            out.push(format!("ContinuousLaserBulletType.strokeTo {}", p.stroke_to.get().js()));
            out.push(format!("ContinuousLaserBulletType.pointyScaling {}", p.pointy_scaling.get().js()));
            out.push(format!("ContinuousLaserBulletType.backLength {}", p.back_length.get().js()));
            out.push(format!("ContinuousLaserBulletType.frontLength {}", p.front_length.get().js()));
            out.push(format!("ContinuousLaserBulletType.width {}", p.width.get().js()));
            out.push(format!("ContinuousLaserBulletType.oscScl {}", p.osc_scl.get().js()));
            out.push(format!("ContinuousLaserBulletType.oscMag {}", p.osc_mag.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::emp_bullet_type::EmpBulletType>() {
            out.push(format!("EmpBulletType.radius {}", p.radius.get().js()));
            out.push(format!("EmpBulletType.timeIncrease {}", p.time_increase.get().js()));
            out.push(format!("EmpBulletType.timeDuration {}", p.time_duration.get().js()));
            out.push(format!("EmpBulletType.powerDamageScl {}", p.power_damage_scl.get().js()));
            out.push(format!("EmpBulletType.powerSclDecrease {}", p.power_scl_decrease.get().js()));
            out.push(format!("EmpBulletType.hitUnits {}", p.hit_units.get().js()));
            out.push(format!("EmpBulletType.unitDamageScl {}", p.unit_damage_scl.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::flak_bullet_type::FlakBulletType>() {
            out.push(format!("FlakBulletType.explodeRange {}", p.explode_range.get().js()));
            out.push(format!("FlakBulletType.explodeDelay {}", p.explode_delay.get().js()));
            out.push(format!("FlakBulletType.flakDelay {}", p.flak_delay.get().js()));
            out.push(format!("FlakBulletType.flakInterval {}", p.flak_interval.get().js()));
        }
        if let Some(p) = c.find_class::<mindustry::entities::bullet::laser_bolt_bullet_type::LaserBoltBulletType>() {
            out.push(format!("LaserBoltBulletType.width {}", p.width.get().js()));
            out.push(format!("LaserBoltBulletType.height {}", p.height.get().js()));
        }
}

#[test]
fn oracle_bullets() {
    Vars::set_content(ContentLoader::new());
    Items::load();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    let mut out = Vec::new();
    let all: Vec<&'static dyn ContentT> = Vars::content().get_by(ContentType::bullet).clone();
    for c in all {
        let b = BulletType::of(c);
        out.push(format!("# {} {} status={}", c.id.get(), c.vt().class_name.rsplit('.').next().unwrap(), b.status.get().map_or("null".into(), |s| s.name.clone())));
        dump(c, &mut out);
    }
    let classes: Vec<(&str, &'static dyn ContentT)> = vec![
        ("ArtilleryBulletType", mindustry::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new()),
        ("BasicBulletType", mindustry::entities::bullet::basic_bullet_type::BasicBulletType::new()),
        ("BombBulletType", mindustry::entities::bullet::bomb_bullet_type::BombBulletType::new()),
        ("ContinuousBulletType", mindustry::entities::bullet::continuous_bullet_type::ContinuousBulletType::new()),
        ("ContinuousFlameBulletType", mindustry::entities::bullet::continuous_flame_bullet_type::ContinuousFlameBulletType::new()),
        ("ContinuousLaserBulletType", mindustry::entities::bullet::continuous_laser_bullet_type::ContinuousLaserBulletType::new()),
        ("EmpBulletType", mindustry::entities::bullet::emp_bullet_type::EmpBulletType::new()),
        ("EmptyBulletType", mindustry::entities::bullet::empty_bullet_type::EmptyBulletType::new()),
        ("ExplosionBulletType", mindustry::entities::bullet::explosion_bullet_type::ExplosionBulletType::new()),
        ("FireBulletType", mindustry::entities::bullet::fire_bullet_type::FireBulletType::new()),
        ("FlakBulletType", mindustry::entities::bullet::flak_bullet_type::FlakBulletType::new()),
        ("InterceptorBulletType", mindustry::entities::bullet::interceptor_bullet_type::InterceptorBulletType::new()),
        ("LaserBoltBulletType", mindustry::entities::bullet::laser_bolt_bullet_type::LaserBoltBulletType::new()),
        ("LaserBulletType", mindustry::entities::bullet::laser_bullet_type::LaserBulletType::new()),
        ("LightningBulletType", mindustry::entities::bullet::lightning_bullet_type::LightningBulletType::new()),
        ("LiquidBulletType", mindustry::entities::bullet::liquid_bullet_type::LiquidBulletType::new()),
        ("MassDriverBolt", mindustry::entities::bullet::mass_driver_bolt::MassDriverBolt::new()),
        ("MissileBulletType", mindustry::entities::bullet::missile_bullet_type::MissileBulletType::new()),
        ("MultiBulletType", mindustry::entities::bullet::multi_bullet_type::MultiBulletType::new()),
        ("PointBulletType", mindustry::entities::bullet::point_bullet_type::PointBulletType::new()),
        ("PointLaserBulletType", mindustry::entities::bullet::point_laser_bullet_type::PointLaserBulletType::new()),
        ("RailBulletType", mindustry::entities::bullet::rail_bullet_type::RailBulletType::new()),
        ("SapBulletType", mindustry::entities::bullet::sap_bullet_type::SapBulletType::new()),
        ("ShrapnelBulletType", mindustry::entities::bullet::shrapnel_bullet_type::ShrapnelBulletType::new()),
        ("SpaceLiquidBulletType", mindustry::entities::bullet::space_liquid_bullet_type::SpaceLiquidBulletType::new()),
    ];
    for (n, c) in classes {
        out.push(format!("## {n}"));
        dump(c, &mut out);
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        if g.starts_with("# ") {
            // anonymous Java subclasses have an empty simple name: id and status only
            let (gi, gs) = (g.split(' ').nth(1).unwrap(), g.rsplit(' ').next().unwrap());
            let (oi, os) = (o.split(' ').nth(1).unwrap(), o.rsplit(' ').next().unwrap());
            assert_eq!((gi, gs), (oi, os), "line {i}");
            continue;
        }
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
