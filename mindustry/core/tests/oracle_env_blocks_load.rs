//! Oracle for the environment region of Blocks.load() (golden: oracle/golden/EnvBlocksOracle.txt; field lists from the
//! Block/Floor defaults goldens): class, Block and Floor fields, references and attributes of the first 167 blocks.
use arc_core::graphics::color::Color;
use arc_core::rt::java::float_to_string;
use mindustry::content::blocks::Blocks;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentT;
use mindustry::ctype::content_type::ContentType;
use mindustry::vars::Vars;
use mindustry::world::block::{Block, BlockT};
use mindustry::world::blocks::environment::floor::Floor;
use mindustry::world::meta::attribute::Attribute;

const GOLDEN: &str = include_str!("../../../oracle/golden/EnvBlocksOracle.txt");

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
fn s(v: &dyn JStr) -> String {
    v.js()
}
fn n(b: Option<&'static dyn BlockT>) -> String {
    b.map_or("null".into(), |b| b.name.clone())
}

#[test]
fn oracle_env_blocks_load() {
    Vars::set_content(ContentLoader::new());
    mindustry::ai::unit_command::UnitCommand::load_all();
    Items::load();
    mindustry::ai::unit_stance::UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    mindustry::content::bullets::Bullets::load();
    mindustry::content::unit_types::UnitTypes::load();
    Blocks::load();
    // the environment region: the first 167 blocks (envCount of the Java oracle)
    let all: Vec<&'static dyn ContentT> = Vars::content().get_by(ContentType::block).iter().take(167).copied().collect();
    let mut out = Vec::new();
    for c in all {
        let b: &Block = Block::of(c);
        let class = c.vt().class_name.rsplit('.').next().unwrap();
        out.push(format!("# {} {} {}", b.id.get(), b.name, class));
        out.push(format!("hasItems {}", s(&b.has_items.get())));
        out.push(format!("hasLiquids {}", s(&b.has_liquids.get())));
        out.push(format!("hasPower {}", s(&b.has_power.get())));
        out.push(format!("outputsLiquid {}", s(&b.outputs_liquid.get())));
        out.push(format!("consumesPower {}", s(&b.consumes_power.get())));
        out.push(format!("outputsPower {}", s(&b.outputs_power.get())));
        out.push(format!("connectedPower {}", s(&b.connected_power.get())));
        out.push(format!("conductivePower {}", s(&b.conductive_power.get())));
        out.push(format!("outputsPayload {}", s(&b.outputs_payload.get())));
        out.push(format!("acceptsUnitPayloads {}", s(&b.accepts_unit_payloads.get())));
        out.push(format!("acceptsPayload {}", s(&b.accepts_payload.get())));
        out.push(format!("acceptsItems {}", s(&b.accepts_items.get())));
        out.push(format!("alwaysAllowDeposit {}", s(&b.always_allow_deposit.get())));
        out.push(format!("allowedInPayloads {}", s(&b.allowed_in_payloads.get())));
        out.push(format!("depositCooldown {}", s(&b.deposit_cooldown.get())));
        out.push(format!("separateItemCapacity {}", s(&b.separate_item_capacity.get())));
        out.push(format!("itemCapacity {}", s(&b.item_capacity.get())));
        out.push(format!("liquidCapacity {}", s(&b.liquid_capacity.get())));
        out.push(format!("liquidPressure {}", s(&b.liquid_pressure.get())));
        out.push(format!("outputFacing {}", s(&b.output_facing.get())));
        out.push(format!("noSideBlend {}", s(&b.no_side_blend.get())));
        out.push(format!("displayFlow {}", s(&b.display_flow.get())));
        out.push(format!("inEditor {}", s(&b.in_editor.get())));
        out.push(format!("editorConfigurable {}", s(&b.editor_configurable.get())));
        out.push(format!("saveConfig {}", s(&b.save_config.get())));
        out.push(format!("copyConfig {}", s(&b.copy_config.get())));
        out.push(format!("clearOnDoubleTap {}", s(&b.clear_on_double_tap.get())));
        out.push(format!("update {}", s(&b.update.get())));
        out.push(format!("destructible {}", s(&b.destructible.get())));
        out.push(format!("unloadable {}", s(&b.unloadable.get())));
        out.push(format!("isDuct {}", s(&b.is_duct.get())));
        out.push(format!("allowResupply {}", s(&b.allow_resupply.get())));
        out.push(format!("solid {}", s(&b.solid.get())));
        out.push(format!("solidifes {}", s(&b.solidifes.get())));
        out.push(format!("teamPassable {}", s(&b.team_passable.get())));
        out.push(format!("underBullets {}", s(&b.under_bullets.get())));
        out.push(format!("rotate {}", s(&b.rotate.get())));
        out.push(format!("rotateDraw {}", s(&b.rotate_draw.get())));
        out.push(format!("rotateDrawEditor {}", s(&b.rotate_draw_editor.get())));
        out.push(format!("visualRotationOffset {}", s(&b.visual_rotation_offset.get())));
        out.push(format!("lockRotation {}", s(&b.lock_rotation.get())));
        out.push(format!("ignoreLineRotation {}", s(&b.ignore_line_rotation.get())));
        out.push(format!("invertFlip {}", s(&b.invert_flip.get())));
        out.push(format!("variants {}", s(&b.variants.get())));
        out.push(format!("drawArrow {}", s(&b.draw_arrow.get())));
        out.push(format!("drawTeamOverlay {}", s(&b.draw_team_overlay.get())));
        out.push(format!("saveData {}", s(&b.save_data.get())));
        out.push(format!("breakable {}", s(&b.breakable.get())));
        out.push(format!("unitMoveBreakable {}", s(&b.unit_move_breakable.get())));
        out.push(format!("rebuildable {}", s(&b.rebuildable.get())));
        out.push(format!("privileged {}", s(&b.privileged.get())));
        out.push(format!("requiresWater {}", s(&b.requires_water.get())));
        out.push(format!("placeableLiquid {}", s(&b.placeable_liquid.get())));
        out.push(format!("placeablePlayer {}", s(&b.placeable_player.get())));
        out.push(format!("placeableOn {}", s(&b.placeable_on.get())));
        out.push(format!("insulated {}", s(&b.insulated.get())));
        out.push(format!("squareSprite {}", s(&b.square_sprite.get())));
        out.push(format!("absorbLasers {}", s(&b.absorb_lasers.get())));
        out.push(format!("enableDrawStatus {}", s(&b.enable_draw_status.get())));
        out.push(format!("drawDisabled {}", s(&b.draw_disabled.get())));
        out.push(format!("autoResetEnabled {}", s(&b.auto_reset_enabled.get())));
        out.push(format!("noUpdateDisabled {}", s(&b.no_update_disabled.get())));
        out.push(format!("updateInUnits {}", s(&b.update_in_units.get())));
        out.push(format!("alwaysUpdateInUnits {}", s(&b.always_update_in_units.get())));
        out.push(format!("canPickup {}", s(&b.can_pickup.get())));
        out.push(format!("deconstructDropAllLiquid {}", s(&b.deconstruct_drop_all_liquid.get())));
        out.push(format!("useColor {}", s(&b.use_color.get())));
        out.push(format!("playerUnmineable {}", s(&b.player_unmineable.get())));
        out.push(format!("scaledHealth {}", s(&b.scaled_health.get())));
        out.push(format!("health {}", s(&b.health.get())));
        out.push(format!("armor {}", s(&b.armor.get())));
        out.push(format!("baseExplosiveness {}", s(&b.base_explosiveness.get())));
        out.push(format!("explosivenessScale {}", s(&b.explosiveness_scale.get())));
        out.push(format!("flammabilityScale {}", s(&b.flammability_scale.get())));
        out.push(format!("baseShake {}", s(&b.base_shake.get())));
        out.push(format!("destroyBulletSameTeam {}", s(&b.destroy_bullet_same_team.get())));
        out.push(format!("drawCracks {}", s(&b.draw_cracks.get())));
        out.push(format!("createRubble {}", s(&b.create_rubble.get())));
        out.push(format!("floating {}", s(&b.floating.get())));
        out.push(format!("size {}", s(&b.size.get())));
        out.push(format!("offset {}", s(&b.offset.get())));
        out.push(format!("sizeOffset {}", s(&b.size_offset.get())));
        out.push(format!("clipSize {}", s(&b.clip_size.get())));
        out.push(format!("lightClipSize {}", s(&b.light_clip_size.get())));
        out.push(format!("placeOverlapRange {}", s(&b.place_overlap_range.get())));
        out.push(format!("crushDamageMultiplier {}", s(&b.crush_damage_multiplier.get())));
        out.push(format!("crushFragile {}", s(&b.crush_fragile.get())));
        out.push(format!("timers {}", s(&b.timers.get())));
        out.push(format!("drawDynamic {}", s(&b.draw_dynamic.get())));
        out.push(format!("drawCached {}", s(&b.draw_cached.get())));
        out.push(format!("fillsTile {}", s(&b.fills_tile.get())));
        out.push(format!("forceDark {}", s(&b.force_dark.get())));
        out.push(format!("alwaysReplace {}", s(&b.always_replace.get())));
        out.push(format!("replaceable {}", s(&b.replaceable.get())));
        out.push(format!("priority {}", s(&b.priority.get())));
        out.push(format!("unitCapModifier {}", s(&b.unit_cap_modifier.get())));
        out.push(format!("configurable {}", s(&b.configurable.get())));
        out.push(format!("ignoreResizeConfig {}", s(&b.ignore_resize_config.get())));
        out.push(format!("commandable {}", s(&b.commandable.get())));
        out.push(format!("allowConfigInventory {}", s(&b.allow_config_inventory.get())));
        out.push(format!("diagonalConfigInventory {}", s(&b.diagonal_config_inventory.get())));
        out.push(format!("selectionRows {}", s(&b.selection_rows.get())));
        out.push(format!("selectionColumns {}", s(&b.selection_columns.get())));
        out.push(format!("logicConfigurable {}", s(&b.logic_configurable.get())));
        out.push(format!("delayLandingConfig {}", s(&b.delay_landing_config.get())));
        out.push(format!("consumesTap {}", s(&b.consumes_tap.get())));
        out.push(format!("drawLiquidLight {}", s(&b.draw_liquid_light.get())));
        out.push(format!("envRequired {}", s(&b.env_required.get())));
        out.push(format!("envEnabled {}", s(&b.env_enabled.get())));
        out.push(format!("envDisabled {}", s(&b.env_disabled.get())));
        out.push(format!("sync {}", s(&b.sync.get())));
        out.push(format!("conveyorPlacement {}", s(&b.conveyor_placement.get())));
        out.push(format!("allowDiagonal {}", s(&b.allow_diagonal.get())));
        out.push(format!("swapDiagonalPlacement {}", s(&b.swap_diagonal_placement.get())));
        out.push(format!("allowRectanglePlacement {}", s(&b.allow_rectangle_placement.get())));
        out.push(format!("schematicPriority {}", s(&b.schematic_priority.get())));
        out.push(format!("mapColor {}", s(&b.map_color.get())));
        out.push(format!("hasColor {}", s(&b.has_color.get())));
        out.push(format!("targetable {}", s(&b.targetable.get())));
        out.push(format!("attacks {}", s(&b.attacks.get())));
        out.push(format!("suppressable {}", s(&b.suppressable.get())));
        out.push(format!("canOverdrive {}", s(&b.can_overdrive.get())));
        out.push(format!("outlineColor {}", s(&b.outline_color.get())));
        out.push(format!("outlineIcon {}", s(&b.outline_icon.get())));
        out.push(format!("outlineRadius {}", s(&b.outline_radius.get())));
        out.push(format!("outlinedIcon {}", s(&b.outlined_icon.get())));
        out.push(format!("hasShadow {}", s(&b.has_shadow.get())));
        out.push(format!("customShadow {}", s(&b.custom_shadow.get())));
        out.push(format!("placePitchChange {}", s(&b.place_pitch_change.get())));
        out.push(format!("breakPitchChange {}", s(&b.break_pitch_change.get())));
        out.push(format!("destroySoundVolume {}", s(&b.destroy_sound_volume.get())));
        out.push(format!("destroyPitchMin {}", s(&b.destroy_pitch_min.get())));
        out.push(format!("destroyPitchMax {}", s(&b.destroy_pitch_max.get())));
        out.push(format!("albedo {}", s(&b.albedo.get())));
        out.push(format!("lightColor {}", s(&b.light_color.get())));
        out.push(format!("emitLight {}", s(&b.emit_light.get())));
        out.push(format!("obstructsLight {}", s(&b.obstructs_light.get())));
        out.push(format!("lightRadius {}", s(&b.light_radius.get())));
        out.push(format!("fogRadius {}", s(&b.fog_radius.get())));
        out.push(format!("ambientSoundVolume {}", s(&b.ambient_sound_volume.get())));
        out.push(format!("buildTime {}", s(&b.build_time.get())));
        out.push(format!("buildCostMultiplier {}", s(&b.build_cost_multiplier.get())));
        out.push(format!("deconstructThreshold {}", s(&b.deconstruct_threshold.get())));
        out.push(format!("instantDeconstruct {}", s(&b.instant_deconstruct.get())));
        out.push(format!("instantBuild {}", s(&b.instant_build.get())));
        out.push(format!("ignoreBuildDarkness {}", s(&b.ignore_build_darkness.get())));
        out.push(format!("researchCostMultiplier {}", s(&b.research_cost_multiplier.get())));
        out.push(format!("instantTransfer {}", s(&b.instant_transfer.get())));
        out.push(format!("maxConsecutive {}", s(&b.max_consecutive.get())));
        out.push(format!("quickRotate {}", s(&b.quick_rotate.get())));
        out.push(format!("allowDerelictRepair {}", s(&b.allow_derelict_repair.get())));
        out.push(format!("selectScroll {}", s(&b.select_scroll.get())));
        out.push(format!("hasConsumers {}", s(&b.has_consumers.get())));
        out.push(format!("regionRotated1 {}", s(&b.region_rotated1.get())));
        out.push(format!("regionRotated2 {}", s(&b.region_rotated2.get())));
        out.push(format!("timerDump {}", s(&b.timer_dump.get())));
        out.push(format!("dumpTime {}", s(&b.dump_time.get())));
        if let Some(f) = c.find_class::<Floor>() {
            out.push(format!("speedMultiplier {}", s(&f.speed_multiplier.get())));
            out.push(format!("dragMultiplier {}", s(&f.drag_multiplier.get())));
            out.push(format!("damageTaken {}", s(&f.damage_taken.get())));
            out.push(format!("drownTime {}", s(&f.drown_time.get())));
            out.push(format!("walkSoundVolume {}", s(&f.walk_sound_volume.get())));
            out.push(format!("walkSoundPitchMin {}", s(&f.walk_sound_pitch_min.get())));
            out.push(format!("walkSoundPitchMax {}", s(&f.walk_sound_pitch_max.get())));
            out.push(format!("statusDuration {}", s(&f.status_duration.get())));
            out.push(format!("liquidMultiplier {}", s(&f.liquid_multiplier.get())));
            out.push(format!("isLiquid {}", s(&f.is_liquid.get())));
            out.push(format!("overlayAlpha {}", s(&f.overlay_alpha.get())));
            out.push(format!("supportsOverlay {}", s(&f.supports_overlay.get())));
            out.push(format!("supportsBeingOverlaid {}", s(&f.supports_being_overlaid.get())));
            out.push(format!("shallow {}", s(&f.shallow.get())));
            out.push(format!("oreDefault {}", s(&f.ore_default.get())));
            out.push(format!("oreScale {}", s(&f.ore_scale.get())));
            out.push(format!("oreThreshold {}", s(&f.ore_threshold.get())));
            out.push(format!("canShadow {}", s(&f.can_shadow.get())));
            out.push(format!("forceDrawLight {}", s(&f.force_draw_light.get())));
            out.push(format!("needsSurface {}", s(&f.needs_surface.get())));
            out.push(format!("allowCorePlacement {}", s(&f.allow_core_placement.get())));
            out.push(format!("wallOre {}", s(&f.wall_ore.get())));
            out.push(format!("blendId {}", s(&f.blend_id.get())));
            out.push(format!("tilingVariants {}", s(&f.tiling_variants.get())));
            out.push(format!("autotile {}", s(&f.autotile.get())));
            out.push(format!("autotileMidVariants {}", s(&f.autotile_mid_variants.get())));
            out.push(format!("autotileVariants {}", s(&f.autotile_variants.get())));
            out.push(format!("drawEdgeIn {}", s(&f.draw_edge_in.get())));
            out.push(format!("drawEdgeOut {}", s(&f.draw_edge_out.get())));
            out.push(format!("tilingSize {}", s(&f.tiling_size.get())));
            out.push(format!(
                "refs {} {} {} {} {} {}",
                f.item_drop.get().map_or("null".into(), |i| i.name.clone()),
                f.liquid_drop.get().map_or("null".into(), |l| l.name.clone()),
                f.status.get().map_or("null".into(), |e| e.name.clone()),
                n(f.wall.get()),
                n(f.decoration.get()),
                f.blend_group().name.clone()
            ));
        } else {
            out.push(format!("refs {}", b.item_drop.get().map_or("null".into(), |i| i.name.clone())));
        }
        let mut attrs = b.attributes.borrow_mut();
        let mut at = String::from("attrs");
        for a in Attribute::all() {
            at.push(' ');
            at.push_str(&float_to_string(attrs.get(a)));
        }
        out.push(at);
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    let mut cls = String::new();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        if g.starts_with("# ") {
            cls = g.to_string();
            // anonymous Java subclasses (double-brace initializers) have an empty simple name: id and name only
            let jn: Vec<&str> = g.split(' ').collect();
            let on: Vec<&str> = o.split(' ').collect();
            assert_eq!(jn[..3], on[..3], "line {i}");
            if !jn[3].is_empty() {
                assert_eq!(jn[3], on[3], "line {i}");
            }
            continue;
        }
        assert_eq!(o, g, "line {i} ({cls})");
    }
    assert_eq!(out.len(), golden.len());
}
