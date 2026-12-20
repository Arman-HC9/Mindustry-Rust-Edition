// port of: Mindustry-160.8/core/src/mindustry/content/Blocks.java

use arc_core::graphics::color::Color;

use crate::content::items::Items;
use crate::content::liquids::Liquids;
use crate::content::status_effects::StatusEffects;
use crate::game::team::Team;
use crate::gen_::Sounds;
use crate::graphics::pal::Pal;
use crate::graphics::cache_layer::CacheLayer;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::construct_block::ConstructBlock;
use crate::world::blocks::environment::floor::Floor;
use crate::world::meta::attribute::Attribute;
use crate::world::blocks::environment::air_block::AirBlock;
use crate::world::blocks::environment::character_overlay::CharacterOverlay;
use crate::world::blocks::environment::cliff::Cliff;
use crate::world::blocks::environment::colored_floor::ColoredFloor;
use crate::world::blocks::environment::colored_wall::ColoredWall;
use crate::world::blocks::environment::empty_floor::EmptyFloor;
use crate::world::blocks::environment::overlay_floor::OverlayFloor;
use crate::world::blocks::environment::prop::Prop;
use crate::world::blocks::environment::remove_ore::RemoveOre;
use crate::world::blocks::environment::remove_wall::RemoveWall;
use crate::world::blocks::environment::rune_overlay::RuneOverlay;
use crate::world::blocks::environment::sea_bush::SeaBush;
use crate::world::blocks::environment::seaweed::Seaweed;
use crate::world::blocks::environment::shallow_liquid::ShallowLiquid;
use crate::world::blocks::environment::spawn_block::SpawnBlock;
use crate::world::blocks::environment::static_prop::StaticProp;
use crate::world::blocks::environment::static_tree::StaticTree;
use crate::world::blocks::environment::static_wall::StaticWall;
use crate::world::blocks::environment::steam_vent::SteamVent;
use crate::world::blocks::environment::tall_block::TallBlock;
use crate::world::blocks::environment::tree_block::TreeBlock;

/// `Blocks`
pub struct Blocks;

crate::content_statics! {
    Blocks {
        air air_opt set_air: &'static dyn BlockT,
        spawn spawn_opt set_spawn: &'static dyn BlockT,
        remove_wall remove_wall_opt set_remove_wall: &'static dyn BlockT,
        remove_ore remove_ore_opt set_remove_ore: &'static dyn BlockT,
        cliff cliff_opt set_cliff: &'static dyn BlockT,
        deepwater deepwater_opt set_deepwater: &'static dyn BlockT,
        water water_opt set_water: &'static dyn BlockT,
        tainted_water tainted_water_opt set_tainted_water: &'static dyn BlockT,
        deep_tainted_water deep_tainted_water_opt set_deep_tainted_water: &'static dyn BlockT,
        darksand_tainted_water darksand_tainted_water_opt set_darksand_tainted_water: &'static dyn BlockT,
        sand_water sand_water_opt set_sand_water: &'static dyn BlockT,
        darksand_water darksand_water_opt set_darksand_water: &'static dyn BlockT,
        tar tar_opt set_tar: &'static dyn BlockT,
        cryofluid cryofluid_opt set_cryofluid: &'static dyn BlockT,
        slag slag_opt set_slag: &'static dyn BlockT,
        space space_opt set_space: &'static dyn BlockT,
        empty empty_opt set_empty: &'static dyn BlockT,
        stone stone_opt set_stone: &'static dyn BlockT,
        craters craters_opt set_craters: &'static dyn BlockT,
        charr charr_opt set_charr: &'static dyn BlockT,
        basalt basalt_opt set_basalt: &'static dyn BlockT,
        hotrock hotrock_opt set_hotrock: &'static dyn BlockT,
        magmarock magmarock_opt set_magmarock: &'static dyn BlockT,
        sand sand_opt set_sand: &'static dyn BlockT,
        darksand darksand_opt set_darksand: &'static dyn BlockT,
        dirt dirt_opt set_dirt: &'static dyn BlockT,
        mud mud_opt set_mud: &'static dyn BlockT,
        dacite dacite_opt set_dacite: &'static dyn BlockT,
        rhyolite rhyolite_opt set_rhyolite: &'static dyn BlockT,
        rhyolite_crater rhyolite_crater_opt set_rhyolite_crater: &'static dyn BlockT,
        rough_rhyolite rough_rhyolite_opt set_rough_rhyolite: &'static dyn BlockT,
        regolith regolith_opt set_regolith: &'static dyn BlockT,
        yellow_stone yellow_stone_opt set_yellow_stone: &'static dyn BlockT,
        carbon_stone carbon_stone_opt set_carbon_stone: &'static dyn BlockT,
        ferric_stone ferric_stone_opt set_ferric_stone: &'static dyn BlockT,
        ferric_craters ferric_craters_opt set_ferric_craters: &'static dyn BlockT,
        beryllic_stone beryllic_stone_opt set_beryllic_stone: &'static dyn BlockT,
        crystalline_stone crystalline_stone_opt set_crystalline_stone: &'static dyn BlockT,
        crystal_floor crystal_floor_opt set_crystal_floor: &'static dyn BlockT,
        yellow_stone_plates yellow_stone_plates_opt set_yellow_stone_plates: &'static dyn BlockT,
        red_stone red_stone_opt set_red_stone: &'static dyn BlockT,
        dense_red_stone dense_red_stone_opt set_dense_red_stone: &'static dyn BlockT,
        red_ice red_ice_opt set_red_ice: &'static dyn BlockT,
        arkycite_floor arkycite_floor_opt set_arkycite_floor: &'static dyn BlockT,
        arkyic_stone arkyic_stone_opt set_arkyic_stone: &'static dyn BlockT,
        rhyolite_vent rhyolite_vent_opt set_rhyolite_vent: &'static dyn BlockT,
        carbon_vent carbon_vent_opt set_carbon_vent: &'static dyn BlockT,
        arkyic_vent arkyic_vent_opt set_arkyic_vent: &'static dyn BlockT,
        yellow_stone_vent yellow_stone_vent_opt set_yellow_stone_vent: &'static dyn BlockT,
        red_stone_vent red_stone_vent_opt set_red_stone_vent: &'static dyn BlockT,
        crystalline_vent crystalline_vent_opt set_crystalline_vent: &'static dyn BlockT,
        stone_vent stone_vent_opt set_stone_vent: &'static dyn BlockT,
        basalt_vent basalt_vent_opt set_basalt_vent: &'static dyn BlockT,
        redmat redmat_opt set_redmat: &'static dyn BlockT,
        bluemat bluemat_opt set_bluemat: &'static dyn BlockT,
        grass grass_opt set_grass: &'static dyn BlockT,
        salt salt_opt set_salt: &'static dyn BlockT,
        snow snow_opt set_snow: &'static dyn BlockT,
        ice ice_opt set_ice: &'static dyn BlockT,
        ice_snow ice_snow_opt set_ice_snow: &'static dyn BlockT,
        shale shale_opt set_shale: &'static dyn BlockT,
        moss moss_opt set_moss: &'static dyn BlockT,
        core_zone core_zone_opt set_core_zone: &'static dyn BlockT,
        spore_moss spore_moss_opt set_spore_moss: &'static dyn BlockT,
        stone_wall stone_wall_opt set_stone_wall: &'static dyn BlockT,
        spore_wall spore_wall_opt set_spore_wall: &'static dyn BlockT,
        dirt_wall dirt_wall_opt set_dirt_wall: &'static dyn BlockT,
        dacite_wall dacite_wall_opt set_dacite_wall: &'static dyn BlockT,
        ice_wall ice_wall_opt set_ice_wall: &'static dyn BlockT,
        snow_wall snow_wall_opt set_snow_wall: &'static dyn BlockT,
        dune_wall dune_wall_opt set_dune_wall: &'static dyn BlockT,
        regolith_wall regolith_wall_opt set_regolith_wall: &'static dyn BlockT,
        yellow_stone_wall yellow_stone_wall_opt set_yellow_stone_wall: &'static dyn BlockT,
        rhyolite_wall rhyolite_wall_opt set_rhyolite_wall: &'static dyn BlockT,
        carbon_wall carbon_wall_opt set_carbon_wall: &'static dyn BlockT,
        ferric_stone_wall ferric_stone_wall_opt set_ferric_stone_wall: &'static dyn BlockT,
        beryllic_stone_wall beryllic_stone_wall_opt set_beryllic_stone_wall: &'static dyn BlockT,
        arkyic_wall arkyic_wall_opt set_arkyic_wall: &'static dyn BlockT,
        crystalline_stone_wall crystalline_stone_wall_opt set_crystalline_stone_wall: &'static dyn BlockT,
        red_ice_wall red_ice_wall_opt set_red_ice_wall: &'static dyn BlockT,
        red_stone_wall red_stone_wall_opt set_red_stone_wall: &'static dyn BlockT,
        red_diamond_wall red_diamond_wall_opt set_red_diamond_wall: &'static dyn BlockT,
        sand_wall sand_wall_opt set_sand_wall: &'static dyn BlockT,
        salt_wall salt_wall_opt set_salt_wall: &'static dyn BlockT,
        shrubs shrubs_opt set_shrubs: &'static dyn BlockT,
        shale_wall shale_wall_opt set_shale_wall: &'static dyn BlockT,
        spore_pine spore_pine_opt set_spore_pine: &'static dyn BlockT,
        snow_pine snow_pine_opt set_snow_pine: &'static dyn BlockT,
        pine pine_opt set_pine: &'static dyn BlockT,
        white_tree_dead white_tree_dead_opt set_white_tree_dead: &'static dyn BlockT,
        white_tree white_tree_opt set_white_tree: &'static dyn BlockT,
        spore_cluster spore_cluster_opt set_spore_cluster: &'static dyn BlockT,
        redweed redweed_opt set_redweed: &'static dyn BlockT,
        purbush purbush_opt set_purbush: &'static dyn BlockT,
        yellow_coral yellow_coral_opt set_yellow_coral: &'static dyn BlockT,
        boulder boulder_opt set_boulder: &'static dyn BlockT,
        snow_boulder snow_boulder_opt set_snow_boulder: &'static dyn BlockT,
        shale_boulder shale_boulder_opt set_shale_boulder: &'static dyn BlockT,
        sand_boulder sand_boulder_opt set_sand_boulder: &'static dyn BlockT,
        dacite_boulder dacite_boulder_opt set_dacite_boulder: &'static dyn BlockT,
        basalt_boulder basalt_boulder_opt set_basalt_boulder: &'static dyn BlockT,
        carbon_boulder carbon_boulder_opt set_carbon_boulder: &'static dyn BlockT,
        ferric_boulder ferric_boulder_opt set_ferric_boulder: &'static dyn BlockT,
        beryllic_boulder beryllic_boulder_opt set_beryllic_boulder: &'static dyn BlockT,
        yellow_stone_boulder yellow_stone_boulder_opt set_yellow_stone_boulder: &'static dyn BlockT,
        arkyic_boulder arkyic_boulder_opt set_arkyic_boulder: &'static dyn BlockT,
        crystal_cluster crystal_cluster_opt set_crystal_cluster: &'static dyn BlockT,
        vibrant_crystal_cluster vibrant_crystal_cluster_opt set_vibrant_crystal_cluster: &'static dyn BlockT,
        crystal_blocks crystal_blocks_opt set_crystal_blocks: &'static dyn BlockT,
        crystal_orbs crystal_orbs_opt set_crystal_orbs: &'static dyn BlockT,
        crystalline_boulder crystalline_boulder_opt set_crystalline_boulder: &'static dyn BlockT,
        red_ice_boulder red_ice_boulder_opt set_red_ice_boulder: &'static dyn BlockT,
        rhyolite_boulder rhyolite_boulder_opt set_rhyolite_boulder: &'static dyn BlockT,
        red_stone_boulder red_stone_boulder_opt set_red_stone_boulder: &'static dyn BlockT,
        metal_floor metal_floor_opt set_metal_floor: &'static dyn BlockT,
        metal_floor_damaged metal_floor_damaged_opt set_metal_floor_damaged: &'static dyn BlockT,
        metal_floor2 metal_floor2_opt set_metal_floor2: &'static dyn BlockT,
        metal_floor3 metal_floor3_opt set_metal_floor3: &'static dyn BlockT,
        metal_floor4 metal_floor4_opt set_metal_floor4: &'static dyn BlockT,
        metal_floor5 metal_floor5_opt set_metal_floor5: &'static dyn BlockT,
        dark_panel1 dark_panel1_opt set_dark_panel1: &'static dyn BlockT,
        dark_panel2 dark_panel2_opt set_dark_panel2: &'static dyn BlockT,
        dark_panel3 dark_panel3_opt set_dark_panel3: &'static dyn BlockT,
        dark_panel4 dark_panel4_opt set_dark_panel4: &'static dyn BlockT,
        dark_panel5 dark_panel5_opt set_dark_panel5: &'static dyn BlockT,
        dark_panel6 dark_panel6_opt set_dark_panel6: &'static dyn BlockT,
        dark_metal dark_metal_opt set_dark_metal: &'static dyn BlockT,
        metal_tiles1 metal_tiles1_opt set_metal_tiles1: &'static dyn BlockT,
        metal_tiles2 metal_tiles2_opt set_metal_tiles2: &'static dyn BlockT,
        metal_tiles3 metal_tiles3_opt set_metal_tiles3: &'static dyn BlockT,
        metal_tiles4 metal_tiles4_opt set_metal_tiles4: &'static dyn BlockT,
        metal_tiles5 metal_tiles5_opt set_metal_tiles5: &'static dyn BlockT,
        metal_tiles6 metal_tiles6_opt set_metal_tiles6: &'static dyn BlockT,
        metal_tiles7 metal_tiles7_opt set_metal_tiles7: &'static dyn BlockT,
        metal_tiles8 metal_tiles8_opt set_metal_tiles8: &'static dyn BlockT,
        metal_tiles9 metal_tiles9_opt set_metal_tiles9: &'static dyn BlockT,
        metal_tiles10 metal_tiles10_opt set_metal_tiles10: &'static dyn BlockT,
        metal_tiles11 metal_tiles11_opt set_metal_tiles11: &'static dyn BlockT,
        metal_tiles12 metal_tiles12_opt set_metal_tiles12: &'static dyn BlockT,
        metal_tiles13 metal_tiles13_opt set_metal_tiles13: &'static dyn BlockT,
        metal_wall1 metal_wall1_opt set_metal_wall1: &'static dyn BlockT,
        metal_wall2 metal_wall2_opt set_metal_wall2: &'static dyn BlockT,
        metal_wall3 metal_wall3_opt set_metal_wall3: &'static dyn BlockT,
        colored_floor colored_floor_opt set_colored_floor: &'static dyn BlockT,
        colored_wall colored_wall_opt set_colored_wall: &'static dyn BlockT,
        character_overlay_gray character_overlay_gray_opt set_character_overlay_gray: &'static dyn BlockT,
        character_overlay_white character_overlay_white_opt set_character_overlay_white: &'static dyn BlockT,
        rune_overlay rune_overlay_opt set_rune_overlay: &'static dyn BlockT,
        crux_rune_overlay crux_rune_overlay_opt set_crux_rune_overlay: &'static dyn BlockT,
        pebbles pebbles_opt set_pebbles: &'static dyn BlockT,
        tendrils tendrils_opt set_tendrils: &'static dyn BlockT,
        ore_copper ore_copper_opt set_ore_copper: &'static dyn BlockT,
        ore_lead ore_lead_opt set_ore_lead: &'static dyn BlockT,
        ore_scrap ore_scrap_opt set_ore_scrap: &'static dyn BlockT,
        ore_coal ore_coal_opt set_ore_coal: &'static dyn BlockT,
        ore_titanium ore_titanium_opt set_ore_titanium: &'static dyn BlockT,
        ore_thorium ore_thorium_opt set_ore_thorium: &'static dyn BlockT,
        ore_beryllium ore_beryllium_opt set_ore_beryllium: &'static dyn BlockT,
        ore_tungsten ore_tungsten_opt set_ore_tungsten: &'static dyn BlockT,
        ore_crystal_thorium ore_crystal_thorium_opt set_ore_crystal_thorium: &'static dyn BlockT,
        wall_ore_thorium wall_ore_thorium_opt set_wall_ore_thorium: &'static dyn BlockT,
        wall_ore_beryllium wall_ore_beryllium_opt set_wall_ore_beryllium: &'static dyn BlockT,
        graphitic_wall graphitic_wall_opt set_graphitic_wall: &'static dyn BlockT,
        wall_ore_graphite wall_ore_graphite_opt set_wall_ore_graphite: &'static dyn BlockT,
        wall_ore_tungsten wall_ore_tungsten_opt set_wall_ore_tungsten: &'static dyn BlockT,
        silicon_smelter silicon_smelter_opt set_silicon_smelter: &'static dyn BlockT,
        silicon_crucible silicon_crucible_opt set_silicon_crucible: &'static dyn BlockT,
        kiln kiln_opt set_kiln: &'static dyn BlockT,
        graphite_press graphite_press_opt set_graphite_press: &'static dyn BlockT,
        plastanium_compressor plastanium_compressor_opt set_plastanium_compressor: &'static dyn BlockT,
        multi_press multi_press_opt set_multi_press: &'static dyn BlockT,
        phase_weaver phase_weaver_opt set_phase_weaver: &'static dyn BlockT,
        surge_smelter surge_smelter_opt set_surge_smelter: &'static dyn BlockT,
        pyratite_mixer pyratite_mixer_opt set_pyratite_mixer: &'static dyn BlockT,
        blast_mixer blast_mixer_opt set_blast_mixer: &'static dyn BlockT,
        cryofluid_mixer cryofluid_mixer_opt set_cryofluid_mixer: &'static dyn BlockT,
        melter melter_opt set_melter: &'static dyn BlockT,
        separator separator_opt set_separator: &'static dyn BlockT,
        disassembler disassembler_opt set_disassembler: &'static dyn BlockT,
        spore_press spore_press_opt set_spore_press: &'static dyn BlockT,
        pulverizer pulverizer_opt set_pulverizer: &'static dyn BlockT,
        incinerator incinerator_opt set_incinerator: &'static dyn BlockT,
        coal_centrifuge coal_centrifuge_opt set_coal_centrifuge: &'static dyn BlockT,
        silicon_arc_furnace silicon_arc_furnace_opt set_silicon_arc_furnace: &'static dyn BlockT,
        electrolyzer electrolyzer_opt set_electrolyzer: &'static dyn BlockT,
        oxidation_chamber oxidation_chamber_opt set_oxidation_chamber: &'static dyn BlockT,
        atmospheric_concentrator atmospheric_concentrator_opt set_atmospheric_concentrator: &'static dyn BlockT,
        electric_heater electric_heater_opt set_electric_heater: &'static dyn BlockT,
        slag_heater slag_heater_opt set_slag_heater: &'static dyn BlockT,
        phase_heater phase_heater_opt set_phase_heater: &'static dyn BlockT,
        heat_redirector heat_redirector_opt set_heat_redirector: &'static dyn BlockT,
        small_heat_redirector small_heat_redirector_opt set_small_heat_redirector: &'static dyn BlockT,
        heat_router heat_router_opt set_heat_router: &'static dyn BlockT,
        slag_incinerator slag_incinerator_opt set_slag_incinerator: &'static dyn BlockT,
        carbide_crucible carbide_crucible_opt set_carbide_crucible: &'static dyn BlockT,
        slag_centrifuge slag_centrifuge_opt set_slag_centrifuge: &'static dyn BlockT,
        surge_crucible surge_crucible_opt set_surge_crucible: &'static dyn BlockT,
        cyanogen_synthesizer cyanogen_synthesizer_opt set_cyanogen_synthesizer: &'static dyn BlockT,
        phase_synthesizer phase_synthesizer_opt set_phase_synthesizer: &'static dyn BlockT,
        heat_reactor heat_reactor_opt set_heat_reactor: &'static dyn BlockT,
        power_source power_source_opt set_power_source: &'static dyn BlockT,
        power_void power_void_opt set_power_void: &'static dyn BlockT,
        item_source item_source_opt set_item_source: &'static dyn BlockT,
        item_void item_void_opt set_item_void: &'static dyn BlockT,
        liquid_source liquid_source_opt set_liquid_source: &'static dyn BlockT,
        liquid_void liquid_void_opt set_liquid_void: &'static dyn BlockT,
        payload_source payload_source_opt set_payload_source: &'static dyn BlockT,
        payload_void payload_void_opt set_payload_void: &'static dyn BlockT,
        illuminator illuminator_opt set_illuminator: &'static dyn BlockT,
        heat_source heat_source_opt set_heat_source: &'static dyn BlockT,
        copper_wall copper_wall_opt set_copper_wall: &'static dyn BlockT,
        copper_wall_large copper_wall_large_opt set_copper_wall_large: &'static dyn BlockT,
        titanium_wall titanium_wall_opt set_titanium_wall: &'static dyn BlockT,
        titanium_wall_large titanium_wall_large_opt set_titanium_wall_large: &'static dyn BlockT,
        plastanium_wall plastanium_wall_opt set_plastanium_wall: &'static dyn BlockT,
        plastanium_wall_large plastanium_wall_large_opt set_plastanium_wall_large: &'static dyn BlockT,
        thorium_wall thorium_wall_opt set_thorium_wall: &'static dyn BlockT,
        thorium_wall_large thorium_wall_large_opt set_thorium_wall_large: &'static dyn BlockT,
        door door_opt set_door: &'static dyn BlockT,
        door_large door_large_opt set_door_large: &'static dyn BlockT,
        phase_wall phase_wall_opt set_phase_wall: &'static dyn BlockT,
        phase_wall_large phase_wall_large_opt set_phase_wall_large: &'static dyn BlockT,
        surge_wall surge_wall_opt set_surge_wall: &'static dyn BlockT,
        surge_wall_large surge_wall_large_opt set_surge_wall_large: &'static dyn BlockT,
        scrap_wall scrap_wall_opt set_scrap_wall: &'static dyn BlockT,
        scrap_wall_large scrap_wall_large_opt set_scrap_wall_large: &'static dyn BlockT,
        scrap_wall_huge scrap_wall_huge_opt set_scrap_wall_huge: &'static dyn BlockT,
        scrap_wall_gigantic scrap_wall_gigantic_opt set_scrap_wall_gigantic: &'static dyn BlockT,
        thruster thruster_opt set_thruster: &'static dyn BlockT,
        beryllium_wall beryllium_wall_opt set_beryllium_wall: &'static dyn BlockT,
        beryllium_wall_large beryllium_wall_large_opt set_beryllium_wall_large: &'static dyn BlockT,
        tungsten_wall tungsten_wall_opt set_tungsten_wall: &'static dyn BlockT,
        tungsten_wall_large tungsten_wall_large_opt set_tungsten_wall_large: &'static dyn BlockT,
        blast_door blast_door_opt set_blast_door: &'static dyn BlockT,
        reinforced_surge_wall reinforced_surge_wall_opt set_reinforced_surge_wall: &'static dyn BlockT,
        reinforced_surge_wall_large reinforced_surge_wall_large_opt set_reinforced_surge_wall_large: &'static dyn BlockT,
        carbide_wall carbide_wall_opt set_carbide_wall: &'static dyn BlockT,
        carbide_wall_large carbide_wall_large_opt set_carbide_wall_large: &'static dyn BlockT,
        shielded_wall shielded_wall_opt set_shielded_wall: &'static dyn BlockT,
        mender mender_opt set_mender: &'static dyn BlockT,
        mend_projector mend_projector_opt set_mend_projector: &'static dyn BlockT,
        overdrive_projector overdrive_projector_opt set_overdrive_projector: &'static dyn BlockT,
        overdrive_dome overdrive_dome_opt set_overdrive_dome: &'static dyn BlockT,
        force_projector force_projector_opt set_force_projector: &'static dyn BlockT,
        shock_mine shock_mine_opt set_shock_mine: &'static dyn BlockT,
        target_dummy target_dummy_opt set_target_dummy: &'static dyn BlockT,
        radar radar_opt set_radar: &'static dyn BlockT,
        build_tower build_tower_opt set_build_tower: &'static dyn BlockT,
        regen_projector regen_projector_opt set_regen_projector: &'static dyn BlockT,
        shockwave_tower shockwave_tower_opt set_shockwave_tower: &'static dyn BlockT,
        shield_projector shield_projector_opt set_shield_projector: &'static dyn BlockT,
        large_shield_projector large_shield_projector_opt set_large_shield_projector: &'static dyn BlockT,
        shield_breaker shield_breaker_opt set_shield_breaker: &'static dyn BlockT,
        conveyor conveyor_opt set_conveyor: &'static dyn BlockT,
        titanium_conveyor titanium_conveyor_opt set_titanium_conveyor: &'static dyn BlockT,
        plastanium_conveyor plastanium_conveyor_opt set_plastanium_conveyor: &'static dyn BlockT,
        armored_conveyor armored_conveyor_opt set_armored_conveyor: &'static dyn BlockT,
        distributor distributor_opt set_distributor: &'static dyn BlockT,
        junction junction_opt set_junction: &'static dyn BlockT,
        item_bridge item_bridge_opt set_item_bridge: &'static dyn BlockT,
        phase_conveyor phase_conveyor_opt set_phase_conveyor: &'static dyn BlockT,
        sorter sorter_opt set_sorter: &'static dyn BlockT,
        inverted_sorter inverted_sorter_opt set_inverted_sorter: &'static dyn BlockT,
        router router_opt set_router: &'static dyn BlockT,
        overflow_gate overflow_gate_opt set_overflow_gate: &'static dyn BlockT,
        underflow_gate underflow_gate_opt set_underflow_gate: &'static dyn BlockT,
        unloader unloader_opt set_unloader: &'static dyn BlockT,
        mass_driver mass_driver_opt set_mass_driver: &'static dyn BlockT,
        duct duct_opt set_duct: &'static dyn BlockT,
        armored_duct armored_duct_opt set_armored_duct: &'static dyn BlockT,
        duct_router duct_router_opt set_duct_router: &'static dyn BlockT,
        overflow_duct overflow_duct_opt set_overflow_duct: &'static dyn BlockT,
        underflow_duct underflow_duct_opt set_underflow_duct: &'static dyn BlockT,
        duct_bridge duct_bridge_opt set_duct_bridge: &'static dyn BlockT,
        duct_unloader duct_unloader_opt set_duct_unloader: &'static dyn BlockT,
        surge_conveyor surge_conveyor_opt set_surge_conveyor: &'static dyn BlockT,
        surge_router surge_router_opt set_surge_router: &'static dyn BlockT,
        unit_cargo_loader unit_cargo_loader_opt set_unit_cargo_loader: &'static dyn BlockT,
        unit_cargo_unload_point unit_cargo_unload_point_opt set_unit_cargo_unload_point: &'static dyn BlockT,
        mechanical_pump mechanical_pump_opt set_mechanical_pump: &'static dyn BlockT,
        rotary_pump rotary_pump_opt set_rotary_pump: &'static dyn BlockT,
        impulse_pump impulse_pump_opt set_impulse_pump: &'static dyn BlockT,
        conduit conduit_opt set_conduit: &'static dyn BlockT,
        pulse_conduit pulse_conduit_opt set_pulse_conduit: &'static dyn BlockT,
        plated_conduit plated_conduit_opt set_plated_conduit: &'static dyn BlockT,
        liquid_router liquid_router_opt set_liquid_router: &'static dyn BlockT,
        liquid_container liquid_container_opt set_liquid_container: &'static dyn BlockT,
        liquid_tank liquid_tank_opt set_liquid_tank: &'static dyn BlockT,
        liquid_junction liquid_junction_opt set_liquid_junction: &'static dyn BlockT,
        bridge_conduit bridge_conduit_opt set_bridge_conduit: &'static dyn BlockT,
        phase_conduit phase_conduit_opt set_phase_conduit: &'static dyn BlockT,
        reinforced_pump reinforced_pump_opt set_reinforced_pump: &'static dyn BlockT,
        reinforced_conduit reinforced_conduit_opt set_reinforced_conduit: &'static dyn BlockT,
        reinforced_liquid_junction reinforced_liquid_junction_opt set_reinforced_liquid_junction: &'static dyn BlockT,
        reinforced_bridge_conduit reinforced_bridge_conduit_opt set_reinforced_bridge_conduit: &'static dyn BlockT,
        reinforced_liquid_router reinforced_liquid_router_opt set_reinforced_liquid_router: &'static dyn BlockT,
        reinforced_liquid_container reinforced_liquid_container_opt set_reinforced_liquid_container: &'static dyn BlockT,
        reinforced_liquid_tank reinforced_liquid_tank_opt set_reinforced_liquid_tank: &'static dyn BlockT,
        combustion_generator combustion_generator_opt set_combustion_generator: &'static dyn BlockT,
        thermal_generator thermal_generator_opt set_thermal_generator: &'static dyn BlockT,
        steam_generator steam_generator_opt set_steam_generator: &'static dyn BlockT,
        differential_generator differential_generator_opt set_differential_generator: &'static dyn BlockT,
        rtg_generator rtg_generator_opt set_rtg_generator: &'static dyn BlockT,
        solar_panel solar_panel_opt set_solar_panel: &'static dyn BlockT,
        large_solar_panel large_solar_panel_opt set_large_solar_panel: &'static dyn BlockT,
        thorium_reactor thorium_reactor_opt set_thorium_reactor: &'static dyn BlockT,
        impact_reactor impact_reactor_opt set_impact_reactor: &'static dyn BlockT,
        battery battery_opt set_battery: &'static dyn BlockT,
        battery_large battery_large_opt set_battery_large: &'static dyn BlockT,
        power_node power_node_opt set_power_node: &'static dyn BlockT,
        power_node_large power_node_large_opt set_power_node_large: &'static dyn BlockT,
        surge_tower surge_tower_opt set_surge_tower: &'static dyn BlockT,
        diode diode_opt set_diode: &'static dyn BlockT,
        turbine_condenser turbine_condenser_opt set_turbine_condenser: &'static dyn BlockT,
        vent_condenser vent_condenser_opt set_vent_condenser: &'static dyn BlockT,
        chemical_combustion_chamber chemical_combustion_chamber_opt set_chemical_combustion_chamber: &'static dyn BlockT,
        pyrolysis_generator pyrolysis_generator_opt set_pyrolysis_generator: &'static dyn BlockT,
        flux_reactor flux_reactor_opt set_flux_reactor: &'static dyn BlockT,
        neoplasia_reactor neoplasia_reactor_opt set_neoplasia_reactor: &'static dyn BlockT,
        beam_node beam_node_opt set_beam_node: &'static dyn BlockT,
        beam_tower beam_tower_opt set_beam_tower: &'static dyn BlockT,
        beam_link beam_link_opt set_beam_link: &'static dyn BlockT,
        mechanical_drill mechanical_drill_opt set_mechanical_drill: &'static dyn BlockT,
        pneumatic_drill pneumatic_drill_opt set_pneumatic_drill: &'static dyn BlockT,
        laser_drill laser_drill_opt set_laser_drill: &'static dyn BlockT,
        blast_drill blast_drill_opt set_blast_drill: &'static dyn BlockT,
        water_extractor water_extractor_opt set_water_extractor: &'static dyn BlockT,
        oil_extractor oil_extractor_opt set_oil_extractor: &'static dyn BlockT,
        cultivator cultivator_opt set_cultivator: &'static dyn BlockT,
        cliff_crusher cliff_crusher_opt set_cliff_crusher: &'static dyn BlockT,
        large_cliff_crusher large_cliff_crusher_opt set_large_cliff_crusher: &'static dyn BlockT,
        plasma_bore plasma_bore_opt set_plasma_bore: &'static dyn BlockT,
        large_plasma_bore large_plasma_bore_opt set_large_plasma_bore: &'static dyn BlockT,
        impact_drill impact_drill_opt set_impact_drill: &'static dyn BlockT,
        eruption_drill eruption_drill_opt set_eruption_drill: &'static dyn BlockT,
        core_shard core_shard_opt set_core_shard: &'static dyn BlockT,
        core_foundation core_foundation_opt set_core_foundation: &'static dyn BlockT,
        core_nucleus core_nucleus_opt set_core_nucleus: &'static dyn BlockT,
        vault vault_opt set_vault: &'static dyn BlockT,
        container container_opt set_container: &'static dyn BlockT,
        core_bastion core_bastion_opt set_core_bastion: &'static dyn BlockT,
        core_citadel core_citadel_opt set_core_citadel: &'static dyn BlockT,
        core_acropolis core_acropolis_opt set_core_acropolis: &'static dyn BlockT,
        reinforced_container reinforced_container_opt set_reinforced_container: &'static dyn BlockT,
        reinforced_vault reinforced_vault_opt set_reinforced_vault: &'static dyn BlockT,
        duo duo_opt set_duo: &'static dyn BlockT,
        scatter scatter_opt set_scatter: &'static dyn BlockT,
        scorch scorch_opt set_scorch: &'static dyn BlockT,
        hail hail_opt set_hail: &'static dyn BlockT,
        arc arc_opt set_arc: &'static dyn BlockT,
        wave wave_opt set_wave: &'static dyn BlockT,
        lancer lancer_opt set_lancer: &'static dyn BlockT,
        swarmer swarmer_opt set_swarmer: &'static dyn BlockT,
        salvo salvo_opt set_salvo: &'static dyn BlockT,
        fuse fuse_opt set_fuse: &'static dyn BlockT,
        ripple ripple_opt set_ripple: &'static dyn BlockT,
        cyclone cyclone_opt set_cyclone: &'static dyn BlockT,
        foreshadow foreshadow_opt set_foreshadow: &'static dyn BlockT,
        spectre spectre_opt set_spectre: &'static dyn BlockT,
        meltdown meltdown_opt set_meltdown: &'static dyn BlockT,
        segment segment_opt set_segment: &'static dyn BlockT,
        parallax parallax_opt set_parallax: &'static dyn BlockT,
        tsunami tsunami_opt set_tsunami: &'static dyn BlockT,
        breach breach_opt set_breach: &'static dyn BlockT,
        diffuse diffuse_opt set_diffuse: &'static dyn BlockT,
        sublimate sublimate_opt set_sublimate: &'static dyn BlockT,
        titan titan_opt set_titan: &'static dyn BlockT,
        disperse disperse_opt set_disperse: &'static dyn BlockT,
        afflict afflict_opt set_afflict: &'static dyn BlockT,
        lustre lustre_opt set_lustre: &'static dyn BlockT,
        scathe scathe_opt set_scathe: &'static dyn BlockT,
        smite smite_opt set_smite: &'static dyn BlockT,
        malign malign_opt set_malign: &'static dyn BlockT,
        ground_factory ground_factory_opt set_ground_factory: &'static dyn BlockT,
        air_factory air_factory_opt set_air_factory: &'static dyn BlockT,
        naval_factory naval_factory_opt set_naval_factory: &'static dyn BlockT,
        additive_reconstructor additive_reconstructor_opt set_additive_reconstructor: &'static dyn BlockT,
        multiplicative_reconstructor multiplicative_reconstructor_opt set_multiplicative_reconstructor: &'static dyn BlockT,
        exponential_reconstructor exponential_reconstructor_opt set_exponential_reconstructor: &'static dyn BlockT,
        tetrative_reconstructor tetrative_reconstructor_opt set_tetrative_reconstructor: &'static dyn BlockT,
        repair_point repair_point_opt set_repair_point: &'static dyn BlockT,
        repair_turret repair_turret_opt set_repair_turret: &'static dyn BlockT,
        tank_fabricator tank_fabricator_opt set_tank_fabricator: &'static dyn BlockT,
        ship_fabricator ship_fabricator_opt set_ship_fabricator: &'static dyn BlockT,
        mech_fabricator mech_fabricator_opt set_mech_fabricator: &'static dyn BlockT,
        tank_refabricator tank_refabricator_opt set_tank_refabricator: &'static dyn BlockT,
        ship_refabricator ship_refabricator_opt set_ship_refabricator: &'static dyn BlockT,
        mech_refabricator mech_refabricator_opt set_mech_refabricator: &'static dyn BlockT,
        prime_refabricator prime_refabricator_opt set_prime_refabricator: &'static dyn BlockT,
        tank_assembler tank_assembler_opt set_tank_assembler: &'static dyn BlockT,
        ship_assembler ship_assembler_opt set_ship_assembler: &'static dyn BlockT,
        mech_assembler mech_assembler_opt set_mech_assembler: &'static dyn BlockT,
        basic_assembler_module basic_assembler_module_opt set_basic_assembler_module: &'static dyn BlockT,
        unit_repair_tower unit_repair_tower_opt set_unit_repair_tower: &'static dyn BlockT,
        payload_conveyor payload_conveyor_opt set_payload_conveyor: &'static dyn BlockT,
        payload_router payload_router_opt set_payload_router: &'static dyn BlockT,
        reinforced_payload_conveyor reinforced_payload_conveyor_opt set_reinforced_payload_conveyor: &'static dyn BlockT,
        reinforced_payload_router reinforced_payload_router_opt set_reinforced_payload_router: &'static dyn BlockT,
        payload_mass_driver payload_mass_driver_opt set_payload_mass_driver: &'static dyn BlockT,
        large_payload_mass_driver large_payload_mass_driver_opt set_large_payload_mass_driver: &'static dyn BlockT,
        small_deconstructor small_deconstructor_opt set_small_deconstructor: &'static dyn BlockT,
        deconstructor deconstructor_opt set_deconstructor: &'static dyn BlockT,
        constructor constructor_opt set_constructor: &'static dyn BlockT,
        large_constructor large_constructor_opt set_large_constructor: &'static dyn BlockT,
        payload_loader payload_loader_opt set_payload_loader: &'static dyn BlockT,
        payload_unloader payload_unloader_opt set_payload_unloader: &'static dyn BlockT,
        message message_opt set_message: &'static dyn BlockT,
        switch_block switch_block_opt set_switch_block: &'static dyn BlockT,
        micro_processor micro_processor_opt set_micro_processor: &'static dyn BlockT,
        logic_processor logic_processor_opt set_logic_processor: &'static dyn BlockT,
        hyper_processor hyper_processor_opt set_hyper_processor: &'static dyn BlockT,
        large_logic_display large_logic_display_opt set_large_logic_display: &'static dyn BlockT,
        logic_display logic_display_opt set_logic_display: &'static dyn BlockT,
        tile_logic_display tile_logic_display_opt set_tile_logic_display: &'static dyn BlockT,
        memory_cell memory_cell_opt set_memory_cell: &'static dyn BlockT,
        memory_bank memory_bank_opt set_memory_bank: &'static dyn BlockT,
        canvas canvas_opt set_canvas: &'static dyn BlockT,
        large_canvas large_canvas_opt set_large_canvas: &'static dyn BlockT,
        reinforced_message reinforced_message_opt set_reinforced_message: &'static dyn BlockT,
        world_processor world_processor_opt set_world_processor: &'static dyn BlockT,
        world_cell world_cell_opt set_world_cell: &'static dyn BlockT,
        world_message world_message_opt set_world_message: &'static dyn BlockT,
        world_switch world_switch_opt set_world_switch: &'static dyn BlockT,
        launch_pad launch_pad_opt set_launch_pad: &'static dyn BlockT,
        advanced_launch_pad advanced_launch_pad_opt set_advanced_launch_pad: &'static dyn BlockT,
        landing_pad landing_pad_opt set_landing_pad: &'static dyn BlockT,
        interplanetary_accelerator interplanetary_accelerator_opt set_interplanetary_accelerator: &'static dyn BlockT,
    }
}

impl Blocks {
    /// `load()`
    pub fn load() {
        let air = AirBlock::new("air");
        Blocks::set_air(air);

        let spawn = SpawnBlock::new("spawn");
        Blocks::set_spawn(spawn);

        let remove_wall = RemoveWall::new("remove-wall");
        Blocks::set_remove_wall(remove_wall);

        let remove_ore = RemoveOre::new("remove-ore");
        Blocks::set_remove_ore(remove_ore);

        let cliff = Cliff::new("cliff");
        cliff.in_editor.set(false);
        cliff.save_data.set(true);
        Blocks::set_cliff(cliff);

        // Registers build blocks
        // no reference is needed here since they can be looked up by name later
        for i in 1..=Vars::maxBlockSize {
            ConstructBlock::new(i);
        }

        let deepwater = Floor::new("deep-water");
        deepwater.speed_multiplier.set(0.2);
        deepwater.variants.set(0);
        deepwater.liquid_drop.set(Liquids::water_opt());
        deepwater.liquid_multiplier.set(1.5);
        deepwater.is_liquid.set(true);
        deepwater.status.set(StatusEffects::wet_opt());
        deepwater.status_duration.set(120.0);
        deepwater.drown_time.set(200.0);
        deepwater.cache_layer.set(CacheLayer::water_opt());
        deepwater.albedo.set(0.9);
        deepwater.supports_overlay.set(true);
        Blocks::set_deepwater(deepwater);

        let water = Floor::new("shallow-water");
        water.speed_multiplier.set(0.5);
        water.variants.set(0);
        water.status.set(StatusEffects::wet_opt());
        water.status_duration.set(90.0);
        water.liquid_drop.set(Liquids::water_opt());
        water.is_liquid.set(true);
        water.cache_layer.set(CacheLayer::water_opt());
        water.albedo.set(0.9);
        water.supports_overlay.set(true);
        Blocks::set_water(water);

        let tainted_water = Floor::new("tainted-water");
        tainted_water.speed_multiplier.set(0.5);
        tainted_water.variants.set(0);
        tainted_water.status.set(StatusEffects::wet_opt());
        tainted_water.status_duration.set(90.0);
        tainted_water.liquid_drop.set(Liquids::water_opt());
        tainted_water.is_liquid.set(true);
        tainted_water.cache_layer.set(CacheLayer::water_opt());
        tainted_water.albedo.set(0.9);
        tainted_water.attributes.borrow_mut().set(Attribute::spores(), 0.15);
        tainted_water.supports_overlay.set(true);
        Blocks::set_tainted_water(tainted_water);

        let deep_tainted_water = Floor::new("deep-tainted-water");
        deep_tainted_water.speed_multiplier.set(0.18);
        deep_tainted_water.variants.set(0);
        deep_tainted_water.status.set(StatusEffects::wet_opt());
        deep_tainted_water.status_duration.set(140.0);
        deep_tainted_water.drown_time.set(200.0);
        deep_tainted_water.liquid_drop.set(Liquids::water_opt());
        deep_tainted_water.liquid_multiplier.set(1.5);
        deep_tainted_water.is_liquid.set(true);
        deep_tainted_water.cache_layer.set(CacheLayer::water_opt());
        deep_tainted_water.albedo.set(0.9);
        deep_tainted_water.attributes.borrow_mut().set(Attribute::spores(), 0.15);
        deep_tainted_water.supports_overlay.set(true);
        Blocks::set_deep_tainted_water(deep_tainted_water);

        let darksand_tainted_water = ShallowLiquid::new("darksand-tainted-water");
        darksand_tainted_water.speed_multiplier.set(0.75);
        darksand_tainted_water.status_duration.set(60.0);
        darksand_tainted_water.albedo.set(0.9);
        darksand_tainted_water.attributes.borrow_mut().set(Attribute::spores(), 0.1);
        darksand_tainted_water.supports_overlay.set(true);
        Blocks::set_darksand_tainted_water(darksand_tainted_water);

        let sand_water = ShallowLiquid::new("sand-water");
        sand_water.speed_multiplier.set(0.8);
        sand_water.status_duration.set(50.0);
        sand_water.albedo.set(0.9);
        sand_water.supports_overlay.set(true);
        Blocks::set_sand_water(sand_water);

        let darksand_water = ShallowLiquid::new("darksand-water");
        darksand_water.speed_multiplier.set(0.8);
        darksand_water.status_duration.set(50.0);
        darksand_water.albedo.set(0.9);
        darksand_water.supports_overlay.set(true);
        Blocks::set_darksand_water(darksand_water);

        let tar = Floor::new("tar");
        tar.drown_time.set(230.0);
        tar.status.set(StatusEffects::tarred_opt());
        tar.status_duration.set(240.0);
        tar.speed_multiplier.set(0.19);
        tar.variants.set(0);
        tar.liquid_drop.set(Liquids::oil_opt());
        tar.is_liquid.set(true);
        tar.cache_layer.set(CacheLayer::tar_opt());
        tar.obstructs_light.set(true);
        Blocks::set_tar(tar);

        let cryofluid = Floor::new("pooled-cryofluid");
        cryofluid.supports_overlay.set(true);
        cryofluid.overlay_alpha.set(0.35);
        cryofluid.drown_time.set(150.0);
        cryofluid.status.set(StatusEffects::freezing_opt());
        cryofluid.status_duration.set(240.0);
        cryofluid.speed_multiplier.set(0.5);
        cryofluid.variants.set(0);
        cryofluid.liquid_drop.set(Liquids::cryofluid_opt());
        cryofluid.liquid_multiplier.set(0.5);
        cryofluid.is_liquid.set(true);
        cryofluid.cache_layer.set(CacheLayer::cryofluid_opt());
        cryofluid.emit_light.set(true);
        cryofluid.light_radius.set(25.0);
        cryofluid.light_color.set({ let mut c = Color::cyan; c.set_a(0.19); c });
        cryofluid.obstructs_light.set(true);
        cryofluid.force_draw_light.set(true);
        Blocks::set_cryofluid(cryofluid);

        let slag = Floor::new("molten-slag");
        slag.drown_time.set(230.0);
        slag.status.set(StatusEffects::melting_opt());
        slag.status_duration.set(240.0);
        slag.speed_multiplier.set(0.19);
        slag.variants.set(0);
        slag.liquid_drop.set(Liquids::slag_opt());
        slag.is_liquid.set(true);
        slag.cache_layer.set(CacheLayer::slag_opt());
        slag.attributes.borrow_mut().set(Attribute::heat(), 0.85);
        slag.emit_light.set(true);
        slag.light_radius.set(40.0);
        slag.light_color.set({ let mut c = Color::orange; c.set_a(0.38); c });
        slag.obstructs_light.set(true);
        slag.force_draw_light.set(true);
        Blocks::set_slag(slag);

        let space = Floor::new("space");
        space.cache_layer.set(CacheLayer::space_opt());
        space.placeable_on.set(false);
        space.solid.set(true);
        space.variants.set(0);
        space.can_shadow.set(false);
        space.draw_edge_out.set(false);
        space.supports_being_overlaid.set(false);
        Blocks::set_space(space);

        let empty = EmptyFloor::new("empty");
        Blocks::set_empty(empty);

        let stone = Floor::new("stone");
        Blocks::set_stone(stone);

        let craters = Floor::new("crater-stone");
        craters.variants.set(3);
        craters.blend_group.set(Some(stone as &dyn BlockT));
        Blocks::set_craters(craters);

        let charr = Floor::new("char");
        charr.blend_group.set(Some(stone as &dyn BlockT));
        charr.attributes.borrow_mut().set(Attribute::water(), -0.25);
        Blocks::set_charr(charr);

        let basalt = Floor::new("basalt");
        basalt.attributes.borrow_mut().set(Attribute::water(), -0.25);
        Blocks::set_basalt(basalt);

        let hotrock = Floor::new("hotrock");
        hotrock.attributes.borrow_mut().set(Attribute::heat(), 0.5);
        hotrock.attributes.borrow_mut().set(Attribute::water(), -0.5);
        hotrock.blend_group.set(Some(basalt as &dyn BlockT));
        hotrock.emit_light.set(true);
        hotrock.light_radius.set(30.0);
        hotrock.light_color.set({ let mut c = Color::orange; c.set_a(0.15); c });
        Blocks::set_hotrock(hotrock);

        let magmarock = Floor::new("magmarock");
        magmarock.attributes.borrow_mut().set(Attribute::heat(), 0.75);
        magmarock.attributes.borrow_mut().set(Attribute::water(), -0.75);
        magmarock.blend_group.set(Some(basalt as &dyn BlockT));
        magmarock.emit_light.set(true);
        magmarock.light_radius.set(50.0);
        magmarock.light_color.set({ let mut c = Color::orange; c.set_a(0.3); c });
        Blocks::set_magmarock(magmarock);

        let sand = Floor::new("sand-floor");
        sand.item_drop.set(Items::sand_opt());
        sand.player_unmineable.set(true);
        sand.attributes.borrow_mut().set(Attribute::oil(), 0.7);
        Blocks::set_sand(sand);

        let darksand = Floor::new("darksand");
        darksand.item_drop.set(Items::sand_opt());
        darksand.player_unmineable.set(true);
        darksand.attributes.borrow_mut().set(Attribute::oil(), 1.5);
        Blocks::set_darksand(darksand);

        let dirt = Floor::new("dirt");
        Blocks::set_dirt(dirt);

        let mud = Floor::new("mud");
        mud.speed_multiplier.set(0.6);
        mud.variants.set(3);
        mud.status.set(StatusEffects::muddy_opt());
        mud.status_duration.set(30.0);
        mud.attributes.borrow_mut().set(Attribute::water(), 1.0);
        mud.cache_layer.set(CacheLayer::mud_opt());
        *mud.walk_sound.borrow_mut() = Sounds::stepMud();
        mud.walk_sound_volume.set(0.08);
        mud.walk_sound_pitch_min.set(0.4);
        mud.walk_sound_pitch_max.set(0.5);
        Blocks::set_mud(mud);

        ShallowLiquid::of(Blocks::darksand_tainted_water()).set(Blocks::tainted_water(), Blocks::darksand());
        ShallowLiquid::of(Blocks::sand_water()).set(Blocks::water(), Blocks::sand());
        ShallowLiquid::of(Blocks::darksand_water()).set(Blocks::water(), Blocks::darksand());

        let dacite = Floor::new("dacite");
        Blocks::set_dacite(dacite);

        let rhyolite = Floor::new("rhyolite");
        rhyolite.attributes.borrow_mut().set(Attribute::water(), -1.0);
        Blocks::set_rhyolite(rhyolite);

        let rhyolite_crater = Floor::new("rhyolite-crater");
        rhyolite_crater.attributes.borrow_mut().set(Attribute::water(), -1.0);
        rhyolite_crater.blend_group.set(Some(rhyolite as &dyn BlockT));
        Blocks::set_rhyolite_crater(rhyolite_crater);

        let rough_rhyolite = Floor::new("rough-rhyolite");
        rough_rhyolite.attributes.borrow_mut().set(Attribute::water(), -1.0);
        rough_rhyolite.variants.set(3);
        Blocks::set_rough_rhyolite(rough_rhyolite);

        let regolith = Floor::new("regolith");
        regolith.attributes.borrow_mut().set(Attribute::water(), -1.0);
        Blocks::set_regolith(regolith);

        let yellow_stone = Floor::new("yellow-stone");
        yellow_stone.attributes.borrow_mut().set(Attribute::water(), -1.0);
        Blocks::set_yellow_stone(yellow_stone);

        let carbon_stone = Floor::new("carbon-stone");
        carbon_stone.attributes.borrow_mut().set(Attribute::water(), -1.0);
        carbon_stone.variants.set(4);
        Blocks::set_carbon_stone(carbon_stone);

        let ferric_stone = Floor::new("ferric-stone");
        ferric_stone.attributes.borrow_mut().set(Attribute::water(), -1.0);
        Blocks::set_ferric_stone(ferric_stone);

        let ferric_craters = Floor::new("ferric-craters");
        ferric_craters.variants.set(3);
        ferric_craters.attributes.borrow_mut().set(Attribute::water(), -1.0);
        ferric_craters.blend_group.set(Some(ferric_stone as &dyn BlockT));
        Blocks::set_ferric_craters(ferric_craters);

        let beryllic_stone = Floor::new("beryllic-stone");
        beryllic_stone.variants.set(4);
        Blocks::set_beryllic_stone(beryllic_stone);

        let crystalline_stone = Floor::new("crystalline-stone");
        crystalline_stone.variants.set(5);
        Blocks::set_crystalline_stone(crystalline_stone);

        let crystal_floor = Floor::new("crystal-floor");
        crystal_floor.variants.set(4);
        Blocks::set_crystal_floor(crystal_floor);

        let yellow_stone_plates = Floor::new("yellow-stone-plates");
        yellow_stone_plates.variants.set(3);
        Blocks::set_yellow_stone_plates(yellow_stone_plates);

        let red_stone = Floor::new("red-stone");
        red_stone.attributes.borrow_mut().set(Attribute::water(), -1.0);
        red_stone.variants.set(4);
        Blocks::set_red_stone(red_stone);

        let dense_red_stone = Floor::new("dense-red-stone");
        dense_red_stone.attributes.borrow_mut().set(Attribute::water(), -1.0);
        dense_red_stone.variants.set(4);
        Blocks::set_dense_red_stone(dense_red_stone);

        let red_ice = Floor::new("red-ice");
        red_ice.drag_multiplier.set(0.4);
        red_ice.speed_multiplier.set(0.9);
        red_ice.attributes.borrow_mut().set(Attribute::water(), 0.4);
        Blocks::set_red_ice(red_ice);

        let arkycite_floor = Floor::new("arkycite-floor");
        arkycite_floor.speed_multiplier.set(0.3);
        arkycite_floor.variants.set(0);
        arkycite_floor.liquid_drop.set(Liquids::arkycite_opt());
        arkycite_floor.is_liquid.set(true);
        //TODO no status for now
        //status = StatusEffects.slow
        //statusDuration = 120f
        arkycite_floor.drown_time.set(200.0);
        arkycite_floor.cache_layer.set(CacheLayer::arkycite_opt());
        arkycite_floor.albedo.set(0.9);
        arkycite_floor.obstructs_light.set(true);
        Blocks::set_arkycite_floor(arkycite_floor);

        let arkyic_stone = Floor::new("arkyic-stone");
        arkyic_stone.variants.set(3);
        Blocks::set_arkyic_stone(arkyic_stone);

        let rhyolite_vent = SteamVent::new("rhyolite-vent");
        rhyolite_vent.parent.set(Some(rhyolite as &dyn BlockT));
        rhyolite_vent.blend_group.set(Some(rhyolite as &dyn BlockT));
        rhyolite_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_rhyolite_vent(rhyolite_vent);

        let carbon_vent = SteamVent::new("carbon-vent");
        carbon_vent.parent.set(Some(carbon_stone as &dyn BlockT));
        carbon_vent.blend_group.set(Some(carbon_stone as &dyn BlockT));
        carbon_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_carbon_vent(carbon_vent);

        let arkyic_vent = SteamVent::new("arkyic-vent");
        arkyic_vent.parent.set(Some(arkyic_stone as &dyn BlockT));
        arkyic_vent.blend_group.set(Some(arkyic_stone as &dyn BlockT));
        arkyic_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_arkyic_vent(arkyic_vent);

        let yellow_stone_vent = SteamVent::new("yellow-stone-vent");
        yellow_stone_vent.parent.set(Some(yellow_stone as &dyn BlockT));
        yellow_stone_vent.blend_group.set(Some(yellow_stone as &dyn BlockT));
        yellow_stone_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_yellow_stone_vent(yellow_stone_vent);

        let red_stone_vent = SteamVent::new("red-stone-vent");
        red_stone_vent.parent.set(Some(dense_red_stone as &dyn BlockT));
        red_stone_vent.blend_group.set(Some(dense_red_stone as &dyn BlockT));
        red_stone_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_red_stone_vent(red_stone_vent);

        let crystalline_vent = SteamVent::new("crystalline-vent");
        crystalline_vent.parent.set(Some(crystalline_stone as &dyn BlockT));
        crystalline_vent.blend_group.set(Some(crystalline_stone as &dyn BlockT));
        crystalline_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_crystalline_vent(crystalline_vent);

        let stone_vent = SteamVent::new("stone-vent");
        stone_vent.parent.set(Some(stone as &dyn BlockT));
        stone_vent.blend_group.set(Some(stone as &dyn BlockT));
        stone_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_stone_vent(stone_vent);

        let basalt_vent = SteamVent::new("basalt-vent");
        basalt_vent.parent.set(Some(basalt as &dyn BlockT));
        basalt_vent.blend_group.set(Some(basalt as &dyn BlockT));
        basalt_vent.attributes.borrow_mut().set(Attribute::steam(), 1.0);
        Blocks::set_basalt_vent(basalt_vent);

        let redmat = Floor::new("redmat");
        Blocks::set_redmat(redmat);

        let bluemat = Floor::new("bluemat");
        Blocks::set_bluemat(bluemat);

        let grass = Floor::new("grass");
        //TODO grass needs a bush? classic had grass bushes.
        grass.attributes.borrow_mut().set(Attribute::water(), 0.1);
        Blocks::set_grass(grass);

        let salt = Floor::new("salt");
        salt.variants.set(0);
        salt.attributes.borrow_mut().set(Attribute::water(), -0.3);
        salt.attributes.borrow_mut().set(Attribute::oil(), 0.3);
        Blocks::set_salt(salt);

        let snow = Floor::new("snow");
        snow.attributes.borrow_mut().set(Attribute::water(), 0.2);
        snow.albedo.set(0.7);
        Blocks::set_snow(snow);

        let ice = Floor::new("ice");
        ice.drag_multiplier.set(0.35);
        ice.speed_multiplier.set(0.9);
        ice.attributes.borrow_mut().set(Attribute::water(), 0.4);
        ice.albedo.set(0.65);
        Blocks::set_ice(ice);

        let ice_snow = Floor::new("ice-snow");
        ice_snow.drag_multiplier.set(0.6);
        ice_snow.variants.set(3);
        ice_snow.attributes.borrow_mut().set(Attribute::water(), 0.3);
        ice_snow.albedo.set(0.6);
        Blocks::set_ice_snow(ice_snow);

        let shale = Floor::new("shale");
        shale.variants.set(3);
        shale.attributes.borrow_mut().set(Attribute::oil(), 2.0);
        Blocks::set_shale(shale);

        let moss = Floor::new("moss");
        moss.variants.set(3);
        moss.attributes.borrow_mut().set(Attribute::spores(), 0.15);
        Blocks::set_moss(moss);

        let core_zone = Floor::new("core-zone");
        core_zone.variants.set(0);
        core_zone.allow_core_placement.set(true);
        Blocks::set_core_zone(core_zone);

        let spore_moss = Floor::new("spore-moss");
        spore_moss.variants.set(3);
        spore_moss.attributes.borrow_mut().set(Attribute::spores(), 0.3);
        Blocks::set_spore_moss(spore_moss);

        let stone_wall = StaticWall::new("stone-wall");
        stone_wall.attributes.borrow_mut().set(Attribute::sand(), 1.0);
        Blocks::set_stone_wall(stone_wall);

        let spore_wall = StaticWall::new("spore-wall");
        Floor::of(tainted_water).wall.set(Some(spore_wall as &dyn BlockT));
        Floor::of(deep_tainted_water).wall.set(Some(spore_wall as &dyn BlockT));
        Floor::of(spore_moss).wall.set(Some(spore_wall as &dyn BlockT));
        Blocks::set_spore_wall(spore_wall);

        let dirt_wall = StaticWall::new("dirt-wall");
        Blocks::set_dirt_wall(dirt_wall);

        let dacite_wall = StaticWall::new("dacite-wall");
        Blocks::set_dacite_wall(dacite_wall);

        let ice_wall = StaticWall::new("ice-wall");
        Floor::of(ice_snow).wall.set(Some(ice_wall as &dyn BlockT));
        ice_wall.albedo.set(0.6);
        Blocks::set_ice_wall(ice_wall);

        let snow_wall = StaticWall::new("snow-wall");
        Blocks::set_snow_wall(snow_wall);

        let dune_wall = StaticWall::new("dune-wall");
        Floor::of(hotrock).wall.set(Some(dune_wall as &dyn BlockT));
        Floor::of(magmarock).wall.set(Some(dune_wall as &dyn BlockT));
        Floor::of(basalt).wall.set(Some(dune_wall as &dyn BlockT));
        Floor::of(darksand_water).wall.set(Some(dune_wall as &dyn BlockT));
        Floor::of(darksand_tainted_water).wall.set(Some(dune_wall as &dyn BlockT));
        dune_wall.attributes.borrow_mut().set(Attribute::sand(), 2.0);
        Blocks::set_dune_wall(dune_wall);

        let regolith_wall = StaticWall::new("regolith-wall");
        Floor::of(regolith).wall.set(Some(regolith_wall as &dyn BlockT));
        regolith_wall.attributes.borrow_mut().set(Attribute::sand(), 1.0);
        Blocks::set_regolith_wall(regolith_wall);

        let yellow_stone_wall = StaticWall::new("yellow-stone-wall");
        Floor::of(yellow_stone).wall.set(Some(yellow_stone_wall as &dyn BlockT));
        Floor::of(slag).wall.set(Some(yellow_stone_wall as &dyn BlockT));
        Floor::of(yellow_stone_plates).wall.set(Some(yellow_stone_wall as &dyn BlockT));
        yellow_stone_wall.attributes.borrow_mut().set(Attribute::sand(), 1.5);
        Blocks::set_yellow_stone_wall(yellow_stone_wall);

        let rhyolite_wall = StaticWall::new("rhyolite-wall");
        Floor::of(rhyolite).wall.set(Some(rhyolite_wall as &dyn BlockT));
        Floor::of(rhyolite_crater).wall.set(Some(rhyolite_wall as &dyn BlockT));
        Floor::of(rough_rhyolite).wall.set(Some(rhyolite_wall as &dyn BlockT));
        rhyolite_wall.attributes.borrow_mut().set(Attribute::sand(), 1.0);
        Blocks::set_rhyolite_wall(rhyolite_wall);

        let carbon_wall = StaticWall::new("carbon-wall");
        Floor::of(carbon_stone).wall.set(Some(carbon_wall as &dyn BlockT));
        carbon_wall.attributes.borrow_mut().set(Attribute::sand(), 0.7);
        Blocks::set_carbon_wall(carbon_wall);

        let ferric_stone_wall = StaticWall::new("ferric-stone-wall");
        Floor::of(ferric_stone).wall.set(Some(ferric_stone_wall as &dyn BlockT));
        ferric_stone_wall.attributes.borrow_mut().set(Attribute::sand(), 0.5);
        Blocks::set_ferric_stone_wall(ferric_stone_wall);

        let beryllic_stone_wall = StaticWall::new("beryllic-stone-wall");
        Floor::of(beryllic_stone).wall.set(Some(beryllic_stone_wall as &dyn BlockT));
        beryllic_stone_wall.attributes.borrow_mut().set(Attribute::sand(), 1.2);
        Blocks::set_beryllic_stone_wall(beryllic_stone_wall);

        let arkyic_wall = StaticWall::new("arkyic-wall");
        arkyic_wall.variants.set(3);
        Floor::of(arkycite_floor).wall.set(Some(arkyic_wall as &dyn BlockT));
        Floor::of(arkyic_stone).wall.set(Some(arkyic_wall as &dyn BlockT));
        Blocks::set_arkyic_wall(arkyic_wall);

        let crystalline_stone_wall = StaticWall::new("crystalline-stone-wall");
        crystalline_stone_wall.variants.set(4);
        Floor::of(crystalline_stone).wall.set(Some(crystalline_stone_wall as &dyn BlockT));
        Floor::of(crystal_floor).wall.set(Some(crystalline_stone_wall as &dyn BlockT));
        Blocks::set_crystalline_stone_wall(crystalline_stone_wall);

        let red_ice_wall = StaticWall::new("red-ice-wall");
        Floor::of(red_ice).wall.set(Some(red_ice_wall as &dyn BlockT));
        Blocks::set_red_ice_wall(red_ice_wall);

        let red_stone_wall = StaticWall::new("red-stone-wall");
        Floor::of(red_stone).wall.set(Some(red_stone_wall as &dyn BlockT));
        Floor::of(dense_red_stone).wall.set(Some(red_stone_wall as &dyn BlockT));
        red_stone_wall.attributes.borrow_mut().set(Attribute::sand(), 1.5);
        Blocks::set_red_stone_wall(red_stone_wall);

        let red_diamond_wall = StaticTree::new("red-diamond-wall");
        red_diamond_wall.variants.set(3);
        Blocks::set_red_diamond_wall(red_diamond_wall);

        let sand_wall = StaticWall::new("sand-wall");
        Floor::of(sand_water).wall.set(Some(sand_wall as &dyn BlockT));
        Floor::of(water).wall.set(Some(sand_wall as &dyn BlockT));
        Floor::of(deepwater).wall.set(Some(sand_wall as &dyn BlockT));
        Floor::of(sand).wall.set(Some(sand_wall as &dyn BlockT));
        sand_wall.attributes.borrow_mut().set(Attribute::sand(), 2.0);
        Blocks::set_sand_wall(sand_wall);

        let salt_wall = StaticWall::new("salt-wall");
        Blocks::set_salt_wall(salt_wall);

        let shrubs = StaticWall::new("shrubs");
        Blocks::set_shrubs(shrubs);

        let shale_wall = StaticWall::new("shale-wall");
        Blocks::set_shale_wall(shale_wall);

        let spore_pine = StaticTree::new("spore-pine");
        Floor::of(moss).wall.set(Some(spore_pine as &dyn BlockT));
        Blocks::set_spore_pine(spore_pine);

        let snow_pine = StaticTree::new("snow-pine");
        Blocks::set_snow_pine(snow_pine);

        let pine = StaticTree::new("pine");
        Blocks::set_pine(pine);

        let white_tree_dead = TreeBlock::new("white-tree-dead");
        Blocks::set_white_tree_dead(white_tree_dead);

        let white_tree = TreeBlock::new("white-tree");
        Blocks::set_white_tree(white_tree);

        let spore_cluster = Prop::new("spore-cluster");
        spore_cluster.variants.set(3);
        *spore_cluster.break_sound.borrow_mut() = Sounds::plantBreak();
        spore_cluster.obstructs_light.set(false);
        Blocks::set_spore_cluster(spore_cluster);

        let redweed = Seaweed::new("redweed");
        redweed.variants.set(3);
        Floor::of(redmat).decoration.set(Some(redweed as &dyn BlockT));
        Blocks::set_redweed(redweed);

        let purbush = SeaBush::new("pur-bush");
        Floor::of(bluemat).decoration.set(Some(purbush as &dyn BlockT));
        Blocks::set_purbush(purbush);

        let yellow_coral = SeaBush::new("yellowcoral");
        yellow_coral.lobes_min.set(2);
        yellow_coral.lobes_max.set(3);
        yellow_coral.mag_max.set(8.0);
        yellow_coral.mag_min.set(2.0);
        yellow_coral.origin.set(0.3);
        yellow_coral.spread.set(40.0);
        yellow_coral.scl_min.set(60.0);
        yellow_coral.scl_max.set(100.0);
        Blocks::set_yellow_coral(yellow_coral);

        let boulder = StaticProp::new("boulder");
        boulder.variants.set(2);
        Floor::of(stone).decoration.set(Some(boulder as &dyn BlockT));
        Floor::of(craters).decoration.set(Some(boulder as &dyn BlockT));
        Floor::of(charr).decoration.set(Some(boulder as &dyn BlockT));
        Blocks::set_boulder(boulder);

        let snow_boulder = StaticProp::new("snow-boulder");
        snow_boulder.variants.set(2);
        Floor::of(snow).decoration.set(Some(snow_boulder as &dyn BlockT));
        Floor::of(ice).decoration.set(Some(snow_boulder as &dyn BlockT));
        Floor::of(ice_snow).decoration.set(Some(snow_boulder as &dyn BlockT));
        Floor::of(salt).decoration.set(Some(snow_boulder as &dyn BlockT));
        Blocks::set_snow_boulder(snow_boulder);

        let shale_boulder = StaticProp::new("shale-boulder");
        shale_boulder.variants.set(2);
        Floor::of(shale).decoration.set(Some(shale_boulder as &dyn BlockT));
        Blocks::set_shale_boulder(shale_boulder);

        let sand_boulder = StaticProp::new("sand-boulder");
        sand_boulder.variants.set(2);
        Floor::of(sand).decoration.set(Some(sand_boulder as &dyn BlockT));
        Blocks::set_sand_boulder(sand_boulder);

        let dacite_boulder = StaticProp::new("dacite-boulder");
        dacite_boulder.variants.set(2);
        Floor::of(dacite).decoration.set(Some(dacite_boulder as &dyn BlockT));
        Blocks::set_dacite_boulder(dacite_boulder);

        let basalt_boulder = StaticProp::new("basalt-boulder");
        basalt_boulder.variants.set(2);
        Floor::of(basalt).decoration.set(Some(basalt_boulder as &dyn BlockT));
        Floor::of(hotrock).decoration.set(Some(basalt_boulder as &dyn BlockT));
        Floor::of(darksand).decoration.set(Some(basalt_boulder as &dyn BlockT));
        Floor::of(magmarock).decoration.set(Some(basalt_boulder as &dyn BlockT));
        Blocks::set_basalt_boulder(basalt_boulder);

        let carbon_boulder = StaticProp::new("carbon-boulder");
        carbon_boulder.variants.set(2);
        Floor::of(carbon_stone).decoration.set(Some(carbon_boulder as &dyn BlockT));
        Blocks::set_carbon_boulder(carbon_boulder);

        let ferric_boulder = StaticProp::new("ferric-boulder");
        ferric_boulder.variants.set(2);
        Floor::of(ferric_stone).decoration.set(Some(ferric_boulder as &dyn BlockT));
        Floor::of(ferric_craters).decoration.set(Some(ferric_boulder as &dyn BlockT));
        Blocks::set_ferric_boulder(ferric_boulder);

        let beryllic_boulder = StaticProp::new("beryllic-boulder");
        beryllic_boulder.variants.set(2);
        Floor::of(beryllic_stone).decoration.set(Some(beryllic_boulder as &dyn BlockT));
        Blocks::set_beryllic_boulder(beryllic_boulder);

        let yellow_stone_boulder = StaticProp::new("yellow-stone-boulder");
        yellow_stone_boulder.variants.set(2);
        Floor::of(yellow_stone).decoration.set(Some(yellow_stone_boulder as &dyn BlockT));
        Floor::of(regolith).decoration.set(Some(yellow_stone_boulder as &dyn BlockT));
        Floor::of(yellow_stone_plates).decoration.set(Some(yellow_stone_boulder as &dyn BlockT));
        Blocks::set_yellow_stone_boulder(yellow_stone_boulder);

        let arkyic_boulder = Prop::new("arkyic-boulder");
        arkyic_boulder.variants.set(3);
        arkyic_boulder.custom_shadow.set(true);
        Floor::of(arkyic_stone).decoration.set(Some(arkyic_boulder as &dyn BlockT));
        arkyic_boulder.obstructs_light.set(false);
        Blocks::set_arkyic_boulder(arkyic_boulder);

        let crystal_cluster = TallBlock::new("crystal-cluster");
        crystal_cluster.variants.set(3);
        crystal_cluster.clip_size.set(128.0);
        Blocks::set_crystal_cluster(crystal_cluster);

        let vibrant_crystal_cluster = TallBlock::new("vibrant-crystal-cluster");
        vibrant_crystal_cluster.variants.set(3);
        vibrant_crystal_cluster.clip_size.set(128.0);
        Blocks::set_vibrant_crystal_cluster(vibrant_crystal_cluster);

        let crystal_blocks = TallBlock::new("crystal-blocks");
        crystal_blocks.variants.set(3);
        crystal_blocks.clip_size.set(128.0);
        crystal_blocks.shadow_alpha.set(0.5);
        crystal_blocks.shadow_offset.set(-2.5);
        Blocks::set_crystal_blocks(crystal_blocks);

        let crystal_orbs = TallBlock::new("crystal-orbs");
        crystal_orbs.variants.set(3);
        crystal_orbs.clip_size.set(128.0);
        crystal_orbs.shadow_alpha.set(0.5);
        crystal_orbs.shadow_offset.set(-2.5);
        Blocks::set_crystal_orbs(crystal_orbs);

        let crystalline_boulder = StaticProp::new("crystalline-boulder");
        crystalline_boulder.variants.set(2);
        Floor::of(crystalline_stone).decoration.set(Some(crystalline_boulder as &dyn BlockT));
        Blocks::set_crystalline_boulder(crystalline_boulder);

        let red_ice_boulder = StaticProp::new("red-ice-boulder");
        red_ice_boulder.variants.set(3);
        Floor::of(red_ice).decoration.set(Some(red_ice_boulder as &dyn BlockT));
        Blocks::set_red_ice_boulder(red_ice_boulder);

        let rhyolite_boulder = StaticProp::new("rhyolite-boulder");
        rhyolite_boulder.variants.set(3);
        Floor::of(rhyolite).decoration.set(Some(rhyolite_boulder as &dyn BlockT));
        Floor::of(rough_rhyolite).decoration.set(Some(rhyolite_boulder as &dyn BlockT));
        Blocks::set_rhyolite_boulder(rhyolite_boulder);

        let red_stone_boulder = StaticProp::new("red-stone-boulder");
        red_stone_boulder.variants.set(4);
        Floor::of(dense_red_stone).decoration.set(Some(red_stone_boulder as &dyn BlockT));
        Floor::of(red_stone).decoration.set(Some(red_stone_boulder as &dyn BlockT));
        Blocks::set_red_stone_boulder(red_stone_boulder);

        let metal_floor = Floor::new_variants("metal-floor", 0);
        Blocks::set_metal_floor(metal_floor);

        let metal_floor_damaged = Floor::new_variants("metal-floor-damaged", 3);
        Blocks::set_metal_floor_damaged(metal_floor_damaged);

        let metal_floor2 = Floor::new_variants("metal-floor-2", 0);
        Blocks::set_metal_floor2(metal_floor2);

        let metal_floor3 = Floor::new_variants("metal-floor-3", 0);
        Blocks::set_metal_floor3(metal_floor3);

        let metal_floor4 = Floor::new_variants("metal-floor-4", 0);
        Blocks::set_metal_floor4(metal_floor4);

        let metal_floor5 = Floor::new_variants("metal-floor-5", 0);
        Blocks::set_metal_floor5(metal_floor5);

        let dark_panel1 = Floor::new_variants("dark-panel-1", 0);
        Blocks::set_dark_panel1(dark_panel1);

        let dark_panel2 = Floor::new_variants("dark-panel-2", 0);
        Blocks::set_dark_panel2(dark_panel2);

        let dark_panel3 = Floor::new_variants("dark-panel-3", 0);
        Blocks::set_dark_panel3(dark_panel3);

        let dark_panel4 = Floor::new_variants("dark-panel-4", 0);
        Blocks::set_dark_panel4(dark_panel4);

        let dark_panel5 = Floor::new_variants("dark-panel-5", 0);
        Blocks::set_dark_panel5(dark_panel5);

        let dark_panel6 = Floor::new_variants("dark-panel-6", 0);
        Blocks::set_dark_panel6(dark_panel6);

        let dark_metal = StaticWall::new("dark-metal");
        Blocks::set_dark_metal(dark_metal);

        let metal_tiles1 = Floor::new("metal-tiles-1");
        metal_tiles1.autotile.set(true);
        metal_tiles1.draw_edge_out.set(false);
        metal_tiles1.draw_edge_in.set(false);
        Blocks::set_metal_tiles1(metal_tiles1);

        let metal_tiles2 = Floor::new("metal-tiles-2");
        metal_tiles2.autotile.set(true);
        metal_tiles2.draw_edge_out.set(false);
        metal_tiles2.draw_edge_in.set(false);
        Blocks::set_metal_tiles2(metal_tiles2);

        let metal_tiles3 = Floor::new("metal-tiles-3");
        metal_tiles3.autotile.set(true);
        metal_tiles3.draw_edge_out.set(false);
        metal_tiles3.draw_edge_in.set(false);
        Blocks::set_metal_tiles3(metal_tiles3);

        let metal_tiles4 = Floor::new("metal-tiles-4");
        metal_tiles4.autotile.set(true);
        metal_tiles4.draw_edge_out.set(false);
        metal_tiles4.draw_edge_in.set(false);
        Blocks::set_metal_tiles4(metal_tiles4);

        let metal_tiles5 = Floor::new("metal-tiles-5");
        metal_tiles5.autotile.set(true);
        metal_tiles5.draw_edge_out.set(false);
        metal_tiles5.draw_edge_in.set(false);
        Blocks::set_metal_tiles5(metal_tiles5);

        let metal_tiles6 = Floor::new("metal-tiles-6");
        metal_tiles6.autotile.set(true);
        metal_tiles6.draw_edge_out.set(false);
        metal_tiles6.draw_edge_in.set(false);
        metal_tiles6.emit_light.set(true);
        metal_tiles6.light_radius.set(30.0);
        metal_tiles6.light_color.set({ let mut c = Team::crux().color.get(); c.set_a(0.3); c });
        Blocks::set_metal_tiles6(metal_tiles6);

        let metal_tiles7 = Floor::new("metal-tiles-7");
        metal_tiles7.autotile.set(true);
        metal_tiles7.draw_edge_out.set(false);
        metal_tiles7.draw_edge_in.set(false);
        metal_tiles7.autotile_mid_variants.set(9);
        Blocks::set_metal_tiles7(metal_tiles7);

        let metal_tiles8 = Floor::new("metal-tiles-8");
        metal_tiles8.autotile.set(true);
        metal_tiles8.draw_edge_out.set(false);
        metal_tiles8.draw_edge_in.set(false);
        metal_tiles8.autotile_mid_variants.set(2);
        Blocks::set_metal_tiles8(metal_tiles8);

        let metal_tiles9 = Floor::new("metal-tiles-9");
        metal_tiles9.autotile.set(true);
        metal_tiles9.draw_edge_out.set(false);
        metal_tiles9.draw_edge_in.set(false);
        Blocks::set_metal_tiles9(metal_tiles9);

        let metal_tiles10 = Floor::new("metal-tiles-10");
        metal_tiles10.autotile.set(true);
        metal_tiles10.draw_edge_out.set(false);
        metal_tiles10.draw_edge_in.set(false);
        Blocks::set_metal_tiles10(metal_tiles10);

        let metal_tiles11 = Floor::new("metal-tiles-11");
        metal_tiles11.autotile.set(true);
        metal_tiles11.draw_edge_out.set(false);
        metal_tiles11.draw_edge_in.set(false);
        metal_tiles11.autotile_variants.set(3);
        Blocks::set_metal_tiles11(metal_tiles11);

        let metal_tiles12 = Floor::new("metal-tiles-12");
        metal_tiles12.autotile.set(true);
        metal_tiles12.draw_edge_out.set(false);
        metal_tiles12.draw_edge_in.set(false);
        metal_tiles12.autotile_variants.set(4);
        metal_tiles12.emit_light.set(true);
        metal_tiles12.light_radius.set(30.0);
        metal_tiles12.light_color.set({ let mut c = Team::crux().color.get(); c.set_a(0.3); c });
        Blocks::set_metal_tiles12(metal_tiles12);

        let metal_tiles13 = Floor::new("metal-tiles-13");
        metal_tiles13.autotile.set(true);
        metal_tiles13.draw_edge_out.set(false);
        metal_tiles13.draw_edge_in.set(false);
        metal_tiles13.autotile_mid_variants.set(6);
        Blocks::set_metal_tiles13(metal_tiles13);

        let metal_wall1 = StaticWall::new("metal-wall-1");
        metal_wall1.autotile.set(true);
        Blocks::set_metal_wall1(metal_wall1);

        let metal_wall2 = StaticWall::new("metal-wall-2");
        metal_wall2.autotile.set(true);
        metal_wall2.autotile_mid_variants.set(2);
        Blocks::set_metal_wall2(metal_wall2);

        let metal_wall3 = StaticWall::new("metal-wall-3");
        metal_wall3.autotile.set(true);
        Blocks::set_metal_wall3(metal_wall3);

        let colored_floor = ColoredFloor::new("colored-floor");
        colored_floor.autotile.set(true);
        colored_floor.draw_edge_out.set(false);
        colored_floor.draw_edge_in.set(false);
        Blocks::set_colored_floor(colored_floor);

        let colored_wall = ColoredWall::new("colored-wall");
        colored_wall.autotile.set(true);
        Blocks::set_colored_wall(colored_wall);

        let character_overlay_gray = CharacterOverlay::new("character-overlay");
        character_overlay_gray.color.set(Pal::metalGrayDark);
        Blocks::set_character_overlay_gray(character_overlay_gray);

        let character_overlay_white = CharacterOverlay::new("character-overlay-white");
        character_overlay_white.color.set(Color::white);
        Blocks::set_character_overlay_white(character_overlay_white);

        let rune_overlay = RuneOverlay::new("rune-overlay");
        rune_overlay.color.set(Color::value_of("3f4049"));
        Blocks::set_rune_overlay(rune_overlay);

        let crux_rune_overlay = RuneOverlay::new("rune-overlay-crux");
        Blocks::set_crux_rune_overlay(crux_rune_overlay);

        for b in [
            metal_floor as &dyn BlockT, metal_floor_damaged, metal_floor2, metal_floor3, metal_floor4, metal_floor5,
            dark_panel1, dark_panel2, dark_panel3, dark_panel4, dark_panel5, dark_panel6,
        ] {
            Floor::of(b).wall.set(Some(dark_metal));
        }

        let pebbles = OverlayFloor::new("pebbles");
        Blocks::set_pebbles(pebbles);

        let tendrils = OverlayFloor::new("tendrils");
        Blocks::set_tendrils(tendrils);

        Self::load_ore();
        Self::load_crafting();
        Self::load_defense();
        Self::load_distribution();
        Self::load_liquid();
        Self::load_power();
        Self::load_production();
        Self::load_storage();
        Self::load_turrets();
        Self::load_units();
        Self::load_units_erekir();
        Self::load_payloads();
        Self::load_sandbox();
        Self::load_legacy();
        Self::load_campaign();
        Self::load_logic();
    }

    /// `load()`, region "ore" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_ore() {
        let ore_block1 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::copper());
        ore_block1.ore_default.set(true);
        ore_block1.ore_threshold.set(0.81);
        ore_block1.ore_scale.set(23.47619);
        Blocks::set_ore_copper(ore_block1);

        let ore_block2 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::lead());
        ore_block2.ore_default.set(true);
        ore_block2.ore_threshold.set(0.828);
        ore_block2.ore_scale.set(23.952381);
        Blocks::set_ore_lead(ore_block2);

        let ore_block3 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::scrap());
        Blocks::set_ore_scrap(ore_block3);

        let ore_block4 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::coal());
        ore_block4.ore_default.set(true);
        ore_block4.ore_threshold.set(0.846);
        ore_block4.ore_scale.set(24.428572);
        Blocks::set_ore_coal(ore_block4);

        let ore_block5 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::titanium());
        ore_block5.ore_default.set(true);
        ore_block5.ore_threshold.set(0.864);
        ore_block5.ore_scale.set(24.904762);
        Blocks::set_ore_titanium(ore_block5);

        let ore_block6 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::thorium());
        ore_block6.ore_default.set(true);
        ore_block6.ore_threshold.set(0.882);
        ore_block6.ore_scale.set(25.380953);
        Blocks::set_ore_thorium(ore_block6);

        let ore_block7 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::beryllium());
        Blocks::set_ore_beryllium(ore_block7);

        let ore_block8 = crate::world::blocks::environment::ore_block::OreBlock::new_item(crate::content::items::Items::tungsten());
        Blocks::set_ore_tungsten(ore_block8);

        let ore_block9 = crate::world::blocks::environment::ore_block::OreBlock::new_ore("ore-crystal-thorium", crate::content::items::Items::thorium());
        Blocks::set_ore_crystal_thorium(ore_block9);

        let ore_block10 = crate::world::blocks::environment::ore_block::OreBlock::new_ore("ore-wall-thorium", crate::content::items::Items::thorium());
        ore_block10.wall_ore.set(true);
        Blocks::set_wall_ore_thorium(ore_block10);

        let ore_block11 = crate::world::blocks::environment::ore_block::OreBlock::new_ore("ore-wall-beryllium", crate::content::items::Items::beryllium());
        ore_block11.wall_ore.set(true);
        Blocks::set_wall_ore_beryllium(ore_block11);

        let static_wall12 = crate::world::blocks::environment::static_wall::StaticWall::new("graphitic-wall");
        static_wall12.item_drop.set(crate::content::items::Items::graphite_opt());
        static_wall12.variants.set(3);
        Blocks::set_graphitic_wall(static_wall12);

        let ore_block13 = crate::world::blocks::environment::ore_block::OreBlock::new_ore("ore-wall-graphite", crate::content::items::Items::graphite());
        ore_block13.wall_ore.set(true);
        Blocks::set_wall_ore_graphite(ore_block13);

        let ore_block14 = crate::world::blocks::environment::ore_block::OreBlock::new_ore("ore-wall-tungsten", crate::content::items::Items::tungsten());
        ore_block14.wall_ore.set(true);
        Blocks::set_wall_ore_tungsten(ore_block14);

    }

    /// `load()`, region "crafting" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_crafting() {
        let generic_crafter1 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("graphite-press");
        generic_crafter1.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30)]);
        generic_crafter1.craft_effect.set(crate::content::fx::Fx::pulverize_medium().this());
        *generic_crafter1.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 1));
        generic_crafter1.craft_time.set(90.0);
        generic_crafter1.size.set(2);
        generic_crafter1.has_items.set(true);
        generic_crafter1.consume_item_amount(crate::content::items::Items::coal(), 2);
        Blocks::set_graphite_press(generic_crafter1);

        let generic_crafter2 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("multi-press");
        generic_crafter2.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 50)]);
        generic_crafter2.craft_effect.set(crate::content::fx::Fx::pulverize_medium().this());
        *generic_crafter2.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 2));
        generic_crafter2.craft_time.set(30.0);
        generic_crafter2.item_capacity.set(20);
        generic_crafter2.size.set(3);
        generic_crafter2.has_items.set(true);
        generic_crafter2.has_liquids.set(true);
        generic_crafter2.has_power.set(true);
        generic_crafter2.consume_power(1.8);
        generic_crafter2.consume_item_amount(crate::content::items::Items::coal(), 3);
        generic_crafter2.consume_liquid(crate::content::liquids::Liquids::water(), 0.1);
        Blocks::set_multi_press(generic_crafter2);

        let generic_crafter3 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("silicon-smelter");
        generic_crafter3.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 25)]);
        generic_crafter3.craft_effect.set(crate::content::fx::Fx::smeltsmoke().this());
        *generic_crafter3.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1));
        generic_crafter3.craft_time.set(40.0);
        generic_crafter3.size.set(2);
        generic_crafter3.has_power.set(true);
        generic_crafter3.has_liquids.set(false);
        let draw_default4 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_flame5 = crate::world::draw::draw_flame::DrawFlame::new_flame_color(arc_core::graphics::color::Color::value_of("ffef99"));
        let draw_multi6 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default4 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_flame5 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter3.drawer.set(draw_multi6);
        *generic_crafter3.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        generic_crafter3.ambient_sound_volume.set(0.07);
        generic_crafter3.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::coal(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 2)]);
        generic_crafter3.consume_power(0.50);
        Blocks::set_silicon_smelter(generic_crafter3);

        let attribute_crafter7 = crate::world::blocks::production::attribute_crafter::AttributeCrafter::new("silicon-crucible");
        attribute_crafter7.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60)]);
        attribute_crafter7.craft_effect.set(crate::content::fx::Fx::smeltsmoke().this());
        *attribute_crafter7.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 8));
        attribute_crafter7.craft_time.set(90.0);
        attribute_crafter7.size.set(3);
        attribute_crafter7.has_power.set(true);
        attribute_crafter7.has_liquids.set(false);
        attribute_crafter7.item_capacity.set(30);
        attribute_crafter7.boost_scale.set(0.15);
        attribute_crafter7.output_scale.set(0.15);
        let draw_default8 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_flame9 = crate::world::draw::draw_flame::DrawFlame::new_flame_color(arc_core::graphics::color::Color::value_of("ffef99"));
        let draw_multi10 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default8 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_flame9 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        attribute_crafter7.drawer.set(draw_multi10);
        *attribute_crafter7.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        attribute_crafter7.ambient_sound_volume.set(0.07);
        attribute_crafter7.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::coal(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 6), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::pyratite(), 1)]);
        attribute_crafter7.consume_power(4.0);
        Blocks::set_silicon_crucible(attribute_crafter7);

        let generic_crafter11 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("kiln");
        generic_crafter11.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30)]);
        generic_crafter11.craft_effect.set(crate::content::fx::Fx::smeltsmoke().this());
        *generic_crafter11.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 1));
        generic_crafter11.craft_time.set(30.0);
        generic_crafter11.size.set(2);
        generic_crafter11.has_items.set(true);
        generic_crafter11.has_power.set(true);
        let draw_default12 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_flame13 = crate::world::draw::draw_flame::DrawFlame::new_flame_color(arc_core::graphics::color::Color::value_of("ffc099"));
        let draw_multi14 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default12 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_flame13 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter11.drawer.set(draw_multi14);
        *generic_crafter11.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        generic_crafter11.ambient_sound_volume.set(0.07);
        generic_crafter11.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 1)]);
        generic_crafter11.consume_power(0.60);
        Blocks::set_kiln(generic_crafter11);

        let generic_crafter15 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("plastanium-compressor");
        generic_crafter15.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 115), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 80)]);
        generic_crafter15.has_items.set(true);
        generic_crafter15.liquid_capacity.set(60.0);
        generic_crafter15.craft_time.set(60.0);
        *generic_crafter15.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 1));
        generic_crafter15.size.set(2);
        generic_crafter15.health.set(320);
        generic_crafter15.has_liquids.set(true);
        generic_crafter15.has_power.set(true);
        generic_crafter15.craft_effect.set(crate::content::fx::Fx::formsmoke().this());
        generic_crafter15.update_effect.set(crate::content::fx::Fx::plasticburn().this());
        let draw_default16 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_fade17 = crate::world::draw::draw_fade::DrawFade::new();
        let draw_multi18 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default16 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_fade17 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter15.drawer.set(draw_multi18);
        generic_crafter15.consume_liquid(crate::content::liquids::Liquids::oil(), 0.25);
        generic_crafter15.consume_power(3.0);
        generic_crafter15.consume_item_amount(crate::content::items::Items::titanium(), 2);
        Blocks::set_plastanium_compressor(generic_crafter15);

        let generic_crafter19 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("phase-weaver");
        generic_crafter19.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 75)]);
        generic_crafter19.craft_effect.set(crate::content::fx::Fx::smeltsmoke().this());
        *generic_crafter19.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 1));
        generic_crafter19.craft_time.set(120.0);
        generic_crafter19.size.set(2);
        generic_crafter19.has_power.set(true);
        let draw_region20 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_weave21 = crate::world::draw::draw_weave::DrawWeave::new();
        let draw_default22 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi23 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region20 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_weave21 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default22 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter19.drawer.set(draw_multi23);
        generic_crafter19.env_enabled.set(generic_crafter19.env_enabled.get() | crate::world::meta::env::Env::space);
        *generic_crafter19.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopTech();
        generic_crafter19.ambient_sound_volume.set(0.02);
        generic_crafter19.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 10)]);
        generic_crafter19.consume_power(5.0);
        generic_crafter19.item_capacity.set(30);
        Blocks::set_phase_weaver(generic_crafter19);

        let generic_crafter24 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("surge-smelter");
        generic_crafter24.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 70)]);
        generic_crafter24.craft_effect.set(crate::content::fx::Fx::smeltsmoke().this());
        *generic_crafter24.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 1));
        generic_crafter24.craft_time.set(75.0);
        generic_crafter24.size.set(3);
        generic_crafter24.has_power.set(true);
        generic_crafter24.item_capacity.set(20);
        let draw_default25 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_flame26 = crate::world::draw::draw_flame::DrawFlame::new();
        let draw_multi27 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default25 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_flame26 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter24.drawer.set(draw_multi27);
        generic_crafter24.consume_power(4.0);
        generic_crafter24.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 3), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 3)]);
        Blocks::set_surge_smelter(generic_crafter24);

        let generic_crafter28 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("cryofluid-mixer");
        generic_crafter28.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 65), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 60)]);
        *generic_crafter28.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::cryofluid(), 12.0 / 60.0));
        generic_crafter28.size.set(2);
        generic_crafter28.has_power.set(true);
        generic_crafter28.has_items.set(true);
        generic_crafter28.has_liquids.set(true);
        generic_crafter28.rotate.set(false);
        generic_crafter28.solid.set(true);
        generic_crafter28.outputs_liquid.set(true);
        generic_crafter28.env_enabled.set(crate::world::meta::env::Env::any);
        let draw_region29 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile30 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid(crate::content::liquids::Liquids::water());
        let draw_liquid_tile31 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid(crate::content::liquids::Liquids::cryofluid());
        generic_crafter28.draw_liquid_light.set(true);
        let draw_default32 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi33 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region29 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile30 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile31 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default32 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter28.drawer.set(draw_multi33);
        generic_crafter28.liquid_capacity.set(36.0);
        generic_crafter28.craft_time.set(120.0);
        generic_crafter28.light_liquid.set(crate::content::liquids::Liquids::cryofluid_opt());
        generic_crafter28.consume_power(1.0);
        generic_crafter28.consume_item(crate::content::items::Items::titanium());
        generic_crafter28.consume_liquid(crate::content::liquids::Liquids::water(), 12.0 / 60.0);
        Blocks::set_cryofluid_mixer(generic_crafter28);

        let generic_crafter34 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("pyratite-mixer");
        generic_crafter34.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 25)]);
        generic_crafter34.has_items.set(true);
        generic_crafter34.has_power.set(true);
        *generic_crafter34.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::pyratite(), 1));
        generic_crafter34.env_enabled.set(generic_crafter34.env_enabled.get() | crate::world::meta::env::Env::space);
        generic_crafter34.size.set(2);
        *generic_crafter34.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopMachineSpin();
        generic_crafter34.ambient_sound_volume.set(0.1);
        generic_crafter34.consume_power(0.20);
        generic_crafter34.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::coal(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 2)]);
        Blocks::set_pyratite_mixer(generic_crafter34);

        let generic_crafter35 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("blast-mixer");
        generic_crafter35.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 20)]);
        generic_crafter35.has_items.set(true);
        generic_crafter35.has_power.set(true);
        *generic_crafter35.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::blast_compound(), 1));
        generic_crafter35.size.set(2);
        generic_crafter35.env_enabled.set(generic_crafter35.env_enabled.get() | crate::world::meta::env::Env::space);
        *generic_crafter35.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopMachineSpin();
        generic_crafter35.ambient_sound_volume.set(0.12);
        generic_crafter35.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::pyratite(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::spore_pod(), 1)]);
        generic_crafter35.consume_power(0.40);
        Blocks::set_blast_mixer(generic_crafter35);

        let generic_crafter36 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("melter");
        generic_crafter36.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 45)]);
        generic_crafter36.health.set(200);
        *generic_crafter36.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::slag(), 12.0 / 60.0));
        generic_crafter36.craft_time.set(10.0);
        generic_crafter36.has_power.set(true);
        generic_crafter36.has_liquids.set(true);
        let draw_region37 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile38 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new();
        let draw_default39 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi40 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region37 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile38 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default39 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter36.drawer.set(draw_multi40);
        generic_crafter36.consume_power(1.0);
        generic_crafter36.consume_item_amount(crate::content::items::Items::scrap(), 1);
        Blocks::set_melter(generic_crafter36);

        let separator41 = crate::world::blocks::production::separator::Separator::new("separator");
        separator41.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 25)]);
        *separator41.results.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 3), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 2)]);
        separator41.has_power.set(true);
        separator41.craft_time.set(35.0);
        separator41.size.set(2);
        separator41.consume_power(1.1);
        separator41.consume_liquid(crate::content::liquids::Liquids::slag(), 4.0 / 60.0);
        let draw_region42 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile43 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new();
        let draw_region44 = crate::world::draw::draw_region::DrawRegion::new_suffix_rotate_speed_spin_sprite("-spinner", 3.0, true);
        let draw_default45 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi46 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region42 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile43 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region44 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default45 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        separator41.drawer.set(draw_multi46);
        Blocks::set_separator(separator41);

        let separator47 = crate::world::blocks::production::separator::Separator::new("disassembler");
        separator47.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 80)]);
        *separator47.results.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 1)]);
        separator47.has_power.set(true);
        separator47.craft_time.set(15.0);
        separator47.size.set(3);
        separator47.item_capacity.set(20);
        separator47.consume_power(4.0);
        separator47.consume_item(crate::content::items::Items::scrap());
        separator47.consume_liquid(crate::content::liquids::Liquids::slag(), 0.12);
        let draw_region48 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile49 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new();
        let draw_region50 = crate::world::draw::draw_region::DrawRegion::new_suffix_rotate_speed_spin_sprite("-spinner", 3.0, true);
        let draw_default51 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi52 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region48 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile49 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region50 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default51 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        separator47.drawer.set(draw_multi52);
        Blocks::set_disassembler(separator47);

        let generic_crafter53 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("spore-press");
        generic_crafter53.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30)]);
        generic_crafter53.liquid_capacity.set(60.0);
        generic_crafter53.craft_time.set(20.0);
        *generic_crafter53.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::oil(), 18.0 / 60.0));
        generic_crafter53.size.set(2);
        generic_crafter53.health.set(320);
        generic_crafter53.has_liquids.set(true);
        generic_crafter53.has_power.set(true);
        generic_crafter53.craft_effect.set(crate::content::fx::Fx::none().this());
        let draw_region54 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_pistons55 = crate::world::draw::draw_pistons::DrawPistons::new();
        draw_pistons55.sin_mag.set(1.0);
        let draw_default56 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_liquid_region57 = crate::world::draw::draw_liquid_region::DrawLiquidRegion::new();
        let draw_region58 = crate::world::draw::draw_region::DrawRegion::new_suffix("-top");
        let draw_multi59 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region54 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_pistons55 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default56 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_region57 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region58 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter53.drawer.set(draw_multi59);
        generic_crafter53.consume_item_amount(crate::content::items::Items::spore_pod(), 1);
        generic_crafter53.consume_power(0.7);
        Blocks::set_spore_press(generic_crafter53);

        let generic_crafter60 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("pulverizer");
        generic_crafter60.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 25)]);
        *generic_crafter60.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 1));
        generic_crafter60.craft_effect.set(crate::content::fx::Fx::pulverize().this());
        generic_crafter60.craft_time.set(40.0);
        generic_crafter60.update_effect.set(crate::content::fx::Fx::pulverize_small().this());
        generic_crafter60.has_power.set(true);
        generic_crafter60.has_items.set(true);
        let draw_default61 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_region62 = crate::world::draw::draw_region::DrawRegion::new_suffix("-rotator");
        draw_region62.spin_sprite.set(true);
        draw_region62.rotate_speed.set(2.0);
        let draw_region63 = crate::world::draw::draw_region::DrawRegion::new_suffix("-top");
        let draw_multi64 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default61 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region62 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region63 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter60.drawer.set(draw_multi64);
        *generic_crafter60.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopGrind();
        generic_crafter60.ambient_sound_volume.set(0.025);
        generic_crafter60.consume_item_amount(crate::content::items::Items::scrap(), 1);
        generic_crafter60.consume_power(0.50);
        Blocks::set_pulverizer(generic_crafter60);

        let generic_crafter65 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("coal-centrifuge");
        generic_crafter65.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30)]);
        generic_crafter65.craft_effect.set(crate::content::fx::Fx::coal_smeltsmoke().this());
        *generic_crafter65.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::coal(), 1));
        generic_crafter65.craft_time.set(30.0);
        generic_crafter65.size.set(2);
        generic_crafter65.has_liquids.set(true);
        generic_crafter65.has_items.set(true);
        generic_crafter65.has_power.set(true);
        generic_crafter65.rotate_draw.set(false);
        generic_crafter65.consume_liquid(crate::content::liquids::Liquids::oil(), 0.1);
        generic_crafter65.consume_power(0.7);
        Blocks::set_coal_centrifuge(generic_crafter65);

        let incinerator66 = crate::world::blocks::production::incinerator::Incinerator::new("incinerator");
        incinerator66.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 15)]);
        incinerator66.health.set(90);
        incinerator66.env_enabled.set(incinerator66.env_enabled.get() | crate::world::meta::env::Env::space);
        incinerator66.consume_power(0.50);
        Blocks::set_incinerator(incinerator66);

        let generic_crafter67 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("silicon-arc-furnace");
        generic_crafter67.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80)]);
        generic_crafter67.craft_effect.set(crate::content::fx::Fx::none().this());
        *generic_crafter67.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 4));
        generic_crafter67.craft_time.set(50.0);
        generic_crafter67.size.set(3);
        generic_crafter67.has_power.set(true);
        generic_crafter67.has_liquids.set(false);
        generic_crafter67.env_enabled.set(generic_crafter67.env_enabled.get() | crate::world::meta::env::Env::space | crate::world::meta::env::Env::underwater);
        generic_crafter67.env_disabled.set(crate::world::meta::env::Env::none);
        generic_crafter67.item_capacity.set(30);
        let draw_region68 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_arc_smelt69 = crate::world::draw::draw_arc_smelt::DrawArcSmelt::new();
        let draw_default70 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi71 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region68 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_arc_smelt69 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default70 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter67.drawer.set(draw_multi71);
        generic_crafter67.fog_radius.set(3);
        *generic_crafter67.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 50)]);
        *generic_crafter67.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        generic_crafter67.ambient_sound_volume.set(0.12);
        generic_crafter67.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 4)]);
        generic_crafter67.consume_power(5.0);
        Blocks::set_silicon_arc_furnace(generic_crafter67);

        let generic_crafter72 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("electrolyzer");
        generic_crafter72.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 80)]);
        generic_crafter72.size.set(3);
        generic_crafter72.research_cost_multiplier.set(1.2);
        generic_crafter72.craft_time.set(10.0);
        generic_crafter72.rotate.set(true);
        generic_crafter72.invert_flip.set(true);
        generic_crafter72.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        generic_crafter72.item_capacity.set(0);
        generic_crafter72.liquid_capacity.set(50.0);
        generic_crafter72.consume_liquid(crate::content::liquids::Liquids::water(), 10.0 / 60.0);
        generic_crafter72.consume_power(1.0);
        let draw_region73 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile74 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::water(), 2.0);
        let draw_bubbles75 = crate::world::draw::draw_bubbles::DrawBubbles::new_color(arc_core::graphics::color::Color::value_of("7693e3"));
        draw_bubbles75.sides.set(10);
        draw_bubbles75.recurrence.set(3.0);
        draw_bubbles75.spread.set(6.0);
        draw_bubbles75.radius.set(1.5);
        draw_bubbles75.amount.set(20);
        let draw_region76 = crate::world::draw::draw_region::DrawRegion::new();
        let draw_liquid_outputs77 = crate::world::draw::draw_liquid_outputs::DrawLiquidOutputs::new();
        let draw_glow_region78 = crate::world::draw::draw_glow_region::DrawGlowRegion::new();
        draw_glow_region78.alpha.set(0.7);
        draw_glow_region78.color.set(arc_core::graphics::color::Color::value_of("c4bdf3"));
        draw_glow_region78.glow_intensity.set(0.3);
        draw_glow_region78.glow_scale.set(6.0);
        let draw_multi79 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region73 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile74 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_bubbles75 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region76 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_outputs77 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_glow_region78 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        generic_crafter72.drawer.set(draw_multi79);
        *generic_crafter72.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopElectricHum();
        generic_crafter72.ambient_sound_volume.set(0.08);
        generic_crafter72.region_rotated1.set(3);
        *generic_crafter72.output_liquids.borrow_mut() = Some(vec![crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::ozone(), 4.0 / 60.0), crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::hydrogen(), 6.0 / 60.0)]);
        *generic_crafter72.liquid_output_directions.borrow_mut() = vec![1, 3];
        Blocks::set_electrolyzer(generic_crafter72);

        let heat_crafter80 = crate::world::blocks::production::heat_crafter::HeatCrafter::new("atmospheric-concentrator");
        heat_crafter80.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 180), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150)]);
        heat_crafter80.size.set(3);
        heat_crafter80.has_liquids.set(true);
        let draw_region81 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile82 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::nitrogen(), 4.1);
        let draw_default83 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_input84 = crate::world::draw::draw_heat_input::DrawHeatInput::new();
        let draw_particles85 = crate::world::draw::draw_particles::DrawParticles::new();
        draw_particles85.color.set(arc_core::graphics::color::Color::value_of("d4f0ff"));
        draw_particles85.alpha.set(0.6);
        draw_particles85.particle_size.set(4.0);
        draw_particles85.particles.set(10);
        draw_particles85.particle_rad.set(12.0);
        draw_particles85.particle_life.set(140.0);
        let draw_multi86 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region81 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile82 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default83 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input84 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_particles85 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_crafter80.drawer.set(draw_multi86);
        heat_crafter80.research_cost_multiplier.set(1.1);
        heat_crafter80.item_capacity.set(0);
        heat_crafter80.liquid_capacity.set(60.0);
        heat_crafter80.consume_power(2.0);
        *heat_crafter80.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopExtract();
        heat_crafter80.ambient_sound_volume.set(0.06);
        heat_crafter80.max_efficiency.set(1.0);
        heat_crafter80.heat_requirement.set(24.0);
        *heat_crafter80.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::nitrogen(), 16.0 / 60.0));
        *heat_crafter80.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 2000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 900), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 2400)]);
        Blocks::set_atmospheric_concentrator(heat_crafter80);

        let heat_producer87 = crate::world::blocks::heat::heat_producer::HeatProducer::new("oxidation-chamber");
        heat_producer87.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 120)]);
        heat_producer87.size.set(3);
        *heat_producer87.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 1));
        heat_producer87.research_cost_multiplier.set(1.1);
        heat_producer87.consume_liquid(crate::content::liquids::Liquids::ozone(), 2.0 / 60.0);
        heat_producer87.consume_item(crate::content::items::Items::beryllium());
        heat_producer87.consume_power(0.5);
        heat_producer87.rotate_draw.set(false);
        let draw_region88 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_region89 = crate::world::draw::draw_liquid_region::DrawLiquidRegion::new();
        let draw_default90 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output91 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_multi92 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region88 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_region89 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default90 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output91 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_producer87.drawer.set(draw_multi92);
        *heat_producer87.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopExtract();
        heat_producer87.ambient_sound_volume.set(0.08);
        heat_producer87.region_rotated1.set(2);
        heat_producer87.craft_time.set(60.0 * 2.0);
        heat_producer87.liquid_capacity.set(30.0);
        heat_producer87.heat_output.set(5.0);
        Blocks::set_oxidation_chamber(heat_producer87);

        let heat_producer93 = crate::world::blocks::heat::heat_producer::HeatProducer::new("electric-heater");
        heat_producer93.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 30)]);
        heat_producer93.research_cost_multiplier.set(4.0);
        let draw_default94 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output95 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_multi96 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default94 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output95 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_producer93.drawer.set(draw_multi96);
        heat_producer93.rotate_draw.set(false);
        heat_producer93.size.set(2);
        heat_producer93.heat_output.set(3.0);
        heat_producer93.region_rotated1.set(1);
        *heat_producer93.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopHum();
        heat_producer93.item_capacity.set(0);
        heat_producer93.consume_power(100.0 / 60.0);
        Blocks::set_electric_heater(heat_producer93);

        let heat_producer97 = crate::world::blocks::heat::heat_producer::HeatProducer::new("slag-heater");
        heat_producer97.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 20)]);
        heat_producer97.research_cost_multiplier.set(4.0);
        let draw_region98 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile99 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid(crate::content::liquids::Liquids::slag());
        let draw_default100 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output101 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_multi102 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region98 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile99 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default100 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output101 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_producer97.drawer.set(draw_multi102);
        heat_producer97.size.set(3);
        heat_producer97.item_capacity.set(0);
        heat_producer97.liquid_capacity.set(120.0);
        heat_producer97.rotate_draw.set(false);
        heat_producer97.region_rotated1.set(1);
        *heat_producer97.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopHum();
        heat_producer97.consume_liquid(crate::content::liquids::Liquids::slag(), 40.0 / 60.0);
        heat_producer97.heat_output.set(8.0);
        *heat_producer97.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 1200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 900), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 2400)]);
        Blocks::set_slag_heater(heat_producer97);

        let heat_producer103 = crate::world::blocks::heat::heat_producer::HeatProducer::new("phase-heater");
        heat_producer103.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 30)]);
        let draw_default104 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output105 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_multi106 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default104 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output105 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_producer103.drawer.set(draw_multi106);
        heat_producer103.size.set(2);
        heat_producer103.heat_output.set(15.0);
        heat_producer103.craft_time.set(60.0 * 8.0);
        *heat_producer103.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopHum();
        heat_producer103.consume_item(crate::content::items::Items::phase_fabric());
        Blocks::set_phase_heater(heat_producer103);

        let heat_conductor107 = crate::world::blocks::heat::heat_conductor::HeatConductor::new("heat-redirector");
        heat_conductor107.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 10)]);
        heat_conductor107.research_cost_multiplier.set(10.0);
        heat_conductor107.group.set(crate::world::meta::block_group::BlockGroup::heat);
        heat_conductor107.size.set(3);
        let draw_default108 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output109 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_heat_input110 = crate::world::draw::draw_heat_input::DrawHeatInput::new_suffix("-heat");
        let draw_multi111 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default108 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output109 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input110 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_conductor107.drawer.set(draw_multi111);
        heat_conductor107.region_rotated1.set(1);
        Blocks::set_heat_redirector(heat_conductor107);

        let heat_conductor112 = crate::world::blocks::heat::heat_conductor::HeatConductor::new("small-heat-redirector");
        heat_conductor112.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 3), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 8)]);
        heat_conductor112.research_cost_multiplier.set(2.0);
        heat_conductor112.research_cost_multipliers.borrow_mut().put(crate::content::items::Items::graphite(), 7.0);
        heat_conductor112.group.set(crate::world::meta::block_group::BlockGroup::heat);
        heat_conductor112.size.set(2);
        let draw_default113 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output114 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_heat_input115 = crate::world::draw::draw_heat_input::DrawHeatInput::new_suffix("-heat");
        let draw_multi116 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default113 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output114 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input115 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_conductor112.drawer.set(draw_multi116);
        heat_conductor112.region_rotated1.set(1);
        Blocks::set_small_heat_redirector(heat_conductor112);

        let heat_conductor117 = crate::world::blocks::heat::heat_conductor::HeatConductor::new("heat-router");
        heat_conductor117.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 10)]);
        heat_conductor117.research_cost_multiplier.set(10.0);
        heat_conductor117.group.set(crate::world::meta::block_group::BlockGroup::heat);
        heat_conductor117.size.set(3);
        let draw_default118 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output119 = crate::world::draw::draw_heat_output::DrawHeatOutput::new_rot_offset_draw_glow(-1, false);
        let draw_heat_output120 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_heat_output121 = crate::world::draw::draw_heat_output::DrawHeatOutput::new_rot_offset_draw_glow(1, false);
        let draw_heat_input122 = crate::world::draw::draw_heat_input::DrawHeatInput::new_suffix("-heat");
        let draw_multi123 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default118 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output119 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output120 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output121 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input122 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_conductor117.drawer.set(draw_multi123);
        heat_conductor117.region_rotated1.set(1);
        heat_conductor117.split_heat.set(true);
        Blocks::set_heat_router(heat_conductor117);

        let item_incinerator124 = crate::world::blocks::production::item_incinerator::ItemIncinerator::new("slag-incinerator");
        item_incinerator124.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 15)]);
        item_incinerator124.size.set(1);
        item_incinerator124.consume_liquid(crate::content::liquids::Liquids::slag(), 0.0);
        Blocks::set_slag_incinerator(item_incinerator124);

        let heat_crafter125 = crate::world::blocks::production::heat_crafter::HeatCrafter::new("carbide-crucible");
        heat_crafter125.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 110), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 60)]);
        heat_crafter125.craft_effect.set(crate::content::fx::Fx::none().this());
        *heat_crafter125.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 1));
        heat_crafter125.craft_time.set(60.0 * 2.25 / 4.0);
        heat_crafter125.size.set(3);
        heat_crafter125.item_capacity.set(20);
        heat_crafter125.has_items.set(true);
        heat_crafter125.has_power.set(true);
        let draw_region126 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_crucible_flame127 = crate::world::draw::draw_crucible_flame::DrawCrucibleFlame::new();
        let draw_default128 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_input129 = crate::world::draw::draw_heat_input::DrawHeatInput::new();
        let draw_multi130 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region126 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_crucible_flame127 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default128 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input129 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_crafter125.drawer.set(draw_multi130);
        *heat_crafter125.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        heat_crafter125.ambient_sound_volume.set(0.09);
        heat_crafter125.heat_requirement.set(40.0);
        heat_crafter125.max_efficiency.set(1.0);
        heat_crafter125.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 3)]);
        heat_crafter125.consume_power(2.0);
        Blocks::set_carbide_crucible(heat_crafter125);

        let generic_crafter131 = crate::world::blocks::production::generic_crafter::GenericCrafter::new("slag-centrifuge");
        generic_crafter131.requirements_visible(crate::type_::category::Category::crafting, crate::world::meta::build_visibility::BuildVisibility::debugOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 40)]);
        generic_crafter131.consume_power(2.0 / 60.0);
        generic_crafter131.size.set(3);
        generic_crafter131.consume_item_amount(crate::content::items::Items::sand(), 1);
        generic_crafter131.consume_liquid(crate::content::liquids::Liquids::slag(), 40.0 / 60.0);
        generic_crafter131.liquid_capacity.set(80.0);
        let draw_region132 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_region133 = crate::world::draw::draw_liquid_region::DrawLiquidRegion::new_draw_liquid(crate::content::liquids::Liquids::slag());
        draw_liquid_region133.alpha.set(0.7);
        let mut drawers = vec![draw_region132 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_region133 as &'static dyn crate::world::draw::draw_block::DrawBlockT];
        for i in 0..5 {
            let mut fi = i;
            let draw_glow_region134 = crate::world::draw::draw_glow_region::DrawGlowRegion::new_layer(-1.0);
            draw_glow_region134.glow_intensity.set(0.3);
            draw_glow_region134.rotate_speed.set(3.0 / (1.0 + (fi) as f32 / 1.4));
            draw_glow_region134.alpha.set(0.4);
            draw_glow_region134.color.set(arc_core::graphics::color::Color::rgbaf(1.0, 0.5, 0.5, 1.0));
            drawers.push(draw_glow_region134 as &'static dyn crate::world::draw::draw_block::DrawBlockT);
        }
        let draw_default135 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi136 = crate::world::draw::draw_multi::DrawMulti::new_drawers({ drawers.push(draw_default135 as &'static dyn crate::world::draw::draw_block::DrawBlockT); drawers.clone() });
        generic_crafter131.drawer.set(draw_multi136);
        generic_crafter131.craft_time.set(60.0 * 2.0);
        *generic_crafter131.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::gallium(), 1.0 / 60.0));
        Blocks::set_slag_centrifuge(generic_crafter131);

        let heat_crafter137 = crate::world::blocks::production::heat_crafter::HeatCrafter::new("surge-crucible");
        heat_crafter137.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 80)]);
        heat_crafter137.size.set(3);
        heat_crafter137.item_capacity.set(20);
        heat_crafter137.heat_requirement.set(40.0);
        heat_crafter137.max_efficiency.set(1.0);
        heat_crafter137.craft_time.set(60.0 * 3.0 / 4.0);
        heat_crafter137.liquid_capacity.set(80.0 * 5.0);
        *heat_crafter137.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        heat_crafter137.ambient_sound_volume.set(0.9);
        *heat_crafter137.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 1));
        let radial_effect138 = crate::entities::effect::radial_effect::RadialEffect::new_effect_amount_spacing_length_offset(crate::content::fx::Fx::surge_cruci_smoke().this(), 4, 90.0, 5.0);
        heat_crafter137.craft_effect.set(radial_effect138);
        let draw_region139 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_circles140 = crate::world::draw::draw_circles::DrawCircles::new();
        draw_circles140.color.set({ let mut c = arc_core::graphics::color::Color::value_of("ffc073"); c.set_a(0.24); c });
        draw_circles140.stroke_max.set(2.5);
        draw_circles140.radius.set(10.0);
        draw_circles140.amount.set(3);
        let draw_liquid_region141 = crate::world::draw::draw_liquid_region::DrawLiquidRegion::new_draw_liquid(crate::content::liquids::Liquids::slag());
        let draw_default142 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_input143 = crate::world::draw::draw_heat_input::DrawHeatInput::new();
        let draw_heat_region144 = crate::world::draw::draw_heat_region::DrawHeatRegion::new();
        draw_heat_region144.color.set(arc_core::graphics::color::Color::value_of("ff6060ff"));
        let draw_heat_region145 = crate::world::draw::draw_heat_region::DrawHeatRegion::new_suffix("-vents");
        { let mut c = draw_heat_region145.color.get(); c.a = 1.0; draw_heat_region145.color.set(c); }
        let draw_multi146 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region139 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_circles140 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_region141 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default142 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input143 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_region144 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_region145 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_crafter137.drawer.set(draw_multi146);
        heat_crafter137.consume_item_amount(crate::content::items::Items::silicon(), 3);
        heat_crafter137.consume_liquid(crate::content::liquids::Liquids::slag(), 160.0 / 60.0);
        heat_crafter137.consume_power(1.5);
        Blocks::set_surge_crucible(heat_crafter137);

        let heat_crafter147 = crate::world::blocks::production::heat_crafter::HeatCrafter::new("cyanogen-synthesizer");
        heat_crafter147.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 140), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 40)]);
        heat_crafter147.heat_requirement.set(20.0);
        heat_crafter147.max_efficiency.set(1.0);
        let draw_region148 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile149 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid(crate::content::liquids::Liquids::cyanogen());
        let draw_particles150 = crate::world::draw::draw_particles::DrawParticles::new();
        draw_particles150.color.set(arc_core::graphics::color::Color::value_of("89e8b6"));
        draw_particles150.alpha.set(0.5);
        draw_particles150.particle_size.set(3.0);
        draw_particles150.particles.set(10);
        draw_particles150.particle_rad.set(9.0);
        draw_particles150.particle_life.set(200.0);
        draw_particles150.reverse.set(true);
        draw_particles150.particle_size_interp.set(&arc_core::math::interp::one);
        let draw_default151 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_input152 = crate::world::draw::draw_heat_input::DrawHeatInput::new();
        let draw_heat_region153 = crate::world::draw::draw_heat_region::DrawHeatRegion::new_suffix("-heat-top");
        let draw_multi154 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region148 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile149 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_particles150 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default151 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input152 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_region153 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_crafter147.drawer.set(draw_multi154);
        heat_crafter147.size.set(3);
        *heat_crafter147.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopExtract();
        heat_crafter147.ambient_sound_volume.set(0.08);
        heat_crafter147.liquid_capacity.set(80.0);
        *heat_crafter147.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::cyanogen(), 12.0 / 60.0));
        heat_crafter147.craft_time.set(80.0 / 4.0);
        heat_crafter147.consume_liquid(crate::content::liquids::Liquids::arkycite(), 160.0 / 60.0);
        heat_crafter147.consume_item(crate::content::items::Items::graphite());
        heat_crafter147.consume_power(2.0);
        Blocks::set_cyanogen_synthesizer(heat_crafter147);

        let heat_crafter155 = crate::world::blocks::production::heat_crafter::HeatCrafter::new("phase-synthesizer");
        heat_crafter155.requirements(crate::type_::category::Category::crafting, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 200)]);
        heat_crafter155.size.set(3);
        heat_crafter155.item_capacity.set(40);
        heat_crafter155.heat_requirement.set(32.0);
        heat_crafter155.max_efficiency.set(1.0);
        heat_crafter155.craft_time.set(60.0 * 2.0 / 4.0);
        heat_crafter155.liquid_capacity.set(10.0 * 4.0);
        *heat_crafter155.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopTech();
        heat_crafter155.ambient_sound_volume.set(0.04);
        *heat_crafter155.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 1));
        let draw_region156 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_spikes157 = crate::world::draw::draw_spikes::DrawSpikes::new();
        draw_spikes157.color.set(arc_core::graphics::color::Color::value_of("ffd59e"));
        draw_spikes157.stroke.set(1.5);
        draw_spikes157.layers.set(2);
        draw_spikes157.amount.set(12);
        draw_spikes157.rotate_speed.set(0.5);
        draw_spikes157.layer_speed.set(-0.9);
        let draw_multi_weave158 = crate::world::draw::draw_multi_weave::DrawMultiWeave::new();
        draw_multi_weave158.glow_color.set(arc_core::graphics::color::Color::rgbaf(1.0, 0.4, 0.4, 0.8));
        let draw_default159 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_input160 = crate::world::draw::draw_heat_input::DrawHeatInput::new();
        let draw_heat_region161 = crate::world::draw::draw_heat_region::DrawHeatRegion::new_suffix("-vents");
        draw_heat_region161.color.set(arc_core::graphics::color::Color::rgbaf(1.0, 0.4, 0.3, 1.0));
        let draw_multi162 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region156 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_spikes157 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_multi_weave158 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default159 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input160 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_region161 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_crafter155.drawer.set(draw_multi162);
        heat_crafter155.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::sand(), 6)]);
        heat_crafter155.consume_liquid(crate::content::liquids::Liquids::ozone(), 8.0 / 60.0);
        heat_crafter155.consume_power(8.0);
        Blocks::set_phase_synthesizer(heat_crafter155);

        let heat_producer163 = crate::world::blocks::heat::heat_producer::HeatProducer::new("heat-reactor");
        heat_producer163.requirements_visible(crate::type_::category::Category::crafting, crate::world::meta::build_visibility::BuildVisibility::debugOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 80)]);
        heat_producer163.size.set(3);
        heat_producer163.craft_time.set(60.0 * 10.0);
        let radial_effect164 = crate::entities::effect::radial_effect::RadialEffect::new_effect_amount_spacing_length_offset(crate::content::fx::Fx::heat_reactor_smoke().this(), 4, 90.0, 7.0);
        heat_producer163.craft_effect.set(radial_effect164);
        heat_producer163.item_capacity.set(20);
        *heat_producer163.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::fissile_matter(), 1));
        heat_producer163.consume_item_amount(crate::content::items::Items::thorium(), 3);
        heat_producer163.consume_liquid(crate::content::liquids::Liquids::nitrogen(), 1.0 / 60.0);
        Blocks::set_heat_reactor(heat_producer163);

    }

    /// `load()`, region "defense" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_defense() {
        let mut wall_health_multiplier = 4;
        let wall1 = crate::world::blocks::defense::wall::Wall::new("copper-wall");
        wall1.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 6)]);
        wall1.health.set(80 * wall_health_multiplier);
        wall1.research_cost_multiplier.set(0.1);
        Blocks::set_copper_wall(wall1);

        let wall2 = crate::world::blocks::defense::wall::Wall::new("copper-wall-large");
        wall2.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::copper_wall().requirements.borrow().clone(), 4.0));
        wall2.health.set(80 * 4 * wall_health_multiplier);
        wall2.size.set(2);
        Blocks::set_copper_wall_large(wall2);

        let wall3 = crate::world::blocks::defense::wall::Wall::new("titanium-wall");
        wall3.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 6)]);
        wall3.health.set(110 * wall_health_multiplier);
        Blocks::set_titanium_wall(wall3);

        let wall4 = crate::world::blocks::defense::wall::Wall::new("titanium-wall-large");
        wall4.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::titanium_wall().requirements.borrow().clone(), 4.0));
        wall4.health.set(110 * wall_health_multiplier * 4);
        wall4.size.set(2);
        Blocks::set_titanium_wall_large(wall4);

        let wall5 = crate::world::blocks::defense::wall::Wall::new("plastanium-wall");
        wall5.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 2)]);
        wall5.health.set(125 * wall_health_multiplier);
        wall5.insulated.set(true);
        wall5.absorb_lasers.set(true);
        wall5.schematic_priority.set(10);
        Blocks::set_plastanium_wall(wall5);

        let wall6 = crate::world::blocks::defense::wall::Wall::new("plastanium-wall-large");
        wall6.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::plastanium_wall().requirements.borrow().clone(), 4.0));
        wall6.health.set(125 * wall_health_multiplier * 4);
        wall6.size.set(2);
        wall6.insulated.set(true);
        wall6.absorb_lasers.set(true);
        wall6.schematic_priority.set(10);
        Blocks::set_plastanium_wall_large(wall6);

        let wall7 = crate::world::blocks::defense::wall::Wall::new("thorium-wall");
        wall7.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 6)]);
        wall7.health.set(200 * wall_health_multiplier);
        Blocks::set_thorium_wall(wall7);

        let wall8 = crate::world::blocks::defense::wall::Wall::new("thorium-wall-large");
        wall8.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::thorium_wall().requirements.borrow().clone(), 4.0));
        wall8.health.set(200 * wall_health_multiplier * 4);
        wall8.size.set(2);
        Blocks::set_thorium_wall_large(wall8);

        let wall9 = crate::world::blocks::defense::wall::Wall::new("phase-wall");
        wall9.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 6)]);
        wall9.health.set(150 * wall_health_multiplier);
        wall9.chance_deflect.set(10.0);
        wall9.flash_hit.set(true);
        Blocks::set_phase_wall(wall9);

        let wall10 = crate::world::blocks::defense::wall::Wall::new("phase-wall-large");
        wall10.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::phase_wall().requirements.borrow().clone(), 4.0));
        wall10.health.set(150 * 4 * wall_health_multiplier);
        wall10.size.set(2);
        wall10.chance_deflect.set(10.0);
        wall10.flash_hit.set(true);
        Blocks::set_phase_wall_large(wall10);

        let wall11 = crate::world::blocks::defense::wall::Wall::new("surge-wall");
        wall11.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 6)]);
        wall11.health.set(230 * wall_health_multiplier);
        wall11.lightning_chance.set(0.05);
        Blocks::set_surge_wall(wall11);

        let wall12 = crate::world::blocks::defense::wall::Wall::new("surge-wall-large");
        wall12.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::surge_wall().requirements.borrow().clone(), 4.0));
        wall12.health.set(230 * 4 * wall_health_multiplier);
        wall12.size.set(2);
        wall12.lightning_chance.set(0.05);
        Blocks::set_surge_wall_large(wall12);

        let door13 = crate::world::blocks::defense::door::Door::new("door");
        door13.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 6), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 4)]);
        door13.health.set(100 * wall_health_multiplier);
        Blocks::set_door(door13);

        let door14 = crate::world::blocks::defense::door::Door::new("door-large");
        door14.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::door().requirements.borrow().clone(), 4.0));
        door14.openfx.set(crate::content::fx::Fx::dooropenlarge().this());
        door14.closefx.set(crate::content::fx::Fx::doorcloselarge().this());
        door14.health.set(100 * 4 * wall_health_multiplier);
        door14.size.set(2);
        Blocks::set_door_large(door14);

        let wall15 = crate::world::blocks::defense::wall::Wall::new("scrap-wall");
        wall15.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::scrap(), 6)]);
        wall15.health.set(60 * wall_health_multiplier);
        wall15.variants.set(5);
        wall15.build_cost_multiplier.set(4.0);
        Blocks::set_scrap_wall(wall15);

        let wall16 = crate::world::blocks::defense::wall::Wall::new("scrap-wall-large");
        wall16.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::scrap_wall().requirements.borrow().clone(), 4.0));
        wall16.health.set(60 * 4 * wall_health_multiplier);
        wall16.size.set(2);
        wall16.variants.set(4);
        wall16.build_cost_multiplier.set(4.0);
        Blocks::set_scrap_wall_large(wall16);

        let wall17 = crate::world::blocks::defense::wall::Wall::new("scrap-wall-huge");
        wall17.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::scrap_wall().requirements.borrow().clone(), 9.0));
        wall17.health.set(60 * 9 * wall_health_multiplier);
        wall17.size.set(3);
        wall17.variants.set(3);
        wall17.build_cost_multiplier.set(4.0);
        Blocks::set_scrap_wall_huge(wall17);

        let wall18 = crate::world::blocks::defense::wall::Wall::new("scrap-wall-gigantic");
        wall18.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::scrap_wall().requirements.borrow().clone(), 16.0));
        wall18.health.set(60 * 16 * wall_health_multiplier);
        wall18.size.set(4);
        wall18.build_cost_multiplier.set(4.0);
        Blocks::set_scrap_wall_gigantic(wall18);

        let thruster19 = crate::world::blocks::defense::thruster::Thruster::new("thruster");
        thruster19.requirements_visible(crate::type_::category::Category::defense, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::scrap(), 96)]);
        thruster19.health.set(55 * 16 * wall_health_multiplier);
        thruster19.size.set(4);
        Blocks::set_thruster(thruster19);

        let wall20 = crate::world::blocks::defense::wall::Wall::new("beryllium-wall");
        wall20.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 6)]);
        wall20.health.set(130 * wall_health_multiplier);
        wall20.armor.set(2.0);
        wall20.build_cost_multiplier.set(8.0);
        Blocks::set_beryllium_wall(wall20);

        let wall21 = crate::world::blocks::defense::wall::Wall::new("beryllium-wall-large");
        wall21.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::beryllium_wall().requirements.borrow().clone(), 4.0));
        wall21.health.set(130 * wall_health_multiplier * 4);
        wall21.armor.set(2.0);
        wall21.build_cost_multiplier.set(5.0);
        wall21.size.set(2);
        Blocks::set_beryllium_wall_large(wall21);

        let wall22 = crate::world::blocks::defense::wall::Wall::new("tungsten-wall");
        wall22.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 6)]);
        wall22.health.set(180 * wall_health_multiplier);
        wall22.armor.set(14.0);
        wall22.build_cost_multiplier.set(8.0);
        Blocks::set_tungsten_wall(wall22);

        let wall23 = crate::world::blocks::defense::wall::Wall::new("tungsten-wall-large");
        wall23.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::tungsten_wall().requirements.borrow().clone(), 4.0));
        wall23.health.set(180 * wall_health_multiplier * 4);
        wall23.armor.set(14.0);
        wall23.build_cost_multiplier.set(5.0);
        wall23.size.set(2);
        Blocks::set_tungsten_wall_large(wall23);

        let auto_door24 = crate::world::blocks::defense::auto_door::AutoDoor::new("blast-door");
        auto_door24.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 24), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 24)]);
        auto_door24.health.set(175 * wall_health_multiplier * 4);
        auto_door24.armor.set(14.0);
        auto_door24.size.set(2);
        Blocks::set_blast_door(auto_door24);

        let wall25 = crate::world::blocks::defense::wall::Wall::new("reinforced-surge-wall");
        wall25.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 6), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 2)]);
        wall25.health.set(250 * wall_health_multiplier);
        wall25.lightning_chance.set(0.05);
        wall25.lightning_damage.set(30.0);
        wall25.armor.set(20.0);
        *wall25.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 100)]);
        Blocks::set_reinforced_surge_wall(wall25);

        let wall26 = crate::world::blocks::defense::wall::Wall::new("reinforced-surge-wall-large");
        wall26.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::reinforced_surge_wall().requirements.borrow().clone(), 4.0));
        wall26.health.set(250 * wall_health_multiplier * 4);
        wall26.lightning_chance.set(0.05);
        wall26.lightning_damage.set(30.0);
        wall26.armor.set(20.0);
        wall26.size.set(2);
        *wall26.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 200)]);
        Blocks::set_reinforced_surge_wall_large(wall26);

        let wall27 = crate::world::blocks::defense::wall::Wall::new("carbide-wall");
        wall27.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 6), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 6)]);
        wall27.health.set(270 * wall_health_multiplier);
        wall27.armor.set(16.0);
        Blocks::set_carbide_wall(wall27);

        let wall28 = crate::world::blocks::defense::wall::Wall::new("carbide-wall-large");
        wall28.requirements(crate::type_::category::Category::defense, crate::type_::item_stack::ItemStack::mult(&Blocks::carbide_wall().requirements.borrow().clone(), 4.0));
        wall28.health.set(270 * wall_health_multiplier * 4);
        wall28.armor.set(16.0);
        wall28.size.set(2);
        Blocks::set_carbide_wall_large(wall28);

        let shield_wall29 = crate::world::blocks::defense::shield_wall::ShieldWall::new("shielded-wall");
        shield_wall29.requirements(crate::type_::category::Category::defense, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 12), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 12)]);
        shield_wall29.consume_power(3.0 / 60.0);
        shield_wall29.outputs_power.set(false);
        shield_wall29.has_power.set(true);
        shield_wall29.consumes_power.set(true);
        shield_wall29.conductive_power.set(true);
        shield_wall29.chance_deflect.set(8.0);
        shield_wall29.health.set(260 * wall_health_multiplier * 4);
        shield_wall29.armor.set(15.0);
        shield_wall29.size.set(2);
        Blocks::set_shielded_wall(shield_wall29);

        let mend_projector30 = crate::world::blocks::defense::mend_projector::MendProjector::new("mender");
        mend_projector30.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 25)]);
        mend_projector30.consume_power(0.3);
        mend_projector30.size.set(1);
        mend_projector30.reload.set(200.0);
        mend_projector30.range.set(40.0);
        mend_projector30.heal_percent.set(4.0);
        mend_projector30.phase_boost.set(4.0);
        mend_projector30.phase_range_boost.set(20.0);
        mend_projector30.health.set(80);
        (mend_projector30.consume_item(crate::content::items::Items::silicon()) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_mender(mend_projector30);

        let mend_projector31 = crate::world::blocks::defense::mend_projector::MendProjector::new("mend-projector");
        mend_projector31.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 50)]);
        mend_projector31.consume_power(1.5);
        mend_projector31.size.set(2);
        mend_projector31.reload.set(250.0);
        mend_projector31.range.set(85.0);
        mend_projector31.heal_percent.set(11.0);
        mend_projector31.phase_boost.set(15.0);
        mend_projector31.scaled_health.set(80.0);
        (mend_projector31.consume_item(crate::content::items::Items::phase_fabric()) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_mend_projector(mend_projector31);

        let overdrive_projector32 = crate::world::blocks::defense::overdrive_projector::OverdriveProjector::new("overdrive-projector");
        overdrive_projector32.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 30)]);
        overdrive_projector32.consume_power(3.50);
        overdrive_projector32.size.set(2);
        (overdrive_projector32.consume_item(crate::content::items::Items::phase_fabric()) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        overdrive_projector32.ambient_sound_volume.set(0.08);
        Blocks::set_overdrive_projector(overdrive_projector32);

        let overdrive_projector33 = crate::world::blocks::defense::overdrive_projector::OverdriveProjector::new("overdrive-dome");
        overdrive_projector33.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 120)]);
        overdrive_projector33.consume_power(10.0);
        overdrive_projector33.size.set(3);
        overdrive_projector33.range.set(200.0);
        overdrive_projector33.speed_boost.set(2.5);
        overdrive_projector33.use_time.set(300.0);
        overdrive_projector33.ambient_sound_volume.set(0.12);
        overdrive_projector33.has_boost.set(false);
        overdrive_projector33.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1)]);
        Blocks::set_overdrive_dome(overdrive_projector33);

        let force_projector34 = crate::world::blocks::defense::force_projector::ForceProjector::new("force-projector");
        force_projector34.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 125)]);
        force_projector34.size.set(3);
        force_projector34.phase_radius_boost.set(80.0);
        force_projector34.radius.set(101.7);
        force_projector34.shield_health.set(750.0);
        force_projector34.cooldown_normal.set(1.5);
        force_projector34.cooldown_liquid.set(1.2);
        force_projector34.cooldown_broken_base.set(0.35);
        force_projector34.item_consumer.set(Some((force_projector34.consume_item(crate::content::items::Items::phase_fabric()) as &'static dyn crate::world::consumers::consume::ConsumeT).boost() as &'static dyn crate::world::consumers::consume::ConsumeT));
        force_projector34.consume_power(4.0);
        Blocks::set_force_projector(force_projector34);

        let shock_mine35 = crate::world::blocks::defense::shock_mine::ShockMine::new("shock-mine");
        shock_mine35.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 12)]);
        shock_mine35.has_shadow.set(false);
        shock_mine35.health.set(50);
        shock_mine35.damage.set(25.0);
        shock_mine35.tile_damage.set(7.0);
        shock_mine35.length.set(10);
        shock_mine35.tendrils.set(4);
        Blocks::set_shock_mine(shock_mine35);

        let radar36 = crate::world::blocks::defense::radar::Radar::new("radar");
        radar36.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::fogOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 10)]);
        radar36.outline_color.set(arc_core::graphics::color::Color::value_of("4a4b53"));
        radar36.fog_radius.set(34);
        *radar36.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 70)]);
        radar36.consume_power(0.6);
        Blocks::set_radar(radar36);

        let build_turret37 = crate::world::blocks::defense::build_turret::BuildTurret::new("build-tower");
        build_turret37.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 60)]);
        build_turret37.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        build_turret37.range.set(200.0);
        build_turret37.size.set(3);
        build_turret37.build_speed.set(1.5);
        build_turret37.consume_power(3.0);
        build_turret37.consume_liquid(crate::content::liquids::Liquids::nitrogen(), 3.0 / 60.0);
        Blocks::set_build_tower(build_turret37);

        let regen_projector38 = crate::world::blocks::defense::regen_projector::RegenProjector::new("regen-projector");
        regen_projector38.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 80)]);
        regen_projector38.size.set(3);
        regen_projector38.range.set(28);
        regen_projector38.base_color.set(crate::graphics::pal::Pal::regen);
        regen_projector38.consume_power(1.0);
        regen_projector38.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 1.0 / 60.0);
        (regen_projector38.consume_item(crate::content::items::Items::phase_fabric()) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        regen_projector38.heal_percent.set(4.0 / 60.0);
        let mut col = arc_core::graphics::color::Color::value_of("8ca9e8");
        let draw_region39 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile40 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::hydrogen(), 9.0 / 4.0);
        let draw_default41 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_glow_region42 = crate::world::draw::draw_glow_region::DrawGlowRegion::new();
        draw_glow_region42.color.set(arc_core::graphics::color::Color::sky);
        let draw_pulse_shape43 = crate::world::draw::draw_pulse_shape::DrawPulseShape::new_square(false);
        draw_pulse_shape43.layer.set(crate::graphics::layer::Layer::effect);
        draw_pulse_shape43.color.set(col);
        let draw_shape44 = crate::world::draw::draw_shape::DrawShape::new();
        draw_shape44.layer.set(crate::graphics::layer::Layer::effect);
        draw_shape44.radius.set(3.5);
        draw_shape44.use_warmup_radius.set(true);
        draw_shape44.time_scl.set(2.0);
        draw_shape44.color.set(col);
        let draw_multi45 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region39 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile40 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default41 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_glow_region42 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_pulse_shape43 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_shape44 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        regen_projector38.drawer.set(draw_multi45);
        Blocks::set_regen_projector(regen_projector38);

        let shockwave_tower46 = crate::world::blocks::defense::shockwave_tower::ShockwaveTower::new("shockwave-tower");
        shockwave_tower46.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 100)]);
        shockwave_tower46.size.set(3);
        shockwave_tower46.consume_liquids(vec![crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::cyanogen(), 1.5 / 60.0)]);
        shockwave_tower46.consume_power(100.0 / 60.0);
        shockwave_tower46.range.set(170.0);
        shockwave_tower46.reload.set(80.0);
        Blocks::set_shockwave_tower(shockwave_tower46);

        let base_shield47 = crate::world::blocks::defense::base_shield::BaseShield::new("shield-projector");
        base_shield47.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::editorOnly(), vec![]);
        base_shield47.size.set(3);
        base_shield47.consume_power(5.0);
        Blocks::set_shield_projector(base_shield47);

        let base_shield48 = crate::world::blocks::defense::base_shield::BaseShield::new("large-shield-projector");
        base_shield48.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::editorOnly(), vec![]);
        base_shield48.size.set(4);
        base_shield48.radius.set(400.0);
        base_shield48.consume_power(5.0);
        Blocks::set_large_shield_projector(base_shield48);

    }

    /// `load()`, region "distribution" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_distribution() {
        let conveyor1 = crate::world::blocks::distribution::conveyor::Conveyor::new("conveyor");
        conveyor1.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 1)]);
        conveyor1.health.set(45);
        conveyor1.speed.set(0.035);
        conveyor1.displayed_speed.set(5.0);
        *conveyor1.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 5)]);
        Blocks::set_conveyor(conveyor1);

        let conveyor2 = crate::world::blocks::distribution::conveyor::Conveyor::new("titanium-conveyor");
        conveyor2.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 1)]);
        conveyor2.health.set(65);
        conveyor2.speed.set(0.0801);
        conveyor2.displayed_speed.set(10.0);
        Blocks::set_titanium_conveyor(conveyor2);

        let stack_conveyor3 = crate::world::blocks::distribution::stack_conveyor::StackConveyor::new("plastanium-conveyor");
        stack_conveyor3.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 1)]);
        stack_conveyor3.health.set(90);
        stack_conveyor3.speed.set(4.0 / 60.0);
        stack_conveyor3.item_capacity.set(10);
        Blocks::set_plastanium_conveyor(stack_conveyor3);

        let armored_conveyor4 = crate::world::blocks::distribution::armored_conveyor::ArmoredConveyor::new("armored-conveyor");
        armored_conveyor4.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 1)]);
        armored_conveyor4.health.set(280);
        armored_conveyor4.speed.set(0.08);
        armored_conveyor4.displayed_speed.set(10.0);
        Blocks::set_armored_conveyor(armored_conveyor4);

        let junction5 = crate::world::blocks::distribution::junction::Junction::new("junction");
        junction5.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 3)]);
        junction5.speed.set(26.0);
        junction5.capacity.set(6);
        junction5.health.set(30);
        junction5.build_cost_multiplier.set(3.0);
        Blocks::set_junction(junction5);

        let buffered_item_bridge6 = crate::world::blocks::distribution::buffered_item_bridge::BufferedItemBridge::new("bridge-conveyor");
        buffered_item_bridge6.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 6), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 6)]);
        buffered_item_bridge6.move_arrows.set(false);
        buffered_item_bridge6.fade_in.set(false);
        buffered_item_bridge6.range.set(4);
        buffered_item_bridge6.speed.set(74.0);
        buffered_item_bridge6.arrow_spacing.set(6.0);
        buffered_item_bridge6.buffer_capacity.set(14);
        buffered_item_bridge6.crush_fragile.set(true);
        Blocks::set_item_bridge(buffered_item_bridge6);

        let item_bridge7 = crate::world::blocks::distribution::item_bridge::ItemBridge::new("phase-conveyor");
        item_bridge7.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 7), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 10)]);
        item_bridge7.range.set(12);
        item_bridge7.transport_time.set(2.0);
        item_bridge7.arrow_period.set(0.9);
        item_bridge7.arrow_time_scl.set(2.75);
        item_bridge7.has_power.set(true);
        item_bridge7.pulse.set(true);
        item_bridge7.env_enabled.set(item_bridge7.env_enabled.get() | crate::world::meta::env::Env::space);
        item_bridge7.consume_power(0.30);
        Blocks::set_phase_conveyor(item_bridge7);

        let sorter8 = crate::world::blocks::distribution::sorter::Sorter::new("sorter");
        sorter8.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 2)]);
        sorter8.build_cost_multiplier.set(3.0);
        Blocks::set_sorter(sorter8);

        let sorter9 = crate::world::blocks::distribution::sorter::Sorter::new("inverted-sorter");
        sorter9.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 2)]);
        sorter9.build_cost_multiplier.set(3.0);
        sorter9.invert.set(true);
        Blocks::set_inverted_sorter(sorter9);

        let router10 = crate::world::blocks::distribution::router::Router::new("router");
        router10.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 3)]);
        router10.build_cost_multiplier.set(4.0);
        Blocks::set_router(router10);

        let router11 = crate::world::blocks::distribution::router::Router::new("distributor");
        router11.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 4)]);
        router11.build_cost_multiplier.set(3.0);
        router11.size.set(2);
        Blocks::set_distributor(router11);

        let overflow_gate12 = crate::world::blocks::distribution::overflow_gate::OverflowGate::new("overflow-gate");
        overflow_gate12.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 4)]);
        overflow_gate12.build_cost_multiplier.set(3.0);
        Blocks::set_overflow_gate(overflow_gate12);

        let overflow_gate13 = crate::world::blocks::distribution::overflow_gate::OverflowGate::new("underflow-gate");
        overflow_gate13.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 4)]);
        overflow_gate13.build_cost_multiplier.set(3.0);
        overflow_gate13.invert.set(true);
        Blocks::set_underflow_gate(overflow_gate13);

        let unloader14 = crate::world::blocks::storage::unloader::Unloader::new("unloader");
        unloader14.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30)]);
        unloader14.speed.set(60.0 / 11.0);
        unloader14.group.set(crate::world::meta::block_group::BlockGroup::transportation);
        Blocks::set_unloader(unloader14);

        let mass_driver15 = crate::world::blocks::distribution::mass_driver::MassDriver::new("mass-driver");
        mass_driver15.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 125), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 125), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 50)]);
        mass_driver15.size.set(3);
        mass_driver15.item_capacity.set(120);
        mass_driver15.reload.set(200.0);
        mass_driver15.range.set(440.0);
        mass_driver15.consume_power(1.75);
        Blocks::set_mass_driver(mass_driver15);

        let duct16 = crate::world::blocks::distribution::duct::Duct::new("duct");
        duct16.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 1)]);
        duct16.health.set(90);
        duct16.speed.set(4.0);
        *duct16.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 5)]);
        Blocks::set_duct(duct16);

        let duct17 = crate::world::blocks::distribution::duct::Duct::new("armored-duct");
        duct17.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 1)]);
        duct17.health.set(140);
        duct17.speed.set(4.0);
        duct17.armored.set(true);
        *duct17.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 100)]);
        Blocks::set_armored_duct(duct17);

        let duct_router18 = crate::world::blocks::distribution::duct_router::DuctRouter::new("duct-router");
        duct_router18.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 10)]);
        duct_router18.health.set(90);
        duct_router18.speed.set(4.0);
        duct_router18.region_rotated1.set(1);
        duct_router18.solid.set(false);
        *duct_router18.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 30)]);
        Blocks::set_duct_router(duct_router18);

        let overflow_duct19 = crate::world::blocks::distribution::overflow_duct::OverflowDuct::new("overflow-duct");
        overflow_duct19.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 8)]);
        overflow_duct19.health.set(90);
        overflow_duct19.speed.set(4.0);
        overflow_duct19.solid.set(false);
        overflow_duct19.research_cost_multiplier.set(1.5);
        Blocks::set_overflow_duct(overflow_duct19);

        let overflow_duct20 = crate::world::blocks::distribution::overflow_duct::OverflowDuct::new("underflow-duct");
        overflow_duct20.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 8)]);
        overflow_duct20.health.set(90);
        overflow_duct20.speed.set(4.0);
        overflow_duct20.solid.set(false);
        overflow_duct20.research_cost_multiplier.set(1.5);
        overflow_duct20.invert.set(true);
        Blocks::set_underflow_duct(overflow_duct20);

        let duct_bridge21 = crate::world::blocks::distribution::duct_bridge::DuctBridge::new("duct-bridge");
        duct_bridge21.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 15)]);
        duct_bridge21.health.set(90);
        duct_bridge21.speed.set(4.0);
        duct_bridge21.build_cost_multiplier.set(2.0);
        duct_bridge21.research_cost_multiplier.set(0.3);
        duct_bridge21.crush_fragile.set(true);
        Blocks::set_duct_bridge(duct_bridge21);

        let directional_unloader22 = crate::world::blocks::distribution::directional_unloader::DirectionalUnloader::new("duct-unloader");
        directional_unloader22.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 10)]);
        directional_unloader22.health.set(120);
        directional_unloader22.speed.set(4.0);
        directional_unloader22.solid.set(false);
        directional_unloader22.under_bullets.set(true);
        directional_unloader22.region_rotated1.set(1);
        Blocks::set_duct_unloader(directional_unloader22);

        let stack_conveyor23 = crate::world::blocks::distribution::stack_conveyor::StackConveyor::new("surge-conveyor");
        stack_conveyor23.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 1)]);
        stack_conveyor23.health.set(130);
        stack_conveyor23.speed.set(5.0 / 60.0);
        stack_conveyor23.item_capacity.set(10);
        stack_conveyor23.output_router.set(false);
        stack_conveyor23.has_power.set(true);
        stack_conveyor23.consumes_power.set(true);
        stack_conveyor23.conductive_power.set(true);
        stack_conveyor23.under_bullets.set(true);
        stack_conveyor23.base_efficiency.set(1.0);
        stack_conveyor23.consume_power(1.0 / 60.0);
        *stack_conveyor23.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 80)]);
        Blocks::set_surge_conveyor(stack_conveyor23);

        let stack_router24 = crate::world::blocks::distribution::stack_router::StackRouter::new("surge-router");
        stack_router24.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 1)]);
        stack_router24.health.set(130);
        stack_router24.speed.set(6.0);
        stack_router24.has_power.set(true);
        stack_router24.consumes_power.set(true);
        stack_router24.conductive_power.set(true);
        stack_router24.base_efficiency.set(1.0);
        stack_router24.under_bullets.set(true);
        stack_router24.solid.set(false);
        stack_router24.consume_power(3.0 / 60.0);
        Blocks::set_surge_router(stack_router24);

        let unit_cargo_loader25 = crate::world::blocks::units::unit_cargo_loader::UnitCargoLoader::new("unit-cargo-loader");
        unit_cargo_loader25.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 20)]);
        unit_cargo_loader25.size.set(3);
        unit_cargo_loader25.unit_build_time.set(60.0 * 8.0);
        unit_cargo_loader25.consume_power(8.0 / 60.0);
        unit_cargo_loader25.consume_liquid(crate::content::liquids::Liquids::nitrogen(), 10.0 / 60.0);
        unit_cargo_loader25.item_capacity.set(200);
        *unit_cargo_loader25.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 2500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 30)]);
        Blocks::set_unit_cargo_loader(unit_cargo_loader25);

        let unit_cargo_unload_point26 = crate::world::blocks::units::unit_cargo_unload_point::UnitCargoUnloadPoint::new("unit-cargo-unload-point");
        unit_cargo_unload_point26.requirements(crate::type_::category::Category::distribution, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 60)]);
        unit_cargo_unload_point26.size.set(2);
        unit_cargo_unload_point26.item_capacity.set(100);
        *unit_cargo_unload_point26.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 20)]);
        Blocks::set_unit_cargo_unload_point(unit_cargo_unload_point26);

    }

    /// `load()`, region "liquid" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_liquid() {
        let pump1 = crate::world::blocks::production::pump::Pump::new("mechanical-pump");
        pump1.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 10)]);
        pump1.pump_amount.set(7.0 / 60.0);
        pump1.liquid_capacity.set(20.0);
        Blocks::set_mechanical_pump(pump1);

        let pump2 = crate::world::blocks::production::pump::Pump::new("rotary-pump");
        pump2.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 35)]);
        pump2.pump_amount.set(0.2);
        pump2.consume_power(0.3);
        pump2.liquid_capacity.set(80.0);
        pump2.has_power.set(true);
        pump2.size.set(2);
        Blocks::set_rotary_pump(pump2);

        let pump3 = crate::world::blocks::production::pump::Pump::new("impulse-pump");
        pump3.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 35)]);
        pump3.pump_amount.set(0.22);
        pump3.consume_power(1.3);
        pump3.liquid_capacity.set(200.0);
        pump3.has_power.set(true);
        pump3.size.set(3);
        Blocks::set_impulse_pump(pump3);

        let conduit4 = crate::world::blocks::liquid::conduit::Conduit::new("conduit");
        conduit4.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 1)]);
        conduit4.liquid_capacity.set(20.0);
        conduit4.health.set(45);
        conduit4.flammability_scale.set(10.0 / 20.0);
        conduit4.explosiveness_scale.set(10.0 / 20.0);
        Blocks::set_conduit(conduit4);

        let conduit5 = crate::world::blocks::liquid::conduit::Conduit::new("pulse-conduit");
        conduit5.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 1)]);
        conduit5.liquid_capacity.set(40.0);
        conduit5.liquid_pressure.set(1.025);
        conduit5.health.set(90);
        conduit5.flammability_scale.set(16.0 / 40.0);
        conduit5.explosiveness_scale.set(16.0 / 40.0);
        Blocks::set_pulse_conduit(conduit5);

        let armored_conduit6 = crate::world::blocks::liquid::armored_conduit::ArmoredConduit::new("plated-conduit");
        armored_conduit6.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 1), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 1)]);
        armored_conduit6.liquid_capacity.set(50.0);
        armored_conduit6.liquid_pressure.set(1.025);
        armored_conduit6.health.set(220);
        armored_conduit6.flammability_scale.set(16.0 / 50.0);
        armored_conduit6.explosiveness_scale.set(16.0 / 50.0);
        Blocks::set_plated_conduit(armored_conduit6);

        let liquid_router7 = crate::world::blocks::liquid::liquid_router::LiquidRouter::new("liquid-router");
        liquid_router7.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 2)]);
        liquid_router7.liquid_capacity.set(120.0);
        liquid_router7.under_bullets.set(true);
        liquid_router7.solid.set(false);
        liquid_router7.flammability_scale.set(20.0 / 120.0);
        liquid_router7.explosiveness_scale.set(20.0 / 120.0);
        Blocks::set_liquid_router(liquid_router7);

        let liquid_router8 = crate::world::blocks::liquid::liquid_router::LiquidRouter::new("liquid-container");
        liquid_router8.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 15)]);
        liquid_router8.liquid_capacity.set(700.0);
        liquid_router8.size.set(2);
        liquid_router8.solid.set(true);
        Blocks::set_liquid_container(liquid_router8);

        let liquid_router9 = crate::world::blocks::liquid::liquid_router::LiquidRouter::new("liquid-tank");
        liquid_router9.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 40)]);
        liquid_router9.size.set(3);
        liquid_router9.solid.set(true);
        liquid_router9.liquid_capacity.set(1800.0);
        liquid_router9.health.set(500);
        Blocks::set_liquid_tank(liquid_router9);

        let liquid_junction10 = crate::world::blocks::liquid::liquid_junction::LiquidJunction::new("liquid-junction");
        liquid_junction10.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 8)]);
        liquid_junction10.solid.set(false);
        Blocks::set_liquid_junction(liquid_junction10);

        let liquid_bridge11 = crate::world::blocks::liquid::liquid_bridge::LiquidBridge::new("bridge-conduit");
        liquid_bridge11.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 8)]);
        liquid_bridge11.floating.set(true);
        liquid_bridge11.move_arrows.set(false);
        liquid_bridge11.fade_in.set(false);
        liquid_bridge11.arrow_spacing.set(6.0);
        liquid_bridge11.range.set(4);
        liquid_bridge11.has_power.set(false);
        liquid_bridge11.liquid_capacity.set(100.0);
        liquid_bridge11.flammability_scale.set(20.0 / 100.0);
        liquid_bridge11.explosiveness_scale.set(20.0 / 100.0);
        liquid_bridge11.no_accept_disabled.set(true);
        Blocks::set_bridge_conduit(liquid_bridge11);

        let liquid_bridge12 = crate::world::blocks::liquid::liquid_bridge::LiquidBridge::new("phase-conduit");
        liquid_bridge12.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 7), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 10)]);
        liquid_bridge12.floating.set(true);
        liquid_bridge12.range.set(12);
        liquid_bridge12.arrow_period.set(0.9);
        liquid_bridge12.arrow_time_scl.set(2.75);
        liquid_bridge12.has_power.set(true);
        liquid_bridge12.can_overdrive.set(false);
        liquid_bridge12.pulse.set(true);
        liquid_bridge12.flammability_scale.set(20.0 / 100.0);
        liquid_bridge12.explosiveness_scale.set(20.0 / 100.0);
        liquid_bridge12.liquid_capacity.set(100.0);
        liquid_bridge12.no_accept_disabled.set(true);
        liquid_bridge12.consume_power(0.30);
        Blocks::set_phase_conduit(liquid_bridge12);

        let pump13 = crate::world::blocks::production::pump::Pump::new("reinforced-pump");
        pump13.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 20)]);
        pump13.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 1.5 / 60.0);
        pump13.pump_amount.set(80.0 / 60.0 / 4.0);
        pump13.liquid_capacity.set(160.0);
        pump13.size.set(2);
        Blocks::set_reinforced_pump(pump13);

        let armored_conduit14 = crate::world::blocks::liquid::armored_conduit::ArmoredConduit::new("reinforced-conduit");
        armored_conduit14.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 2)]);
        armored_conduit14.bot_color.set(crate::graphics::pal::Pal::darkestMetal);
        armored_conduit14.leaks.set(true);
        armored_conduit14.liquid_capacity.set(50.0);
        armored_conduit14.liquid_pressure.set(1.03);
        armored_conduit14.health.set(250);
        armored_conduit14.research_cost_multiplier.set(3.0);
        armored_conduit14.under_bullets.set(true);
        armored_conduit14.flammability_scale.set(20.0 / 50.0);
        armored_conduit14.explosiveness_scale.set(20.0 / 50.0);
        Blocks::set_reinforced_conduit(armored_conduit14);

        let liquid_junction15 = crate::world::blocks::liquid::liquid_junction::LiquidJunction::new("reinforced-liquid-junction");
        liquid_junction15.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 4), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 8)]);
        liquid_junction15.build_cost_multiplier.set(3.0);
        liquid_junction15.health.set(250);
        (Blocks::reinforced_conduit() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::liquid::conduit::Conduit>().expect("Conduit").junction_replacement.set(Some(liquid_junction15 as &'static dyn crate::world::block::BlockT));
        liquid_junction15.research_cost_multiplier.set(1.0);
        liquid_junction15.solid.set(false);
        liquid_junction15.under_bullets.set(true);
        Blocks::set_reinforced_liquid_junction(liquid_junction15);

        let direction_liquid_bridge16 = crate::world::blocks::distribution::direction_liquid_bridge::DirectionLiquidBridge::new("reinforced-bridge-conduit");
        direction_liquid_bridge16.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 20)]);
        direction_liquid_bridge16.range.set(4);
        direction_liquid_bridge16.has_power.set(false);
        direction_liquid_bridge16.liquid_capacity.set(120.0);
        direction_liquid_bridge16.research_cost_multiplier.set(1.0);
        direction_liquid_bridge16.under_bullets.set(true);
        direction_liquid_bridge16.health.set(250);
        direction_liquid_bridge16.flammability_scale.set(20.0 / 120.0);
        direction_liquid_bridge16.explosiveness_scale.set(20.0 / 120.0);
        direction_liquid_bridge16.floating.set(true);
        (Blocks::reinforced_conduit() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::liquid::conduit::Conduit>().expect("Conduit").rot_bridge_replacement.set(Some(direction_liquid_bridge16 as &'static dyn crate::world::block::BlockT));
        Blocks::set_reinforced_bridge_conduit(direction_liquid_bridge16);

        let liquid_router17 = crate::world::blocks::liquid::liquid_router::LiquidRouter::new("reinforced-liquid-router");
        liquid_router17.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 4)]);
        liquid_router17.liquid_capacity.set(150.0);
        liquid_router17.liquid_padding.set(3.0 / 4.0);
        liquid_router17.research_cost_multiplier.set(3.0);
        liquid_router17.under_bullets.set(true);
        liquid_router17.solid.set(false);
        liquid_router17.health.set(250);
        liquid_router17.flammability_scale.set(40.0 / 150.0);
        liquid_router17.explosiveness_scale.set(40.0 / 150.0);
        Blocks::set_reinforced_liquid_router(liquid_router17);

        let liquid_router18 = crate::world::blocks::liquid::liquid_router::LiquidRouter::new("reinforced-liquid-container");
        liquid_router18.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 16)]);
        liquid_router18.liquid_capacity.set(1000.0);
        liquid_router18.size.set(2);
        liquid_router18.liquid_padding.set(6.0 / 4.0);
        liquid_router18.research_cost_multiplier.set(4.0);
        liquid_router18.solid.set(true);
        liquid_router18.health.set(400);
        Blocks::set_reinforced_liquid_container(liquid_router18);

        let liquid_router19 = crate::world::blocks::liquid::liquid_router::LiquidRouter::new("reinforced-liquid-tank");
        liquid_router19.requirements(crate::type_::category::Category::liquid, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 50)]);
        liquid_router19.size.set(3);
        liquid_router19.solid.set(true);
        liquid_router19.liquid_capacity.set(2700.0);
        liquid_router19.liquid_padding.set(2.0);
        liquid_router19.health.set(900);
        Blocks::set_reinforced_liquid_tank(liquid_router19);

    }

    /// `load()`, region "power" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_power() {
        let power_node1 = crate::world::blocks::power::power_node::PowerNode::new("power-node");
        power_node1.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 2), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 6)]);
        power_node1.max_nodes.set(10);
        power_node1.laser_range.set(6.0);
        power_node1.under_bullets.set(true);
        power_node1.crush_fragile.set(true);
        Blocks::set_power_node(power_node1);

        let power_node2 = crate::world::blocks::power::power_node::PowerNode::new("power-node-large");
        power_node2.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 3)]);
        power_node2.size.set(2);
        power_node2.max_nodes.set(15);
        power_node2.laser_range.set(15.0);
        Blocks::set_power_node_large(power_node2);

        let power_node3 = crate::world::blocks::power::power_node::PowerNode::new("surge-tower");
        power_node3.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 7), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 15)]);
        power_node3.size.set(2);
        power_node3.max_nodes.set(2);
        power_node3.laser_range.set(40.0);
        power_node3.schematic_priority.set(-15);
        Blocks::set_surge_tower(power_node3);

        let power_diode4 = crate::world::blocks::power::power_diode::PowerDiode::new("diode");
        power_diode4.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 10)]);
        Blocks::set_diode(power_diode4);

        let battery5 = crate::world::blocks::power::battery::Battery::new("battery");
        battery5.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 20)]);
        battery5.consume_power_buffered(4000.0);
        battery5.base_explosiveness.set(1.0);
        Blocks::set_battery(battery5);

        let battery6 = crate::world::blocks::power::battery::Battery::new("battery-large");
        battery6.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30)]);
        battery6.size.set(3);
        battery6.consume_power_buffered(50000.0);
        battery6.base_explosiveness.set(5.0);
        Blocks::set_battery_large(battery6);

        let consume_generator7 = crate::world::blocks::power::consume_generator::ConsumeGenerator::new("combustion-generator");
        consume_generator7.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 15)]);
        consume_generator7.power_production.set(1.0);
        consume_generator7.item_duration.set(120.0);
        *consume_generator7.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        consume_generator7.ambient_sound_volume.set(0.03);
        consume_generator7.generate_effect.set(crate::content::fx::Fx::generatespark().this());
        consume_generator7.explosion_shake.set(1.0);
        consume_generator7.explosion_scorch_size.set(1);
        consume_generator7.explosion_fireballs.set(3);
        let consume_item_flammable8 = crate::world::consumers::consume_item_flammable::ConsumeItemFlammable::new_default();
        consume_generator7.consume(consume_item_flammable8);
        let consume_item_explode9 = crate::world::consumers::consume_item_explode::ConsumeItemExplode::new_default();
        consume_generator7.consume(consume_item_explode9);
        consume_generator7.item_duration_multipliers.borrow_mut().put(crate::content::items::Items::pyratite(), 3.0);
        let draw_default10 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_warmup_region11 = crate::world::draw::draw_warmup_region::DrawWarmupRegion::new();
        let draw_multi12 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default10 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_warmup_region11 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        consume_generator7.drawer.set(draw_multi12);
        Blocks::set_combustion_generator(consume_generator7);

        let thermal_generator13 = crate::world::blocks::power::thermal_generator::ThermalGenerator::new("thermal-generator");
        thermal_generator13.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 40)]);
        thermal_generator13.power_production.set(1.8);
        thermal_generator13.generate_effect.set(crate::content::fx::Fx::redgeneratespark().this());
        thermal_generator13.effect_chance.set(0.011);
        thermal_generator13.size.set(2);
        thermal_generator13.floating.set(true);
        *thermal_generator13.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopHum();
        thermal_generator13.ambient_sound_volume.set(0.06);
        Blocks::set_thermal_generator(thermal_generator13);

        let consume_generator14 = crate::world::blocks::power::consume_generator::ConsumeGenerator::new("steam-generator");
        consume_generator14.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30)]);
        consume_generator14.power_production.set(5.5);
        consume_generator14.item_duration.set(90.0);
        consume_generator14.consume_liquid(crate::content::liquids::Liquids::water(), 0.1);
        consume_generator14.has_liquids.set(true);
        consume_generator14.size.set(2);
        consume_generator14.generate_effect.set(crate::content::fx::Fx::generatespark().this());
        *consume_generator14.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        consume_generator14.ambient_sound_volume.set(0.06);
        consume_generator14.explosion_shake.set(1.0);
        consume_generator14.explosion_scorch_size.set(2);
        consume_generator14.explosion_fireballs.set(6);
        let consume_item_flammable15 = crate::world::consumers::consume_item_flammable::ConsumeItemFlammable::new_default();
        consume_generator14.consume(consume_item_flammable15);
        let consume_item_explode16 = crate::world::consumers::consume_item_explode::ConsumeItemExplode::new_default();
        consume_generator14.consume(consume_item_explode16);
        consume_generator14.item_duration_multipliers.borrow_mut().put(crate::content::items::Items::pyratite(), 3.0);
        let draw_default17 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_warmup_region18 = crate::world::draw::draw_warmup_region::DrawWarmupRegion::new();
        let draw_region19 = crate::world::draw::draw_region::DrawRegion::new_suffix("-turbine");
        draw_region19.rotate_speed.set(2.0);
        let draw_region20 = crate::world::draw::draw_region::DrawRegion::new_suffix("-turbine");
        draw_region20.rotate_speed.set(-2.0);
        draw_region20.rotation.set(45.0);
        let draw_region21 = crate::world::draw::draw_region::DrawRegion::new_suffix("-cap");
        let draw_liquid_region22 = crate::world::draw::draw_liquid_region::DrawLiquidRegion::new();
        let draw_multi23 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default17 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_warmup_region18 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region19 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region20 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region21 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_region22 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        consume_generator14.drawer.set(draw_multi23);
        Blocks::set_steam_generator(consume_generator14);

        let consume_generator24 = crate::world::blocks::power::consume_generator::ConsumeGenerator::new("differential-generator");
        consume_generator24.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 65), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 50)]);
        consume_generator24.power_production.set(18.0);
        consume_generator24.item_duration.set(220.0);
        consume_generator24.has_liquids.set(true);
        consume_generator24.has_items.set(true);
        consume_generator24.size.set(3);
        *consume_generator24.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopDifferential();
        consume_generator24.generate_effect.set(crate::content::fx::Fx::generatespark().this());
        consume_generator24.ambient_sound_volume.set(0.12);
        let draw_default25 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_warmup_region26 = crate::world::draw::draw_warmup_region::DrawWarmupRegion::new();
        let draw_liquid_region27 = crate::world::draw::draw_liquid_region::DrawLiquidRegion::new();
        let draw_multi28 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default25 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_warmup_region26 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_region27 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        consume_generator24.drawer.set(draw_multi28);
        consume_generator24.consume_item(crate::content::items::Items::pyratite());
        consume_generator24.consume_liquid(crate::content::liquids::Liquids::cryofluid(), 0.1);
        Blocks::set_differential_generator(consume_generator24);

        let consume_generator29 = crate::world::blocks::power::consume_generator::ConsumeGenerator::new("rtg-generator");
        consume_generator29.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 50)]);
        consume_generator29.size.set(2);
        consume_generator29.power_production.set(4.5);
        consume_generator29.item_duration.set(60.0 * 14.0);
        consume_generator29.env_enabled.set(crate::world::meta::env::Env::any);
        consume_generator29.generate_effect.set(crate::content::fx::Fx::generatespark().this());
        consume_generator29.item_duration_multipliers.borrow_mut().put(crate::content::items::Items::phase_fabric(), 210.0 / 14.0);
        let draw_default30 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_warmup_region31 = crate::world::draw::draw_warmup_region::DrawWarmupRegion::new();
        let draw_multi32 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default30 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_warmup_region31 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        consume_generator29.drawer.set(draw_multi32);
        let consume_item_radioactive33 = crate::world::consumers::consume_item_radioactive::ConsumeItemRadioactive::new_default();
        consume_generator29.consume(consume_item_radioactive33);
        Blocks::set_rtg_generator(consume_generator29);

        let solar_generator34 = crate::world::blocks::power::solar_generator::SolarGenerator::new("solar-panel");
        solar_generator34.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 8)]);
        solar_generator34.power_production.set(0.12);
        Blocks::set_solar_panel(solar_generator34);

        let solar_generator35 = crate::world::blocks::power::solar_generator::SolarGenerator::new("solar-panel-large");
        solar_generator35.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 15)]);
        solar_generator35.size.set(3);
        solar_generator35.power_production.set(1.6);
        Blocks::set_large_solar_panel(solar_generator35);

        let nuclear_reactor36 = crate::world::blocks::power::nuclear_reactor::NuclearReactor::new("thorium-reactor");
        nuclear_reactor36.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 50)]);
        *nuclear_reactor36.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopThoriumReactor();
        nuclear_reactor36.ambient_sound_volume.set(0.11);
        nuclear_reactor36.size.set(3);
        nuclear_reactor36.health.set(1400);
        nuclear_reactor36.item_duration.set(360.0);
        nuclear_reactor36.power_production.set(15.0);
        nuclear_reactor36.heating.set(0.005);
        nuclear_reactor36.coolant_power.set(0.125);
        nuclear_reactor36.explosion_shake.set(4.0);
        nuclear_reactor36.explosion_scorch_size.set(8);
        nuclear_reactor36.explosion_ignition_chance.set(0.5);
        nuclear_reactor36.explosion_fireballs.set(11);
        nuclear_reactor36.consume_item(crate::content::items::Items::thorium());
        (nuclear_reactor36.consume_liquid(crate::content::liquids::Liquids::cryofluid(), nuclear_reactor36.heating.get() / nuclear_reactor36.coolant_power.get()) as &'static dyn crate::world::consumers::consume::ConsumeT).set_update(false);
        Blocks::set_thorium_reactor(nuclear_reactor36);

        let impact_reactor37 = crate::world::blocks::power::impact_reactor::ImpactReactor::new("impact-reactor");
        impact_reactor37.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 400), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 250)]);
        impact_reactor37.size.set(4);
        impact_reactor37.health.set(900);
        impact_reactor37.power_production.set(130.0);
        impact_reactor37.item_duration.set(140.0);
        *impact_reactor37.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopPulse();
        impact_reactor37.ambient_sound_volume.set(0.08);
        impact_reactor37.liquid_capacity.set(80.0);
        impact_reactor37.consume_power(25.0);
        impact_reactor37.consume_item(crate::content::items::Items::blast_compound());
        impact_reactor37.consume_liquid(crate::content::liquids::Liquids::cryofluid(), 0.25);
        Blocks::set_impact_reactor(impact_reactor37);

        let beam_node38 = crate::world::blocks::power::beam_node::BeamNode::new("beam-node");
        beam_node38.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 8)]);
        beam_node38.outputs_power.set(true);
        beam_node38.consumes_power.set(true);
        beam_node38.health.set(90);
        beam_node38.range.set(10);
        beam_node38.fog_radius.set(1);
        *beam_node38.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 5)]);
        beam_node38.crush_fragile.set(true);
        beam_node38.consume_power_buffered(1000.0);
        Blocks::set_beam_node(beam_node38);

        let beam_node39 = crate::world::blocks::power::beam_node::BeamNode::new("beam-tower");
        beam_node39.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 10)]);
        beam_node39.size.set(3);
        beam_node39.outputs_power.set(true);
        beam_node39.consumes_power.set(true);
        beam_node39.range.set(23);
        beam_node39.scaled_health.set(90.0);
        beam_node39.fog_radius.set(2);
        beam_node39.consume_power_buffered(40000.0);
        Blocks::set_beam_tower(beam_node39);

        let long_power_node40 = crate::world::blocks::power::long_power_node::LongPowerNode::new("beam-link");
        long_power_node40.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 75)]);
        long_power_node40.size.set(3);
        long_power_node40.max_nodes.set(1);
        long_power_node40.laser_range.set(500.0);
        long_power_node40.power_layer.set(crate::graphics::layer::Layer::legUnit + 2.0);
        long_power_node40.autolink.set(false);
        long_power_node40.same_block_connection.set(true);
        long_power_node40.laser_color2.set(arc_core::graphics::color::Color::value_of("ffd9c2"));
        long_power_node40.laser_scale.set(0.8);
        long_power_node40.scaled_health.set(130.0);
        long_power_node40.use_lod.set(false);
        Blocks::set_beam_link(long_power_node40);

        let thermal_generator41 = crate::world::blocks::power::thermal_generator::ThermalGenerator::new("turbine-condenser");
        thermal_generator41.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 60)]);
        thermal_generator41.attribute.set(crate::world::meta::attribute::Attribute::steam());
        thermal_generator41.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        thermal_generator41.display_efficiency_scale.set(1.0 / 9.0);
        thermal_generator41.min_efficiency.set(9.0 - 0.0001);
        thermal_generator41.power_production.set(3.0 / 9.0);
        thermal_generator41.display_efficiency.set(false);
        thermal_generator41.generate_effect.set(crate::content::fx::Fx::turbinegenerate().this());
        thermal_generator41.effect_chance.set(0.04);
        thermal_generator41.size.set(3);
        *thermal_generator41.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopHum();
        thermal_generator41.ambient_sound_volume.set(0.06);
        let draw_default42 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_blur_spin43 = crate::world::draw::draw_blur_spin::DrawBlurSpin::new_suffix_speed("-rotator", 0.6 * 9.0);
        draw_blur_spin43.blur_thresh.set(0.01);
        let draw_multi44 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default42 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_blur_spin43 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        thermal_generator41.drawer.set(draw_multi44);
        thermal_generator41.has_liquids.set(true);
        *thermal_generator41.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::water(), 5.0 / 60.0 / 9.0));
        thermal_generator41.liquid_capacity.set(20.0);
        thermal_generator41.fog_radius.set(3);
        *thermal_generator41.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 15)]);
        Blocks::set_turbine_condenser(thermal_generator41);

        let consume_generator45 = crate::world::blocks::power::consume_generator::ConsumeGenerator::new("chemical-combustion-chamber");
        consume_generator45.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), (40.0) as i32), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30)]);
        consume_generator45.power_production.set(550.0 / 60.0);
        *consume_generator45.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 2000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1500)]);
        consume_generator45.consume_liquids(vec![crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::ozone(), 2.0 / 60.0), crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::arkycite(), 40.0 / 60.0)]);
        consume_generator45.size.set(3);
        let draw_region46 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_pistons47 = crate::world::draw::draw_pistons::DrawPistons::new();
        draw_pistons47.sin_mag.set(3.0);
        draw_pistons47.sin_scl.set(5.0);
        let draw_region48 = crate::world::draw::draw_region::DrawRegion::new_suffix("-mid");
        let draw_liquid_tile49 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::arkycite(), 37.0 / 4.0);
        let draw_default50 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_glow_region51 = crate::world::draw::draw_glow_region::DrawGlowRegion::new();
        draw_glow_region51.alpha.set(1.0);
        draw_glow_region51.glow_scale.set(5.0);
        draw_glow_region51.color.set(arc_core::graphics::color::Color::value_of("c967b099"));
        let draw_multi52 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region46 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_pistons47 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region48 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile49 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default50 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_glow_region51 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        consume_generator45.drawer.set(draw_multi52);
        consume_generator45.generate_effect.set(crate::content::fx::Fx::none().this());
        consume_generator45.liquid_capacity.set(20.0 * 5.0);
        *consume_generator45.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        consume_generator45.ambient_sound_volume.set(0.06);
        Blocks::set_chemical_combustion_chamber(consume_generator45);

        let consume_generator53 = crate::world::blocks::power::consume_generator::ConsumeGenerator::new("pyrolysis-generator");
        consume_generator53.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), (60.0) as i32), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100)]);
        consume_generator53.power_production.set(1400.0 / 60.0);
        let draw_region54 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_pistons55 = crate::world::draw::draw_pistons::DrawPistons::new();
        draw_pistons55.sin_mag.set(2.75);
        draw_pistons55.sin_scl.set(5.0);
        draw_pistons55.sides.set(8);
        draw_pistons55.side_offset.set(arc_core::math::mathf::PI / 2.0);
        let draw_region56 = crate::world::draw::draw_region::DrawRegion::new_suffix("-mid");
        let draw_liquid_tile57 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::arkycite(), 38.0 / 4.0);
        let draw_default58 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_glow_region59 = crate::world::draw::draw_glow_region::DrawGlowRegion::new();
        draw_glow_region59.alpha.set(1.0);
        draw_glow_region59.glow_scale.set(5.0);
        draw_glow_region59.color.set(crate::graphics::pal::Pal::slagOrange);
        let draw_multi60 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region54 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_pistons55 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region56 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile57 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default58 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_glow_region59 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        consume_generator53.drawer.set(draw_multi60);
        consume_generator53.consume_liquids(vec![crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::slag(), 20.0 / 60.0), crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::arkycite(), 40.0 / 60.0)]);
        consume_generator53.size.set(3);
        consume_generator53.liquid_capacity.set(30.0 * 5.0);
        *consume_generator53.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::water(), 20.0 / 60.0));
        consume_generator53.generate_effect.set(crate::content::fx::Fx::none().this());
        *consume_generator53.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopSmelter();
        consume_generator53.ambient_sound_volume.set(0.06);
        consume_generator53.research_cost_multiplier.set(0.4);
        Blocks::set_pyrolysis_generator(consume_generator53);

        let variable_reactor61 = crate::world::blocks::power::variable_reactor::VariableReactor::new("flux-reactor");
        variable_reactor61.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 240), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 480), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 120)]);
        variable_reactor61.power_production.set(18000.0 / 60.0);
        variable_reactor61.max_heat.set(150.0);
        variable_reactor61.consume_liquid(crate::content::liquids::Liquids::cyanogen(), 9.0 / 60.0);
        variable_reactor61.liquid_capacity.set(30.0);
        variable_reactor61.explosion_min_warmup.set(0.5);
        variable_reactor61.explosion_radius.set(17);
        variable_reactor61.explosion_damage.set(2500);
        *variable_reactor61.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopFlux();
        variable_reactor61.ambient_sound_volume.set(0.15);
        variable_reactor61.size.set(5);
        let draw_region62 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile63 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid(crate::content::liquids::Liquids::cyanogen());
        let draw_region64 = crate::world::draw::draw_region::DrawRegion::new_suffix("-mid");
        let draw_soft_particles65 = crate::world::draw::draw_soft_particles::DrawSoftParticles::new();
        draw_soft_particles65.alpha.set(0.35);
        draw_soft_particles65.particle_rad.set(12.0);
        draw_soft_particles65.particle_size.set(9.0);
        draw_soft_particles65.particle_life.set(120.0);
        draw_soft_particles65.particles.set(27);
        let draw_default66 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_input67 = crate::world::draw::draw_heat_input::DrawHeatInput::new();
        let draw_glow_region68 = crate::world::draw::draw_glow_region::DrawGlowRegion::new_suffix("-ventglow");
        draw_glow_region68.color.set(arc_core::graphics::color::Color::value_of("32603a"));
        let draw_multi69 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region62 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile63 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region64 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_soft_particles65 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default66 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_input67 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_glow_region68 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        variable_reactor61.drawer.set(draw_multi69);
        Blocks::set_flux_reactor(variable_reactor61);

        let heater_generator70 = crate::world::blocks::power::heater_generator::HeaterGenerator::new("neoplasia-reactor");
        heater_generator70.requirements(crate::type_::category::Category::power, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 750), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 200)]);
        heater_generator70.size.set(5);
        heater_generator70.liquid_capacity.set(80.0);
        *heater_generator70.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::neoplasm(), 20.0 / 60.0));
        heater_generator70.explode_on_full.set(true);
        heater_generator70.heat_output.set(60.0);
        heater_generator70.consume_liquid(crate::content::liquids::Liquids::arkycite(), 80.0 / 60.0);
        heater_generator70.consume_liquid(crate::content::liquids::Liquids::water(), 10.0 / 60.0);
        heater_generator70.consume_item(crate::content::items::Items::phase_fabric());
        heater_generator70.item_duration.set(60.0 * 3.0);
        heater_generator70.item_capacity.set(10);
        heater_generator70.explosion_radius.set(9);
        heater_generator70.explosion_damage.set(2000);
        let wrap_effect71 = crate::entities::effect::wrap_effect::WrapEffect::new_effect_color(crate::content::fx::Fx::titan_smoke().this(), crate::content::liquids::Liquids::neoplasm().color.get());
        let multi_effect72 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::big_shockwave().this(), wrap_effect71 as &'static dyn crate::entities::effect_class::EffectT, crate::content::fx::Fx::neoplasm_splat().this()]);
        heater_generator70.explode_effect.set(multi_effect72);
        *heater_generator70.explode_sound.borrow_mut() = crate::gen_::Sounds::explosionReactorNeoplasm();
        heater_generator70.power_production.set(140.0);
        *heater_generator70.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopBio();
        heater_generator70.ambient_sound_volume.set(0.2);
        heater_generator70.explosion_puddles.set(80);
        heater_generator70.explosion_puddle_range.set((crate::vars::Vars::tilesize) as f32 * 7.0);
        heater_generator70.explosion_puddle_liquid.set(crate::content::liquids::Liquids::neoplasm_opt());
        heater_generator70.explosion_puddle_amount.set(200.0);
        heater_generator70.explosion_min_warmup.set(0.5);
        let radial_effect73 = crate::entities::effect::radial_effect::RadialEffect::new_effect_amount_spacing_length_offset(crate::content::fx::Fx::neoplasia_smoke().this(), 4, 90.0, 54.0 / 4.0);
        heater_generator70.consume_effect.set(radial_effect73);
        let draw_region74 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile75 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::arkycite(), 3.0);
        let draw_circles76 = crate::world::draw::draw_circles::DrawCircles::new();
        draw_circles76.color.set({ let mut c = arc_core::graphics::color::Color::value_of("feb380"); c.set_a(0.8); c });
        draw_circles76.stroke_max.set(3.25);
        draw_circles76.radius.set(65.0 / 4.0);
        draw_circles76.amount.set(5);
        draw_circles76.time_scl.set(200.0);
        let draw_region77 = crate::world::draw::draw_region::DrawRegion::new_suffix("-center");
        let draw_cells78 = crate::world::draw::draw_cells::DrawCells::new();
        draw_cells78.color.set(arc_core::graphics::color::Color::value_of("c33e2b"));
        draw_cells78.particle_color_from.set(arc_core::graphics::color::Color::value_of("e8803f"));
        draw_cells78.particle_color_to.set(arc_core::graphics::color::Color::value_of("8c1225"));
        draw_cells78.particles.set(50);
        draw_cells78.range.set(4.0);
        let draw_default79 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output80 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_glow_region81 = crate::world::draw::draw_glow_region::DrawGlowRegion::new_suffix("-glow");
        draw_glow_region81.color.set(arc_core::graphics::color::Color::value_of("70170b"));
        draw_glow_region81.alpha.set(0.7);
        let draw_multi82 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region74 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile75 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_circles76 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region77 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_cells78 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default79 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output80 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_glow_region81 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heater_generator70.drawer.set(draw_multi82);
        Blocks::set_neoplasia_reactor(heater_generator70);

    }

    /// `load()`, region "production" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_production() {
        let drill1 = crate::world::blocks::production::drill::Drill::new("mechanical-drill");
        drill1.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 12)]);
        drill1.tier.set(2);
        drill1.drill_time.set(600.0);
        drill1.size.set(2);
        drill1.env_enabled.set(drill1.env_enabled.get() ^ crate::world::meta::env::Env::space);
        *drill1.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 10)]);
        (drill1.consume_liquid(crate::content::liquids::Liquids::water(), 0.05) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_mechanical_drill(drill1);

        let drill2 = crate::world::blocks::production::drill::Drill::new("pneumatic-drill");
        drill2.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 18), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 10)]);
        drill2.tier.set(3);
        drill2.drill_time.set(400.0);
        drill2.size.set(2);
        (drill2.consume_liquid(crate::content::liquids::Liquids::water(), 3.5 / 60.0) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_pneumatic_drill(drill2);

        let drill3 = crate::world::blocks::production::drill::Drill::new("laser-drill");
        drill3.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 20)]);
        drill3.drill_time.set(280.0);
        drill3.size.set(3);
        drill3.has_power.set(true);
        drill3.tier.set(4);
        drill3.update_effect.set(crate::content::fx::Fx::pulverize_medium().this());
        drill3.drill_effect.set(crate::content::fx::Fx::mine_big().this());
        drill3.consume_power(1.10);
        (drill3.consume_liquid(crate::content::liquids::Liquids::water(), 0.08) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_laser_drill(drill3);

        let drill4 = crate::world::blocks::production::drill::Drill::new("blast-drill");
        drill4.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 65), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 75)]);
        drill4.drill_time.set(280.0);
        drill4.size.set(4);
        drill4.draw_rim.set(true);
        drill4.has_power.set(true);
        drill4.tier.set(5);
        drill4.update_effect.set(crate::content::fx::Fx::pulverize_red().this());
        drill4.update_effect_chance.set(0.03);
        drill4.drill_effect.set(crate::content::fx::Fx::mine_huge().this());
        drill4.rotate_speed.set(6.0);
        drill4.warmup_speed.set(0.01);
        drill4.item_capacity.set(20);
        drill4.liquid_boost_intensity.set(1.8);
        drill4.consume_power(3.0);
        (drill4.consume_liquid(crate::content::liquids::Liquids::water(), 0.1) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_blast_drill(drill4);

        let solid_pump5 = crate::world::blocks::production::solid_pump::SolidPump::new("water-extractor");
        solid_pump5.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30)]);
        solid_pump5.result.set(crate::content::liquids::Liquids::water_opt());
        solid_pump5.pump_amount.set(0.11);
        solid_pump5.size.set(2);
        solid_pump5.liquid_capacity.set(40.0);
        solid_pump5.rotate_speed.set(1.4);
        solid_pump5.attribute.set(Some(crate::world::meta::attribute::Attribute::water()));
        solid_pump5.env_required.set(solid_pump5.env_required.get() | crate::world::meta::env::Env::groundWater);
        solid_pump5.consume_power(1.5);
        Blocks::set_water_extractor(solid_pump5);

        let attribute_crafter6 = crate::world::blocks::production::attribute_crafter::AttributeCrafter::new("cultivator");
        attribute_crafter6.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 10)]);
        *attribute_crafter6.output_item.borrow_mut() = Some(crate::type_::item_stack::ItemStack::new(crate::content::items::Items::spore_pod(), 1));
        attribute_crafter6.craft_time.set(100.0);
        attribute_crafter6.size.set(2);
        attribute_crafter6.has_liquids.set(true);
        attribute_crafter6.has_power.set(true);
        attribute_crafter6.has_items.set(true);
        attribute_crafter6.liquid_capacity.set(80.0);
        attribute_crafter6.craft_effect.set(crate::content::fx::Fx::none().this());
        attribute_crafter6.env_required.set(attribute_crafter6.env_required.get() | crate::world::meta::env::Env::spores);
        attribute_crafter6.attribute.set(crate::world::meta::attribute::Attribute::spores());
        *attribute_crafter6.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopCultivator();
        attribute_crafter6.ambient_sound_volume.set(0.075);
        attribute_crafter6.legacy_read_warmup.set(true);
        let draw_region7 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_liquid_tile8 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid(crate::content::liquids::Liquids::water());
        let draw_default9 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_cultivator10 = crate::world::draw::draw_cultivator::DrawCultivator::new();
        let draw_region11 = crate::world::draw::draw_region::DrawRegion::new_suffix("-top");
        let draw_multi12 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region7 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile8 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default9 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_cultivator10 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region11 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        attribute_crafter6.drawer.set(draw_multi12);
        attribute_crafter6.max_boost.set(2.0);
        attribute_crafter6.consume_power(80.0 / 60.0);
        attribute_crafter6.consume_liquid(crate::content::liquids::Liquids::water(), 18.0 / 60.0);
        Blocks::set_cultivator(attribute_crafter6);

        let fracker13 = crate::world::blocks::production::fracker::Fracker::new("oil-extractor");
        fracker13.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 175), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 115), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 115), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 75)]);
        fracker13.result.set(crate::content::liquids::Liquids::oil_opt());
        fracker13.update_effect.set(crate::content::fx::Fx::pulverize().this());
        fracker13.update_effect_chance.set(0.05);
        fracker13.pump_amount.set(0.25);
        fracker13.size.set(3);
        fracker13.liquid_capacity.set(40.0);
        fracker13.attribute.set(Some(crate::world::meta::attribute::Attribute::oil()));
        fracker13.base_efficiency.set(0.0);
        fracker13.item_use_time.set(60.0);
        fracker13.consume_item(crate::content::items::Items::sand());
        fracker13.consume_power(3.0);
        fracker13.consume_liquid(crate::content::liquids::Liquids::water(), 0.15);
        Blocks::set_oil_extractor(fracker13);

        let attribute_crafter14 = crate::world::blocks::production::attribute_crafter::AttributeCrafter::new("vent-condenser");
        attribute_crafter14.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 60)]);
        attribute_crafter14.attribute.set(crate::world::meta::attribute::Attribute::steam());
        attribute_crafter14.group.set(crate::world::meta::block_group::BlockGroup::liquids);
        attribute_crafter14.min_efficiency.set(9.0 - 0.0001);
        attribute_crafter14.base_efficiency.set(0.0);
        attribute_crafter14.display_efficiency.set(false);
        attribute_crafter14.craft_effect.set(crate::content::fx::Fx::turbinegenerate().this());
        let draw_region15 = crate::world::draw::draw_region::DrawRegion::new_suffix("-bottom");
        let draw_blur_spin16 = crate::world::draw::draw_blur_spin::DrawBlurSpin::new_suffix_speed("-rotator", 6.0);
        let draw_region17 = crate::world::draw::draw_region::DrawRegion::new_suffix("-mid");
        let draw_liquid_tile18 = crate::world::draw::draw_liquid_tile::DrawLiquidTile::new_draw_liquid_padding(crate::content::liquids::Liquids::water(), 38.0 / 4.0);
        let draw_default19 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_multi20 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_region15 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_blur_spin16 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_region17 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_liquid_tile18 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_default19 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        attribute_crafter14.drawer.set(draw_multi20);
        attribute_crafter14.craft_time.set(120.0);
        attribute_crafter14.size.set(3);
        *attribute_crafter14.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopHum();
        attribute_crafter14.ambient_sound_volume.set(0.06);
        attribute_crafter14.has_liquids.set(true);
        attribute_crafter14.boost_scale.set(1.0 / 9.0);
        attribute_crafter14.item_capacity.set(0);
        *attribute_crafter14.output_liquid.borrow_mut() = Some(crate::type_::liquid_stack::LiquidStack::new(crate::content::liquids::Liquids::water(), 30.0 / 60.0));
        attribute_crafter14.consume_power(0.5);
        attribute_crafter14.liquid_capacity.set(60.0);
        Blocks::set_vent_condenser(attribute_crafter14);

        let wall_crafter21 = crate::world::blocks::production::wall_crafter::WallCrafter::new("cliff-crusher");
        wall_crafter21.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 20)]);
        wall_crafter21.consume_power(11.0 / 60.0);
        wall_crafter21.drill_time.set(110.0);
        wall_crafter21.size.set(2);
        wall_crafter21.attribute.set(crate::world::meta::attribute::Attribute::sand());
        wall_crafter21.output.set(crate::content::items::Items::sand_opt());
        wall_crafter21.fog_radius.set(2);
        *wall_crafter21.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 40)]);
        *wall_crafter21.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopDrill();
        wall_crafter21.ambient_sound_volume.set(0.04);
        Blocks::set_cliff_crusher(wall_crafter21);

        let wall_crafter22 = crate::world::blocks::production::wall_crafter::WallCrafter::new("large-cliff-crusher");
        wall_crafter22.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 50)]);
        wall_crafter22.consume_power(1.0);
        wall_crafter22.drill_time.set(48.0);
        wall_crafter22.size.set(3);
        wall_crafter22.attribute.set(crate::world::meta::attribute::Attribute::sand());
        wall_crafter22.output.set(crate::content::items::Items::sand_opt());
        wall_crafter22.fog_radius.set(3);
        *wall_crafter22.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopDrill();
        wall_crafter22.ambient_sound_volume.set(0.08);
        wall_crafter22.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 1.0 / 60.0);
        wall_crafter22.item_consumer.set(Some((wall_crafter22.consume_item(crate::content::items::Items::graphite()) as &'static dyn crate::world::consumers::consume::ConsumeT).boost() as &'static dyn crate::world::consumers::consume::ConsumeT));
        wall_crafter22.item_capacity.set(20);
        wall_crafter22.boost_item_use_time.set(60.0 / 0.75);
        Blocks::set_large_cliff_crusher(wall_crafter22);

        let beam_drill23 = crate::world::blocks::production::beam_drill::BeamDrill::new("plasma-bore");
        beam_drill23.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 40)]);
        beam_drill23.consume_power(0.15);
        beam_drill23.drill_time.set(160.0);
        beam_drill23.tier.set(3);
        beam_drill23.size.set(2);
        beam_drill23.range.set(5);
        beam_drill23.fog_radius.set(3);
        *beam_drill23.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 10)]);
        (beam_drill23.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 0.25 / 60.0) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_plasma_bore(beam_drill23);

        let beam_drill24 = crate::world::blocks::production::beam_drill::BeamDrill::new("large-plasma-bore");
        beam_drill24.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 70)]);
        beam_drill24.consume_power(0.8);
        beam_drill24.drill_time.set(100.0);
        beam_drill24.tier.set(5);
        beam_drill24.size.set(3);
        beam_drill24.range.set(6);
        beam_drill24.fog_radius.set(4);
        beam_drill24.laser_width.set(0.7);
        beam_drill24.item_capacity.set(20);
        beam_drill24.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 0.5 / 60.0);
        (beam_drill24.consume_liquid(crate::content::liquids::Liquids::nitrogen(), 3.0 / 60.0) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        *beam_drill24.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 1200)]);
        Blocks::set_large_plasma_bore(beam_drill24);

        let burst_drill25 = crate::world::blocks::production::burst_drill::BurstDrill::new("impact-drill");
        burst_drill25.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 60)]);
        burst_drill25.drill_time.set(60.0 * 12.0);
        burst_drill25.size.set(4);
        burst_drill25.has_power.set(true);
        burst_drill25.tier.set(6);
        let multi_effect26 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::mine_impact().this(), crate::content::fx::Fx::drill_steam().this(), crate::entities::effect::wrap_effect::WrapEffect::new_effect_color_rotation(crate::content::fx::Fx::mine_impact_wave().this(), crate::graphics::pal::Pal::redLight, 40.0) as &'static dyn crate::entities::effect_class::EffectT]);
        burst_drill25.drill_effect.set(multi_effect26);
        burst_drill25.shake.set(4.0);
        burst_drill25.item_capacity.set(40);
        burst_drill25.blocked_item.set(crate::content::items::Items::thorium_opt());
        burst_drill25.research_cost_multiplier.set(0.5);
        burst_drill25.drill_multipliers.borrow_mut().put(crate::content::items::Items::beryllium(), 2.0);
        burst_drill25.liquid_boost_intensity.set(1.75);
        burst_drill25.fog_radius.set(4);
        burst_drill25.consume_power(160.0 / 60.0);
        burst_drill25.consume_liquid(crate::content::liquids::Liquids::water(), 10.0 / 60.0);
        (burst_drill25.consume_liquid(crate::content::liquids::Liquids::ozone(), 3.0 / 60.0) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_impact_drill(burst_drill25);

        let burst_drill27 = crate::world::blocks::production::burst_drill::BurstDrill::new("eruption-drill");
        burst_drill27.requirements(crate::type_::category::Category::production, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 150)]);
        burst_drill27.drill_time.set(281.25);
        burst_drill27.size.set(5);
        burst_drill27.has_power.set(true);
        burst_drill27.tier.set(7);
        let multi_effect28 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::mine_impact().this(), crate::content::fx::Fx::drill_steam().this(), crate::entities::effect::wrap_effect::WrapEffect::new_effect_color_rotation(crate::content::fx::Fx::dynamic_spikes().this(), crate::content::liquids::Liquids::hydrogen().color.get(), 30.0) as &'static dyn crate::entities::effect_class::EffectT, crate::entities::effect::wrap_effect::WrapEffect::new_effect_color_rotation(crate::content::fx::Fx::mine_impact_wave().this(), crate::content::liquids::Liquids::hydrogen().color.get(), 45.0) as &'static dyn crate::entities::effect_class::EffectT]);
        burst_drill27.drill_effect.set(multi_effect28);
        burst_drill27.shake.set(4.0);
        burst_drill27.item_capacity.set(60);
        burst_drill27.arrow_offset.set(2.0);
        burst_drill27.arrow_spacing.set(5.0);
        burst_drill27.arrows.set(2);
        { let mut c = burst_drill27.glow_color.get(); c.a = 0.6; burst_drill27.glow_color.set(c); }
        burst_drill27.fog_radius.set(5);
        burst_drill27.drill_multipliers.borrow_mut().put(crate::content::items::Items::beryllium(), 2.0);
        burst_drill27.liquid_boost_intensity.set(2.0);
        burst_drill27.consume_power(6.0);
        burst_drill27.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 4.0 / 60.0);
        (burst_drill27.consume_liquid(crate::content::liquids::Liquids::cyanogen(), 0.75 / 60.0) as &'static dyn crate::world::consumers::consume::ConsumeT).boost();
        Blocks::set_eruption_drill(burst_drill27);

    }

    /// `load()`, region "storage" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_storage() {
        let core_block1 = crate::world::blocks::storage::core_block::CoreBlock::new("core-shard");
        core_block1.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::coreZoneOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 800)]);
        core_block1.always_unlocked.set(true);
        core_block1.is_first_tier.set(true);
        core_block1.unit_type.set(crate::content::unit_types::UnitTypes::alpha_opt());
        core_block1.health.set(1100);
        core_block1.item_capacity.set(4000);
        core_block1.size.set(3);
        core_block1.build_cost_multiplier.set(2.0);
        core_block1.unit_cap_modifier.set(8);
        Blocks::set_core_shard(core_block1);

        let core_block2 = crate::world::blocks::storage::core_block::CoreBlock::new("core-foundation");
        core_block2.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 2000)]);
        core_block2.unit_type.set(crate::content::unit_types::UnitTypes::beta_opt());
        core_block2.health.set(3500);
        core_block2.item_capacity.set(9000);
        core_block2.size.set(4);
        core_block2.thruster_length.set(34.0 / 4.0);
        core_block2.unit_cap_modifier.set(16);
        core_block2.research_cost_multiplier.set(0.07);
        Blocks::set_core_foundation(core_block2);

        let core_block3 = crate::world::blocks::storage::core_block::CoreBlock::new("core-nucleus");
        core_block3.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 8000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 8000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 5000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 4000)]);
        core_block3.unit_type.set(crate::content::unit_types::UnitTypes::gamma_opt());
        core_block3.health.set(6000);
        core_block3.item_capacity.set(13000);
        core_block3.size.set(5);
        core_block3.thruster_length.set(40.0 / 4.0);
        core_block3.unit_cap_modifier.set(24);
        core_block3.research_cost_multiplier.set(0.11);
        Blocks::set_core_nucleus(core_block3);

        let core_block4 = crate::world::blocks::storage::core_block::CoreBlock::new("core-bastion");
        core_block4.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 800)]);
        core_block4.is_first_tier.set(true);
        core_block4.unit_type.set(crate::content::unit_types::UnitTypes::evoke_opt());
        core_block4.health.set(4500);
        core_block4.item_capacity.set(2000);
        core_block4.size.set(4);
        core_block4.thruster_length.set(34.0 / 4.0);
        core_block4.armor.set(5.0);
        core_block4.always_unlocked.set(true);
        core_block4.incinerate_non_buildable.set(true);
        core_block4.requires_core_zone.set(true);
        core_block4.build_cost_multiplier.set(0.7);
        core_block4.unit_cap_modifier.set(15);
        core_block4.research_cost_multiplier.set(0.07);
        Blocks::set_core_bastion(core_block4);

        let core_block5 = crate::world::blocks::storage::core_block::CoreBlock::new("core-citadel");
        core_block5.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 4000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 4000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 1000)]);
        core_block5.unit_type.set(crate::content::unit_types::UnitTypes::incite_opt());
        core_block5.health.set(16000);
        core_block5.item_capacity.set(3000);
        core_block5.size.set(5);
        core_block5.thruster_length.set(40.0 / 4.0);
        core_block5.armor.set(10.0);
        core_block5.incinerate_non_buildable.set(true);
        core_block5.build_cost_multiplier.set(0.7);
        core_block5.requires_core_zone.set(true);
        core_block5.unit_cap_modifier.set(15);
        core_block5.research_cost_multipliers.borrow_mut().put(crate::content::items::Items::silicon(), 0.5);
        core_block5.research_cost_multiplier.set(0.17);
        Blocks::set_core_citadel(core_block5);

        let core_block6 = crate::world::blocks::storage::core_block::CoreBlock::new("core-acropolis");
        core_block6.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 6000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 5000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 5000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 3000)]);
        core_block6.unit_type.set(crate::content::unit_types::UnitTypes::emanate_opt());
        core_block6.health.set(30000);
        core_block6.item_capacity.set(4000);
        core_block6.size.set(6);
        core_block6.thruster_length.set(48.0 / 4.0);
        core_block6.armor.set(15.0);
        core_block6.incinerate_non_buildable.set(true);
        core_block6.build_cost_multiplier.set(0.7);
        core_block6.requires_core_zone.set(true);
        core_block6.unit_cap_modifier.set(15);
        core_block6.research_cost_multipliers.borrow_mut().put(crate::content::items::Items::silicon(), 0.4);
        core_block6.research_cost_multiplier.set(0.1);
        Blocks::set_core_acropolis(core_block6);

        let storage_block7 = crate::world::blocks::storage::storage_block::StorageBlock::new("container");
        storage_block7.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 100)]);
        storage_block7.size.set(2);
        storage_block7.item_capacity.set(300);
        storage_block7.scaled_health.set(55.0);
        Blocks::set_container(storage_block7);

        let storage_block8 = crate::world::blocks::storage::storage_block::StorageBlock::new("vault");
        storage_block8.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 125)]);
        storage_block8.size.set(3);
        storage_block8.item_capacity.set(1000);
        storage_block8.scaled_health.set(55.0);
        Blocks::set_vault(storage_block8);

        let storage_block9 = crate::world::blocks::storage::storage_block::StorageBlock::new("reinforced-container");
        storage_block9.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 40)]);
        storage_block9.size.set(2);
        storage_block9.item_capacity.set(160);
        storage_block9.scaled_health.set(120.0);
        storage_block9.core_merge.set(false);
        Blocks::set_reinforced_container(storage_block9);

        let storage_block10 = crate::world::blocks::storage::storage_block::StorageBlock::new("reinforced-vault");
        storage_block10.requirements(crate::type_::category::Category::effect, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 125), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 100)]);
        storage_block10.size.set(3);
        storage_block10.item_capacity.set(900);
        storage_block10.scaled_health.set(120.0);
        storage_block10.core_merge.set(false);
        Blocks::set_reinforced_vault(storage_block10);

    }

    /// `load()`, region "turrets" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_turrets() {
        let item_turret1 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("duo");
        item_turret1.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 35)]);
        let basic_bullet_type2 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(2.5, 9.0);
        basic_bullet_type2.width.set(7.0);
        basic_bullet_type2.height.set(9.0);
        basic_bullet_type2.lifetime.set(60.0);
        basic_bullet_type2.ammo_multiplier.set(2.0);
        basic_bullet_type2.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type2.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type2.trail_color.set(crate::graphics::pal::Pal::copperAmmoBack);
        basic_bullet_type2.back_color.set(crate::graphics::pal::Pal::copperAmmoBack);
        basic_bullet_type2.hit_color.set(crate::graphics::pal::Pal::copperAmmoBack);
        basic_bullet_type2.front_color.set(crate::graphics::pal::Pal::copperAmmoFront);
        let basic_bullet_type3 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(3.5, 18.0);
        basic_bullet_type3.width.set(9.0);
        basic_bullet_type3.height.set(12.0);
        basic_bullet_type3.ammo_multiplier.set(4.0);
        basic_bullet_type3.lifetime.set(60.0);
        basic_bullet_type3.reload_multiplier.set(0.8);
        basic_bullet_type3.range_change.set(16.0);
        basic_bullet_type3.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type3.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type3.trail_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type3.back_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type3.hit_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type3.front_color.set(crate::graphics::pal::Pal::graphiteAmmoFront);
        let basic_bullet_type4 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(3.0, 12.0);
        basic_bullet_type4.width.set(7.0);
        basic_bullet_type4.height.set(9.0);
        basic_bullet_type4.homing_power.set(0.2);
        basic_bullet_type4.reload_multiplier.set(1.5);
        basic_bullet_type4.ammo_multiplier.set(5.0);
        basic_bullet_type4.lifetime.set(60.0);
        basic_bullet_type4.trail_length.set(5);
        basic_bullet_type4.trail_width.set(1.5);
        basic_bullet_type4.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type4.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type4.trail_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type4.back_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type4.hit_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type4.front_color.set(crate::graphics::pal::Pal::siliconAmmoFront);
        item_turret1.ammo(vec![(crate::content::items::Items::copper(), basic_bullet_type2 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::graphite(), basic_bullet_type3 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::silicon(), basic_bullet_type4 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let shoot_alternate5 = crate::entities::pattern::shoot_alternate::ShootAlternate::new_spread(3.5);
        item_turret1.shoot.set(shoot_alternate5);
        item_turret1.recoils.set(2);
        let draw_turret6 = crate::world::draw::draw_turret::DrawTurret::new();
        for i in 0..2 {
            let mut f = i;
            let region_part7 = crate::entities::part::region_part::RegionPart::new_region(&format!("{}{}", "-barrel-", (if i == 0 { "l" } else { "r" })));
            *region_part7.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
            region_part7.recoil_index.set(f);
            region_part7.under.set(true);
            region_part7.move_y.set(-1.5);
            draw_turret6.parts.borrow_mut().push(region_part7 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        }
        item_turret1.drawer.set(draw_turret6);
        *item_turret1.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootDuo();
        item_turret1.recoil.set(0.5);
        item_turret1.shoot_y.set(3.0);
        item_turret1.reload.set(20.0);
        item_turret1.range.set(160.0);
        item_turret1.shoot_cone.set(15.0);
        item_turret1.ammo_use_effect.set(crate::content::fx::Fx::casing1().this());
        item_turret1.health.set(250);
        item_turret1.inaccuracy.set(2.0);
        item_turret1.rotate_speed.set(10.0);
        item_turret1.coolant.set(Some(item_turret1.consume_coolant(0.1) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret1.coolant_multiplier.set(10.0);
        item_turret1.research_cost_multiplier.set(0.05);
        item_turret1.deposit_cooldown.set(2.0);
        item_turret1.limit_range_margin(5.0);
        Blocks::set_duo(item_turret1);

        let item_turret8 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("scatter");
        item_turret8.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 85), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 45)]);
        let flak_bullet_type9 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.0, 3.0);
        flak_bullet_type9.lifetime.set(60.0);
        flak_bullet_type9.ammo_multiplier.set(5.0);
        flak_bullet_type9.shoot_effect.set(crate::content::fx::Fx::shoot_small().this());
        flak_bullet_type9.reload_multiplier.set(0.5);
        flak_bullet_type9.width.set(6.0);
        flak_bullet_type9.height.set(8.0);
        flak_bullet_type9.hit_effect.set(crate::content::fx::Fx::flak_explosion().this());
        flak_bullet_type9.splash_damage.set(22.0 * 1.5);
        flak_bullet_type9.splash_damage_radius.set(24.0);
        flak_bullet_type9.front_color.set(crate::graphics::pal::Pal::scrapAmmoFront);
        flak_bullet_type9.hit_color.set(crate::graphics::pal::Pal::scrapAmmoBack);
        flak_bullet_type9.back_color.set(crate::graphics::pal::Pal::scrapAmmoBack);
        flak_bullet_type9.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let flak_bullet_type10 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.2, 3.0);
        flak_bullet_type10.lifetime.set(60.0);
        flak_bullet_type10.ammo_multiplier.set(4.0);
        flak_bullet_type10.shoot_effect.set(crate::content::fx::Fx::shoot_small().this());
        flak_bullet_type10.width.set(6.0);
        flak_bullet_type10.height.set(8.0);
        flak_bullet_type10.hit_effect.set(crate::content::fx::Fx::flak_explosion().this());
        flak_bullet_type10.splash_damage.set(27.0 * 1.5);
        flak_bullet_type10.splash_damage_radius.set(15.0);
        let flak_bullet_type11 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.0, 3.0);
        flak_bullet_type11.trail_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        flak_bullet_type11.back_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        flak_bullet_type11.front_color.set(crate::graphics::pal::Pal::glassAmmoFront);
        flak_bullet_type11.hit_color.set(crate::graphics::pal::Pal::glassAmmoFront);
        flak_bullet_type11.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        flak_bullet_type11.lifetime.set(60.0);
        flak_bullet_type11.ammo_multiplier.set(5.0);
        flak_bullet_type11.shoot_effect.set(crate::content::fx::Fx::shoot_small().this());
        flak_bullet_type11.reload_multiplier.set(0.8);
        flak_bullet_type11.width.set(6.0);
        flak_bullet_type11.height.set(8.0);
        flak_bullet_type11.hit_effect.set(crate::content::fx::Fx::flak_explosion().this());
        flak_bullet_type11.splash_damage.set(30.0 * 1.5);
        flak_bullet_type11.splash_damage_radius.set(20.0);
        flak_bullet_type11.frag_bullets.set(6);
        let basic_bullet_type12 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(3.0, 5.0);
        basic_bullet_type12.width.set(5.0);
        basic_bullet_type12.height.set(12.0);
        basic_bullet_type12.shrink_y.set(1.0);
        basic_bullet_type12.lifetime.set(20.0);
        basic_bullet_type12.trail_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        basic_bullet_type12.back_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        basic_bullet_type12.front_color.set(crate::graphics::pal::Pal::glassAmmoFront);
        basic_bullet_type12.hit_color.set(crate::graphics::pal::Pal::glassAmmoFront);
        basic_bullet_type12.despawn_effect.set(crate::content::fx::Fx::none().this());
        basic_bullet_type12.collides_ground.set(false);
        flak_bullet_type11.frag_bullet.set(Some(basic_bullet_type12 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        item_turret8.ammo(vec![(crate::content::items::Items::scrap(), flak_bullet_type9 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::lead(), flak_bullet_type10 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::metaglass(), flak_bullet_type11 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let draw_turret13 = crate::world::draw::draw_turret::DrawTurret::new();
        let region_part14 = crate::entities::part::region_part::RegionPart::new_region("-mid");
        *region_part14.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        region_part14.under.set(false);
        region_part14.move_y.set(-1.25);
        draw_turret13.parts.borrow_mut().push(region_part14 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        item_turret8.drawer.set(draw_turret13);
        item_turret8.reload.set(18.0);
        item_turret8.range.set(220.0);
        item_turret8.size.set(2);
        item_turret8.target_ground.set(false);
        item_turret8.shoot.get().shot_delay.set(5.0);
        item_turret8.shoot.get().shots.set(2);
        item_turret8.recoil.set(1.0);
        item_turret8.rotate_speed.set(15.0);
        item_turret8.inaccuracy.set(17.0);
        item_turret8.shoot_cone.set(35.0);
        item_turret8.scaled_health.set(200.0);
        *item_turret8.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootScatter();
        item_turret8.coolant.set(Some(item_turret8.consume_coolant(0.2) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret8.research_cost_multiplier.set(0.05);
        item_turret8.deposit_cooldown.set(0.5);
        item_turret8.limit_range_margin(2.0);
        Blocks::set_scatter(item_turret8);

        let item_turret15 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("scorch");
        item_turret15.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 22)]);
        let bullet_type16 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(3.35, 17.0);
        bullet_type16.ammo_multiplier.set(3.0);
        bullet_type16.hit_size.set(7.0);
        bullet_type16.lifetime.set(18.0);
        bullet_type16.pierce.set(true);
        bullet_type16.collides_air.set(false);
        bullet_type16.status_duration.set(60.0 * 4.0);
        bullet_type16.shoot_effect.set(crate::content::fx::Fx::shoot_small_flame().this());
        bullet_type16.hit_effect.set(crate::content::fx::Fx::hit_flame_small().this());
        bullet_type16.despawn_effect.set(crate::content::fx::Fx::none().this());
        bullet_type16.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        bullet_type16.hittable.set(false);
        let bullet_type17 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(4.0, 30.0);
        bullet_type17.ammo_multiplier.set(10.0);
        bullet_type17.hit_size.set(7.0);
        bullet_type17.lifetime.set(18.0);
        bullet_type17.pierce.set(true);
        bullet_type17.collides_air.set(false);
        bullet_type17.status_duration.set(60.0 * 10.0);
        bullet_type17.shoot_effect.set(crate::content::fx::Fx::shoot_pyra_flame().this());
        bullet_type17.hit_effect.set(crate::content::fx::Fx::hit_flame_small().this());
        bullet_type17.despawn_effect.set(crate::content::fx::Fx::none().this());
        bullet_type17.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        bullet_type17.hittable.set(false);
        item_turret15.ammo(vec![(crate::content::items::Items::coal(), bullet_type16 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::pyratite(), bullet_type17 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret15.recoil.set(0.0);
        item_turret15.reload.set(6.0);
        item_turret15.coolant_multiplier.set(1.5);
        item_turret15.range.set(60.0);
        item_turret15.shoot_y.set(3.0);
        item_turret15.shoot_cone.set(50.0);
        item_turret15.target_air.set(false);
        item_turret15.ammo_use_effect.set(crate::content::fx::Fx::none().this());
        item_turret15.health.set(400);
        *item_turret15.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootFlame();
        item_turret15.coolant.set(Some(item_turret15.consume_coolant(0.1) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret15.deposit_cooldown.set(1.0);
        Blocks::set_scorch(item_turret15);

        let item_turret18 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("hail");
        item_turret18.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 17)]);
        let artillery_bullet_type19 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.0, 20.0);
        artillery_bullet_type19.knockback.set(0.8);
        artillery_bullet_type19.lifetime.set(80.0);
        artillery_bullet_type19.height.set(11.0);
        artillery_bullet_type19.width.set(11.0);
        artillery_bullet_type19.collides_tiles.set(false);
        artillery_bullet_type19.splash_damage_radius.set(25.0 * 0.75);
        artillery_bullet_type19.splash_damage.set(33.0);
        artillery_bullet_type19.trail_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        artillery_bullet_type19.back_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        artillery_bullet_type19.hit_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        artillery_bullet_type19.front_color.set(crate::graphics::pal::Pal::graphiteAmmoFront);
        artillery_bullet_type19.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let artillery_bullet_type20 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.0, 20.0);
        artillery_bullet_type20.knockback.set(0.8);
        artillery_bullet_type20.lifetime.set(80.0);
        artillery_bullet_type20.height.set(11.0);
        artillery_bullet_type20.width.set(11.0);
        artillery_bullet_type20.collides_tiles.set(false);
        artillery_bullet_type20.splash_damage_radius.set(25.0 * 0.75);
        artillery_bullet_type20.splash_damage.set(33.0);
        artillery_bullet_type20.reload_multiplier.set(1.2);
        artillery_bullet_type20.ammo_multiplier.set(3.0);
        artillery_bullet_type20.homing_power.set(0.08);
        artillery_bullet_type20.homing_range.set(50.0);
        artillery_bullet_type20.trail_length.set(7);
        artillery_bullet_type20.trail_width.set(3.0);
        artillery_bullet_type20.trail_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        artillery_bullet_type20.back_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        artillery_bullet_type20.hit_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        artillery_bullet_type20.front_color.set(crate::graphics::pal::Pal::siliconAmmoFront);
        artillery_bullet_type20.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let artillery_bullet_type21 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.0, 25.0);
        artillery_bullet_type21.hit_effect.set(crate::content::fx::Fx::blast_explosion().this());
        artillery_bullet_type21.knockback.set(0.8);
        artillery_bullet_type21.lifetime.set(80.0);
        artillery_bullet_type21.height.set(13.0);
        artillery_bullet_type21.width.set(13.0);
        artillery_bullet_type21.collides_tiles.set(false);
        artillery_bullet_type21.splash_damage_radius.set(25.0 * 0.75);
        artillery_bullet_type21.splash_damage.set(45.0);
        artillery_bullet_type21.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        artillery_bullet_type21.status_duration.set(60.0 * 12.0);
        artillery_bullet_type21.hit_color.set(crate::graphics::pal::Pal::lightishOrange);
        artillery_bullet_type21.trail_color.set(crate::graphics::pal::Pal::lightishOrange);
        artillery_bullet_type21.front_color.set(crate::graphics::pal::Pal::lightishOrange);
        artillery_bullet_type21.back_color.set(crate::graphics::pal::Pal::lightOrange);
        artillery_bullet_type21.make_fire.set(true);
        artillery_bullet_type21.trail_effect.set(crate::content::fx::Fx::incend_trail().this());
        artillery_bullet_type21.ammo_multiplier.set(4.0);
        artillery_bullet_type21.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        item_turret18.ammo(vec![(crate::content::items::Items::graphite(), artillery_bullet_type19 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::silicon(), artillery_bullet_type20 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::pyratite(), artillery_bullet_type21 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret18.target_air.set(false);
        item_turret18.reload.set(60.0);
        item_turret18.recoil.set(2.0);
        item_turret18.range.set(235.0);
        item_turret18.inaccuracy.set(1.0);
        item_turret18.shoot_cone.set(10.0);
        item_turret18.health.set(260);
        *item_turret18.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootArtillerySmall();
        item_turret18.coolant.set(Some(item_turret18.consume_coolant(0.1) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret18.coolant_multiplier.set(10.0);
        item_turret18.deposit_cooldown.set(2.0);
        item_turret18.limit_range_margin(0.0);
        Blocks::set_hail(item_turret18);

        let liquid_turret22 = crate::world::blocks::defense::turrets::liquid_turret::LiquidTurret::new("wave");
        liquid_turret22.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 45), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 25)]);
        let liquid_bullet_type23 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::water()));
        liquid_bullet_type23.knockback.set(0.7);
        liquid_bullet_type23.drag.set(0.01);
        liquid_bullet_type23.layer.set(crate::graphics::layer::Layer::bullet - 2.0);
        let liquid_bullet_type24 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::slag()));
        liquid_bullet_type24.damage.set(4.0);
        liquid_bullet_type24.drag.set(0.01);
        let liquid_bullet_type25 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::cryofluid()));
        liquid_bullet_type25.drag.set(0.01);
        let liquid_bullet_type26 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::oil()));
        liquid_bullet_type26.drag.set(0.01);
        liquid_bullet_type26.layer.set(crate::graphics::layer::Layer::bullet - 2.0);
        liquid_turret22.ammo(vec![(crate::content::liquids::Liquids::water(), liquid_bullet_type23 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::slag(), liquid_bullet_type24 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::cryofluid(), liquid_bullet_type25 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::oil(), liquid_bullet_type26 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        liquid_turret22.size.set(2);
        liquid_turret22.recoil.set(0.0);
        liquid_turret22.reload.set(3.0);
        liquid_turret22.inaccuracy.set(5.0);
        liquid_turret22.shoot_cone.set(50.0);
        liquid_turret22.liquid_capacity.set(10.0);
        liquid_turret22.shoot_effect.set(Some(crate::content::fx::Fx::shoot_liquid().this()));
        liquid_turret22.range.set(110.0);
        liquid_turret22.scaled_health.set(250.0);
        *liquid_turret22.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::turret, crate::world::meta::block_flag::BlockFlag::extinguisher]);
        Blocks::set_wave(liquid_turret22);

        let power_turret27 = crate::world::blocks::defense::turrets::power_turret::PowerTurret::new("lancer");
        power_turret27.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 30)]);
        power_turret27.range.set(165.0);
        power_turret27.shoot.get().first_shot_delay.set(40.0);
        power_turret27.recoil.set(2.0);
        power_turret27.reload.set(80.0);
        power_turret27.shake.set(2.0);
        power_turret27.shoot_effect.set(Some(crate::content::fx::Fx::lancer_laser_shoot().this()));
        power_turret27.smoke_effect.set(Some(crate::content::fx::Fx::none().this()));
        power_turret27.heat_color.set(arc_core::graphics::color::Color::red);
        power_turret27.size.set(2);
        power_turret27.scaled_health.set(280.0);
        power_turret27.target_air.set(false);
        power_turret27.move_while_charging.set(false);
        power_turret27.accurate_delay.set(false);
        *power_turret27.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootLancer();
        power_turret27.coolant.set(Some(power_turret27.consume_coolant(0.2) as &'static dyn crate::world::consumers::consume::ConsumeT));
        *power_turret27.charge_sound.borrow_mut() = crate::gen_::Sounds::chargeLancer();
        power_turret27.consume_power(6.0);
        let laser_bullet_type28 = crate::entities::bullet::laser_bullet_type::LaserBulletType::new_damage(140.0);
        *laser_bullet_type28.colors.borrow_mut() = vec![{ let mut c = crate::graphics::pal::Pal::lancerLaser; c.set_a(0.4); c }, crate::graphics::pal::Pal::lancerLaser, arc_core::graphics::color::Color::white];
        let multi_effect29 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::lancer_laser_charge().this(), crate::content::fx::Fx::lancer_laser_charge_begin().this()]);
        laser_bullet_type28.charge_effect.set(multi_effect29);
        laser_bullet_type28.building_damage_multiplier.set(0.25);
        laser_bullet_type28.armor_multiplier.set(4.0);
        laser_bullet_type28.hit_effect.set(crate::content::fx::Fx::hit_lancer().this());
        laser_bullet_type28.hit_size.set(4.0);
        laser_bullet_type28.lifetime.set(16.0);
        laser_bullet_type28.draw_size.set(400.0);
        laser_bullet_type28.collides_air.set(false);
        laser_bullet_type28.length.set(173.0);
        laser_bullet_type28.ammo_multiplier.set(1.0);
        laser_bullet_type28.pierce_cap.set(4);
        power_turret27.shoot_type.set(Some(laser_bullet_type28 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        Blocks::set_lancer(power_turret27);

        let power_turret30 = crate::world::blocks::defense::turrets::power_turret::PowerTurret::new("arc");
        power_turret30.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 50)]);
        let lightning_bullet_type31 = crate::entities::bullet::lightning_bullet_type::LightningBulletType::new();
        lightning_bullet_type31.damage.set(12.0);
        lightning_bullet_type31.lightning_length.set(25);
        lightning_bullet_type31.collides_air.set(false);
        lightning_bullet_type31.ammo_multiplier.set(1.0);
        lightning_bullet_type31.building_damage_multiplier.set(0.4);
        lightning_bullet_type31.pierce_cap.set(5);
        let bullet_type32 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(0.0001, 0.0);
        bullet_type32.lifetime.set(crate::content::fx::Fx::lightning().this().lifetime.get());
        bullet_type32.hit_effect.set(crate::content::fx::Fx::hit_lancer().this());
        bullet_type32.despawn_effect.set(crate::content::fx::Fx::none().this());
        bullet_type32.status.set(crate::content::status_effects::StatusEffects::shocked_opt());
        bullet_type32.hittable.set(false);
        bullet_type32.light_color.set(arc_core::graphics::color::Color::white);
        bullet_type32.collides_air.set(false);
        bullet_type32.building_damage_multiplier.set(0.4);
        bullet_type32.shield_damage_multiplier.set(0.2);
        lightning_bullet_type31.lightning_type.set(Some(bullet_type32 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        power_turret30.shoot_type.set(Some(lightning_bullet_type31 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        power_turret30.research_cost_multiplier.set(1.0 / 3.0);
        power_turret30.reload.set(35.0);
        power_turret30.shoot_cone.set(40.0);
        power_turret30.rotate_speed.set(8.0);
        power_turret30.target_air.set(false);
        power_turret30.range.set(90.0);
        power_turret30.shoot_effect.set(Some(crate::content::fx::Fx::lightning_shoot().this()));
        power_turret30.heat_color.set(arc_core::graphics::color::Color::red);
        power_turret30.recoil.set(1.0);
        power_turret30.size.set(1);
        power_turret30.health.set(260);
        *power_turret30.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootArc();
        power_turret30.consume_power(3.3);
        power_turret30.coolant.set(Some(power_turret30.consume_coolant(0.1) as &'static dyn crate::world::consumers::consume::ConsumeT));
        power_turret30.coolant_multiplier.set(30.0);
        Blocks::set_arc(power_turret30);

        let tractor_beam_turret33 = crate::world::blocks::defense::turrets::tractor_beam_turret::TractorBeamTurret::new("parallax");
        tractor_beam_turret33.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 160), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 110), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 50)]);
        tractor_beam_turret33.has_power.set(true);
        tractor_beam_turret33.size.set(2);
        tractor_beam_turret33.force.set(16.0);
        tractor_beam_turret33.scaled_force.set(9.0);
        tractor_beam_turret33.range.set(300.0);
        tractor_beam_turret33.damage.set(0.5);
        tractor_beam_turret33.scaled_health.set(160.0);
        tractor_beam_turret33.rotate_speed.set(12.0);
        tractor_beam_turret33.consume_power(3.3);
        Blocks::set_parallax(tractor_beam_turret33);

        let item_turret34 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("swarmer");
        item_turret34.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 35), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 45), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30)]);
        let missile_bullet_type35 = crate::entities::bullet::missile_bullet_type::MissileBulletType::new_speed_damage(3.7, 10.0);
        missile_bullet_type35.width.set(8.0);
        missile_bullet_type35.height.set(8.0);
        missile_bullet_type35.shrink_y.set(0.0);
        missile_bullet_type35.splash_damage_radius.set(30.0);
        missile_bullet_type35.splash_damage.set(30.0 * 1.5);
        missile_bullet_type35.ammo_multiplier.set(5.0);
        missile_bullet_type35.hit_effect.set(crate::content::fx::Fx::blast_explosion().this());
        missile_bullet_type35.despawn_effect.set(crate::content::fx::Fx::blast_explosion().this());
        missile_bullet_type35.status.set(crate::content::status_effects::StatusEffects::blasted_opt());
        missile_bullet_type35.trail_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        missile_bullet_type35.back_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        missile_bullet_type35.hit_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        missile_bullet_type35.front_color.set(crate::graphics::pal::Pal::blastAmmoFront);
        let missile_bullet_type36 = crate::entities::bullet::missile_bullet_type::MissileBulletType::new_speed_damage(3.7, 12.0);
        missile_bullet_type36.front_color.set(crate::graphics::pal::Pal::lightishOrange);
        missile_bullet_type36.back_color.set(crate::graphics::pal::Pal::lightOrange);
        missile_bullet_type36.width.set(7.0);
        missile_bullet_type36.height.set(8.0);
        missile_bullet_type36.shrink_y.set(0.0);
        missile_bullet_type36.homing_power.set(0.08);
        missile_bullet_type36.splash_damage_radius.set(20.0);
        missile_bullet_type36.splash_damage.set(30.0 * 1.5);
        missile_bullet_type36.make_fire.set(true);
        missile_bullet_type36.ammo_multiplier.set(5.0);
        missile_bullet_type36.hit_effect.set(crate::content::fx::Fx::blast_explosion().this());
        missile_bullet_type36.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        let missile_bullet_type37 = crate::entities::bullet::missile_bullet_type::MissileBulletType::new_speed_damage(3.7, 18.0);
        missile_bullet_type37.width.set(8.0);
        missile_bullet_type37.height.set(8.0);
        missile_bullet_type37.shrink_y.set(0.0);
        missile_bullet_type37.splash_damage_radius.set(25.0);
        missile_bullet_type37.splash_damage.set(25.0 * 1.4);
        missile_bullet_type37.hit_effect.set(crate::content::fx::Fx::blast_explosion().this());
        missile_bullet_type37.despawn_effect.set(crate::content::fx::Fx::blast_explosion().this());
        missile_bullet_type37.ammo_multiplier.set(4.0);
        missile_bullet_type37.lightning_damage.set(10.0);
        missile_bullet_type37.lightning.set(2);
        missile_bullet_type37.lightning_length.set(10);
        missile_bullet_type37.trail_color.set(crate::graphics::pal::Pal::surgeAmmoBack);
        missile_bullet_type37.back_color.set(crate::graphics::pal::Pal::surgeAmmoBack);
        missile_bullet_type37.hit_color.set(crate::graphics::pal::Pal::surgeAmmoBack);
        missile_bullet_type37.front_color.set(crate::graphics::pal::Pal::surgeAmmoFront);
        item_turret34.ammo(vec![(crate::content::items::Items::blast_compound(), missile_bullet_type35 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::pyratite(), missile_bullet_type36 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::surge_alloy(), missile_bullet_type37 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let shoot_barrel38 = crate::entities::pattern::shoot_barrel::ShootBarrel::new();
        *shoot_barrel38.barrels.borrow_mut() = vec![-4.0, -1.25, 0.0, 0.0, 0.0, 0.0, 4.0, -1.25, 0.0];
        shoot_barrel38.shots.set(4);
        shoot_barrel38.shot_delay.set(5.0);
        item_turret34.shoot.set(shoot_barrel38);
        item_turret34.shoot_y.set(4.5);
        item_turret34.reload.set(60.0 * 4.0 / 7.0);
        item_turret34.inaccuracy.set(10.0);
        item_turret34.range.set(240.0);
        item_turret34.consume_ammo_once.set(false);
        item_turret34.size.set(2);
        item_turret34.scaled_health.set(300.0);
        *item_turret34.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootMissile();
        item_turret34.env_enabled.set(item_turret34.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret34.rotate_speed.set(4.0);
        item_turret34.limit_range_margin(5.0);
        item_turret34.coolant.set(Some(item_turret34.consume_coolant(0.3) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret34.deposit_cooldown.set(2.0);
        Blocks::set_swarmer(item_turret34);

        let item_turret39 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("salvo");
        item_turret39.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 50)]);
        let basic_bullet_type40 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(2.5, 15.0);
        basic_bullet_type40.width.set(7.0);
        basic_bullet_type40.height.set(9.0);
        basic_bullet_type40.lifetime.set(60.0);
        basic_bullet_type40.ammo_multiplier.set(5.0);
        basic_bullet_type40.armor_multiplier.set(1.5);
        basic_bullet_type40.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type40.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type40.trail_color.set(crate::graphics::pal::Pal::copperAmmoBack);
        basic_bullet_type40.back_color.set(crate::graphics::pal::Pal::copperAmmoBack);
        basic_bullet_type40.hit_color.set(crate::graphics::pal::Pal::copperAmmoBack);
        basic_bullet_type40.front_color.set(crate::graphics::pal::Pal::copperAmmoFront);
        let basic_bullet_type41 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(3.5, 31.0);
        basic_bullet_type41.width.set(9.0);
        basic_bullet_type41.height.set(12.0);
        basic_bullet_type41.ammo_multiplier.set(4.0);
        basic_bullet_type41.lifetime.set(60.0);
        basic_bullet_type41.reload_multiplier.set(0.8);
        basic_bullet_type41.range_change.set(4.0 * 8.0);
        basic_bullet_type41.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type41.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type41.trail_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type41.back_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type41.hit_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type41.front_color.set(crate::graphics::pal::Pal::graphiteAmmoFront);
        let basic_bullet_type42 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(3.2, 25.0);
        basic_bullet_type42.width.set(10.0);
        basic_bullet_type42.height.set(12.0);
        basic_bullet_type42.hit_color.set(crate::graphics::pal::Pal::lightishOrange);
        basic_bullet_type42.front_color.set(crate::graphics::pal::Pal::lightishOrange);
        basic_bullet_type42.back_color.set(crate::graphics::pal::Pal::lightOrange);
        basic_bullet_type42.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        let multi_effect43 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::hit_bullet_color().this(), crate::content::fx::Fx::fire_hit().this()]);
        basic_bullet_type42.hit_effect.set(multi_effect43);
        basic_bullet_type42.ammo_multiplier.set(5.0);
        basic_bullet_type42.splash_damage.set(15.0);
        basic_bullet_type42.splash_damage_radius.set(22.0);
        basic_bullet_type42.make_fire.set(true);
        basic_bullet_type42.lifetime.set(60.0);
        let basic_bullet_type44 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage_bullet_sprite(3.0, 23.0, "bullet");
        basic_bullet_type44.width.set(8.0);
        basic_bullet_type44.height.set(10.0);
        basic_bullet_type44.homing_power.set(0.2);
        basic_bullet_type44.reload_multiplier.set(1.5);
        basic_bullet_type44.ammo_multiplier.set(5.0);
        basic_bullet_type44.lifetime.set(60.0);
        basic_bullet_type44.trail_length.set(5);
        basic_bullet_type44.trail_width.set(1.5);
        basic_bullet_type44.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type44.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type44.trail_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type44.back_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type44.hit_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type44.front_color.set(crate::graphics::pal::Pal::siliconAmmoFront);
        let basic_bullet_type45 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage_bullet_sprite(4.0, 28.0, "bullet");
        basic_bullet_type45.width.set(8.0);
        basic_bullet_type45.height.set(13.0);
        basic_bullet_type45.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        basic_bullet_type45.smoke_effect.set(crate::content::fx::Fx::shoot_big_smoke().this());
        basic_bullet_type45.ammo_multiplier.set(4.0);
        basic_bullet_type45.lifetime.set(60.0);
        basic_bullet_type45.armor_multiplier.set(0.8);
        basic_bullet_type45.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type45.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type45.trail_color.set(crate::graphics::pal::Pal::thoriumAmmoBack);
        basic_bullet_type45.hit_color.set(crate::graphics::pal::Pal::thoriumAmmoBack);
        basic_bullet_type45.back_color.set(crate::graphics::pal::Pal::thoriumAmmoBack);
        basic_bullet_type45.front_color.set(crate::graphics::pal::Pal::thoriumAmmoFront);
        item_turret39.ammo(vec![(crate::content::items::Items::copper(), basic_bullet_type40 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::graphite(), basic_bullet_type41 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::pyratite(), basic_bullet_type42 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::silicon(), basic_bullet_type44 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::thorium(), basic_bullet_type45 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let draw_turret46 = crate::world::draw::draw_turret::DrawTurret::new();
        let region_part47 = crate::entities::part::region_part::RegionPart::new_region("-side");
        *region_part47.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part47.move_x.set(0.6);
        region_part47.move_rot.set(-15.0);
        region_part47.mirror.set(true);
        region_part47.layer_offset.set(0.001);
        region_part47.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil(), 0.5, -0.5, -8.0));
        let region_part48 = crate::entities::part::region_part::RegionPart::new_region("-barrel");
        *region_part48.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        region_part48.move_y.set(-2.5);
        draw_turret46.parts.borrow_mut().push(region_part47 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret46.parts.borrow_mut().push(region_part48 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        item_turret39.drawer.set(draw_turret46);
        item_turret39.size.set(2);
        item_turret39.range.set(190.0);
        item_turret39.reload.set(29.0);
        item_turret39.consume_ammo_once.set(false);
        item_turret39.ammo_eject_back.set(3.0);
        item_turret39.recoil.set(0.0);
        item_turret39.shake.set(1.0);
        item_turret39.shoot.get().shots.set(4);
        item_turret39.shoot.get().shot_delay.set(3.0);
        item_turret39.ammo_use_effect.set(crate::content::fx::Fx::casing2().this());
        item_turret39.scaled_health.set(240.0);
        *item_turret39.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootSalvo();
        item_turret39.limit_range();
        item_turret39.coolant.set(Some(item_turret39.consume_coolant(0.2) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret39.deposit_cooldown.set(2.0);
        Blocks::set_salvo(item_turret39);

        let point_defense_turret49 = crate::world::blocks::defense::turrets::point_defense_turret::PointDefenseTurret::new("segment");
        point_defense_turret49.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 40)]);
        point_defense_turret49.scaled_health.set(250.0);
        point_defense_turret49.range.set(180.0);
        point_defense_turret49.has_power.set(true);
        point_defense_turret49.consume_power(8.0);
        point_defense_turret49.size.set(2);
        point_defense_turret49.shoot_length.set(5.0);
        point_defense_turret49.bullet_damage.set(30.0);
        point_defense_turret49.reload.set(8.0);
        point_defense_turret49.env_enabled.set(point_defense_turret49.env_enabled.get() | crate::world::meta::env::Env::space);
        Blocks::set_segment(point_defense_turret49);

        let liquid_turret50 = crate::world::blocks::defense::turrets::liquid_turret::LiquidTurret::new("tsunami");
        liquid_turret50.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 400), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 100)]);
        let liquid_bullet_type51 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::water()));
        liquid_bullet_type51.lifetime.set(49.0);
        liquid_bullet_type51.speed.set(4.0);
        liquid_bullet_type51.knockback.set(1.7);
        liquid_bullet_type51.puddle_size.set(8.0);
        liquid_bullet_type51.orb_size.set(4.0);
        liquid_bullet_type51.drag.set(0.001);
        liquid_bullet_type51.ammo_multiplier.set(0.4);
        liquid_bullet_type51.status_duration.set(60.0 * 4.0);
        liquid_bullet_type51.damage.set(0.2);
        liquid_bullet_type51.layer.set(crate::graphics::layer::Layer::bullet - 2.0);
        let liquid_bullet_type52 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::slag()));
        liquid_bullet_type52.lifetime.set(49.0);
        liquid_bullet_type52.speed.set(4.0);
        liquid_bullet_type52.knockback.set(1.3);
        liquid_bullet_type52.puddle_size.set(8.0);
        liquid_bullet_type52.orb_size.set(4.0);
        liquid_bullet_type52.damage.set(4.75);
        liquid_bullet_type52.drag.set(0.001);
        liquid_bullet_type52.ammo_multiplier.set(0.4);
        liquid_bullet_type52.status_duration.set(60.0 * 4.0);
        let liquid_bullet_type53 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::cryofluid()));
        liquid_bullet_type53.lifetime.set(49.0);
        liquid_bullet_type53.speed.set(4.0);
        liquid_bullet_type53.knockback.set(1.3);
        liquid_bullet_type53.puddle_size.set(8.0);
        liquid_bullet_type53.orb_size.set(4.0);
        liquid_bullet_type53.drag.set(0.001);
        liquid_bullet_type53.ammo_multiplier.set(0.4);
        liquid_bullet_type53.status_duration.set(60.0 * 4.0);
        liquid_bullet_type53.damage.set(0.2);
        let liquid_bullet_type54 = crate::entities::bullet::liquid_bullet_type::LiquidBulletType::new_liquid(Some(crate::content::liquids::Liquids::oil()));
        liquid_bullet_type54.lifetime.set(49.0);
        liquid_bullet_type54.speed.set(4.0);
        liquid_bullet_type54.knockback.set(1.3);
        liquid_bullet_type54.puddle_size.set(8.0);
        liquid_bullet_type54.orb_size.set(4.0);
        liquid_bullet_type54.drag.set(0.001);
        liquid_bullet_type54.ammo_multiplier.set(0.4);
        liquid_bullet_type54.status_duration.set(60.0 * 4.0);
        liquid_bullet_type54.damage.set(0.2);
        liquid_bullet_type54.layer.set(crate::graphics::layer::Layer::bullet - 2.0);
        liquid_turret50.ammo(vec![(crate::content::liquids::Liquids::water(), liquid_bullet_type51 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::slag(), liquid_bullet_type52 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::cryofluid(), liquid_bullet_type53 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::oil(), liquid_bullet_type54 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        liquid_turret50.size.set(3);
        liquid_turret50.reload.set(3.0);
        let shoot_alternate55 = crate::entities::pattern::shoot_alternate::ShootAlternate::new_spread(4.0);
        liquid_turret50.shoot.set(shoot_alternate55);
        liquid_turret50.shoot.get().shots.set(2);
        liquid_turret50.velocity_rnd.set(0.1);
        liquid_turret50.inaccuracy.set(3.0);
        liquid_turret50.recoil.set(1.0);
        liquid_turret50.shoot_cone.set(45.0);
        liquid_turret50.liquid_capacity.set(40.0);
        liquid_turret50.shoot_effect.set(Some(crate::content::fx::Fx::shoot_liquid().this()));
        liquid_turret50.range.set(190.0);
        liquid_turret50.scaled_health.set(250.0);
        *liquid_turret50.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::turret, crate::world::meta::block_flag::BlockFlag::extinguisher]);
        Blocks::set_tsunami(liquid_turret50);

        let item_turret56 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("fuse");
        item_turret56.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 225), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 225), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 100)]);
        item_turret56.reload.set(35.0);
        item_turret56.shake.set(4.0);
        item_turret56.range.set(90.0);
        item_turret56.recoil.set(5.0);
        let shoot_spread57 = crate::entities::pattern::shoot_spread::ShootSpread::new_shots_spread(3, 20.0);
        item_turret56.shoot.set(shoot_spread57);
        item_turret56.shoot_cone.set(30.0);
        item_turret56.size.set(3);
        item_turret56.env_enabled.set(item_turret56.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret56.scaled_health.set(220.0);
        *item_turret56.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootFuse();
        item_turret56.shoot_sound_volume.set(0.9);
        item_turret56.coolant.set(Some(item_turret56.consume_coolant(0.3) as &'static dyn crate::world::consumers::consume::ConsumeT));
        let mut brange = item_turret56.range.get() + 10.0;
        let shrapnel_bullet_type58 = crate::entities::bullet::shrapnel_bullet_type::ShrapnelBulletType::new();
        shrapnel_bullet_type58.length.set(brange);
        shrapnel_bullet_type58.damage.set(66.0);
        shrapnel_bullet_type58.ammo_multiplier.set(4.0);
        shrapnel_bullet_type58.width.set(17.0);
        shrapnel_bullet_type58.reload_multiplier.set(1.3);
        let shrapnel_bullet_type59 = crate::entities::bullet::shrapnel_bullet_type::ShrapnelBulletType::new();
        shrapnel_bullet_type59.length.set(brange);
        shrapnel_bullet_type59.damage.set(105.0);
        shrapnel_bullet_type59.ammo_multiplier.set(5.0);
        shrapnel_bullet_type59.to_color.set(crate::graphics::pal::Pal::thoriumPink);
        shrapnel_bullet_type59.smoke_effect.set(crate::content::fx::Fx::thorium_shoot().this());
        shrapnel_bullet_type59.shoot_effect.set(crate::content::fx::Fx::thorium_shoot().this());
        item_turret56.ammo(vec![(crate::content::items::Items::titanium(), shrapnel_bullet_type58 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::thorium(), shrapnel_bullet_type59 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret56.deposit_cooldown.set(1.0);
        Blocks::set_fuse(item_turret56);

        let item_turret60 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("ripple");
        item_turret60.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 135), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 60)]);
        let artillery_bullet_type61 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.0, 40.0);
        let multi_effect62 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::flak_explosion().this(), crate::content::fx::Fx::shockwave_smaller().this()]);
        artillery_bullet_type61.hit_effect.set(multi_effect62);
        artillery_bullet_type61.knockback.set(0.8);
        artillery_bullet_type61.lifetime.set(80.0);
        artillery_bullet_type61.width.set(12.0);
        artillery_bullet_type61.height.set(14.0);
        artillery_bullet_type61.collides_tiles.set(false);
        artillery_bullet_type61.splash_damage_radius.set(30.0 * 0.75);
        artillery_bullet_type61.splash_damage.set(70.0);
        artillery_bullet_type61.trail_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        artillery_bullet_type61.hit_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        artillery_bullet_type61.back_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        artillery_bullet_type61.front_color.set(crate::graphics::pal::Pal::graphiteAmmoFront);
        artillery_bullet_type61.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        artillery_bullet_type61.life_scale_rand_max.set(1.08);
        artillery_bullet_type61.life_scale_rand_min.set(0.95);
        let artillery_bullet_type63 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.0, 40.0);
        let multi_effect64 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::flak_explosion().this(), crate::content::fx::Fx::shockwave_smaller().this()]);
        artillery_bullet_type63.hit_effect.set(multi_effect64);
        artillery_bullet_type63.knockback.set(0.8);
        artillery_bullet_type63.lifetime.set(80.0);
        artillery_bullet_type63.width.set(12.0);
        artillery_bullet_type63.height.set(14.0);
        artillery_bullet_type63.collides_tiles.set(false);
        artillery_bullet_type63.splash_damage_radius.set(30.0 * 0.75);
        artillery_bullet_type63.splash_damage.set(70.0);
        artillery_bullet_type63.reload_multiplier.set(1.2);
        artillery_bullet_type63.ammo_multiplier.set(3.0);
        artillery_bullet_type63.homing_power.set(0.08);
        artillery_bullet_type63.homing_range.set(50.0);
        artillery_bullet_type63.trail_length.set(9);
        artillery_bullet_type63.trail_width.set(3.1);
        artillery_bullet_type63.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        artillery_bullet_type63.trail_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        artillery_bullet_type63.hit_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        artillery_bullet_type63.back_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        artillery_bullet_type63.front_color.set(crate::graphics::pal::Pal::siliconAmmoFront);
        artillery_bullet_type63.life_scale_rand_max.set(1.08);
        artillery_bullet_type63.life_scale_rand_min.set(0.95);
        *artillery_bullet_type63.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::closest();
        let artillery_bullet_type65 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.0, 48.0);
        let multi_effect66 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::blast_explosion().this(), crate::content::fx::Fx::shockwave().this()]);
        artillery_bullet_type65.hit_effect.set(multi_effect66);
        artillery_bullet_type65.knockback.set(0.8);
        artillery_bullet_type65.lifetime.set(80.0);
        artillery_bullet_type65.width.set(13.0);
        artillery_bullet_type65.height.set(15.0);
        artillery_bullet_type65.collides_tiles.set(false);
        artillery_bullet_type65.splash_damage_radius.set(30.0 * 0.75);
        artillery_bullet_type65.splash_damage.set(90.0);
        artillery_bullet_type65.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        artillery_bullet_type65.status_duration.set(60.0 * 12.0);
        artillery_bullet_type65.front_color.set(crate::graphics::pal::Pal::lightishOrange);
        artillery_bullet_type65.hit_color.set(crate::graphics::pal::Pal::lightOrange);
        artillery_bullet_type65.back_color.set(crate::graphics::pal::Pal::lightOrange);
        artillery_bullet_type65.make_fire.set(true);
        artillery_bullet_type65.trail_effect.set(crate::content::fx::Fx::incend_trail().this());
        artillery_bullet_type65.ammo_multiplier.set(4.0);
        artillery_bullet_type65.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        artillery_bullet_type65.life_scale_rand_max.set(1.08);
        artillery_bullet_type65.life_scale_rand_min.set(0.95);
        let artillery_bullet_type67 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage_bullet_sprite(2.0, 40.0, "shell");
        let multi_effect68 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::blast_explosion().this(), crate::content::fx::Fx::shockwave().this()]);
        artillery_bullet_type67.hit_effect.set(multi_effect68);
        artillery_bullet_type67.knockback.set(0.8);
        artillery_bullet_type67.lifetime.set(80.0);
        artillery_bullet_type67.width.set(14.0);
        artillery_bullet_type67.height.set(16.0);
        artillery_bullet_type67.collides_tiles.set(false);
        artillery_bullet_type67.ammo_multiplier.set(4.0);
        artillery_bullet_type67.splash_damage_radius.set(50.0 * 0.75);
        artillery_bullet_type67.splash_damage.set(90.0);
        artillery_bullet_type67.status.set(crate::content::status_effects::StatusEffects::blasted_opt());
        artillery_bullet_type67.life_scale_rand_max.set(1.08);
        artillery_bullet_type67.life_scale_rand_min.set(0.95);
        artillery_bullet_type67.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        artillery_bullet_type67.trail_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        artillery_bullet_type67.hit_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        artillery_bullet_type67.back_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        artillery_bullet_type67.front_color.set(crate::graphics::pal::Pal::blastAmmoFront);
        let artillery_bullet_type69 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage_bullet_sprite(3.4, 40.0, "shell");
        let multi_effect70 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::plastic_explosion().this(), crate::content::fx::Fx::shockwave().this()]);
        artillery_bullet_type69.hit_effect.set(multi_effect70);
        artillery_bullet_type69.knockback.set(1.0);
        artillery_bullet_type69.lifetime.set(80.0);
        artillery_bullet_type69.width.set(13.0);
        artillery_bullet_type69.height.set(15.0);
        artillery_bullet_type69.collides_tiles.set(false);
        artillery_bullet_type69.splash_damage_radius.set(40.0 * 0.75);
        artillery_bullet_type69.splash_damage.set(90.0);
        let basic_bullet_type71 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage_bullet_sprite(2.5, 14.0, "bullet");
        basic_bullet_type71.width.set(10.0);
        basic_bullet_type71.height.set(12.0);
        basic_bullet_type71.shrink_y.set(1.0);
        basic_bullet_type71.lifetime.set(15.0);
        basic_bullet_type71.back_color.set(crate::graphics::pal::Pal::plastaniumBack);
        basic_bullet_type71.front_color.set(crate::graphics::pal::Pal::plastaniumFront);
        basic_bullet_type71.despawn_effect.set(crate::content::fx::Fx::none().this());
        basic_bullet_type71.collides_air.set(false);
        artillery_bullet_type69.frag_bullet.set(Some(basic_bullet_type71 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        artillery_bullet_type69.frag_bullets.set(15);
        artillery_bullet_type69.back_color.set(crate::graphics::pal::Pal::plastaniumBack);
        artillery_bullet_type69.front_color.set(crate::graphics::pal::Pal::plastaniumFront);
        artillery_bullet_type69.life_scale_rand_max.set(1.08);
        artillery_bullet_type69.life_scale_rand_min.set(0.95);
        item_turret60.ammo(vec![(crate::content::items::Items::graphite(), artillery_bullet_type61 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::silicon(), artillery_bullet_type63 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::pyratite(), artillery_bullet_type65 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::blast_compound(), artillery_bullet_type67 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::plastanium(), artillery_bullet_type69 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret60.target_air.set(false);
        item_turret60.size.set(3);
        item_turret60.shoot.get().shots.set(4);
        item_turret60.inaccuracy.set(11.0);
        item_turret60.reload.set(120.0);
        item_turret60.ammo_eject_back.set(5.0);
        item_turret60.ammo_use_effect.set(crate::content::fx::Fx::casing3_double().this());
        item_turret60.ammo_per_shot.set(2);
        item_turret60.velocity_rnd.set(0.2);
        item_turret60.recoil.set(6.0);
        item_turret60.shake.set(2.0);
        item_turret60.range.set(290.0);
        item_turret60.min_range.set(50.0);
        item_turret60.coolant.set(Some(item_turret60.consume_coolant(0.3) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret60.scaled_health.set(130.0);
        item_turret60.deposit_cooldown.set(2.0);
        *item_turret60.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootRipple();
        item_turret60.scale_lifetime_offset.set(1.0 / 10.0);
        *item_turret60.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::grouped_default();
        Blocks::set_ripple(item_turret60);

        let item_turret72 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("cyclone");
        item_turret72.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 125), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 80)]);
        let flak_bullet_type73 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.0, 6.0);
        flak_bullet_type73.ammo_multiplier.set(2.0);
        flak_bullet_type73.shoot_effect.set(crate::content::fx::Fx::shoot_small().this());
        flak_bullet_type73.reload_multiplier.set(0.8);
        flak_bullet_type73.width.set(6.0);
        flak_bullet_type73.height.set(11.0);
        flak_bullet_type73.hit_effect.set(crate::content::fx::Fx::flak_explosion().this());
        flak_bullet_type73.splash_damage.set(45.0);
        flak_bullet_type73.splash_damage_radius.set(25.0);
        let basic_bullet_type74 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage_bullet_sprite(3.0, 12.0, "bullet");
        basic_bullet_type74.width.set(5.0);
        basic_bullet_type74.height.set(12.0);
        basic_bullet_type74.shrink_y.set(1.0);
        basic_bullet_type74.lifetime.set(20.0);
        basic_bullet_type74.back_color.set(crate::graphics::pal::Pal::gray);
        basic_bullet_type74.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type74.despawn_effect.set(crate::content::fx::Fx::none().this());
        flak_bullet_type73.frag_bullet.set(Some(basic_bullet_type74 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        flak_bullet_type73.frag_bullets.set(4);
        flak_bullet_type73.explode_range.set(20.0);
        flak_bullet_type73.collides_ground.set(true);
        flak_bullet_type73.trail_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        flak_bullet_type73.hit_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        flak_bullet_type73.back_color.set(crate::graphics::pal::Pal::glassAmmoBack);
        flak_bullet_type73.front_color.set(crate::graphics::pal::Pal::glassAmmoFront);
        flak_bullet_type73.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let flak_bullet_type75 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.0, 8.0);
        flak_bullet_type75.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        flak_bullet_type75.ammo_multiplier.set(5.0);
        flak_bullet_type75.splash_damage.set(45.0);
        flak_bullet_type75.splash_damage_radius.set(60.0);
        flak_bullet_type75.collides_ground.set(true);
        flak_bullet_type75.status.set(crate::content::status_effects::StatusEffects::blasted_opt());
        flak_bullet_type75.trail_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        flak_bullet_type75.hit_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        flak_bullet_type75.back_color.set(crate::graphics::pal::Pal::blastAmmoBack);
        flak_bullet_type75.front_color.set(crate::graphics::pal::Pal::blastAmmoFront);
        flak_bullet_type75.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let flak_bullet_type76 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.0, 8.0);
        flak_bullet_type76.ammo_multiplier.set(4.0);
        flak_bullet_type76.splash_damage_radius.set(40.0);
        flak_bullet_type76.splash_damage.set(37.5);
        let basic_bullet_type77 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage_bullet_sprite(2.5, 12.0, "bullet");
        basic_bullet_type77.width.set(10.0);
        basic_bullet_type77.height.set(12.0);
        basic_bullet_type77.shrink_y.set(1.0);
        basic_bullet_type77.lifetime.set(15.0);
        basic_bullet_type77.back_color.set(crate::graphics::pal::Pal::plastaniumBack);
        basic_bullet_type77.front_color.set(crate::graphics::pal::Pal::plastaniumFront);
        basic_bullet_type77.despawn_effect.set(crate::content::fx::Fx::none().this());
        flak_bullet_type76.frag_bullet.set(Some(basic_bullet_type77 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        flak_bullet_type76.frag_bullets.set(6);
        flak_bullet_type76.hit_effect.set(crate::content::fx::Fx::plastic_explosion().this());
        flak_bullet_type76.front_color.set(crate::graphics::pal::Pal::plastaniumFront);
        flak_bullet_type76.back_color.set(crate::graphics::pal::Pal::plastaniumBack);
        flak_bullet_type76.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        flak_bullet_type76.collides_ground.set(true);
        flak_bullet_type76.explode_range.set(20.0);
        flak_bullet_type76.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let flak_bullet_type78 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(4.5, 13.0);
        flak_bullet_type78.ammo_multiplier.set(5.0);
        flak_bullet_type78.splash_damage.set(50.0 * 1.5);
        flak_bullet_type78.splash_damage_radius.set(38.0);
        flak_bullet_type78.lightning.set(2);
        flak_bullet_type78.lightning_length.set(7);
        flak_bullet_type78.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        flak_bullet_type78.collides_ground.set(true);
        flak_bullet_type78.explode_range.set(20.0);
        flak_bullet_type78.trail_color.set(crate::graphics::pal::Pal::surgeAmmoBack);
        flak_bullet_type78.hit_color.set(crate::graphics::pal::Pal::surgeAmmoBack);
        flak_bullet_type78.back_color.set(crate::graphics::pal::Pal::surgeAmmoBack);
        flak_bullet_type78.front_color.set(crate::graphics::pal::Pal::surgeAmmoFront);
        flak_bullet_type78.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        item_turret72.ammo(vec![(crate::content::items::Items::metaglass(), flak_bullet_type73 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::blast_compound(), flak_bullet_type75 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::plastanium(), flak_bullet_type76 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::surge_alloy(), flak_bullet_type78 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret72.shoot_y.set(10.0);
        let shoot_barrel79 = crate::entities::pattern::shoot_barrel::ShootBarrel::new();
        *shoot_barrel79.barrels.borrow_mut() = vec![0.0, 1.0, 0.0, 3.0, 0.0, 0.0, -3.0, 0.0, 0.0];
        item_turret72.shoot.set(shoot_barrel79);
        item_turret72.recoils.set(3);
        let draw_turret80 = crate::world::draw::draw_turret::DrawTurret::new();
        for i in (0 + 1..=3).rev() {
            let mut f = i;
            let region_part81 = crate::entities::part::region_part::RegionPart::new_region(&format!("{}{}", "-barrel-", i));
            *region_part81.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
            region_part81.recoil_index.set(f - 1);
            region_part81.under.set(true);
            region_part81.move_y.set(-2.0);
            draw_turret80.parts.borrow_mut().push(region_part81 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        }
        item_turret72.drawer.set(draw_turret80);
        item_turret72.reload.set(10.0);
        item_turret72.range.set(200.0);
        item_turret72.size.set(3);
        item_turret72.recoil.set(1.5);
        item_turret72.recoil_time.set(10.0);
        item_turret72.rotate_speed.set(7.0);
        item_turret72.inaccuracy.set(10.0);
        item_turret72.shoot_cone.set(30.0);
        *item_turret72.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootCyclone();
        item_turret72.coolant.set(Some(item_turret72.consume_coolant(0.3) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret72.scaled_health.set(145.0);
        item_turret72.deposit_cooldown.set(2.0);
        item_turret72.limit_range();
        Blocks::set_cyclone(item_turret72);

        let item_turret82 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("foreshadow");
        item_turret82.range.set(500.0);
        let mut brange = item_turret82.range.get();
        item_turret82.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 600), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 600)]);
        let rail_bullet_type83 = crate::entities::bullet::rail_bullet_type::RailBulletType::new();
        rail_bullet_type83.shoot_effect.set(crate::content::fx::Fx::inst_shoot().this());
        rail_bullet_type83.hit_effect.set(crate::content::fx::Fx::inst_hit().this());
        rail_bullet_type83.pierce_effect.set(crate::content::fx::Fx::rail_hit().this());
        rail_bullet_type83.smoke_effect.set(crate::content::fx::Fx::smoke_cloud().this());
        rail_bullet_type83.point_effect.set(crate::content::fx::Fx::inst_trail().this());
        rail_bullet_type83.despawn_effect.set(crate::content::fx::Fx::inst_bomb().this());
        rail_bullet_type83.point_effect_space.set(20.0);
        rail_bullet_type83.damage.set(1350.0);
        rail_bullet_type83.building_damage_multiplier.set(0.2);
        rail_bullet_type83.pierce_damage_factor.set(1.0);
        rail_bullet_type83.length.set(brange);
        rail_bullet_type83.hit_shake.set(6.0);
        rail_bullet_type83.ammo_multiplier.set(1.0);
        item_turret82.ammo(vec![(crate::content::items::Items::surge_alloy(), rail_bullet_type83 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret82.max_ammo.set(40);
        item_turret82.ammo_per_shot.set(5);
        item_turret82.rotate_speed.set(1.5);
        item_turret82.reload.set(200.0);
        item_turret82.ammo_use_effect.set(crate::content::fx::Fx::casing3_double().this());
        item_turret82.recoil.set(5.0);
        item_turret82.cooldown_time.set(item_turret82.reload.get());
        item_turret82.shake.set(4.0);
        item_turret82.size.set(4);
        item_turret82.shoot_cone.set(2.0);
        *item_turret82.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootForeshadow();
        *item_turret82.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::strongest();
        item_turret82.env_enabled.set(item_turret82.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret82.coolant_multiplier.set(0.4);
        item_turret82.liquid_capacity.set(60.0);
        item_turret82.scaled_health.set(150.0);
        item_turret82.coolant.set(Some(item_turret82.consume_coolant(1.0) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret82.deposit_cooldown.set(2.0);
        item_turret82.consume_power(10.0);
        Blocks::set_foreshadow(item_turret82);

        let item_turret84 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("spectre");
        item_turret84.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 900), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 175), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 250)]);
        let basic_bullet_type85 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(7.5, 50.0);
        basic_bullet_type85.hit_size.set(4.8);
        basic_bullet_type85.width.set(15.0);
        basic_bullet_type85.height.set(21.0);
        basic_bullet_type85.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        basic_bullet_type85.ammo_multiplier.set(4.0);
        basic_bullet_type85.reload_multiplier.set(1.7);
        basic_bullet_type85.knockback.set(0.3);
        basic_bullet_type85.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type85.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type85.trail_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type85.back_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type85.hit_color.set(crate::graphics::pal::Pal::graphiteAmmoBack);
        basic_bullet_type85.front_color.set(crate::graphics::pal::Pal::graphiteAmmoFront);
        let basic_bullet_type86 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(8.0, 80.0);
        basic_bullet_type86.hit_size.set(5.0);
        basic_bullet_type86.width.set(16.0);
        basic_bullet_type86.height.set(23.0);
        basic_bullet_type86.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        basic_bullet_type86.pierce_cap.set(2);
        basic_bullet_type86.pierce_building.set(true);
        basic_bullet_type86.knockback.set(0.7);
        basic_bullet_type86.trail_color.set(crate::graphics::pal::Pal::thoriumAmmoBack);
        basic_bullet_type86.hit_color.set(crate::graphics::pal::Pal::thoriumAmmoBack);
        basic_bullet_type86.back_color.set(crate::graphics::pal::Pal::thoriumAmmoBack);
        basic_bullet_type86.front_color.set(crate::graphics::pal::Pal::thoriumAmmoFront);
        let basic_bullet_type87 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(7.0, 70.0);
        basic_bullet_type87.hit_size.set(5.0);
        basic_bullet_type87.width.set(16.0);
        basic_bullet_type87.height.set(21.0);
        basic_bullet_type87.front_color.set(crate::graphics::pal::Pal::lightishOrange);
        basic_bullet_type87.back_color.set(crate::graphics::pal::Pal::lightOrange);
        basic_bullet_type87.status.set(crate::content::status_effects::StatusEffects::burning_opt());
        let multi_effect88 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::hit_bullet_small().this(), crate::content::fx::Fx::fire_hit().this()]);
        basic_bullet_type87.hit_effect.set(multi_effect88);
        basic_bullet_type87.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        basic_bullet_type87.make_fire.set(true);
        basic_bullet_type87.pierce_cap.set(2);
        basic_bullet_type87.pierce_building.set(true);
        basic_bullet_type87.knockback.set(0.6);
        basic_bullet_type87.ammo_multiplier.set(3.0);
        basic_bullet_type87.splash_damage.set(20.0);
        basic_bullet_type87.splash_damage_radius.set(25.0);
        item_turret84.ammo(vec![(crate::content::items::Items::graphite(), basic_bullet_type85 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::thorium(), basic_bullet_type86 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::pyratite(), basic_bullet_type87 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret84.reload.set(7.0);
        item_turret84.recoil_time.set(item_turret84.reload.get() * 2.0);
        item_turret84.coolant_multiplier.set(0.5);
        item_turret84.liquid_capacity.set(120.0);
        item_turret84.ammo_use_effect.set(crate::content::fx::Fx::casing3().this());
        item_turret84.range.set(260.0);
        item_turret84.inaccuracy.set(3.0);
        item_turret84.recoil.set(3.0);
        let shoot_alternate89 = crate::entities::pattern::shoot_alternate::ShootAlternate::new_spread(8.0);
        item_turret84.shoot.set(shoot_alternate89);
        item_turret84.shake.set(2.0);
        item_turret84.size.set(4);
        item_turret84.shoot_cone.set(24.0);
        *item_turret84.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootSpectre();
        item_turret84.scaled_health.set(160.0);
        item_turret84.coolant.set(Some(item_turret84.consume_coolant(1.0) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret84.rotate_speed.set(4.0);
        item_turret84.deposit_cooldown.set(2.0);
        item_turret84.limit_range();
        Blocks::set_spectre(item_turret84);

        let laser_turret90 = crate::world::blocks::defense::turrets::laser_turret::LaserTurret::new("meltdown");
        laser_turret90.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 1200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 350), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 325), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 325)]);
        laser_turret90.shoot_effect.set(Some(crate::content::fx::Fx::shoot_big_smoke2().this()));
        laser_turret90.shoot_cone.set(40.0);
        laser_turret90.recoil.set(4.0);
        laser_turret90.size.set(4);
        laser_turret90.shake.set(2.0);
        laser_turret90.range.set(195.0);
        laser_turret90.reload.set(90.0);
        laser_turret90.firing_move_fract.set(0.5);
        laser_turret90.shoot_duration.set(230.0);
        *laser_turret90.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootMeltdown();
        *laser_turret90.loop_sound.borrow_mut() = crate::gen_::Sounds::beamMeltdown();
        laser_turret90.loop_sound_volume.set(2.0);
        laser_turret90.env_enabled.set(laser_turret90.env_enabled.get() | crate::world::meta::env::Env::space);
        laser_turret90.rotate_speed.set(1.5);
        let continuous_laser_bullet_type91 = crate::entities::bullet::continuous_laser_bullet_type::ContinuousLaserBulletType::new_damage(78.0);
        continuous_laser_bullet_type91.length.set(200.0);
        continuous_laser_bullet_type91.hit_effect.set(crate::content::fx::Fx::hit_meltdown().this());
        continuous_laser_bullet_type91.hit_color.set(crate::graphics::pal::Pal::meltdownHit);
        continuous_laser_bullet_type91.status.set(crate::content::status_effects::StatusEffects::melting_opt());
        continuous_laser_bullet_type91.draw_size.set(420.0);
        continuous_laser_bullet_type91.timescale_damage.set(true);
        continuous_laser_bullet_type91.incend_chance.set(0.4);
        continuous_laser_bullet_type91.incend_spread.set(5.0);
        continuous_laser_bullet_type91.incend_amount.set(1);
        continuous_laser_bullet_type91.ammo_multiplier.set(1.0);
        laser_turret90.shoot_type.set(Some(continuous_laser_bullet_type91 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        laser_turret90.scaled_health.set(200.0);
        laser_turret90.liquid_capacity.set(60.0);
        laser_turret90.coolant.set(Some(laser_turret90.consume_coolant(0.5) as &'static dyn crate::world::consumers::consume::ConsumeT));
        laser_turret90.consume_power(17.0);
        Blocks::set_meltdown(laser_turret90);

        let item_turret92 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("breach");
        item_turret92.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 125)]);
        let multi_effect93 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::shoot_big_color().this(), crate::content::fx::Fx::color_spark_big().this()]);
        let mut sfe = multi_effect93;
        let basic_bullet_type94 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(7.5, 85.0);
        basic_bullet_type94.width.set(12.0);
        basic_bullet_type94.hit_size.set(7.0);
        basic_bullet_type94.height.set(20.0);
        basic_bullet_type94.shoot_effect.set(sfe);
        basic_bullet_type94.smoke_effect.set(crate::content::fx::Fx::shoot_big_smoke().this());
        basic_bullet_type94.ammo_multiplier.set(1.0);
        basic_bullet_type94.pierce_cap.set(2);
        basic_bullet_type94.pierce.set(true);
        basic_bullet_type94.pierce_building.set(true);
        basic_bullet_type94.trail_color.set(crate::graphics::pal::Pal::berylShot);
        basic_bullet_type94.back_color.set(crate::graphics::pal::Pal::berylShot);
        basic_bullet_type94.hit_color.set(crate::graphics::pal::Pal::berylShot);
        basic_bullet_type94.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type94.trail_width.set(2.1);
        basic_bullet_type94.trail_length.set(10);
        basic_bullet_type94.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type94.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type94.building_damage_multiplier.set(0.3);
        let basic_bullet_type95 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(8.0, 95.0);
        basic_bullet_type95.width.set(13.0);
        basic_bullet_type95.height.set(19.0);
        basic_bullet_type95.hit_size.set(7.0);
        basic_bullet_type95.shoot_effect.set(sfe);
        basic_bullet_type95.smoke_effect.set(crate::content::fx::Fx::shoot_big_smoke().this());
        basic_bullet_type95.ammo_multiplier.set(2.0);
        basic_bullet_type95.reload_multiplier.set(1.0);
        basic_bullet_type95.pierce_cap.set(4);
        basic_bullet_type95.pierce.set(true);
        basic_bullet_type95.pierce_building.set(true);
        basic_bullet_type95.trail_color.set(crate::graphics::pal::Pal::tungstenShot);
        basic_bullet_type95.back_color.set(crate::graphics::pal::Pal::tungstenShot);
        basic_bullet_type95.hit_color.set(crate::graphics::pal::Pal::tungstenShot);
        basic_bullet_type95.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type95.trail_width.set(2.2);
        basic_bullet_type95.trail_length.set(11);
        basic_bullet_type95.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type95.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type95.range_change.set(40.0);
        basic_bullet_type95.building_damage_multiplier.set(0.3);
        let basic_bullet_type96 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(12.0, 325.0 / 0.75);
        basic_bullet_type96.width.set(15.0);
        basic_bullet_type96.height.set(21.0);
        basic_bullet_type96.hit_size.set(7.0);
        basic_bullet_type96.shoot_effect.set(sfe);
        basic_bullet_type96.smoke_effect.set(crate::content::fx::Fx::shoot_big_smoke().this());
        basic_bullet_type96.ammo_multiplier.set(2.0);
        basic_bullet_type96.reload_multiplier.set(0.2);
        basic_bullet_type96.trail_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        basic_bullet_type96.back_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        basic_bullet_type96.hit_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        basic_bullet_type96.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type96.trail_width.set(2.2);
        basic_bullet_type96.trail_length.set(11);
        basic_bullet_type96.trail_effect.set(crate::content::fx::Fx::disperse_trail().this());
        basic_bullet_type96.trail_interval.set(2.0);
        basic_bullet_type96.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type96.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type96.range_change.set(7.0 * 8.0);
        basic_bullet_type96.building_damage_multiplier.set(0.3);
        basic_bullet_type96.trail_rotation.set(true);
        *basic_bullet_type96.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootBreachCarbide();
        basic_bullet_type96.frag_bullets.set(3);
        basic_bullet_type96.frag_random_spread.set(0.0);
        basic_bullet_type96.frag_spread.set(25.0);
        basic_bullet_type96.frag_velocity_min.set(1.0);
        let basic_bullet_type97 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(8.1, 227.0);
        basic_bullet_type97.lifetime.set(8.0);
        basic_bullet_type97.width.set(11.0);
        basic_bullet_type97.height.set(14.0);
        basic_bullet_type97.hit_size.set(7.0);
        basic_bullet_type97.shoot_effect.set(sfe);
        basic_bullet_type97.ammo_multiplier.set(1.0);
        basic_bullet_type97.reload_multiplier.set(1.0);
        basic_bullet_type97.pierce_cap.set(2);
        basic_bullet_type97.pierce.set(true);
        basic_bullet_type97.pierce_building.set(true);
        basic_bullet_type97.trail_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        basic_bullet_type97.back_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        basic_bullet_type97.hit_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        basic_bullet_type97.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type97.trail_width.set(1.8);
        basic_bullet_type97.trail_length.set(11);
        basic_bullet_type97.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type97.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type97.building_damage_multiplier.set(0.2);
        basic_bullet_type96.frag_bullet.set(Some(basic_bullet_type97 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        item_turret92.ammo(vec![(crate::content::items::Items::beryllium(), basic_bullet_type94 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::tungsten(), basic_bullet_type95 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::carbide(), basic_bullet_type96 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret92.coolant_multiplier.set(15.0);
        *item_turret92.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootBreach();
        item_turret92.target_under_blocks.set(false);
        item_turret92.shake.set(1.0);
        item_turret92.ammo_per_shot.set(2);
        let draw_turret98 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        item_turret92.drawer.set(draw_turret98);
        item_turret92.shoot_y.set(-2.0);
        item_turret92.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        item_turret92.size.set(3);
        item_turret92.env_enabled.set(item_turret92.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret92.reload.set(40.0);
        item_turret92.recoil.set(2.0);
        item_turret92.range.set(190.0);
        item_turret92.shoot_cone.set(3.0);
        item_turret92.scaled_health.set(180.0);
        item_turret92.rotate_speed.set(1.5);
        item_turret92.research_cost_multiplier.set(0.05);
        item_turret92.build_time.set(60.0 * 9.0);
        item_turret92.coolant.set(Some(item_turret92.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_liquid::ConsumeLiquid::new(crate::content::liquids::Liquids::water(), 15.0 / 60.0))) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret92.limit_range_margin(12.0);
        Blocks::set_breach(item_turret92);

        let item_turret99 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("diffuse");
        item_turret99.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 50)]);
        let basic_bullet_type100 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(8.0, 41.0);
        basic_bullet_type100.knockback.set(4.0);
        basic_bullet_type100.width.set(25.0);
        basic_bullet_type100.hit_size.set(7.0);
        basic_bullet_type100.height.set(20.0);
        basic_bullet_type100.shoot_effect.set(crate::content::fx::Fx::shoot_big_color().this());
        basic_bullet_type100.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_square_sparse().this());
        basic_bullet_type100.ammo_multiplier.set(1.0);
        basic_bullet_type100.trail_color.set(arc_core::graphics::color::Color::value_of("ea8878"));
        basic_bullet_type100.back_color.set(arc_core::graphics::color::Color::value_of("ea8878"));
        basic_bullet_type100.hit_color.set(arc_core::graphics::color::Color::value_of("ea8878"));
        basic_bullet_type100.front_color.set(crate::graphics::pal::Pal::redLight);
        basic_bullet_type100.trail_width.set(6.0);
        basic_bullet_type100.trail_length.set(3);
        basic_bullet_type100.despawn_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        basic_bullet_type100.hit_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        basic_bullet_type100.building_damage_multiplier.set(0.2);
        let basic_bullet_type101 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(8.0, 90.0);
        basic_bullet_type101.knockback.set(3.0);
        basic_bullet_type101.width.set(25.0);
        basic_bullet_type101.hit_size.set(7.0);
        basic_bullet_type101.height.set(20.0);
        basic_bullet_type101.shoot_effect.set(crate::content::fx::Fx::shoot_big_color().this());
        basic_bullet_type101.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_square_sparse().this());
        basic_bullet_type101.ammo_multiplier.set(2.0);
        basic_bullet_type101.trail_color.set(arc_core::graphics::color::Color::value_of("a0b380"));
        basic_bullet_type101.back_color.set(arc_core::graphics::color::Color::value_of("a0b380"));
        basic_bullet_type101.hit_color.set(arc_core::graphics::color::Color::value_of("a0b380"));
        basic_bullet_type101.front_color.set(arc_core::graphics::color::Color::value_of("e4ffd6"));
        basic_bullet_type101.trail_width.set(6.0);
        basic_bullet_type101.trail_length.set(3);
        basic_bullet_type101.despawn_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        basic_bullet_type101.hit_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        basic_bullet_type101.building_damage_multiplier.set(0.2);
        let basic_bullet_type102 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(8.0, 35.0);
        basic_bullet_type102.knockback.set(3.0);
        basic_bullet_type102.width.set(25.0);
        basic_bullet_type102.hit_size.set(7.0);
        basic_bullet_type102.height.set(20.0);
        basic_bullet_type102.homing_power.set(0.045);
        basic_bullet_type102.shoot_effect.set(crate::content::fx::Fx::shoot_big_color().this());
        basic_bullet_type102.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_square_sparse().this());
        basic_bullet_type102.ammo_multiplier.set(1.0);
        basic_bullet_type102.trail_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type102.back_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type102.hit_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type102.front_color.set(arc_core::graphics::color::Color::value_of("dae1ee"));
        basic_bullet_type102.trail_width.set(6.0);
        basic_bullet_type102.trail_length.set(6);
        basic_bullet_type102.despawn_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        basic_bullet_type102.hit_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        basic_bullet_type102.building_damage_multiplier.set(0.2);
        item_turret99.ammo(vec![(crate::content::items::Items::graphite(), basic_bullet_type100 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::oxide(), basic_bullet_type101 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::silicon(), basic_bullet_type102 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let shoot_spread103 = crate::entities::pattern::shoot_spread::ShootSpread::new_shots_spread(15, 4.0);
        item_turret99.shoot.set(shoot_spread103);
        item_turret99.coolant_multiplier.set(15.0);
        item_turret99.inaccuracy.set(0.2);
        item_turret99.velocity_rnd.set(0.17);
        item_turret99.shake.set(1.0);
        item_turret99.ammo_per_shot.set(3);
        item_turret99.max_ammo.set(30);
        item_turret99.consume_ammo_once.set(true);
        item_turret99.target_under_blocks.set(false);
        *item_turret99.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootDiffuse();
        let draw_turret104 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let region_part105 = crate::entities::part::region_part::RegionPart::new_region("-front");
        *region_part105.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part105.move_rot.set(-10.0);
        region_part105.mirror.set(true);
        region_part105.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil(), 0.0, -3.0, -5.0));
        region_part105.heat_color.set(arc_core::graphics::color::Color::red);
        draw_turret104.parts.borrow_mut().push(region_part105 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        item_turret99.drawer.set(draw_turret104);
        item_turret99.shoot_y.set(5.0);
        item_turret99.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        item_turret99.size.set(3);
        item_turret99.env_enabled.set(item_turret99.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret99.reload.set(30.0);
        item_turret99.recoil.set(2.0);
        item_turret99.range.set(125.0);
        item_turret99.shoot_cone.set(40.0);
        item_turret99.scaled_health.set(210.0);
        item_turret99.rotate_speed.set(3.0);
        item_turret99.coolant.set(Some(item_turret99.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_liquid::ConsumeLiquid::new(crate::content::liquids::Liquids::water(), 15.0 / 60.0))) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret99.limit_range_margin(25.0);
        Blocks::set_diffuse(item_turret99);

        let continuous_liquid_turret106 = crate::world::blocks::defense::turrets::continuous_liquid_turret::ContinuousLiquidTurret::new("sublimate");
        continuous_liquid_turret106.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 400)]);
        let draw_turret107 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let mut heatc = arc_core::graphics::color::Color::value_of("fa2859");
        continuous_liquid_turret106.heat_color.set(heatc);
        let region_part108 = crate::entities::part::region_part::RegionPart::new_region("-back");
        *region_part108.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part108.mirror.set(true);
        region_part108.move_rot.set(40.0);
        region_part108.x.set(22.0 / 4.0);
        region_part108.y.set(-1.0 / 4.0);
        region_part108.move_y.set(6.0 / 4.0);
        region_part108.under.set(true);
        region_part108.heat_color.set(heatc);
        let region_part109 = crate::entities::part::region_part::RegionPart::new_region("-front");
        *region_part109.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part109.mirror.set(true);
        region_part109.move_rot.set(40.0);
        region_part109.x.set(20.0 / 4.0);
        region_part109.y.set(17.0 / 4.0);
        region_part109.move_x.set(1.0);
        region_part109.move_y.set(1.0);
        region_part109.under.set(true);
        region_part109.heat_color.set(heatc);
        let region_part110 = crate::entities::part::region_part::RegionPart::new_region("-nozzle");
        *region_part110.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part110.mirror.set(true);
        region_part110.move_x.set(8.0 / 4.0);
        region_part110.heat_color.set(arc_core::graphics::color::Color::value_of("f03b0e"));
        draw_turret107.parts.borrow_mut().push(region_part108); draw_turret107.parts.borrow_mut().push(region_part109); draw_turret107.parts.borrow_mut().push(region_part110);
        continuous_liquid_turret106.drawer.set(draw_turret107);
        continuous_liquid_turret106.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        continuous_liquid_turret106.liquid_capacity.set(50.0);
        continuous_liquid_turret106.liquid_consumed.set(18.0 / 60.0);
        continuous_liquid_turret106.target_interval.set(5.0);
        continuous_liquid_turret106.new_target_interval.set(30.0);
        continuous_liquid_turret106.target_under_blocks.set(false);
        continuous_liquid_turret106.shoot_y.set(8.0);
        continuous_liquid_turret106.range.set(130.0);
        let mut r = continuous_liquid_turret106.range.get();
        *continuous_liquid_turret106.loop_sound.borrow_mut() = crate::gen_::Sounds::shootSublimate();
        *continuous_liquid_turret106.shoot_sound.borrow_mut() = crate::gen_::Sounds::none();
        continuous_liquid_turret106.loop_sound_volume.set(1.0);
        let continuous_flame_bullet_type111 = crate::entities::bullet::continuous_flame_bullet_type::ContinuousFlameBulletType::new();
        continuous_flame_bullet_type111.damage.set(60.0);
        continuous_flame_bullet_type111.length.set(r);
        continuous_flame_bullet_type111.ammo_multiplier.set(1.2);
        continuous_flame_bullet_type111.knockback.set(1.0);
        continuous_flame_bullet_type111.pierce_cap.set(2);
        continuous_flame_bullet_type111.building_damage_multiplier.set(0.3);
        continuous_flame_bullet_type111.timescale_damage.set(true);
        *continuous_flame_bullet_type111.colors.borrow_mut() = vec![{ let mut c = arc_core::graphics::color::Color::value_of("eb7abe"); c.set_a(0.55); c }, { let mut c = arc_core::graphics::color::Color::value_of("e189f5"); c.set_a(0.7); c }, { let mut c = arc_core::graphics::color::Color::value_of("907ef7"); c.set_a(0.8); c }, arc_core::graphics::color::Color::value_of("91a4ff"), arc_core::graphics::color::Color::white];
        let continuous_flame_bullet_type112 = crate::entities::bullet::continuous_flame_bullet_type::ContinuousFlameBulletType::new();
        continuous_flame_bullet_type112.damage.set(130.0);
        continuous_flame_bullet_type112.range_change.set(70.0);
        continuous_flame_bullet_type112.length.set(r + continuous_flame_bullet_type112.range_change.get());
        continuous_flame_bullet_type112.knockback.set(2.0);
        continuous_flame_bullet_type112.pierce_cap.set(3);
        continuous_flame_bullet_type112.building_damage_multiplier.set(0.3);
        continuous_flame_bullet_type112.timescale_damage.set(true);
        *continuous_flame_bullet_type112.colors.borrow_mut() = vec![{ let mut c = arc_core::graphics::color::Color::value_of("465ab8"); c.set_a(0.55); c }, { let mut c = arc_core::graphics::color::Color::value_of("66a6d2"); c.set_a(0.7); c }, { let mut c = arc_core::graphics::color::Color::value_of("89e8b6"); c.set_a(0.8); c }, arc_core::graphics::color::Color::value_of("cafcbe"), arc_core::graphics::color::Color::white];
        continuous_flame_bullet_type112.flare_color.set(arc_core::graphics::color::Color::value_of("89e8b6"));
        continuous_flame_bullet_type112.hit_color.set(continuous_flame_bullet_type112.flare_color.get());
        continuous_flame_bullet_type112.light_color.set(continuous_flame_bullet_type112.flare_color.get());
        continuous_liquid_turret106.ammo(vec![(crate::content::liquids::Liquids::ozone(), continuous_flame_bullet_type111 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::liquids::Liquids::cyanogen(), continuous_flame_bullet_type112 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        continuous_liquid_turret106.scaled_health.set(210.0);
        continuous_liquid_turret106.size.set(3);
        *continuous_liquid_turret106.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 400), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 400), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 800)]);
        Blocks::set_sublimate(continuous_liquid_turret106);

        let item_turret113 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("titan");
        item_turret113.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 400)]);
        let artillery_bullet_type114 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage_bullet_sprite(2.5, 350.0, "shell");
        let multi_effect115 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::titan_explosion().this(), crate::content::fx::Fx::titan_smoke().this()]);
        artillery_bullet_type114.hit_effect.set(multi_effect115);
        artillery_bullet_type114.despawn_effect.set(crate::content::fx::Fx::none().this());
        artillery_bullet_type114.knockback.set(2.0);
        artillery_bullet_type114.lifetime.set(140.0);
        artillery_bullet_type114.height.set(19.0);
        artillery_bullet_type114.width.set(17.0);
        artillery_bullet_type114.splash_damage_radius.set(65.0);
        artillery_bullet_type114.splash_damage.set(350.0);
        artillery_bullet_type114.scaled_splash_damage.set(true);
        artillery_bullet_type114.trail_color.set({ let mut c = arc_core::graphics::color::Color::value_of("ea8878"); c.lerp(&crate::graphics::pal::Pal::redLight, 0.5); c });
        artillery_bullet_type114.hit_color.set({ let mut c = arc_core::graphics::color::Color::value_of("ea8878"); c.lerp(&crate::graphics::pal::Pal::redLight, 0.5); c });
        artillery_bullet_type114.back_color.set({ let mut c = arc_core::graphics::color::Color::value_of("ea8878"); c.lerp(&crate::graphics::pal::Pal::redLight, 0.5); c });
        artillery_bullet_type114.front_color.set(arc_core::graphics::color::Color::white);
        artillery_bullet_type114.ammo_multiplier.set(1.0);
        *artillery_bullet_type114.hit_sound.borrow_mut() = crate::gen_::Sounds::explosionTitan();
        artillery_bullet_type114.status.set(crate::content::status_effects::StatusEffects::blasted_opt());
        artillery_bullet_type114.trail_length.set(32);
        artillery_bullet_type114.trail_width.set(3.35);
        artillery_bullet_type114.trail_sin_scl.set(2.5);
        artillery_bullet_type114.trail_sin_mag.set(0.5);
        artillery_bullet_type114.trail_effect.set(crate::content::fx::Fx::none().this());
        artillery_bullet_type114.despawn_shake.set(7.0);
        artillery_bullet_type114.shoot_effect.set(crate::content::fx::Fx::shoot_titan().this());
        artillery_bullet_type114.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_titan().this());
        artillery_bullet_type114.trail_interp.set(Box::leak(Box::new(arc_core::math::interp::InterpFn(|v: f32| arc_core::math::mathf::java_fmax(arc_core::math::mathf::Mathf::slope(v), 0.8)))) as &'static dyn arc_core::math::interp::Interp);
        artillery_bullet_type114.shrink_x.set(0.2);
        artillery_bullet_type114.shrink_y.set(0.1);
        artillery_bullet_type114.building_damage_multiplier.set(0.3);
        *artillery_bullet_type114.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::grouped_default();
        let artillery_bullet_type116 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage_bullet_sprite(3.25, 700.0, "shell");
        let multi_effect117 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::titan_explosion_small().this(), crate::content::fx::Fx::titan_smoke_small().this()]);
        artillery_bullet_type116.hit_effect.set(multi_effect117);
        artillery_bullet_type116.despawn_effect.set(crate::content::fx::Fx::none().this());
        artillery_bullet_type116.knockback.set(3.0);
        artillery_bullet_type116.lifetime.set(140.0);
        artillery_bullet_type116.height.set(28.0);
        artillery_bullet_type116.width.set(15.0);
        artillery_bullet_type116.splash_damage_radius.set(36.0);
        artillery_bullet_type116.splash_damage.set(750.0);
        artillery_bullet_type116.range_change.set(10.0 * 8.0);
        artillery_bullet_type116.reload_multiplier.set(0.8);
        artillery_bullet_type116.scaled_splash_damage.set(true);
        artillery_bullet_type116.trail_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        artillery_bullet_type116.hit_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        artillery_bullet_type116.back_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        artillery_bullet_type116.front_color.set(arc_core::graphics::color::Color::white);
        artillery_bullet_type116.ammo_multiplier.set(1.0);
        *artillery_bullet_type116.hit_sound.borrow_mut() = crate::gen_::Sounds::explosionTitan();
        artillery_bullet_type116.status.set(crate::content::status_effects::StatusEffects::blasted_opt());
        artillery_bullet_type116.trail_length.set(32);
        artillery_bullet_type116.trail_width.set(3.35);
        artillery_bullet_type116.trail_sin_scl.set(2.5);
        artillery_bullet_type116.trail_sin_mag.set(0.5);
        artillery_bullet_type116.trail_effect.set(crate::content::fx::Fx::disperse_trail().this());
        artillery_bullet_type116.trail_interval.set(2.0);
        artillery_bullet_type116.despawn_shake.set(7.0);
        artillery_bullet_type116.shoot_effect.set(crate::content::fx::Fx::shoot_titan().this());
        artillery_bullet_type116.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_titan().this());
        artillery_bullet_type116.trail_rotation.set(true);
        artillery_bullet_type116.trail_interp.set(Box::leak(Box::new(arc_core::math::interp::InterpFn(|v: f32| arc_core::math::mathf::java_fmax(arc_core::math::mathf::Mathf::slope(v), 0.8)))) as &'static dyn arc_core::math::interp::Interp);
        artillery_bullet_type116.shrink_x.set(0.2);
        artillery_bullet_type116.shrink_y.set(0.1);
        artillery_bullet_type116.building_damage_multiplier.set(0.2);
        artillery_bullet_type116.frag_life_min.set(1.5);
        *artillery_bullet_type116.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::strongest();
        artillery_bullet_type116.frag_bullets.set(12);
        let artillery_bullet_type118 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage_bullet_sprite(0.5, 50.0, "shell");
        let wave_effect119 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect119.lifetime.set(8.0);
        wave_effect119.stroke_from.set(1.0);
        wave_effect119.size_to.set(8.0);
        let multi_effect120 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::titan_explosion_frag().this(), crate::content::fx::Fx::titan_light_small().this(), wave_effect119 as &'static dyn crate::entities::effect_class::EffectT]);
        artillery_bullet_type118.hit_effect.set(multi_effect120);
        artillery_bullet_type118.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        artillery_bullet_type118.width.set(8.0);
        artillery_bullet_type118.height.set(12.0);
        artillery_bullet_type118.lifetime.set(50.0);
        artillery_bullet_type118.knockback.set(0.5);
        artillery_bullet_type118.splash_damage_radius.set(22.0);
        artillery_bullet_type118.splash_damage.set(50.0);
        artillery_bullet_type118.scaled_splash_damage.set(true);
        artillery_bullet_type118.pierce_armor.set(true);
        artillery_bullet_type118.hit_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        artillery_bullet_type118.front_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        artillery_bullet_type118.back_color.set(arc_core::graphics::color::Color::value_of("ab8ec5"));
        artillery_bullet_type118.front_color.set(arc_core::graphics::color::Color::white);
        artillery_bullet_type118.building_damage_multiplier.set(0.25);
        artillery_bullet_type118.shrink_y.set(0.3);
        artillery_bullet_type116.frag_bullet.set(Some(artillery_bullet_type118 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        let artillery_bullet_type121 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage_bullet_sprite(2.5, 300.0, "shell");
        let multi_effect122 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::titan_explosion_large().this(), crate::content::fx::Fx::titan_smoke_large().this(), crate::content::fx::Fx::smoke_aoe_cloud().this()]);
        artillery_bullet_type121.hit_effect.set(multi_effect122);
        artillery_bullet_type121.despawn_effect.set(crate::content::fx::Fx::none().this());
        artillery_bullet_type121.knockback.set(2.0);
        artillery_bullet_type121.lifetime.set(190.0);
        artillery_bullet_type121.height.set(19.0);
        artillery_bullet_type121.width.set(17.0);
        artillery_bullet_type121.reload_multiplier.set(0.7);
        artillery_bullet_type121.splash_damage_radius.set(110.0);
        artillery_bullet_type121.range_change.set(8.0);
        artillery_bullet_type121.splash_damage.set(180.0);
        artillery_bullet_type121.scaled_splash_damage.set(true);
        artillery_bullet_type121.trail_color.set(arc_core::graphics::color::Color::value_of("a0b380"));
        artillery_bullet_type121.back_color.set(arc_core::graphics::color::Color::value_of("a0b380"));
        artillery_bullet_type121.hit_color.set(arc_core::graphics::color::Color::value_of("a0b380"));
        artillery_bullet_type121.front_color.set(arc_core::graphics::color::Color::value_of("e4ffd6"));
        artillery_bullet_type121.ammo_multiplier.set(1.0);
        *artillery_bullet_type121.hit_sound.borrow_mut() = crate::gen_::Sounds::explosionTitan();
        artillery_bullet_type121.trail_length.set(32);
        artillery_bullet_type121.trail_width.set(3.35);
        artillery_bullet_type121.trail_sin_scl.set(2.5);
        artillery_bullet_type121.trail_sin_mag.set(0.5);
        artillery_bullet_type121.trail_effect.set(crate::content::fx::Fx::vapor().this());
        artillery_bullet_type121.trail_interval.set(3.0);
        artillery_bullet_type121.despawn_shake.set(7.0);
        artillery_bullet_type121.shoot_effect.set(crate::content::fx::Fx::shoot_titan().this());
        artillery_bullet_type121.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_titan().this());
        artillery_bullet_type121.trail_interp.set(Box::leak(Box::new(arc_core::math::interp::InterpFn(|v: f32| arc_core::math::mathf::java_fmax(arc_core::math::mathf::Mathf::slope(v), 0.8)))) as &'static dyn arc_core::math::interp::Interp);
        artillery_bullet_type121.shrink_x.set(0.2);
        artillery_bullet_type121.shrink_y.set(0.1);
        artillery_bullet_type121.building_damage_multiplier.set(0.25);
        artillery_bullet_type121.status.set(crate::content::status_effects::StatusEffects::corroded_opt());
        artillery_bullet_type121.status_duration.set(60.0 * 8.0);
        artillery_bullet_type121.frag_bullets.set(1);
        let empty_bullet_type123 = crate::entities::bullet::empty_bullet_type::EmptyBulletType::new();
        empty_bullet_type123.damage.set(0.0);
        empty_bullet_type123.lifetime.set(60.0 * 2.5);
        empty_bullet_type123.bullet_interval.set(20.0);
        empty_bullet_type123.despawn_effect.set(crate::content::fx::Fx::none().this());
        empty_bullet_type123.hit_effect.set(crate::content::fx::Fx::none().this());
        let empty_bullet_type124 = crate::entities::bullet::empty_bullet_type::EmptyBulletType::new();
        empty_bullet_type124.splash_damage.set(15.0);
        empty_bullet_type124.collides_ground.set(true);
        empty_bullet_type124.collides_air.set(false);
        empty_bullet_type124.collides.set(false);
        empty_bullet_type124.despawn_effect.set(crate::content::fx::Fx::none().this());
        empty_bullet_type124.hit_effect.set(crate::content::fx::Fx::none().this());
        empty_bullet_type124.pierce.set(true);
        empty_bullet_type124.instant_disappear.set(true);
        empty_bullet_type124.splash_damage_radius.set(90.0);
        empty_bullet_type124.building_damage_multiplier.set(0.0);
        empty_bullet_type123.interval_bullet.set(Some(empty_bullet_type124 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        artillery_bullet_type121.frag_bullet.set(Some(empty_bullet_type123 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        *artillery_bullet_type121.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::grouped_default();
        item_turret113.ammo(vec![(crate::content::items::Items::thorium(), artillery_bullet_type114 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::carbide(), artillery_bullet_type116 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::oxide(), artillery_bullet_type121 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        *item_turret113.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootTank();
        item_turret113.ammo_per_shot.set(4);
        item_turret113.max_ammo.set(item_turret113.ammo_per_shot.get() * 3);
        item_turret113.target_air.set(false);
        item_turret113.shake.set(4.0);
        item_turret113.recoil.set(1.0);
        item_turret113.reload.set(60.0 * 2.3);
        item_turret113.shoot_y.set(7.0);
        item_turret113.rotate_speed.set(1.4);
        item_turret113.min_warmup.set(0.85);
        item_turret113.new_target_interval.set(40.0);
        item_turret113.shoot_warmup_speed.set(0.07);
        item_turret113.warmup_maintain_time.set(120.0);
        item_turret113.coolant.set(Some(item_turret113.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_liquid::ConsumeLiquid::new(crate::content::liquids::Liquids::water(), 30.0 / 60.0))) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret113.coolant_multiplier.set(3.75);
        let draw_turret125 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let region_part126 = crate::entities::part::region_part::RegionPart::new_region("-barrel");
        *region_part126.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil().curve_interp(&arc_core::math::interp::pow2In);
        region_part126.move_y.set(-5.0 * 4.0 / 3.0);
        region_part126.heat_color.set(arc_core::graphics::color::Color::value_of("f03b0e"));
        region_part126.mirror.set(false);
        let region_part127 = crate::entities::part::region_part::RegionPart::new_region("-side");
        *region_part127.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        *region_part127.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part127.mirror.set(true);
        region_part127.move_x.set(2.0 * 4.0 / 3.0);
        region_part127.move_y.set(-0.5);
        region_part127.move_rot.set(-40.0);
        region_part127.under.set(true);
        region_part127.heat_color.set(arc_core::graphics::color::Color::red);
        draw_turret125.parts.borrow_mut().push(region_part126); draw_turret125.parts.borrow_mut().push(region_part127);
        item_turret113.drawer.set(draw_turret125);
        item_turret113.shoot_warmup_speed.set(0.08);
        item_turret113.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        item_turret113.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 5.0 / 60.0);
        item_turret113.scaled_health.set(250.0);
        item_turret113.range.set(390.0);
        item_turret113.size.set(4);
        Blocks::set_titan(item_turret113);

        let item_turret128 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("disperse");
        item_turret128.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 350)]);
        let basic_bullet_type129 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new();
        basic_bullet_type129.damage.set(65.0);
        basic_bullet_type129.speed.set(8.5);
        basic_bullet_type129.height.set(16.0);
        basic_bullet_type129.width.set(16.0);
        basic_bullet_type129.shrink_y.set(0.3);
        *basic_bullet_type129.back_sprite.borrow_mut() = Some("large-bomb-back".to_string());
        *basic_bullet_type129.sprite.borrow_mut() = "mine-bullet".to_string();
        item_turret128.velocity_rnd.set(0.11);
        basic_bullet_type129.collides_ground.set(false);
        basic_bullet_type129.collides_tiles.set(false);
        basic_bullet_type129.shoot_effect.set(crate::content::fx::Fx::shoot_big2().this());
        basic_bullet_type129.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_disperse().this());
        basic_bullet_type129.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type129.hit_color.set(arc_core::graphics::color::Color::sky);
        basic_bullet_type129.trail_color.set(arc_core::graphics::color::Color::sky);
        basic_bullet_type129.back_color.set(arc_core::graphics::color::Color::sky);
        basic_bullet_type129.trail_chance.set(0.44);
        basic_bullet_type129.ammo_multiplier.set(3.0);
        basic_bullet_type129.lifetime.set(34.0);
        basic_bullet_type129.rotation_offset.set(90.0);
        basic_bullet_type129.trail_rotation.set(true);
        basic_bullet_type129.trail_effect.set(crate::content::fx::Fx::disperse_trail().this());
        basic_bullet_type129.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type129.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let basic_bullet_type130 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new();
        basic_bullet_type130.damage.set(90.0);
        basic_bullet_type130.reload_multiplier.set(0.85);
        basic_bullet_type130.range_change.set(-120.0);
        basic_bullet_type130.speed.set(9.5);
        basic_bullet_type130.height.set(16.0);
        basic_bullet_type130.width.set(16.0);
        basic_bullet_type130.pierce_cap.set(2);
        basic_bullet_type130.shrink_y.set(0.3);
        *basic_bullet_type130.back_sprite.borrow_mut() = Some("large-bomb-back".to_string());
        *basic_bullet_type130.sprite.borrow_mut() = "mine-bullet".to_string();
        item_turret128.velocity_rnd.set(0.5);
        basic_bullet_type130.collides_ground.set(false);
        basic_bullet_type130.collides_tiles.set(false);
        basic_bullet_type130.shoot_effect.set(crate::content::fx::Fx::shoot_big2().this());
        basic_bullet_type130.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_disperse().this());
        basic_bullet_type130.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type130.hit_color.set(arc_core::graphics::color::Color::value_of("e89dbd"));
        basic_bullet_type130.trail_color.set(arc_core::graphics::color::Color::value_of("e89dbd"));
        basic_bullet_type130.back_color.set(arc_core::graphics::color::Color::value_of("e89dbd"));
        basic_bullet_type130.trail_chance.set(0.44);
        basic_bullet_type130.ammo_multiplier.set(1.0);
        basic_bullet_type130.lifetime.set(34.0);
        basic_bullet_type130.extra_range_margin.set(32.0);
        basic_bullet_type130.rotation_offset.set(90.0);
        basic_bullet_type130.trail_rotation.set(true);
        basic_bullet_type130.trail_effect.set(crate::content::fx::Fx::disperse_trail().this());
        basic_bullet_type130.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type130.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let basic_bullet_type131 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new();
        basic_bullet_type131.damage.set(37.0);
        basic_bullet_type131.homing_power.set(0.045);
        basic_bullet_type131.speed.set(9.0);
        basic_bullet_type131.height.set(16.0);
        basic_bullet_type131.width.set(16.0);
        basic_bullet_type131.shrink_y.set(0.3);
        *basic_bullet_type131.back_sprite.borrow_mut() = Some("large-bomb-back".to_string());
        *basic_bullet_type131.sprite.borrow_mut() = "mine-bullet".to_string();
        item_turret128.velocity_rnd.set(0.11);
        basic_bullet_type131.collides_ground.set(false);
        basic_bullet_type131.collides_tiles.set(false);
        basic_bullet_type131.shoot_effect.set(crate::content::fx::Fx::shoot_big2().this());
        basic_bullet_type131.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_disperse().this());
        basic_bullet_type131.front_color.set(arc_core::graphics::color::Color::value_of("dae1ee"));
        basic_bullet_type131.hit_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type131.trail_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type131.back_color.set(crate::graphics::pal::Pal::siliconAmmoBack);
        basic_bullet_type131.ammo_multiplier.set(4.0);
        basic_bullet_type131.lifetime.set(34.0);
        basic_bullet_type131.rotation_offset.set(90.0);
        basic_bullet_type131.trail_length.set(7);
        basic_bullet_type131.extra_range_margin.set(32.0);
        basic_bullet_type131.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type131.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        let basic_bullet_type132 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new();
        basic_bullet_type132.reload_multiplier.set(0.75);
        basic_bullet_type132.damage.set(65.0);
        basic_bullet_type132.range_change.set(8.0 * 3.0);
        basic_bullet_type132.lightning.set(3);
        basic_bullet_type132.lightning_length.set(4);
        basic_bullet_type132.lightning_damage.set(18.0);
        basic_bullet_type132.lightning_length_rand.set(3);
        basic_bullet_type132.speed.set(6.0);
        basic_bullet_type132.height.set(16.0);
        basic_bullet_type132.width.set(16.0);
        basic_bullet_type132.shrink_y.set(0.3);
        *basic_bullet_type132.back_sprite.borrow_mut() = Some("large-bomb-back".to_string());
        *basic_bullet_type132.sprite.borrow_mut() = "mine-bullet".to_string();
        item_turret128.velocity_rnd.set(0.11);
        basic_bullet_type132.collides_ground.set(false);
        basic_bullet_type132.collides_tiles.set(false);
        basic_bullet_type132.shoot_effect.set(crate::content::fx::Fx::shoot_big2().this());
        basic_bullet_type132.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_disperse().this());
        basic_bullet_type132.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type132.hit_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type132.trail_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type132.back_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type132.trail_chance.set(0.44);
        basic_bullet_type132.ammo_multiplier.set(3.0);
        basic_bullet_type132.lifetime.set(34.0);
        basic_bullet_type132.rotation_offset.set(90.0);
        basic_bullet_type132.trail_rotation.set(true);
        basic_bullet_type132.trail_effect.set(crate::content::fx::Fx::disperse_trail().this());
        basic_bullet_type132.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type132.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type132.bullet_interval.set(4.0);
        let bullet_type133 = crate::entities::bullet::bullet_type::BulletType::new();
        bullet_type133.collides_ground.set(false);
        bullet_type133.collides_tiles.set(false);
        bullet_type133.lightning_length_rand.set(4);
        bullet_type133.lightning_length.set(2);
        bullet_type133.lightning_cone.set(30.0);
        bullet_type133.lightning_damage.set(20.0);
        bullet_type133.lightning.set(1);
        bullet_type133.collides.set(false);
        bullet_type133.hittable.set(false);
        bullet_type133.instant_disappear.set(true);
        bullet_type133.despawn_effect.set(crate::content::fx::Fx::none().this());
        bullet_type133.hit_effect.set(crate::content::fx::Fx::none().this());
        basic_bullet_type132.interval_bullet.set(Some(bullet_type133 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        item_turret128.ammo(vec![(crate::content::items::Items::tungsten(), basic_bullet_type129 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::thorium(), basic_bullet_type130 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::silicon(), basic_bullet_type131 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::surge_alloy(), basic_bullet_type132 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        item_turret128.reload.set(9.0);
        item_turret128.shoot_y.set(15.0);
        item_turret128.rotate_speed.set(5.0);
        item_turret128.shoot_cone.set(30.0);
        item_turret128.consume_ammo_once.set(true);
        *item_turret128.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootDisperse();
        let draw_turret134 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let region_part135 = crate::entities::part::region_part::RegionPart::new_region("-side");
        region_part135.mirror.set(true);
        region_part135.under.set(true);
        region_part135.move_x.set(1.75);
        region_part135.move_y.set(-0.5);
        let region_part136 = crate::entities::part::region_part::RegionPart::new_region("-mid");
        region_part136.under.set(true);
        region_part136.move_y.set(-1.5);
        *region_part136.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        *region_part136.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil().add(0.25).min(crate::entities::part::draw_part::PartProgress::warmup());
        region_part136.heat_color.set({ let mut c = arc_core::graphics::color::Color::sky; c.set_a(0.9); c });
        let region_part137 = crate::entities::part::region_part::RegionPart::new_region("-blade");
        *region_part137.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part137.heat_color.set({ let mut c = arc_core::graphics::color::Color::sky; c.set_a(0.9); c });
        region_part137.mirror.set(true);
        region_part137.under.set(true);
        region_part137.move_y.set(1.0);
        region_part137.move_x.set(1.5);
        region_part137.move_rot.set(8.0);
        draw_turret134.parts.borrow_mut().push(region_part135 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret134.parts.borrow_mut().push(region_part136 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret134.parts.borrow_mut().push(region_part137 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        item_turret128.drawer.set(draw_turret134);
        let shoot_alternate138 = crate::entities::pattern::shoot_alternate::ShootAlternate::new();
        shoot_alternate138.spread.set(4.7);
        shoot_alternate138.shots.set(4);
        shoot_alternate138.barrels.set(4);
        item_turret128.shoot.set(shoot_alternate138);
        item_turret128.target_ground.set(false);
        item_turret128.inaccuracy.set(8.0);
        item_turret128.shoot_warmup_speed.set(0.08);
        item_turret128.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        item_turret128.scaled_health.set(280.0);
        item_turret128.range.set(310.0);
        item_turret128.size.set(4);
        item_turret128.coolant.set(Some(item_turret128.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_liquid::ConsumeLiquid::new(crate::content::liquids::Liquids::water(), 20.0 / 60.0))) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret128.coolant_multiplier.set(6.25);
        item_turret128.limit_range_margin(16.0);
        Blocks::set_disperse(item_turret128);

        let power_turret139 = crate::world::blocks::defense::turrets::power_turret::PowerTurret::new("afflict");
        power_turret139.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 40)]);
        power_turret139.build_cost_multiplier.set(1.0);
        let basic_bullet_type140 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new();
        let wave_effect141 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect141.color_to.set(crate::graphics::pal::Pal::surge);
        wave_effect141.size_to.set(26.0);
        wave_effect141.lifetime.set(14.0);
        wave_effect141.stroke_from.set(4.0);
        let multi_effect142 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::shoot_titan().this(), wave_effect141 as &'static dyn crate::entities::effect_class::EffectT]);
        basic_bullet_type140.shoot_effect.set(multi_effect142);
        basic_bullet_type140.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_titan().this());
        basic_bullet_type140.hit_color.set(crate::graphics::pal::Pal::surge);
        *basic_bullet_type140.sprite.borrow_mut() = "large-orb".to_string();
        basic_bullet_type140.trail_effect.set(crate::content::fx::Fx::missile_trail().this());
        basic_bullet_type140.trail_interval.set(3.0);
        basic_bullet_type140.trail_param.set(4.0);
        basic_bullet_type140.pierce_cap.set(2);
        basic_bullet_type140.building_damage_multiplier.set(0.5);
        basic_bullet_type140.frag_on_hit.set(false);
        basic_bullet_type140.speed.set(5.0);
        basic_bullet_type140.damage.set(180.0);
        basic_bullet_type140.lifetime.set(80.0);
        basic_bullet_type140.height.set(16.0);
        basic_bullet_type140.width.set(16.0);
        basic_bullet_type140.back_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type140.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type140.shrink_y.set(0.0);
        basic_bullet_type140.shrink_x.set(0.0);
        basic_bullet_type140.trail_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type140.trail_length.set(12);
        basic_bullet_type140.trail_width.set(2.2);
        let explosion_effect143 = crate::entities::effect::explosion_effect::ExplosionEffect::new();
        explosion_effect143.wave_color.set(crate::graphics::pal::Pal::surge);
        explosion_effect143.smoke_color.set(arc_core::graphics::color::Color::gray);
        explosion_effect143.spark_color.set(crate::graphics::pal::Pal::surge);
        explosion_effect143.wave_stroke.set(4.0);
        explosion_effect143.wave_rad.set(40.0);
        basic_bullet_type140.hit_effect.set(explosion_effect143);
        basic_bullet_type140.despawn_effect.set(explosion_effect143);
        *basic_bullet_type140.despawn_sound.borrow_mut() = crate::gen_::Sounds::explosionAfflict();
        *basic_bullet_type140.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootAfflict();
        let basic_bullet_type144 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(3.0, 35.0);
        basic_bullet_type144.width.set(9.0);
        basic_bullet_type144.hit_size.set(5.0);
        basic_bullet_type144.height.set(15.0);
        basic_bullet_type144.pierce_cap.set(3);
        basic_bullet_type144.lifetime.set(28.0);
        basic_bullet_type144.pierce_building.set(true);
        basic_bullet_type144.trail_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type144.back_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type144.hit_color.set(crate::graphics::pal::Pal::surge);
        basic_bullet_type144.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type144.trail_width.set(2.1);
        basic_bullet_type144.trail_length.set(5);
        let wave_effect145 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect145.color_to.set(crate::graphics::pal::Pal::surge);
        wave_effect145.color_from.set(crate::graphics::pal::Pal::surge);
        wave_effect145.size_to.set(4.0);
        wave_effect145.stroke_from.set(4.0);
        wave_effect145.lifetime.set(10.0);
        basic_bullet_type144.despawn_effect.set(wave_effect145);
        basic_bullet_type144.hit_effect.set(wave_effect145);
        basic_bullet_type144.building_damage_multiplier.set(0.3);
        basic_bullet_type144.homing_power.set(0.1);
        basic_bullet_type140.interval_bullet.set(Some(basic_bullet_type144 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        basic_bullet_type140.frag_bullet.set(Some(basic_bullet_type144 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        basic_bullet_type140.bullet_interval.set(3.0);
        basic_bullet_type140.interval_random_spread.set(20.0);
        basic_bullet_type140.interval_bullets.set(2);
        basic_bullet_type140.interval_angle.set(180.0);
        basic_bullet_type140.interval_spread.set(300.0);
        basic_bullet_type140.frag_bullets.set(20);
        basic_bullet_type140.frag_velocity_min.set(0.5);
        basic_bullet_type140.frag_velocity_max.set(1.2);
        basic_bullet_type140.frag_life_min.set(0.5);
        power_turret139.shoot_type.set(Some(basic_bullet_type140 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        let draw_turret146 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let region_part147 = crate::entities::part::region_part::RegionPart::new_region("-blade");
        *region_part147.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        region_part147.heat_color.set(arc_core::graphics::color::Color::value_of("ff6214"));
        region_part147.mirror.set(true);
        region_part147.under.set(true);
        region_part147.move_x.set(2.0);
        region_part147.move_y.set(-1.0);
        region_part147.move_rot.set(-7.0);
        let region_part148 = crate::entities::part::region_part::RegionPart::new_region("-blade-glow");
        *region_part148.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        *region_part148.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part148.heat_color.set(arc_core::graphics::color::Color::value_of("ff6214"));
        region_part148.draw_region.set(false);
        region_part148.mirror.set(true);
        region_part148.under.set(true);
        region_part148.move_x.set(2.0);
        region_part148.move_y.set(-1.0);
        region_part148.move_rot.set(-7.0);
        draw_turret146.parts.borrow_mut().push(region_part147 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret146.parts.borrow_mut().push(region_part148 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        power_turret139.drawer.set(draw_turret146);
        power_turret139.consume_power(5.0);
        power_turret139.heat_requirement.set(20.0);
        power_turret139.max_heat_efficiency.set(1.0);
        power_turret139.new_target_interval.set(40.0);
        power_turret139.inaccuracy.set(1.0);
        power_turret139.shake.set(2.0);
        power_turret139.shoot_y.set(4.0);
        power_turret139.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        power_turret139.size.set(4);
        power_turret139.env_enabled.set(power_turret139.env_enabled.get() | crate::world::meta::env::Env::space);
        power_turret139.reload.set(50.0);
        power_turret139.cooldown_time.set(100.0);
        power_turret139.recoil.set(3.0);
        power_turret139.range.set(368.0);
        power_turret139.shoot_cone.set(20.0);
        power_turret139.scaled_health.set(220.0);
        power_turret139.rotate_speed.set(1.5);
        power_turret139.research_cost_multiplier.set(0.04);
        power_turret139.build_cost_multiplier.set(1.5);
        power_turret139.limit_range(-55.0);
        Blocks::set_afflict(power_turret139);

        let continuous_turret149 = crate::world::blocks::defense::turrets::continuous_turret::ContinuousTurret::new("lustre");
        continuous_turret149.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 90)]);
        let point_laser_bullet_type150 = crate::entities::bullet::point_laser_bullet_type::PointLaserBulletType::new();
        point_laser_bullet_type150.damage.set(210.0);
        point_laser_bullet_type150.building_damage_multiplier.set(0.3);
        point_laser_bullet_type150.hit_color.set(arc_core::graphics::color::Color::value_of("fda981"));
        continuous_turret149.shoot_type.set(Some(point_laser_bullet_type150 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        let draw_turret151 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let mut heatp = crate::entities::part::draw_part::PartProgress::warmup().blend(crate::entities::part::draw_part::PartProgress::of(move |p: &crate::entities::part::draw_part::PartParams| arc_core::math::mathf::Mathf::absin_time(2.0, 1.0) * p.warmup), 0.2);
        let region_part152 = crate::entities::part::region_part::RegionPart::new_region("-blade");
        *region_part152.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        *region_part152.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part152.heat_color.set(arc_core::graphics::color::Color::value_of("ff6214"));
        region_part152.mirror.set(true);
        region_part152.under.set(true);
        region_part152.move_x.set(2.0);
        region_part152.move_rot.set(-7.0);
        region_part152.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::warmup(), 0.0, -2.0, 3.0));
        let region_part153 = crate::entities::part::region_part::RegionPart::new_region("-inner");
        *region_part153.heat_progress.borrow_mut() = heatp.clone();
        *region_part153.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part153.heat_color.set(arc_core::graphics::color::Color::value_of("ff6214"));
        region_part153.mirror.set(true);
        region_part153.under.set(false);
        region_part153.move_x.set(2.0);
        region_part153.move_y.set(-8.0);
        let region_part154 = crate::entities::part::region_part::RegionPart::new_region("-mid");
        *region_part154.heat_progress.borrow_mut() = heatp.clone();
        *region_part154.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part154.heat_color.set(arc_core::graphics::color::Color::value_of("ff6214"));
        region_part154.move_y.set(-8.0);
        region_part154.mirror.set(false);
        region_part154.under.set(true);
        draw_turret151.parts.borrow_mut().push(region_part152 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret151.parts.borrow_mut().push(region_part153 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret151.parts.borrow_mut().push(region_part154 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        continuous_turret149.drawer.set(draw_turret151);
        continuous_turret149.scale_damage_efficiency.set(true);
        *continuous_turret149.shoot_sound.borrow_mut() = crate::gen_::Sounds::none();
        continuous_turret149.loop_sound_volume.set(1.0);
        *continuous_turret149.loop_sound.borrow_mut() = crate::gen_::Sounds::beamLustre();
        continuous_turret149.shoot_warmup_speed.set(0.08);
        continuous_turret149.shoot_cone.set(360.0);
        continuous_turret149.aim_change_speed.set(0.9);
        continuous_turret149.rotate_speed.set(0.9);
        continuous_turret149.shoot_y.set(0.5);
        continuous_turret149.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        continuous_turret149.size.set(4);
        continuous_turret149.env_enabled.set(continuous_turret149.env_enabled.get() | crate::world::meta::env::Env::space);
        continuous_turret149.range.set(250.0);
        continuous_turret149.scaled_health.set(210.0);
        *continuous_turret149.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::strongest();
        continuous_turret149.consume_liquid(crate::content::liquids::Liquids::nitrogen(), 6.0 / 60.0);
        continuous_turret149.consume_power(200.0 / 60.0);
        Blocks::set_lustre(continuous_turret149);

        let item_turret155 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("scathe");
        item_turret155.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 450), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 400), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 200)]);
        item_turret155.predict_target.set(false);
        let bullet_type156 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(0.0, 0.0);
        bullet_type156.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        bullet_type156.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_missile_color().this());
        bullet_type156.hit_color.set(crate::graphics::pal::Pal::redLight);
        bullet_type156.ammo_multiplier.set(1.0);
        let missile_unit_type157 = crate::type_::unit::missile_unit_type::MissileUnitType::new("scathe-missile");
        missile_unit_type157.speed.set(4.6);
        missile_unit_type157.max_range.set(6.0);
        missile_unit_type157.lifetime.set(60.0 * 5.5);
        missile_unit_type157.hit_size.set(10.0);
        missile_unit_type157.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        missile_unit_type157.trail_color.set(Some(crate::graphics::pal::Pal::redLight));
        missile_unit_type157.engine_color.set(Some(crate::graphics::pal::Pal::redLight));
        missile_unit_type157.engine_layer.set(crate::graphics::layer::Layer::effect);
        missile_unit_type157.engine_size.set(3.1);
        missile_unit_type157.engine_offset.set(10.0);
        missile_unit_type157.rotate_speed.set(0.25);
        missile_unit_type157.trail_length.set(18);
        missile_unit_type157.missile_accel_time.set(50.0);
        missile_unit_type157.low_altitude.set(true);
        *missile_unit_type157.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMissileTrail();
        missile_unit_type157.loop_sound_volume.set(0.6);
        *missile_unit_type157.death_sound.borrow_mut() = crate::gen_::Sounds::explosionMissile();
        missile_unit_type157.target_air.set(false);
        missile_unit_type157.target_under_blocks.set(false);
        missile_unit_type157.fog_radius.set(6.0);
        missile_unit_type157.health.set(240.0);
        let weapon158 = crate::type_::weapon::Weapon::new();
        weapon158.shoot_cone.set(360.0);
        weapon158.mirror.set(false);
        weapon158.reload.set(1.0);
        missile_unit_type157.death_explosion_effect.set(crate::content::fx::Fx::massive_explosion().this());
        weapon158.shoot_on_death.set(true);
        weapon158.shake.set(10.0);
        let explosion_bullet_type159 = crate::entities::bullet::explosion_bullet_type::ExplosionBulletType::new_splash_damage_splash_damage_radius(1000.0, 65.0);
        explosion_bullet_type159.hit_color.set(crate::graphics::pal::Pal::redLight);
        let wave_effect160 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect160.lifetime.set(10.0);
        wave_effect160.stroke_from.set(4.0);
        wave_effect160.size_to.set(130.0);
        let multi_effect161 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::massive_explosion().this(), crate::content::fx::Fx::scathe_explosion().this(), crate::content::fx::Fx::scathe_light().this(), wave_effect160 as &'static dyn crate::entities::effect_class::EffectT]);
        explosion_bullet_type159.shoot_effect.set(multi_effect161);
        explosion_bullet_type159.collides_air.set(false);
        explosion_bullet_type159.building_damage_multiplier.set(0.1);
        explosion_bullet_type159.ammo_multiplier.set(1.0);
        explosion_bullet_type159.frag_life_min.set(0.1);
        explosion_bullet_type159.frag_bullets.set(7);
        let artillery_bullet_type162 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.4, 32.0);
        artillery_bullet_type162.building_damage_multiplier.set(0.1);
        artillery_bullet_type162.drag.set(0.02);
        artillery_bullet_type162.hit_effect.set(crate::content::fx::Fx::massive_explosion().this());
        artillery_bullet_type162.despawn_effect.set(crate::content::fx::Fx::scathe_slash().this());
        artillery_bullet_type162.knockback.set(0.8);
        artillery_bullet_type162.lifetime.set(23.0);
        artillery_bullet_type162.height.set(18.0);
        artillery_bullet_type162.width.set(18.0);
        artillery_bullet_type162.collides_tiles.set(false);
        artillery_bullet_type162.splash_damage_radius.set(40.0);
        artillery_bullet_type162.splash_damage.set(100.0);
        artillery_bullet_type162.hit_color.set(crate::graphics::pal::Pal::redLight);
        artillery_bullet_type162.trail_color.set(crate::graphics::pal::Pal::redLight);
        artillery_bullet_type162.back_color.set(crate::graphics::pal::Pal::redLight);
        artillery_bullet_type162.front_color.set(arc_core::graphics::color::Color::white);
        artillery_bullet_type162.smoke_effect.set(crate::content::fx::Fx::shoot_big_smoke2().this());
        artillery_bullet_type162.despawn_shake.set(7.0);
        artillery_bullet_type162.light_radius.set(30.0);
        artillery_bullet_type162.light_color.set(crate::graphics::pal::Pal::redLight);
        artillery_bullet_type162.light_opacity.set(0.5);
        artillery_bullet_type162.trail_length.set(20);
        artillery_bullet_type162.trail_width.set(3.5);
        artillery_bullet_type162.trail_effect.set(crate::content::fx::Fx::none().this());
        explosion_bullet_type159.frag_bullet.set(Some(artillery_bullet_type162 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        weapon158.bullet.set(Some(explosion_bullet_type159 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        missile_unit_type157.weapons.borrow_mut().push(weapon158 as &'static dyn crate::type_::weapon::WeaponT);
        let move_effect_ability163 = crate::entities::abilities::move_effect_ability::MoveEffectAbility::new();
        move_effect_ability163.effect.set(crate::content::fx::Fx::missile_trail_smoke().this());
        move_effect_ability163.rotation.set(180.0);
        move_effect_ability163.y.set(-9.0);
        move_effect_ability163.color.set({ let mut c = { let mut c = arc_core::graphics::color::Color::grays(0.6); c.lerp(&crate::graphics::pal::Pal::redLight, 0.5); c }; c.set_a(0.4); c });
        move_effect_ability163.interval.set(7.0);
        missile_unit_type157.abilities.borrow_mut().push(move_effect_ability163 as &'static dyn crate::entities::abilities::ability::AbilityT);
        bullet_type156.spawn_unit.set(Some(missile_unit_type157 as &'static dyn crate::type_::unit_type::UnitTypeT));
        let bullet_type164 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(0.0, 0.0);
        bullet_type164.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        bullet_type164.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_missile_color().this());
        bullet_type164.hit_color.set(arc_core::graphics::color::Color::value_of("ffd37f"));
        bullet_type164.ammo_multiplier.set(5.0);
        bullet_type164.reload_multiplier.set(0.8);
        let missile_unit_type165 = crate::type_::unit::missile_unit_type::MissileUnitType::new("scathe-missile-phase");
        missile_unit_type165.speed.set(2.5);
        missile_unit_type165.max_range.set(6.0);
        missile_unit_type165.lifetime.set(60.0 * 9.77);
        missile_unit_type165.hit_size.set(10.0);
        missile_unit_type165.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        missile_unit_type165.trail_color.set(Some(arc_core::graphics::color::Color::value_of("ffd37f")));
        missile_unit_type165.engine_color.set(Some(arc_core::graphics::color::Color::value_of("ffd37f")));
        missile_unit_type165.engine_layer.set(crate::graphics::layer::Layer::effect);
        missile_unit_type165.engine_size.set(3.1);
        missile_unit_type165.engine_offset.set(10.0);
        missile_unit_type165.rotate_speed.set(0.2);
        missile_unit_type165.trail_length.set(18);
        missile_unit_type165.missile_accel_time.set(50.0);
        missile_unit_type165.low_altitude.set(true);
        *missile_unit_type165.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMissileTrail();
        missile_unit_type165.loop_sound_volume.set(0.6);
        *missile_unit_type165.death_sound.borrow_mut() = crate::gen_::Sounds::explosionMissile();
        missile_unit_type165.target_air.set(false);
        missile_unit_type165.target_under_blocks.set(false);
        let shape_part166 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part166.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::constant(1.0);
        shape_part166.color.set(crate::graphics::pal::Pal::accent);
        shape_part166.sides.set(6);
        shape_part166.radius.set(3.0);
        shape_part166.rotate_speed.set(3.0);
        shape_part166.hollow.set(true);
        shape_part166.layer.set(crate::graphics::layer::Layer::effect);
        shape_part166.y.set(1.8);
        missile_unit_type165.parts.borrow_mut().push(shape_part166 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        missile_unit_type165.fog_radius.set(6.0);
        missile_unit_type165.health.set(500.0);
        let weapon167 = crate::type_::weapon::Weapon::new();
        weapon167.shoot_cone.set(360.0);
        weapon167.mirror.set(false);
        weapon167.reload.set(1.0);
        missile_unit_type165.death_explosion_effect.set(crate::content::fx::Fx::massive_explosion().this());
        weapon167.shoot_on_death.set(true);
        weapon167.shake.set(10.0);
        let explosion_bullet_type168 = crate::entities::bullet::explosion_bullet_type::ExplosionBulletType::new_splash_damage_splash_damage_radius(320.0, 120.0);
        explosion_bullet_type168.reload_multiplier.set(0.8);
        explosion_bullet_type168.ammo_multiplier.set(5.0);
        explosion_bullet_type168.hit_color.set(missile_unit_type165.engine_color.get().expect("NullPointerException"));
        let wave_effect169 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect169.lifetime.set(10.0);
        wave_effect169.stroke_from.set(4.0);
        wave_effect169.size_to.set(130.0);
        let multi_effect170 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::massive_explosion().this(), crate::content::fx::Fx::scathe_explosion().this(), crate::content::fx::Fx::scathe_light().this(), wave_effect169 as &'static dyn crate::entities::effect_class::EffectT]);
        explosion_bullet_type168.shoot_effect.set(multi_effect170);
        explosion_bullet_type168.collides_air.set(false);
        explosion_bullet_type168.building_damage_multiplier.set(0.1);
        explosion_bullet_type168.frag_life_min.set(0.1);
        explosion_bullet_type168.frag_bullets.set(7);
        let artillery_bullet_type171 = crate::entities::bullet::artillery_bullet_type::ArtilleryBulletType::new_speed_damage(3.4, 32.0);
        artillery_bullet_type171.building_damage_multiplier.set(0.2);
        artillery_bullet_type171.drag.set(0.02);
        artillery_bullet_type171.hit_effect.set(crate::content::fx::Fx::massive_explosion().this());
        artillery_bullet_type171.despawn_effect.set(crate::content::fx::Fx::scathe_slash().this());
        artillery_bullet_type171.knockback.set(0.8);
        artillery_bullet_type171.lifetime.set(23.0);
        artillery_bullet_type171.height.set(18.0);
        artillery_bullet_type171.width.set(18.0);
        artillery_bullet_type171.collides_tiles.set(false);
        artillery_bullet_type171.splash_damage_radius.set(56.0);
        artillery_bullet_type171.splash_damage.set(120.0);
        artillery_bullet_type171.hit_color.set(missile_unit_type165.engine_color.get().expect("NullPointerException"));
        artillery_bullet_type171.trail_color.set(missile_unit_type165.engine_color.get().expect("NullPointerException"));
        artillery_bullet_type171.back_color.set(missile_unit_type165.engine_color.get().expect("NullPointerException"));
        artillery_bullet_type171.front_color.set(arc_core::graphics::color::Color::white);
        artillery_bullet_type171.smoke_effect.set(crate::content::fx::Fx::shoot_big_smoke2().this());
        artillery_bullet_type171.despawn_shake.set(7.0);
        artillery_bullet_type171.light_radius.set(30.0);
        artillery_bullet_type171.light_color.set(missile_unit_type165.engine_color.get().expect("NullPointerException"));
        artillery_bullet_type171.light_opacity.set(0.5);
        artillery_bullet_type171.trail_length.set(20);
        artillery_bullet_type171.trail_width.set(3.5);
        artillery_bullet_type171.trail_effect.set(crate::content::fx::Fx::none().this());
        explosion_bullet_type168.frag_bullet.set(Some(artillery_bullet_type171 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        weapon167.bullet.set(Some(explosion_bullet_type168 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        missile_unit_type165.weapons.borrow_mut().push(weapon167 as &'static dyn crate::type_::weapon::WeaponT);
        let move_effect_ability172 = crate::entities::abilities::move_effect_ability::MoveEffectAbility::new();
        move_effect_ability172.effect.set(crate::content::fx::Fx::missile_trail_smoke().this());
        move_effect_ability172.rotation.set(180.0);
        move_effect_ability172.y.set(-9.0);
        move_effect_ability172.color.set({ let mut c = { let mut c = arc_core::graphics::color::Color::grays(0.6); c.lerp(&crate::graphics::pal::Pal::redLight, 0.5); c }; c.set_a(0.4); c });
        move_effect_ability172.interval.set(15.0);
        missile_unit_type165.abilities.borrow_mut().push(move_effect_ability172 as &'static dyn crate::entities::abilities::ability::AbilityT);
        let force_field_ability173 = crate::entities::abilities::force_field_ability::ForceFieldAbility::new(120.0, 0.0, 3000.0, 999999999.0);
        missile_unit_type165.abilities.borrow_mut().push(force_field_ability173 as &'static dyn crate::entities::abilities::ability::AbilityT);
        bullet_type164.spawn_unit.set(Some(missile_unit_type165 as &'static dyn crate::type_::unit_type::UnitTypeT));
        let bullet_type174 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(0.0, 0.0);
        bullet_type174.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        bullet_type174.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_missile_color().this());
        bullet_type174.hit_color.set(arc_core::graphics::color::Color::value_of("f7e97e"));
        bullet_type174.ammo_multiplier.set(1.0);
        bullet_type174.reload_multiplier.set(0.9);
        let missile_unit_type175 = crate::type_::unit::missile_unit_type::MissileUnitType::new("scathe-missile-surge");
        missile_unit_type175.speed.set(4.4);
        missile_unit_type175.max_range.set(6.0);
        missile_unit_type175.lifetime.set(60.0 * 1.4);
        missile_unit_type175.hit_size.set(10.0);
        missile_unit_type175.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        missile_unit_type175.trail_color.set(Some(arc_core::graphics::color::Color::value_of("f7e97e")));
        missile_unit_type175.engine_color.set(Some(arc_core::graphics::color::Color::value_of("f7e97e")));
        missile_unit_type175.engine_layer.set(crate::graphics::layer::Layer::effect);
        missile_unit_type175.engine_size.set(3.1);
        missile_unit_type175.engine_offset.set(10.0);
        missile_unit_type175.rotate_speed.set(0.25);
        missile_unit_type175.trail_length.set(18);
        missile_unit_type175.missile_accel_time.set(30.0);
        missile_unit_type175.low_altitude.set(true);
        *missile_unit_type175.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMissileTrail();
        missile_unit_type175.loop_sound_volume.set(0.6);
        *missile_unit_type175.death_sound.borrow_mut() = crate::gen_::Sounds::explosionMissile();
        missile_unit_type175.target_air.set(false);
        missile_unit_type175.target_under_blocks.set(false);
        missile_unit_type175.fog_radius.set(6.0);
        missile_unit_type175.health.set(300.0);
        let weapon176 = crate::type_::weapon::Weapon::new();
        weapon176.shoot_cone.set(360.0);
        weapon176.rotate.set(true);
        weapon176.rotate_speed.set(0.0);
        weapon176.rotation_limit.set(0.0);
        weapon176.reload.set(1.0);
        missile_unit_type175.death_explosion_effect.set(crate::content::fx::Fx::massive_explosion().this());
        weapon176.shoot_on_death.set(true);
        weapon176.shake.set(10.0);
        let explosion_bullet_type177 = crate::entities::bullet::explosion_bullet_type::ExplosionBulletType::new_splash_damage_splash_damage_radius(1800.0, 40.0);
        explosion_bullet_type177.ammo_multiplier.set(1.0);
        explosion_bullet_type177.reload_multiplier.set(0.9);
        explosion_bullet_type177.lightning.set(10);
        explosion_bullet_type177.lightning_damage.set(45.0);
        explosion_bullet_type177.lightning_length.set(12);
        explosion_bullet_type177.hit_color.set(missile_unit_type175.engine_color.get().expect("NullPointerException"));
        let multi_effect178 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::massive_explosion().this(), crate::content::fx::Fx::scathe_explosion_small().this()]);
        explosion_bullet_type177.shoot_effect.set(multi_effect178);
        explosion_bullet_type177.collides_air.set(false);
        explosion_bullet_type177.building_damage_multiplier.set(0.1);
        explosion_bullet_type177.frag_life_min.set(0.1);
        explosion_bullet_type177.frag_bullets.set(5);
        explosion_bullet_type177.frag_random_spread.set(0.0);
        explosion_bullet_type177.frag_spread.set(20.0);
        let bullet_type179 = crate::entities::bullet::bullet_type::BulletType::new();
        bullet_type179.shoot_effect.set(crate::content::fx::Fx::shoot_big().this());
        bullet_type179.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_missile_color().this());
        bullet_type179.hit_color.set(missile_unit_type175.engine_color.get().expect("NullPointerException"));
        bullet_type179.ammo_multiplier.set(1.0);
        let missile_unit_type180 = crate::type_::unit::missile_unit_type::MissileUnitType::new("scathe-missile-surge-split");
        missile_unit_type180.speed.set(4.8);
        missile_unit_type180.max_range.set(6.0);
        missile_unit_type180.lifetime.set(60.0 * 3.7);
        missile_unit_type180.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        missile_unit_type180.trail_color.set(Some(arc_core::graphics::color::Color::value_of("f7e97e")));
        missile_unit_type180.engine_color.set(Some(arc_core::graphics::color::Color::value_of("f7e97e")));
        missile_unit_type180.engine_layer.set(crate::graphics::layer::Layer::effect);
        missile_unit_type180.engine_size.set(2.2);
        missile_unit_type180.engine_offset.set(8.0);
        missile_unit_type180.rotate_speed.set(1.4);
        missile_unit_type180.trail_length.set(12);
        missile_unit_type180.low_altitude.set(true);
        *missile_unit_type180.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMissileTrail();
        missile_unit_type180.loop_sound_volume.set(0.6);
        *missile_unit_type180.death_sound.borrow_mut() = crate::gen_::Sounds::explosionMissile();
        missile_unit_type180.target_air.set(false);
        missile_unit_type180.target_under_blocks.set(false);
        missile_unit_type180.fog_radius.set(6.0);
        missile_unit_type180.health.set(50.0);
        let weapon181 = crate::type_::weapon::Weapon::new();
        weapon181.shoot_cone.set(360.0);
        weapon181.mirror.set(false);
        weapon181.reload.set(1.0);
        missile_unit_type180.death_explosion_effect.set(crate::content::fx::Fx::massive_explosion().this());
        weapon181.shoot_on_death.set(true);
        weapon181.shake.set(10.0);
        let explosion_bullet_type182 = crate::entities::bullet::explosion_bullet_type::ExplosionBulletType::new_splash_damage_splash_damage_radius(180.0, 35.0);
        explosion_bullet_type182.lightning.set(4);
        explosion_bullet_type182.lightning_damage.set(25.0);
        explosion_bullet_type182.lightning_length.set(6);
        explosion_bullet_type182.hit_color.set(missile_unit_type180.engine_color.get().expect("NullPointerException"));
        let wave_effect183 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect183.lifetime.set(10.0);
        wave_effect183.stroke_from.set(4.0);
        wave_effect183.size_to.set(100.0);
        let multi_effect184 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::massive_explosion().this(), crate::content::fx::Fx::scathe_explosion_small().this(), crate::content::fx::Fx::scathe_light_small().this(), wave_effect183 as &'static dyn crate::entities::effect_class::EffectT]);
        explosion_bullet_type182.shoot_effect.set(multi_effect184);
        explosion_bullet_type182.collides_air.set(false);
        explosion_bullet_type182.building_damage_multiplier.set(0.1);
        weapon181.bullet.set(Some(explosion_bullet_type182 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        missile_unit_type180.weapons.borrow_mut().push(weapon181 as &'static dyn crate::type_::weapon::WeaponT);
        let move_effect_ability185 = crate::entities::abilities::move_effect_ability::MoveEffectAbility::new();
        move_effect_ability185.effect.set(crate::content::fx::Fx::missile_trail_smoke_small().this());
        move_effect_ability185.rotation.set(180.0);
        move_effect_ability185.y.set(-9.0);
        move_effect_ability185.color.set({ let mut c = { let mut c = arc_core::graphics::color::Color::grays(0.6); c.lerp(&arc_core::graphics::color::Color::value_of("f7e97e"), 0.5); c }; c.set_a(0.4); c });
        move_effect_ability185.interval.set(5.0);
        missile_unit_type180.abilities.borrow_mut().push(move_effect_ability185 as &'static dyn crate::entities::abilities::ability::AbilityT);
        bullet_type179.spawn_unit.set(Some(missile_unit_type180 as &'static dyn crate::type_::unit_type::UnitTypeT));
        explosion_bullet_type177.frag_bullet.set(Some(bullet_type179 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        weapon176.bullet.set(Some(explosion_bullet_type177 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        missile_unit_type175.weapons.borrow_mut().push(weapon176 as &'static dyn crate::type_::weapon::WeaponT);
        let move_effect_ability186 = crate::entities::abilities::move_effect_ability::MoveEffectAbility::new();
        move_effect_ability186.effect.set(crate::content::fx::Fx::missile_trail_smoke().this());
        move_effect_ability186.rotation.set(180.0);
        move_effect_ability186.y.set(-9.0);
        move_effect_ability186.color.set({ let mut c = { let mut c = arc_core::graphics::color::Color::grays(0.6); c.lerp(&arc_core::graphics::color::Color::value_of("f7e97e"), 0.5); c }; c.set_a(0.4); c });
        move_effect_ability186.interval.set(7.0);
        missile_unit_type175.abilities.borrow_mut().push(move_effect_ability186 as &'static dyn crate::entities::abilities::ability::AbilityT);
        bullet_type174.spawn_unit.set(Some(missile_unit_type175 as &'static dyn crate::type_::unit_type::UnitTypeT));
        item_turret155.ammo(vec![(crate::content::items::Items::carbide(), bullet_type156 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::phase_fabric(), bullet_type164 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT), (crate::content::items::Items::surge_alloy(), bullet_type174 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let draw_turret187 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let region_part188 = crate::entities::part::region_part::RegionPart::new_region("-blade");
        *region_part188.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        *region_part188.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part188.heat_color.set(arc_core::graphics::color::Color::red);
        region_part188.move_rot.set(-22.0);
        region_part188.move_x.set(0.0);
        region_part188.move_y.set(-5.0);
        region_part188.mirror.set(true);
        let region_part189 = crate::entities::part::region_part::RegionPart::new_region("-side");
        *region_part189.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().delay(0.6);
        *region_part189.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        region_part189.heat_color.set(arc_core::graphics::color::Color::red);
        region_part189.mirror.set(true);
        region_part189.under.set(false);
        region_part189.move_y.set(-4.0);
        region_part189.move_x.set(1.0);
        region_part189.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil(), 1.0, 6.0, -40.0));
        region_part188.children.borrow_mut().push(region_part189 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        let region_part190 = crate::entities::part::region_part::RegionPart::new_region("-mid");
        *region_part190.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        *region_part190.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().add(-0.2).add_progress(crate::entities::part::draw_part::PartProgress::of(move |p: &crate::entities::part::draw_part::PartParams| arc_core::math::mathf::Mathf::sin_time(9.0, 0.2) * p.warmup));
        region_part190.mirror.set(false);
        region_part190.under.set(true);
        region_part190.move_y.set(-5.0);
        let region_part191 = crate::entities::part::region_part::RegionPart::new_region("-missile");
        *region_part191.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::reload().curve_interp(&arc_core::math::interp::pow2In);
        region_part191.color_to.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part191.color.set(Some(arc_core::graphics::color::Color::white));
        region_part191.mix_color_to.set(Some(crate::graphics::pal::Pal::accent));
        region_part191.mix_color.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part191.outline.set(false);
        region_part191.under.set(true);
        region_part191.layer_offset.set(-0.01);
        region_part191.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::warmup().inv(), 0.0, -4.0, 0.0));
        draw_turret187.parts.borrow_mut().push(region_part188 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret187.parts.borrow_mut().push(region_part190 as &'static dyn crate::entities::part::draw_part::DrawPartT); draw_turret187.parts.borrow_mut().push(region_part191 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        let region_part192 = crate::entities::part::region_part::RegionPart::new_region("-missile");
        *region_part192.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::reload().curve_interp(&arc_core::math::interp::pow2In);
        region_part192.color_to.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part192.color.set(Some(arc_core::graphics::color::Color::white));
        region_part192.mix_color_to.set(Some(crate::graphics::pal::Pal::accent));
        region_part192.mix_color.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part192.outline.set(false);
        region_part192.under.set(true);
        region_part192.layer_offset.set(-0.01);
        region_part192.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::warmup().inv(), 0.0, -4.0, 0.0));
        let region_part193 = crate::entities::part::region_part::RegionPart::new_region("-missile-phase");
        *region_part193.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::reload().curve_interp(&arc_core::math::interp::pow2In);
        region_part193.color_to.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part193.color.set(Some(arc_core::graphics::color::Color::white));
        region_part193.mix_color_to.set(Some(crate::graphics::pal::Pal::accent));
        region_part193.mix_color.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part193.outline.set(false);
        region_part193.under.set(true);
        region_part193.layer_offset.set(-0.01);
        region_part193.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::warmup().inv(), 0.0, -4.0, 0.0));
        let region_part194 = crate::entities::part::region_part::RegionPart::new_region("-missile-surge");
        *region_part194.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::reload().curve_interp(&arc_core::math::interp::pow2In);
        region_part194.color_to.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part194.color.set(Some(arc_core::graphics::color::Color::white));
        region_part194.mix_color_to.set(Some(crate::graphics::pal::Pal::accent));
        region_part194.mix_color.set(Some(arc_core::graphics::color::Color::rgbaf(1.0, 1.0, 1.0, 0.0)));
        region_part194.outline.set(false);
        region_part194.under.set(true);
        region_part194.layer_offset.set(-0.01);
        region_part194.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::warmup().inv(), 0.0, -4.0, 0.0));
        draw_turret187.set_ammo_parts(vec![(crate::content::items::Items::carbide() as &'static dyn crate::ctype::unlockable_content::UnlockableT, vec![region_part192 as &'static dyn crate::entities::part::draw_part::DrawPartT]), (crate::content::items::Items::phase_fabric() as &'static dyn crate::ctype::unlockable_content::UnlockableT, vec![region_part193 as &'static dyn crate::entities::part::draw_part::DrawPartT]), (crate::content::items::Items::surge_alloy() as &'static dyn crate::ctype::unlockable_content::UnlockableT, vec![region_part194 as &'static dyn crate::entities::part::draw_part::DrawPartT])]);
        item_turret155.drawer.set(draw_turret187);
        item_turret155.recoil.set(0.5);
        item_turret155.fog_radius_multiplier.set(0.4);
        item_turret155.coolant_multiplier.set(15.0);
        *item_turret155.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootScathe();
        item_turret155.min_warmup.set(0.94);
        item_turret155.new_target_interval.set(40.0);
        *item_turret155.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::strongest();
        item_turret155.shoot_warmup_speed.set(0.03);
        item_turret155.target_air.set(false);
        item_turret155.target_under_blocks.set(false);
        item_turret155.shake.set(6.0);
        item_turret155.ammo_per_shot.set(15);
        item_turret155.max_ammo.set(45);
        item_turret155.shoot_y.set(-1.0);
        item_turret155.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        item_turret155.size.set(4);
        item_turret155.env_enabled.set(item_turret155.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret155.reload.set(600.0);
        item_turret155.range.set(1350.0);
        item_turret155.shoot_cone.set(1.0);
        item_turret155.scaled_health.set(220.0);
        item_turret155.rotate_speed.set(0.9);
        item_turret155.coolant.set(Some(item_turret155.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_liquid::ConsumeLiquid::new(crate::content::liquids::Liquids::water(), 15.0 / 60.0))) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret155.limit_range();
        Blocks::set_scathe(item_turret155);

        let item_turret195 = crate::world::blocks::defense::turrets::item_turret::ItemTurret::new("smite");
        item_turret195.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 400), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 800), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 300)]);
        let basic_bullet_type196 = crate::entities::bullet::basic_bullet_type::BasicBulletType::new_speed_damage(7.0, 250.0);
        *basic_bullet_type196.sprite.borrow_mut() = "large-orb".to_string();
        basic_bullet_type196.width.set(17.0);
        basic_bullet_type196.height.set(21.0);
        basic_bullet_type196.hit_size.set(8.0);
        let wave_effect197 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect197.color_to.set(crate::graphics::pal::Pal::accent);
        wave_effect197.color_from.set(crate::graphics::pal::Pal::accent);
        wave_effect197.lifetime.set(12.0);
        wave_effect197.size_to.set(20.0);
        wave_effect197.stroke_from.set(3.0);
        wave_effect197.stroke_to.set(0.3);
        let multi_effect198 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::shoot_titan().this(), crate::content::fx::Fx::color_spark_big().this(), wave_effect197 as &'static dyn crate::entities::effect_class::EffectT]);
        basic_bullet_type196.shoot_effect.set(multi_effect198);
        basic_bullet_type196.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_smite().this());
        basic_bullet_type196.ammo_multiplier.set(1.0);
        basic_bullet_type196.pierce_cap.set(4);
        basic_bullet_type196.pierce.set(true);
        basic_bullet_type196.pierce_building.set(true);
        basic_bullet_type196.trail_color.set(crate::graphics::pal::Pal::accent);
        basic_bullet_type196.back_color.set(crate::graphics::pal::Pal::accent);
        basic_bullet_type196.hit_color.set(crate::graphics::pal::Pal::accent);
        basic_bullet_type196.front_color.set(arc_core::graphics::color::Color::white);
        basic_bullet_type196.trail_width.set(2.8);
        basic_bullet_type196.trail_length.set(9);
        basic_bullet_type196.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        basic_bullet_type196.building_damage_multiplier.set(0.3);
        let wave_effect199 = crate::entities::effect::wave_effect::WaveEffect::new();
        wave_effect199.size_to.set(30.0);
        wave_effect199.color_to.set(crate::graphics::pal::Pal::accent);
        wave_effect199.color_from.set(crate::graphics::pal::Pal::accent);
        wave_effect199.lifetime.set(12.0);
        let multi_effect200 = crate::entities::effect::multi_effect::MultiEffect::new_effects(vec![crate::content::fx::Fx::hit_bullet_color().this(), wave_effect199 as &'static dyn crate::entities::effect_class::EffectT]);
        basic_bullet_type196.despawn_effect.set(multi_effect200);
        basic_bullet_type196.trail_rotation.set(true);
        basic_bullet_type196.trail_effect.set(crate::content::fx::Fx::disperse_trail().this());
        basic_bullet_type196.trail_interval.set(3.0);
        let lightning_bullet_type201 = crate::entities::bullet::lightning_bullet_type::LightningBulletType::new();
        lightning_bullet_type201.damage.set(30.0);
        lightning_bullet_type201.collides_air.set(false);
        lightning_bullet_type201.ammo_multiplier.set(1.0);
        lightning_bullet_type201.lightning_color.set(crate::graphics::pal::Pal::accent);
        lightning_bullet_type201.lightning_length.set(5);
        lightning_bullet_type201.lightning_length_rand.set(10);
        lightning_bullet_type201.building_damage_multiplier.set(0.25);
        let bullet_type202 = crate::entities::bullet::bullet_type::BulletType::new_speed_damage(0.0001, 0.0);
        bullet_type202.lifetime.set(crate::content::fx::Fx::lightning().this().lifetime.get());
        bullet_type202.hit_effect.set(crate::content::fx::Fx::hit_lancer().this());
        bullet_type202.despawn_effect.set(crate::content::fx::Fx::none().this());
        bullet_type202.status.set(crate::content::status_effects::StatusEffects::shocked_opt());
        bullet_type202.hittable.set(false);
        bullet_type202.light_color.set(arc_core::graphics::color::Color::white);
        bullet_type202.building_damage_multiplier.set(0.25);
        lightning_bullet_type201.lightning_type.set(Some(bullet_type202 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        basic_bullet_type196.interval_bullet.set(Some(lightning_bullet_type201 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        basic_bullet_type196.bullet_interval.set(3.0);
        item_turret195.ammo(vec![(crate::content::items::Items::surge_alloy(), basic_bullet_type196 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT)]);
        let shoot_alternate203 = crate::entities::pattern::shoot_alternate::ShootAlternate::new();
        shoot_alternate203.spread.set(3.3 * 1.9);
        shoot_alternate203.barrels.set(5);
        shoot_alternate203.shots.set(5);
        let shoot_helix204 = crate::entities::pattern::shoot_helix::ShootHelix::new();
        shoot_helix204.scl.set(4.0);
        shoot_helix204.mag.set(3.0);
        let shoot_multi205 = crate::entities::pattern::shoot_multi::ShootMulti::new_source_dest(shoot_alternate203 as &'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT, vec![shoot_helix204 as &'static dyn crate::entities::pattern::shoot_pattern::ShootPatternT]);
        item_turret195.shoot.set(shoot_multi205);
        *item_turret195.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootSmite();
        item_turret195.min_warmup.set(0.99);
        item_turret195.coolant_multiplier.set(15.0);
        let mut halo_progress = crate::entities::part::draw_part::PartProgress::warmup().delay(0.5);
        let mut halo_y = -15.0;
        let mut halo_rot_speed = 1.0;
        item_turret195.shake.set(2.0);
        item_turret195.ammo_per_shot.set(2);
        let draw_turret206 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let region_part207 = crate::entities::part::region_part::RegionPart::new_region("-mid");
        *region_part207.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::heat().blend(crate::entities::part::draw_part::PartProgress::warmup(), 0.5);
        region_part207.mirror.set(false);
        let region_part208 = crate::entities::part::region_part::RegionPart::new_region("-blade");
        *region_part208.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        *region_part208.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part208.mirror.set(true);
        region_part208.move_x.set(5.5);
        region_part208.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil(), 0.0, -3.0, 0.0));
        let region_part209 = crate::entities::part::region_part::RegionPart::new_region("-front");
        *region_part209.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        *region_part209.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        region_part209.mirror.set(true);
        region_part209.under.set(true);
        region_part209.move_y.set(4.0);
        region_part209.move_x.set(6.5);
        region_part209.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil(), 0.0, -5.5, 0.0));
        let region_part210 = crate::entities::part::region_part::RegionPart::new_region("-back");
        *region_part210.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        *region_part210.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part210.mirror.set(true);
        region_part210.under.set(true);
        region_part210.move_x.set(5.5);
        let shape_part211 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part211.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().delay(0.2);
        shape_part211.color.set(crate::graphics::pal::Pal::accent);
        shape_part211.circle.set(true);
        shape_part211.hollow.set(true);
        shape_part211.stroke.set(0.0);
        shape_part211.stroke_to.set(2.0);
        shape_part211.radius.set(10.0);
        shape_part211.layer.set(crate::graphics::layer::Layer::effect);
        shape_part211.y.set(halo_y);
        shape_part211.rotate_speed.set(halo_rot_speed);
        let shape_part212 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part212.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().delay(0.2);
        shape_part212.color.set(crate::graphics::pal::Pal::accent);
        shape_part212.circle.set(true);
        shape_part212.hollow.set(true);
        shape_part212.stroke.set(0.0);
        shape_part212.stroke_to.set(1.6);
        shape_part212.radius.set(4.0);
        shape_part212.layer.set(crate::graphics::layer::Layer::effect);
        shape_part212.y.set(halo_y);
        shape_part212.rotate_speed.set(halo_rot_speed);
        let halo_part213 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part213.progress.borrow_mut() = halo_progress.clone();
        halo_part213.color.set(crate::graphics::pal::Pal::accent);
        halo_part213.layer.set(crate::graphics::layer::Layer::effect);
        halo_part213.y.set(halo_y);
        halo_part213.halo_rotation.set(90.0);
        halo_part213.shapes.set(2);
        halo_part213.tri_length.set(0.0);
        halo_part213.tri_length_to.set(20.0);
        halo_part213.halo_radius.set(16.0);
        halo_part213.tri.set(true);
        halo_part213.radius.set(4.0);
        let halo_part214 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part214.progress.borrow_mut() = halo_progress.clone();
        halo_part214.color.set(crate::graphics::pal::Pal::accent);
        halo_part214.layer.set(crate::graphics::layer::Layer::effect);
        halo_part214.y.set(halo_y);
        halo_part214.halo_rotation.set(90.0);
        halo_part214.shapes.set(2);
        halo_part214.tri_length.set(0.0);
        halo_part214.tri_length_to.set(5.0);
        halo_part214.halo_radius.set(16.0);
        halo_part214.tri.set(true);
        halo_part214.radius.set(4.0);
        halo_part214.shape_rotation.set(180.0);
        let halo_part215 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part215.progress.borrow_mut() = halo_progress.clone();
        halo_part215.color.set(crate::graphics::pal::Pal::accent);
        halo_part215.layer.set(crate::graphics::layer::Layer::effect);
        halo_part215.y.set(halo_y);
        halo_part215.halo_rotate_speed.set(-halo_rot_speed);
        halo_part215.shapes.set(4);
        halo_part215.tri_length.set(0.0);
        halo_part215.tri_length_to.set(5.0);
        halo_part215.halo_rotation.set(45.0);
        halo_part215.halo_radius.set(16.0);
        halo_part215.tri.set(true);
        halo_part215.radius.set(8.0);
        let halo_part216 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part216.progress.borrow_mut() = halo_progress.clone();
        halo_part216.color.set(crate::graphics::pal::Pal::accent);
        halo_part216.layer.set(crate::graphics::layer::Layer::effect);
        halo_part216.y.set(halo_y);
        halo_part216.halo_rotate_speed.set(-halo_rot_speed);
        halo_part216.shapes.set(4);
        halo_part216.shape_rotation.set(180.0);
        halo_part216.tri_length.set(0.0);
        halo_part216.tri_length_to.set(2.0);
        halo_part216.halo_rotation.set(45.0);
        halo_part216.halo_radius.set(16.0);
        halo_part216.tri.set(true);
        halo_part216.radius.set(8.0);
        let halo_part217 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part217.progress.borrow_mut() = halo_progress.clone();
        halo_part217.color.set(crate::graphics::pal::Pal::accent);
        halo_part217.layer.set(crate::graphics::layer::Layer::effect);
        halo_part217.y.set(halo_y);
        halo_part217.halo_rotate_speed.set(halo_rot_speed);
        halo_part217.shapes.set(4);
        halo_part217.tri_length.set(0.0);
        halo_part217.tri_length_to.set(3.0);
        halo_part217.halo_rotation.set(45.0);
        halo_part217.halo_radius.set(10.0);
        halo_part217.tri.set(true);
        halo_part217.radius.set(6.0);
        draw_turret206.parts.borrow_mut().push(region_part207); draw_turret206.parts.borrow_mut().push(region_part208); draw_turret206.parts.borrow_mut().push(region_part209); draw_turret206.parts.borrow_mut().push(region_part210); draw_turret206.parts.borrow_mut().push(shape_part211); draw_turret206.parts.borrow_mut().push(shape_part212); draw_turret206.parts.borrow_mut().push(halo_part213); draw_turret206.parts.borrow_mut().push(halo_part214); draw_turret206.parts.borrow_mut().push(halo_part215); draw_turret206.parts.borrow_mut().push(halo_part216); draw_turret206.parts.borrow_mut().push(halo_part217);
        for i in 0..3 {
            let mut fi = i;
            let region_part218 = crate::entities::part::region_part::RegionPart::new_region("-blade-bar");
            *region_part218.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
            *region_part218.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
            region_part218.mirror.set(true);
            region_part218.under.set(true);
            region_part218.outline.set(false);
            region_part218.layer_offset.set(-0.3);
            region_part218.turret_heat_layer.set(crate::graphics::layer::Layer::turret - 0.2);
            region_part218.y.set(44.0 / 4.0 - (fi) as f32 * 38.0 / 4.0);
            region_part218.move_x.set(2.0);
            region_part218.color.set(Some(crate::graphics::pal::Pal::accent));
            draw_turret206.parts.borrow_mut().push(region_part218 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        }
        for i in 0..4 {
            let mut fi = i;
            let region_part219 = crate::entities::part::region_part::RegionPart::new_region("-spine");
            *region_part219.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().delay((fi) as f32 / 5.0);
            *region_part219.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
            region_part219.mirror.set(true);
            region_part219.under.set(true);
            region_part219.layer_offset.set(-0.3);
            region_part219.turret_heat_layer.set(crate::graphics::layer::Layer::turret - 0.2);
            region_part219.move_y.set(-22.0 / 4.0 - (fi) as f32 * 3.0);
            region_part219.move_x.set(52.0 / 4.0 - (fi) as f32 * 1.0 + 2.0);
            region_part219.move_rot.set((-fi) as f32 * 30.0);
            region_part219.color.set(Some(crate::graphics::pal::Pal::accent));
            region_part219.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil().delay((fi) as f32 / 5.0), 0.0, 0.0, 35.0));
            draw_turret206.parts.borrow_mut().push(region_part219 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        }
        item_turret195.drawer.set(draw_turret206);
        item_turret195.shoot_warmup_speed.set(0.04);
        item_turret195.shoot_y.set(15.0);
        item_turret195.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        item_turret195.size.set(5);
        item_turret195.env_enabled.set(item_turret195.env_enabled.get() | crate::world::meta::env::Env::space);
        item_turret195.warmup_maintain_time.set(120.0);
        item_turret195.reload.set(100.0);
        item_turret195.recoil.set(2.0);
        item_turret195.range.set(300.0);
        item_turret195.tracking_range.set(item_turret195.range.get() * 1.4);
        item_turret195.shoot_cone.set(30.0);
        item_turret195.scaled_health.set(350.0);
        item_turret195.rotate_speed.set(1.5);
        item_turret195.coolant.set(Some(item_turret195.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_liquid::ConsumeLiquid::new(crate::content::liquids::Liquids::water(), 15.0 / 60.0))) as &'static dyn crate::world::consumers::consume::ConsumeT));
        item_turret195.limit_range();
        *item_turret195.loop_sound.borrow_mut() = crate::gen_::Sounds::loopGlow();
        item_turret195.loop_sound_volume.set(0.8);
        Blocks::set_smite(item_turret195);

        let power_turret220 = crate::world::blocks::defense::turrets::power_turret::PowerTurret::new("malign");
        power_turret220.requirements(crate::type_::category::Category::turret, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 200)]);
        let mut halo_progress = crate::entities::part::draw_part::PartProgress::warmup();
        let mut halo_color = arc_core::graphics::color::Color::value_of("d370d3");
        let mut heat_col = arc_core::graphics::color::Color::purple;
        let mut halo_y = -15.0;
        let mut halo_rot_speed = 1.5;
        let mut circle_progress = crate::entities::part::draw_part::PartProgress::warmup().delay(0.9);
        let mut circle_color = halo_color;
        let mut circle_y = 25.0;
        let mut circle_rad = 11.0;
        let mut circle_rot_speed = 3.5;
        let mut circle_stroke = 1.6;
        *power_turret220.shoot_sound.borrow_mut() = crate::gen_::Sounds::shootMalign();
        *power_turret220.loop_sound.borrow_mut() = crate::gen_::Sounds::loopMalign();
        power_turret220.loop_sound_volume.set(1.3);
        let flak_bullet_type221 = crate::entities::bullet::flak_bullet_type::FlakBulletType::new_speed_damage(8.0, 70.0);
        *flak_bullet_type221.sprite.borrow_mut() = "missile-large".to_string();
        flak_bullet_type221.lifetime.set(40.0);
        flak_bullet_type221.width.set(12.0);
        flak_bullet_type221.height.set(22.0);
        flak_bullet_type221.hit_size.set(7.0);
        flak_bullet_type221.shoot_effect.set(crate::content::fx::Fx::shoot_smoke_square_big().this());
        flak_bullet_type221.smoke_effect.set(crate::content::fx::Fx::shoot_smoke_disperse().this());
        flak_bullet_type221.ammo_multiplier.set(1.0);
        flak_bullet_type221.lightning_color.set(circle_color);
        flak_bullet_type221.trail_color.set(circle_color);
        flak_bullet_type221.back_color.set(circle_color);
        flak_bullet_type221.hit_color.set(circle_color);
        flak_bullet_type221.front_color.set(arc_core::graphics::color::Color::white);
        flak_bullet_type221.trail_width.set(3.0);
        flak_bullet_type221.trail_length.set(12);
        flak_bullet_type221.despawn_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        flak_bullet_type221.hit_effect.set(crate::content::fx::Fx::hit_bullet_color().this());
        flak_bullet_type221.building_damage_multiplier.set(0.3);
        flak_bullet_type221.trail_effect.set(crate::content::fx::Fx::color_spark().this());
        flak_bullet_type221.trail_rotation.set(true);
        flak_bullet_type221.trail_interval.set(3.0);
        flak_bullet_type221.homing_power.set(0.17);
        flak_bullet_type221.homing_delay.set(19.0);
        flak_bullet_type221.homing_range.set(160.0);
        flak_bullet_type221.explode_range.set(100.0);
        flak_bullet_type221.explode_delay.set(0.0);
        flak_bullet_type221.flak_interval.set(20.0);
        flak_bullet_type221.despawn_shake.set(3.0);
        let lightning_bullet_type222 = crate::entities::bullet::lightning_bullet_type::LightningBulletType::new();
        lightning_bullet_type222.lightning_color.set(circle_color);
        lightning_bullet_type222.lightning_cone.set(15.0);
        lightning_bullet_type222.lightning_length.set(35);
        lightning_bullet_type222.lightning_length_rand.set(5);
        lightning_bullet_type222.damage.set(18.0);
        flak_bullet_type221.interval_bullet.set(Some(lightning_bullet_type222 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        let laser_bullet_type223 = crate::entities::bullet::laser_bullet_type::LaserBulletType::new_damage(65.0);
        *laser_bullet_type223.colors.borrow_mut() = vec![{ let mut c = halo_color; c.set_a(0.4); c }, halo_color, arc_core::graphics::color::Color::white];
        laser_bullet_type223.building_damage_multiplier.set(0.25);
        laser_bullet_type223.width.set(19.0);
        laser_bullet_type223.hit_effect.set(crate::content::fx::Fx::hit_lancer().this());
        laser_bullet_type223.side_angle.set(175.0);
        laser_bullet_type223.side_width.set(1.0);
        laser_bullet_type223.side_length.set(40.0);
        laser_bullet_type223.lifetime.set(22.0);
        laser_bullet_type223.draw_size.set(400.0);
        laser_bullet_type223.length.set(120.0);
        laser_bullet_type223.pierce_cap.set(2);
        laser_bullet_type223.optimal_life_fract.set(1.0);
        flak_bullet_type221.frag_bullet.set(Some(laser_bullet_type223 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        flak_bullet_type221.interval_bullets.set(1);
        flak_bullet_type221.interval_random_spread.set(0.0);
        flak_bullet_type221.frag_random_spread.set(0.0);
        flak_bullet_type221.frag_spread.set(0.0);
        flak_bullet_type221.bullet_interval.set(20.0);
        flak_bullet_type221.splash_damage.set(0.0);
        flak_bullet_type221.hit_effect.set(crate::content::fx::Fx::hit_squares_color().this());
        flak_bullet_type221.collides_ground.set(true);
        power_turret220.shoot_type.set(Some(flak_bullet_type221 as &'static dyn crate::entities::bullet::bullet_type::BulletTypeT));
        power_turret220.size.set(5);
        let draw_turret224 = crate::world::draw::draw_turret::DrawTurret::new_base_prefix("reinforced-");
        let shape_part225 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part225.progress.borrow_mut() = circle_progress.clone();
        shape_part225.color.set(circle_color);
        shape_part225.circle.set(true);
        shape_part225.hollow.set(true);
        shape_part225.stroke.set(0.0);
        shape_part225.stroke_to.set(circle_stroke);
        shape_part225.radius.set(circle_rad);
        shape_part225.layer.set(crate::graphics::layer::Layer::effect);
        shape_part225.y.set(circle_y);
        let shape_part226 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part226.progress.borrow_mut() = circle_progress.clone();
        shape_part226.rotate_speed.set(-circle_rot_speed);
        shape_part226.color.set(circle_color);
        shape_part226.sides.set(4);
        shape_part226.hollow.set(true);
        shape_part226.stroke.set(0.0);
        shape_part226.stroke_to.set(circle_stroke);
        shape_part226.radius.set(circle_rad - 1.0);
        shape_part226.layer.set(crate::graphics::layer::Layer::effect);
        shape_part226.y.set(circle_y);
        let shape_part227 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part227.progress.borrow_mut() = circle_progress.clone();
        shape_part227.rotate_speed.set(-circle_rot_speed);
        shape_part227.color.set(circle_color);
        shape_part227.sides.set(4);
        shape_part227.hollow.set(true);
        shape_part227.stroke.set(0.0);
        shape_part227.stroke_to.set(circle_stroke);
        shape_part227.radius.set(circle_rad - 1.0);
        shape_part227.layer.set(crate::graphics::layer::Layer::effect);
        shape_part227.y.set(circle_y);
        let shape_part228 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part228.progress.borrow_mut() = circle_progress.clone();
        shape_part228.rotate_speed.set(-circle_rot_speed / 2.0);
        shape_part228.color.set(circle_color);
        shape_part228.sides.set(4);
        shape_part228.hollow.set(true);
        shape_part228.stroke.set(0.0);
        shape_part228.stroke_to.set(2.0);
        shape_part228.radius.set(3.0);
        shape_part228.layer.set(crate::graphics::layer::Layer::effect);
        shape_part228.y.set(circle_y);
        let halo_part229 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part229.progress.borrow_mut() = circle_progress.clone();
        halo_part229.color.set(circle_color);
        halo_part229.tri.set(true);
        halo_part229.shapes.set(3);
        halo_part229.tri_length.set(0.0);
        halo_part229.tri_length_to.set(5.0);
        halo_part229.radius.set(6.0);
        halo_part229.halo_radius.set(circle_rad);
        halo_part229.halo_rotate_speed.set(halo_rot_speed / 2.0);
        halo_part229.shape_rotation.set(180.0);
        halo_part229.halo_rotation.set(180.0);
        halo_part229.layer.set(crate::graphics::layer::Layer::effect);
        halo_part229.y.set(circle_y);
        let region_part230 = crate::entities::part::region_part::RegionPart::new_region("-mouth");
        region_part230.heat_color.set(heat_col);
        *region_part230.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part230.move_y.set(-8.0);
        let region_part231 = crate::entities::part::region_part::RegionPart::new_region("-end");
        region_part231.move_y.set(0.0);
        let region_part232 = crate::entities::part::region_part::RegionPart::new_region("-front");
        region_part232.heat_color.set(heat_col);
        *region_part232.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part232.mirror.set(true);
        region_part232.move_rot.set(33.0);
        region_part232.move_y.set(-4.0);
        region_part232.move_x.set(10.0);
        let region_part233 = crate::entities::part::region_part::RegionPart::new_region("-back");
        region_part233.heat_color.set(heat_col);
        *region_part233.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup();
        region_part233.mirror.set(true);
        region_part233.move_rot.set(10.0);
        region_part233.move_x.set(2.0);
        region_part233.move_y.set(5.0);
        let region_part234 = crate::entities::part::region_part::RegionPart::new_region("-mid");
        region_part234.heat_color.set(heat_col);
        *region_part234.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::recoil();
        region_part234.move_y.set(-9.5);
        let shape_part235 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part235.progress.borrow_mut() = halo_progress.clone();
        shape_part235.color.set(halo_color);
        shape_part235.circle.set(true);
        shape_part235.hollow.set(true);
        shape_part235.stroke.set(0.0);
        shape_part235.stroke_to.set(2.0);
        shape_part235.radius.set(10.0);
        shape_part235.layer.set(crate::graphics::layer::Layer::effect);
        shape_part235.y.set(halo_y);
        let shape_part236 = crate::entities::part::shape_part::ShapePart::new();
        *shape_part236.progress.borrow_mut() = halo_progress.clone();
        shape_part236.color.set(halo_color);
        shape_part236.sides.set(3);
        shape_part236.rotation.set(90.0);
        shape_part236.hollow.set(true);
        shape_part236.stroke.set(0.0);
        shape_part236.stroke_to.set(2.0);
        shape_part236.radius.set(4.0);
        shape_part236.layer.set(crate::graphics::layer::Layer::effect);
        shape_part236.y.set(halo_y);
        let halo_part237 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part237.progress.borrow_mut() = halo_progress.clone();
        halo_part237.color.set(halo_color);
        halo_part237.sides.set(3);
        halo_part237.shapes.set(3);
        halo_part237.hollow.set(true);
        halo_part237.stroke.set(0.0);
        halo_part237.stroke_to.set(2.0);
        halo_part237.radius.set(3.0);
        halo_part237.halo_radius.set(10.0 + halo_part237.radius.get() / 2.0);
        halo_part237.halo_rotate_speed.set(halo_rot_speed);
        halo_part237.layer.set(crate::graphics::layer::Layer::effect);
        halo_part237.y.set(halo_y);
        let halo_part238 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part238.progress.borrow_mut() = halo_progress.clone();
        halo_part238.color.set(halo_color);
        halo_part238.tri.set(true);
        halo_part238.shapes.set(3);
        halo_part238.tri_length.set(0.0);
        halo_part238.tri_length_to.set(10.0);
        halo_part238.radius.set(6.0);
        halo_part238.halo_radius.set(16.0);
        halo_part238.halo_rotation.set(180.0);
        halo_part238.layer.set(crate::graphics::layer::Layer::effect);
        halo_part238.y.set(halo_y);
        let halo_part239 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part239.progress.borrow_mut() = halo_progress.clone();
        halo_part239.color.set(halo_color);
        halo_part239.tri.set(true);
        halo_part239.shapes.set(3);
        halo_part239.tri_length.set(0.0);
        halo_part239.tri_length_to.set(3.0);
        halo_part239.radius.set(6.0);
        halo_part239.halo_radius.set(16.0);
        halo_part239.shape_rotation.set(180.0);
        halo_part239.halo_rotation.set(180.0);
        halo_part239.layer.set(crate::graphics::layer::Layer::effect);
        halo_part239.y.set(halo_y);
        let halo_part240 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part240.progress.borrow_mut() = halo_progress.clone();
        halo_part240.color.set(halo_color);
        halo_part240.sides.set(3);
        halo_part240.tri.set(true);
        halo_part240.shapes.set(3);
        halo_part240.tri_length.set(0.0);
        halo_part240.tri_length_to.set(10.0);
        halo_part240.shape_rotation.set(180.0);
        halo_part240.radius.set(6.0);
        halo_part240.halo_radius.set(16.0);
        halo_part240.halo_rotate_speed.set(-halo_rot_speed);
        halo_part240.halo_rotation.set(180.0 / 3.0);
        halo_part240.layer.set(crate::graphics::layer::Layer::effect);
        halo_part240.y.set(halo_y);
        let halo_part241 = crate::entities::part::halo_part::HaloPart::new();
        *halo_part241.progress.borrow_mut() = halo_progress.clone();
        halo_part241.color.set(halo_color);
        halo_part241.sides.set(3);
        halo_part241.tri.set(true);
        halo_part241.shapes.set(3);
        halo_part241.tri_length.set(0.0);
        halo_part241.tri_length_to.set(4.0);
        halo_part241.radius.set(6.0);
        halo_part241.halo_radius.set(16.0);
        halo_part241.halo_rotate_speed.set(-halo_rot_speed);
        halo_part241.halo_rotation.set(180.0 / 3.0);
        halo_part241.layer.set(crate::graphics::layer::Layer::effect);
        halo_part241.y.set(halo_y);
        draw_turret224.parts.borrow_mut().push(shape_part225); draw_turret224.parts.borrow_mut().push(shape_part226); draw_turret224.parts.borrow_mut().push(shape_part227); draw_turret224.parts.borrow_mut().push(shape_part228); draw_turret224.parts.borrow_mut().push(halo_part229); draw_turret224.parts.borrow_mut().push(region_part230); draw_turret224.parts.borrow_mut().push(region_part231); draw_turret224.parts.borrow_mut().push(region_part232); draw_turret224.parts.borrow_mut().push(region_part233); draw_turret224.parts.borrow_mut().push(region_part234); draw_turret224.parts.borrow_mut().push(shape_part235); draw_turret224.parts.borrow_mut().push(shape_part236); draw_turret224.parts.borrow_mut().push(halo_part237); draw_turret224.parts.borrow_mut().push(halo_part238); draw_turret224.parts.borrow_mut().push(halo_part239); draw_turret224.parts.borrow_mut().push(halo_part240); draw_turret224.parts.borrow_mut().push(halo_part241);
        let mut heat_col2 = { let mut c = { let mut c = heat_col; c.add_rgb(0.1, 0.1, 0.1); c }; c.mul_f(1.2); c };
        for i in 1..4 {
            let mut fi = i;
            let region_part242 = crate::entities::part::region_part::RegionPart::new_region("-spine");
            region_part242.outline.set(false);
            *region_part242.progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().delay((fi) as f32 / 5.0);
            *region_part242.heat_progress.borrow_mut() = crate::entities::part::draw_part::PartProgress::warmup().add_progress(crate::entities::part::draw_part::PartProgress::of(move |p: &crate::entities::part::draw_part::PartParams| (arc_core::math::mathf::Mathf::absin_time(3.0, 0.2) - 0.2) * p.warmup));
            region_part242.mirror.set(true);
            region_part242.under.set(true);
            region_part242.layer_offset.set(-0.3);
            region_part242.turret_heat_layer.set(crate::graphics::layer::Layer::turret - 0.2);
            region_part242.move_y.set(9.0);
            region_part242.move_x.set(1.0 + (fi) as f32 * 4.0);
            region_part242.move_rot.set((fi) as f32 * 60.0 - 130.0);
            region_part242.color.set(Some(arc_core::graphics::color::Color::value_of("bb68c3")));
            region_part242.heat_color.set(heat_col2);
            region_part242.moves.borrow_mut().push(crate::entities::part::draw_part::PartMove::new_rot(crate::entities::part::draw_part::PartProgress::recoil().delay((fi) as f32 / 5.0), 1.0, 0.0, 3.0));
            draw_turret224.parts.borrow_mut().push(region_part242 as &'static dyn crate::entities::part::draw_part::DrawPartT);
        }
        power_turret220.drawer.set(draw_turret224);
        power_turret220.velocity_rnd.set(0.15);
        power_turret220.heat_requirement.set(144.0);
        power_turret220.max_heat_efficiency.set(1.0);
        power_turret220.warmup_maintain_time.set(120.0);
        power_turret220.consume_power(40.0);
        *power_turret220.unit_sort.borrow_mut() = crate::entities::unit_sorts::UnitSorts::strongest();
        let shoot_summon243 = crate::entities::pattern::shoot_summon::ShootSummon::new_with(0.0, 0.0, circle_rad, 20.0);
        power_turret220.shoot.set(shoot_summon243);
        power_turret220.min_warmup.set(0.96);
        power_turret220.shoot_warmup_speed.set(0.08);
        power_turret220.shoot_y.set(circle_y - 5.0);
        power_turret220.outline_color.set(crate::graphics::pal::Pal::darkOutline);
        power_turret220.env_enabled.set(power_turret220.env_enabled.get() | crate::world::meta::env::Env::space);
        power_turret220.reload.set(3.5);
        power_turret220.range.set(410.0);
        power_turret220.tracking_range.set(power_turret220.range.get() * 1.4);
        power_turret220.shoot_cone.set(100.0);
        power_turret220.scaled_health.set(370.0);
        power_turret220.rotate_speed.set(2.6);
        power_turret220.recoil.set(0.5);
        power_turret220.recoil_time.set(30.0);
        power_turret220.shake.set(3.0);
        Blocks::set_malign(power_turret220);

    }

    /// `load()`, region "units" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_units() {
        let unit_factory1 = crate::world::blocks::units::unit_factory::UnitFactory::new("ground-factory");
        unit_factory1.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80)]);
        *unit_factory1.plans.borrow_mut() = vec![crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::dagger(), 60.0 * 15.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 10)]), crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::crawler(), 60.0 * 10.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::coal(), 10)]), crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::nova(), 60.0 * 40.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 20)])];
        unit_factory1.size.set(3);
        unit_factory1.consume_power(1.2);
        unit_factory1.research_cost_multiplier.set(0.5);
        Blocks::set_ground_factory(unit_factory1);

        let unit_factory2 = crate::world::blocks::units::unit_factory::UnitFactory::new("air-factory");
        unit_factory2.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60)]);
        *unit_factory2.plans.borrow_mut() = vec![crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::flare(), 60.0 * 15.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 15)]), crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::mono(), 60.0 * 35.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 15)])];
        unit_factory2.size.set(3);
        unit_factory2.consume_power(1.2);
        unit_factory2.research_cost_multiplier.set(0.5);
        Blocks::set_air_factory(unit_factory2);

        let unit_factory3 = crate::world::blocks::units::unit_factory::UnitFactory::new("naval-factory");
        unit_factory3.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 120)]);
        *unit_factory3.plans.borrow_mut() = vec![crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::risso(), 60.0 * 45.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 20), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 35)]), crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::retusa(), 60.0 * 35.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 20)])];
        unit_factory3.size.set(3);
        unit_factory3.consume_power(1.2);
        unit_factory3.floating.set(true);
        Blocks::set_naval_factory(unit_factory3);

        let reconstructor4 = crate::world::blocks::units::reconstructor::Reconstructor::new("additive-reconstructor");
        reconstructor4.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 90)]);
        reconstructor4.size.set(3);
        reconstructor4.consume_power(3.0);
        reconstructor4.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 40)]);
        reconstructor4.construct_time.set(60.0 * 10.0);
        reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::nova(), crate::content::unit_types::UnitTypes::pulsar()]); reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::dagger(), crate::content::unit_types::UnitTypes::mace()]); reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::crawler(), crate::content::unit_types::UnitTypes::atrax()]); reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::flare(), crate::content::unit_types::UnitTypes::horizon()]); reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::mono(), crate::content::unit_types::UnitTypes::poly()]); reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::risso(), crate::content::unit_types::UnitTypes::minke()]); reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::retusa(), crate::content::unit_types::UnitTypes::oxynoe()]);
        Blocks::set_additive_reconstructor(reconstructor4);

        let reconstructor5 = crate::world::blocks::units::reconstructor::Reconstructor::new("multiplicative-reconstructor");
        reconstructor5.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 650), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 450), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 350), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 650)]);
        reconstructor5.size.set(5);
        reconstructor5.consume_power(6.0);
        reconstructor5.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 130), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 40)]);
        reconstructor5.construct_time.set(60.0 * 30.0);
        reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::horizon(), crate::content::unit_types::UnitTypes::zenith()]); reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::mace(), crate::content::unit_types::UnitTypes::fortress()]); reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::poly(), crate::content::unit_types::UnitTypes::mega()]); reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::minke(), crate::content::unit_types::UnitTypes::bryde()]); reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::pulsar(), crate::content::unit_types::UnitTypes::quasar()]); reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::atrax(), crate::content::unit_types::UnitTypes::spiroct()]); reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::oxynoe(), crate::content::unit_types::UnitTypes::cyerce()]);
        Blocks::set_multiplicative_reconstructor(reconstructor5);

        let reconstructor6 = crate::world::blocks::units::reconstructor::Reconstructor::new("exponential-reconstructor");
        reconstructor6.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 2000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 2000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 750), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 450), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 600)]);
        reconstructor6.size.set(7);
        reconstructor6.consume_power(13.0);
        reconstructor6.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 850), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 750), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 650)]);
        reconstructor6.consume_liquid(crate::content::liquids::Liquids::cryofluid(), 1.0);
        *reconstructor6.create_sound.borrow_mut() = crate::gen_::Sounds::unitCreateBig();
        reconstructor6.construct_time.set(60.0 * 60.0 * 1.5);
        reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::zenith(), crate::content::unit_types::UnitTypes::antumbra()]); reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::spiroct(), crate::content::unit_types::UnitTypes::arkyid()]); reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::fortress(), crate::content::unit_types::UnitTypes::scepter()]); reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::bryde(), crate::content::unit_types::UnitTypes::sei()]); reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::mega(), crate::content::unit_types::UnitTypes::quad()]); reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::quasar(), crate::content::unit_types::UnitTypes::vela()]); reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::cyerce(), crate::content::unit_types::UnitTypes::aegires()]);
        Blocks::set_exponential_reconstructor(reconstructor6);

        let reconstructor7 = crate::world::blocks::units::reconstructor::Reconstructor::new("tetrative-reconstructor");
        reconstructor7.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 4000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 3000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 600), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 600), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 800)]);
        reconstructor7.size.set(9);
        reconstructor7.consume_power(25.0);
        reconstructor7.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 600), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 350)]);
        reconstructor7.consume_liquid(crate::content::liquids::Liquids::cryofluid(), 3.0);
        reconstructor7.construct_time.set(60.0 * 60.0 * 4.0);
        *reconstructor7.create_sound.borrow_mut() = crate::gen_::Sounds::unitCreateBig();
        reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::antumbra(), crate::content::unit_types::UnitTypes::eclipse()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::arkyid(), crate::content::unit_types::UnitTypes::toxopid()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::scepter(), crate::content::unit_types::UnitTypes::reign()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::sei(), crate::content::unit_types::UnitTypes::omura()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::quad(), crate::content::unit_types::UnitTypes::oct()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::vela(), crate::content::unit_types::UnitTypes::corvus()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::aegires(), crate::content::unit_types::UnitTypes::navanax()]);
        Blocks::set_tetrative_reconstructor(reconstructor7);

        let repair_turret8 = crate::world::blocks::units::repair_turret::RepairTurret::new("repair-point");
        repair_turret8.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 20)]);
        repair_turret8.repair_speed.set(0.45);
        repair_turret8.repair_radius.set(60.0);
        repair_turret8.beam_width.set(0.73);
        repair_turret8.power_use.set(1.0);
        repair_turret8.pulse_radius.set(5.0);
        repair_turret8.ambient_sound_volume.set(0.9);
        Blocks::set_repair_point(repair_turret8);

        let repair_turret9 = crate::world::blocks::units::repair_turret::RepairTurret::new("repair-turret");
        repair_turret9.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::plastanium(), 60)]);
        repair_turret9.size.set(2);
        repair_turret9.length.set(6.0);
        repair_turret9.repair_speed.set(3.0);
        repair_turret9.repair_radius.set(145.0);
        repair_turret9.power_use.set(5.0);
        repair_turret9.beam_width.set(1.1);
        repair_turret9.pulse_radius.set(6.1);
        repair_turret9.coolant_use.set(0.16);
        repair_turret9.coolant_multiplier.set(1.6);
        repair_turret9.accept_coolant.set(true);
        repair_turret9.ambient_sound_volume.set(1.25);
        Blocks::set_repair_turret(repair_turret9);

    }

    /// `load()`, region "units - erekir" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_units_erekir() {
        let unit_factory1 = crate::world::blocks::units::unit_factory::UnitFactory::new("tank-fabricator");
        unit_factory1.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 150)]);
        unit_factory1.size.set(3);
        unit_factory1.configurable.set(false);
        unit_factory1.plans.borrow_mut().push(crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::stell(), 60.0 * 35.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50)]));
        *unit_factory1.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80)]);
        *unit_factory1.region_suffix.borrow_mut() = "-dark".to_string();
        unit_factory1.fog_radius.set(3);
        unit_factory1.consume_power(1.5);
        Blocks::set_tank_fabricator(unit_factory1);

        let unit_factory2 = crate::world::blocks::units::unit_factory::UnitFactory::new("ship-fabricator");
        unit_factory2.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 200)]);
        unit_factory2.size.set(3);
        unit_factory2.configurable.set(false);
        unit_factory2.plans.borrow_mut().push(crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::elude(), 60.0 * 40.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 70)]));
        *unit_factory2.region_suffix.borrow_mut() = "-dark".to_string();
        unit_factory2.fog_radius.set(3);
        unit_factory2.research_cost_multiplier.set(0.5);
        unit_factory2.consume_power(1.5);
        Blocks::set_ship_fabricator(unit_factory2);

        let unit_factory3 = crate::world::blocks::units::unit_factory::UnitFactory::new("mech-fabricator");
        unit_factory3.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 10)]);
        unit_factory3.size.set(3);
        unit_factory3.configurable.set(false);
        unit_factory3.plans.borrow_mut().push(crate::world::blocks::units::unit_factory::UnitPlan::new(crate::content::unit_types::UnitTypes::merui(), 60.0 * 40.0, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 70)]));
        *unit_factory3.region_suffix.borrow_mut() = "-dark".to_string();
        unit_factory3.fog_radius.set(3);
        unit_factory3.research_cost_multiplier.set(0.65);
        unit_factory3.consume_power(1.5);
        Blocks::set_mech_fabricator(unit_factory3);

        let reconstructor4 = crate::world::blocks::units::reconstructor::Reconstructor::new("tank-refabricator");
        reconstructor4.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100)]);
        *reconstructor4.region_suffix.borrow_mut() = "-dark".to_string();
        reconstructor4.size.set(3);
        reconstructor4.show_all_commands.set(false);
        reconstructor4.consume_power(3.0);
        reconstructor4.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 3.0 / 60.0);
        reconstructor4.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 30)]);
        reconstructor4.construct_time.set(60.0 * 30.0);
        reconstructor4.research_cost_multiplier.set(0.75);
        reconstructor4.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::stell(), crate::content::unit_types::UnitTypes::locus()]);
        Blocks::set_tank_refabricator(reconstructor4);

        let reconstructor5 = crate::world::blocks::units::reconstructor::Reconstructor::new("ship-refabricator");
        reconstructor5.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 15)]);
        *reconstructor5.region_suffix.borrow_mut() = "-dark".to_string();
        reconstructor5.size.set(3);
        reconstructor5.show_all_commands.set(false);
        reconstructor5.consume_power(2.5);
        reconstructor5.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 3.0 / 60.0);
        reconstructor5.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 40)]);
        reconstructor5.construct_time.set(60.0 * 50.0);
        reconstructor5.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::elude(), crate::content::unit_types::UnitTypes::avert()]);
        *reconstructor5.research_cost.borrow_mut() = Some(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 80)]);
        Blocks::set_ship_refabricator(reconstructor5);

        let reconstructor6 = crate::world::blocks::units::reconstructor::Reconstructor::new("mech-refabricator");
        reconstructor6.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 175), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150)]);
        *reconstructor6.region_suffix.borrow_mut() = "-dark".to_string();
        reconstructor6.size.set(3);
        reconstructor6.show_all_commands.set(false);
        reconstructor6.consume_power(2.5);
        reconstructor6.consume_liquid(crate::content::liquids::Liquids::hydrogen(), 3.0 / 60.0);
        reconstructor6.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 40)]);
        reconstructor6.construct_time.set(60.0 * 45.0);
        reconstructor6.research_cost_multiplier.set(0.75);
        reconstructor6.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::merui(), crate::content::unit_types::UnitTypes::cleroi()]);
        Blocks::set_mech_refabricator(reconstructor6);

        let reconstructor7 = crate::world::blocks::units::reconstructor::Reconstructor::new("prime-refabricator");
        reconstructor7.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 400)]);
        *reconstructor7.region_suffix.borrow_mut() = "-dark".to_string();
        reconstructor7.research_cost_multipliers.borrow_mut().put(crate::content::items::Items::thorium(), 0.2);
        reconstructor7.size.set(5);
        reconstructor7.show_all_commands.set(false);
        reconstructor7.consume_power(4.5);
        reconstructor7.consume_liquid(crate::content::liquids::Liquids::nitrogen(), 10.0 / 60.0);
        reconstructor7.consume_items(vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 100)]);
        reconstructor7.construct_time.set(60.0 * 60.0);
        reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::locus(), crate::content::unit_types::UnitTypes::precept()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::cleroi(), crate::content::unit_types::UnitTypes::anthicus()]); reconstructor7.upgrades.borrow_mut().push(vec![crate::content::unit_types::UnitTypes::avert(), crate::content::unit_types::UnitTypes::obviate()]);
        Blocks::set_prime_refabricator(reconstructor7);

        let unit_assembler8 = crate::world::blocks::units::unit_assembler::UnitAssembler::new("tank-assembler");
        unit_assembler8.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 650)]);
        *unit_assembler8.region_suffix.borrow_mut() = "-dark".to_string();
        unit_assembler8.size.set(5);
        unit_assembler8.plans.borrow_mut().push(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new(crate::content::unit_types::UnitTypes::vanquish(), 60.0 * 50.0, crate::type_::payload_stack::PayloadStack::list(&[(crate::content::unit_types::UnitTypes::stell() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 4), (crate::content::blocks::Blocks::tungsten_wall_large() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 10)]))); unit_assembler8.plans.borrow_mut().push(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new(crate::content::unit_types::UnitTypes::conquer(), 60.0 * 60.0 * 3.0, crate::type_::payload_stack::PayloadStack::list(&[(crate::content::unit_types::UnitTypes::locus() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 6), (crate::content::blocks::Blocks::carbide_wall_large() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 20)])));
        unit_assembler8.area_size.set(13);
        unit_assembler8.research_cost_multiplier.set(0.4);
        unit_assembler8.consume_power(2.5);
        unit_assembler8.consume_liquid(crate::content::liquids::Liquids::cyanogen(), 9.0 / 60.0);
        Blocks::set_tank_assembler(unit_assembler8);

        let unit_assembler9 = crate::world::blocks::units::unit_assembler::UnitAssembler::new("ship-assembler");
        unit_assembler9.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 550), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 900), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 400)]);
        *unit_assembler9.region_suffix.borrow_mut() = "-dark".to_string();
        unit_assembler9.size.set(5);
        unit_assembler9.plans.borrow_mut().push(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new(crate::content::unit_types::UnitTypes::quell(), 60.0 * 60.0, crate::type_::payload_stack::PayloadStack::list(&[(crate::content::unit_types::UnitTypes::elude() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 4), (crate::content::blocks::Blocks::beryllium_wall_large() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 12)]))); unit_assembler9.plans.borrow_mut().push(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new(crate::content::unit_types::UnitTypes::disrupt(), 60.0 * 60.0 * 3.0, crate::type_::payload_stack::PayloadStack::list(&[(crate::content::unit_types::UnitTypes::avert() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 6), (crate::content::blocks::Blocks::carbide_wall_large() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 20)])));
        unit_assembler9.area_size.set(13);
        unit_assembler9.consume_power(2.5);
        unit_assembler9.consume_liquid(crate::content::liquids::Liquids::cyanogen(), 12.0 / 60.0);
        Blocks::set_ship_assembler(unit_assembler9);

        let unit_assembler10 = crate::world::blocks::units::unit_assembler::UnitAssembler::new("mech-assembler");
        unit_assembler10.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 600), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 550), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 1000)]);
        *unit_assembler10.region_suffix.borrow_mut() = "-dark".to_string();
        unit_assembler10.size.set(5);
        unit_assembler10.plans.borrow_mut().push(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new(crate::content::unit_types::UnitTypes::tecta(), 60.0 * 70.0, crate::type_::payload_stack::PayloadStack::list(&[(crate::content::unit_types::UnitTypes::merui() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 5), (crate::content::blocks::Blocks::tungsten_wall_large() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 12)]))); unit_assembler10.plans.borrow_mut().push(crate::world::blocks::units::unit_assembler::AssemblerUnitPlan::new(crate::content::unit_types::UnitTypes::collaris(), 60.0 * 60.0 * 3.0, crate::type_::payload_stack::PayloadStack::list(&[(crate::content::unit_types::UnitTypes::cleroi() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 6), (crate::content::blocks::Blocks::carbide_wall_large() as &'static dyn crate::ctype::unlockable_content::UnlockableT, 20)])));
        unit_assembler10.area_size.set(13);
        unit_assembler10.consume_power(3.0);
        unit_assembler10.consume_liquid(crate::content::liquids::Liquids::cyanogen(), 12.0 / 60.0);
        Blocks::set_mech_assembler(unit_assembler10);

        let unit_assembler_module11 = crate::world::blocks::units::unit_assembler_module::UnitAssemblerModule::new("basic-assembler-module");
        unit_assembler_module11.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 500), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 400)]);
        unit_assembler_module11.consume_power(3.5);
        *unit_assembler_module11.region_suffix.borrow_mut() = "-dark".to_string();
        unit_assembler_module11.research_cost_multiplier.set(0.75);
        unit_assembler_module11.size.set(5);
        Blocks::set_basic_assembler_module(unit_assembler_module11);

        let repair_tower12 = crate::world::blocks::units::repair_tower::RepairTower::new("unit-repair-tower");
        repair_tower12.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 80)]);
        repair_tower12.size.set(2);
        repair_tower12.range.set(100.0);
        repair_tower12.heal_amount.set(1.5);
        repair_tower12.consume_power(1.0);
        repair_tower12.consume_liquid(crate::content::liquids::Liquids::ozone(), 3.0 / 60.0);
        Blocks::set_unit_repair_tower(repair_tower12);

    }

    /// `load()`, region "payloads" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_payloads() {
        let payload_conveyor1 = crate::world::blocks::payloads::payload_conveyor::PayloadConveyor::new("payload-conveyor");
        payload_conveyor1.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 10)]);
        payload_conveyor1.can_overdrive.set(false);
        Blocks::set_payload_conveyor(payload_conveyor1);

        let payload_router2 = crate::world::blocks::payloads::payload_router::PayloadRouter::new("payload-router");
        payload_router2.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 10)]);
        payload_router2.can_overdrive.set(false);
        Blocks::set_payload_router(payload_router2);

        let payload_conveyor3 = crate::world::blocks::payloads::payload_conveyor::PayloadConveyor::new("reinforced-payload-conveyor");
        payload_conveyor3.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 10)]);
        payload_conveyor3.move_time.set(35.0);
        payload_conveyor3.can_overdrive.set(false);
        payload_conveyor3.health.set(800);
        payload_conveyor3.research_cost_multiplier.set(4.0);
        payload_conveyor3.under_bullets.set(true);
        Blocks::set_reinforced_payload_conveyor(payload_conveyor3);

        let payload_router4 = crate::world::blocks::payloads::payload_router::PayloadRouter::new("reinforced-payload-router");
        payload_router4.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 15)]);
        payload_router4.move_time.set(35.0);
        payload_router4.health.set(800);
        payload_router4.can_overdrive.set(false);
        payload_router4.research_cost_multiplier.set(4.0);
        payload_router4.under_bullets.set(true);
        Blocks::set_reinforced_payload_router(payload_router4);

        let payload_mass_driver5 = crate::world::blocks::payloads::payload_mass_driver::PayloadMassDriver::new("payload-mass-driver");
        payload_mass_driver5.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 40), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 20)]);
        *payload_mass_driver5.region_suffix.borrow_mut() = "-dark".to_string();
        payload_mass_driver5.size.set(3);
        payload_mass_driver5.reload.set(45.0);
        payload_mass_driver5.charge_time.set(70.0);
        payload_mass_driver5.range.set(700.0);
        payload_mass_driver5.max_payload_size.set(2.5);
        payload_mass_driver5.fog_radius.set(5);
        payload_mass_driver5.consume_power(0.5);
        Blocks::set_payload_mass_driver(payload_mass_driver5);

        let payload_mass_driver6 = crate::world::blocks::payloads::payload_mass_driver::PayloadMassDriver::new("large-payload-mass-driver");
        payload_mass_driver6.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 120), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 30)]);
        *payload_mass_driver6.region_suffix.borrow_mut() = "-dark".to_string();
        payload_mass_driver6.size.set(5);
        payload_mass_driver6.reload.set(130.0);
        payload_mass_driver6.charge_time.set(100.0);
        payload_mass_driver6.range.set(2100.0);
        payload_mass_driver6.max_payload_size.set(4.0);
        payload_mass_driver6.consume_power(3.0);
        Blocks::set_large_payload_mass_driver(payload_mass_driver6);

        let payload_deconstructor7 = crate::world::blocks::payloads::payload_deconstructor::PayloadDeconstructor::new("small-deconstructor");
        payload_deconstructor7.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 70), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 25), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 50)]);
        *payload_deconstructor7.region_suffix.borrow_mut() = "-dark".to_string();
        payload_deconstructor7.item_capacity.set(100);
        payload_deconstructor7.item_buffer.set(payload_deconstructor7.item_capacity.get() - 20);
        payload_deconstructor7.consume_power(1.0);
        payload_deconstructor7.size.set(3);
        payload_deconstructor7.deconstruct_speed.set(3.0);
        payload_deconstructor7.separate_item_capacity.set(true);
        payload_deconstructor7.max_payload_size.set(3.0);
        Blocks::set_small_deconstructor(payload_deconstructor7);

        let payload_deconstructor8 = crate::world::blocks::payloads::payload_deconstructor::PayloadDeconstructor::new("deconstructor");
        payload_deconstructor8.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::carbide(), 50)]);
        *payload_deconstructor8.region_suffix.borrow_mut() = "-dark".to_string();
        payload_deconstructor8.item_capacity.set(320);
        payload_deconstructor8.item_buffer.set(payload_deconstructor8.item_capacity.get() - 20);
        payload_deconstructor8.consume_power(3.0);
        payload_deconstructor8.size.set(5);
        payload_deconstructor8.deconstruct_speed.set(6.0);
        payload_deconstructor8.separate_item_capacity.set(true);
        Blocks::set_deconstructor(payload_deconstructor8);

        let constructor9 = crate::world::blocks::payloads::constructor::Constructor::new("constructor");
        constructor9.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 40)]);
        *constructor9.region_suffix.borrow_mut() = "-dark".to_string();
        constructor9.has_power.set(true);
        constructor9.build_speed.set(0.6);
        constructor9.consume_power(2.5);
        constructor9.size.set(3);
        *constructor9.filter.borrow_mut() = vec![crate::content::blocks::Blocks::tungsten_wall_large(), crate::content::blocks::Blocks::beryllium_wall_large(), crate::content::blocks::Blocks::carbide_wall_large(), crate::content::blocks::Blocks::reinforced_surge_wall_large(), crate::content::blocks::Blocks::reinforced_liquid_container(), crate::content::blocks::Blocks::reinforced_container(), crate::content::blocks::Blocks::beam_node()];
        Blocks::set_constructor(constructor9);

        let constructor10 = crate::world::blocks::payloads::constructor::Constructor::new("large-constructor");
        constructor10.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::oxide(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 80)]);
        *constructor10.region_suffix.borrow_mut() = "-dark".to_string();
        constructor10.has_power.set(true);
        constructor10.build_speed.set(5.0);
        constructor10.max_block_size.set(4);
        constructor10.min_block_size.set(3);
        constructor10.size.set(5);
        constructor10.consume_power(5.0);
        Blocks::set_large_constructor(constructor10);

        let payload_loader11 = crate::world::blocks::payloads::payload_loader::PayloadLoader::new("payload-loader");
        payload_loader11.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 160), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 90)]);
        *payload_loader11.region_suffix.borrow_mut() = "-dark".to_string();
        payload_loader11.has_power.set(true);
        payload_loader11.consume_power(2.0);
        payload_loader11.size.set(3);
        payload_loader11.fog_radius.set(5);
        Blocks::set_payload_loader(payload_loader11);

        let payload_unloader12 = crate::world::blocks::payloads::payload_unloader::PayloadUnloader::new("payload-unloader");
        payload_unloader12.requirements(crate::type_::category::Category::units, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 140), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 220), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::tungsten(), 180)]);
        *payload_unloader12.region_suffix.borrow_mut() = "-dark".to_string();
        payload_unloader12.has_power.set(true);
        payload_unloader12.consume_power(2.0);
        payload_unloader12.size.set(3);
        payload_unloader12.fog_radius.set(5);
        Blocks::set_payload_unloader(payload_unloader12);

    }

    /// `load()`, region "sandbox" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_sandbox() {
        let power_source1 = crate::world::blocks::sandbox::power_source::PowerSource::new("power-source");
        power_source1.requirements_visible(crate::type_::category::Category::power, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        power_source1.power_production.set(1000000.0 / 60.0);
        power_source1.always_unlocked.set(true);
        Blocks::set_power_source(power_source1);

        let power_void2 = crate::world::blocks::sandbox::power_void::PowerVoid::new("power-void");
        power_void2.requirements_visible(crate::type_::category::Category::power, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        power_void2.always_unlocked.set(true);
        Blocks::set_power_void(power_void2);

        let item_source3 = crate::world::blocks::sandbox::item_source::ItemSource::new("item-source");
        item_source3.requirements_visible(crate::type_::category::Category::distribution, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        item_source3.always_unlocked.set(true);
        Blocks::set_item_source(item_source3);

        let item_void4 = crate::world::blocks::sandbox::item_void::ItemVoid::new("item-void");
        item_void4.requirements_visible(crate::type_::category::Category::distribution, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        item_void4.always_unlocked.set(true);
        Blocks::set_item_void(item_void4);

        let liquid_source5 = crate::world::blocks::sandbox::liquid_source::LiquidSource::new("liquid-source");
        liquid_source5.requirements_visible(crate::type_::category::Category::liquid, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        liquid_source5.always_unlocked.set(true);
        liquid_source5.floating.set(true);
        Blocks::set_liquid_source(liquid_source5);

        let liquid_void6 = crate::world::blocks::sandbox::liquid_void::LiquidVoid::new("liquid-void");
        liquid_void6.requirements_visible(crate::type_::category::Category::liquid, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        liquid_void6.always_unlocked.set(true);
        liquid_void6.floating.set(true);
        Blocks::set_liquid_void(liquid_void6);

        let payload_source7 = crate::world::blocks::payloads::payload_source::PayloadSource::new("payload-source");
        payload_source7.requirements_visible(crate::type_::category::Category::units, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        payload_source7.size.set(5);
        payload_source7.always_unlocked.set(true);
        Blocks::set_payload_source(payload_source7);

        let payload_void8 = crate::world::blocks::payloads::payload_void::PayloadVoid::new("payload-void");
        payload_void8.requirements_visible(crate::type_::category::Category::units, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        payload_void8.size.set(5);
        payload_void8.always_unlocked.set(true);
        Blocks::set_payload_void(payload_void8);

        let heat_producer9 = crate::world::blocks::heat::heat_producer::HeatProducer::new("heat-source");
        heat_producer9.requirements_visible(crate::type_::category::Category::crafting, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        let draw_default10 = crate::world::draw::draw_default::DrawDefault::new();
        let draw_heat_output11 = crate::world::draw::draw_heat_output::DrawHeatOutput::new();
        let draw_multi12 = crate::world::draw::draw_multi::DrawMulti::new_drawers(vec![draw_default10 as &'static dyn crate::world::draw::draw_block::DrawBlockT, draw_heat_output11 as &'static dyn crate::world::draw::draw_block::DrawBlockT]);
        heat_producer9.drawer.set(draw_multi12);
        heat_producer9.rotate_draw.set(false);
        heat_producer9.size.set(1);
        heat_producer9.heat_output.set(1000.0);
        heat_producer9.warmup_rate.set(1000.0);
        heat_producer9.region_rotated1.set(1);
        heat_producer9.item_capacity.set(0);
        heat_producer9.always_unlocked.set(true);
        *heat_producer9.ambient_sound.borrow_mut() = crate::gen_::Sounds::none();
        heat_producer9.all_database_tabs.set(true);
        Blocks::set_heat_source(heat_producer9);

        let target_dummy13 = crate::world::blocks::defense::target_dummy::TargetDummy::new("target-dummy");
        target_dummy13.requirements_visible(crate::type_::category::Category::defense, crate::world::meta::build_visibility::BuildVisibility::sandboxOnly(), vec![]);
        target_dummy13.size.set(2);
        target_dummy13.always_unlocked.set(true);
        Blocks::set_target_dummy(target_dummy13);

        let light_block14 = crate::world::blocks::power::light_block::LightBlock::new("illuminator");
        light_block14.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::lightingOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 12), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 8)]);
        light_block14.brightness.set(0.75);
        light_block14.radius.set(140.0);
        light_block14.consume_power(0.05);
        Blocks::set_illuminator(light_block14);

    }

    /// `load()`, region "legacy" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_legacy() {
        let legacy_mech_pad1 = crate::world::blocks::legacy::legacy_mech_pad::LegacyMechPad::new("legacy-mech-pad");
        let legacy_unit_factory2 = crate::world::blocks::legacy::legacy_unit_factory::LegacyUnitFactory::new("legacy-unit-factory");
        let legacy_unit_factory3 = crate::world::blocks::legacy::legacy_unit_factory::LegacyUnitFactory::new("legacy-unit-factory-air");
        legacy_unit_factory3.replacement.set(crate::content::blocks::Blocks::air_factory_opt());
        let legacy_unit_factory4 = crate::world::blocks::legacy::legacy_unit_factory::LegacyUnitFactory::new("legacy-unit-factory-ground");
        legacy_unit_factory4.replacement.set(crate::content::blocks::Blocks::ground_factory_opt());
        let legacy_command_center5 = crate::world::blocks::legacy::legacy_command_center::LegacyCommandCenter::new("command-center");
        legacy_command_center5.size.set(2);
    }

    /// `load()`, region "campaign" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_campaign() {
        let launch_pad1 = crate::world::blocks::campaign::launch_pad::LaunchPad::new("launch-pad");
        launch_pad1.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::legacyLaunchPadOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 350), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 140), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 150)]);
        launch_pad1.size.set(3);
        launch_pad1.item_capacity.set(100);
        launch_pad1.launch_time.set(60.0 * 20.0);
        launch_pad1.has_power.set(true);
        launch_pad1.accept_multiple_items.set(true);
        launch_pad1.consume_power(4.0);
        Blocks::set_launch_pad(launch_pad1);

        let launch_pad2 = crate::world::blocks::campaign::launch_pad::LaunchPad::new("advanced-launch-pad");
        launch_pad2.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::notLegacyLaunchPadOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 350), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 250), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 300), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 200)]);
        launch_pad2.size.set(4);
        launch_pad2.item_capacity.set(100);
        launch_pad2.launch_time.set(60.0 * 30.0);
        launch_pad2.liquid_capacity.set(40.0);
        launch_pad2.has_power.set(true);
        launch_pad2.draw_liquid.set(crate::content::liquids::Liquids::oil_opt());
        launch_pad2.consume_liquid(crate::content::liquids::Liquids::oil(), 9.0 / 60.0);
        launch_pad2.consume_power(8.0);
        Blocks::set_advanced_launch_pad(launch_pad2);

        let landing_pad3 = crate::world::blocks::campaign::landing_pad::LandingPad::new("landing-pad");
        landing_pad3.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::notLegacyLaunchPadOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 100)]);
        landing_pad3.size.set(4);
        landing_pad3.item_capacity.set(100);
        let radial_effect4 = crate::entities::effect::radial_effect::RadialEffect::new_effect_amount_spacing_length_offset_effect_rotation_offset(crate::content::fx::Fx::steam_cool_smoke().this(), 4, 90.0, 9.5, 180.0);
        landing_pad3.cooling_effect.set(radial_effect4);
        landing_pad3.liquid_capacity.set(3000.0);
        landing_pad3.consume_liquid_amount.set(1500.0);
        Blocks::set_landing_pad(landing_pad3);

        let accelerator5 = crate::world::blocks::campaign::accelerator::Accelerator::new("interplanetary-accelerator");
        accelerator5.requirements_visible(crate::type_::category::Category::effect, crate::world::meta::build_visibility::BuildVisibility::campaignOnly(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 16000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 11000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 13000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::titanium(), 12000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 6000), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 5000)]);
        accelerator5.research_cost_multiplier.set(0.1);
        accelerator5.power_buffer_requirement.set(1000000.0);
        accelerator5.size.set(7);
        accelerator5.has_power.set(true);
        accelerator5.consume_power(10.0);
        accelerator5.build_cost_multiplier.set(0.5);
        accelerator5.scaled_health.set(80.0);
        Blocks::set_interplanetary_accelerator(accelerator5);

    }

    /// `load()`, region "logic" (generated by tools/content2rs2.py).
    #[allow(clippy::all, unused_variables, unused_mut, unused_assignments)]
    fn load_logic() {
        let message_block1 = crate::world::blocks::logic::message_block::MessageBlock::new("message");
        message_block1.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 5)]);
        Blocks::set_message(message_block1);

        let switch_block2 = crate::world::blocks::logic::switch_block::SwitchBlock::new("switch");
        switch_block2.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 5), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 5)]);
        Blocks::set_switch_block(switch_block2);

        let logic_block3 = crate::world::blocks::logic::logic_block::LogicBlock::new("micro-processor");
        logic_block3.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 90), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50)]);
        logic_block3.instructions_per_tick.set(2);
        logic_block3.size.set(1);
        Blocks::set_micro_processor(logic_block3);

        let logic_block4 = crate::world::blocks::logic::logic_block::LogicBlock::new("logic-processor");
        logic_block4.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 320), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 60), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 50)]);
        logic_block4.instructions_per_tick.set(8);
        logic_block4.range.set((8 * 22) as f32);
        logic_block4.size.set(2);
        Blocks::set_logic_processor(logic_block4);

        let logic_block5 = crate::world::blocks::logic::logic_block::LogicBlock::new("hyper-processor");
        logic_block5.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 450), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::thorium(), 75), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 50)]);
        logic_block5.consume_liquid(crate::content::liquids::Liquids::cryofluid(), 0.08);
        logic_block5.has_liquids.set(true);
        logic_block5.instructions_per_tick.set(25);
        logic_block5.range.set((8 * 42) as f32);
        logic_block5.size.set(3);
        Blocks::set_hyper_processor(logic_block5);

        let memory_block6 = crate::world::blocks::logic::memory_block::MemoryBlock::new("memory-cell");
        memory_block6.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30)]);
        memory_block6.memory_capacity.set(64);
        Blocks::set_memory_cell(memory_block6);

        let memory_block7 = crate::world::blocks::logic::memory_block::MemoryBlock::new("memory-bank");
        memory_block7.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 80), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 30), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::copper(), 30)]);
        memory_block7.memory_capacity.set(512);
        memory_block7.size.set(2);
        Blocks::set_memory_bank(memory_block7);

        let logic_display8 = crate::world::blocks::logic::logic_display::LogicDisplay::new("logic-display");
        logic_display8.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 50), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 50)]);
        logic_display8.display_size.set(80);
        logic_display8.size.set(3);
        Blocks::set_logic_display(logic_display8);

        let logic_display9 = crate::world::blocks::logic::logic_display::LogicDisplay::new("large-logic-display");
        logic_display9.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 200), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 150), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 100), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 75)]);
        logic_display9.display_size.set(176);
        logic_display9.size.set(6);
        Blocks::set_large_logic_display(logic_display9);

        let tileable_logic_display10 = crate::world::blocks::logic::tileable_logic_display::TileableLogicDisplay::new("tile-logic-display");
        tileable_logic_display10.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::lead(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::metaglass(), 8), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::phase_fabric(), 3)]);
        Blocks::set_tile_logic_display(tileable_logic_display10);

        let canvas_block11 = crate::world::blocks::logic::canvas_block::CanvasBlock::new("canvas");
        canvas_block11.requirements_visible(crate::type_::category::Category::logic, crate::world::meta::build_visibility::BuildVisibility::shown(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 10)]);
        canvas_block11.canvas_size.set(12);
        canvas_block11.padding.set(7.0 / 4.0 * 2.0);
        canvas_block11.size.set(2);
        Blocks::set_canvas(canvas_block11);

        let canvas_block12 = crate::world::blocks::logic::canvas_block::CanvasBlock::new("large-canvas");
        canvas_block12.requirements_visible(crate::type_::category::Category::logic, crate::world::meta::build_visibility::BuildVisibility::shown(), vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::silicon(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 15), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::surge_alloy(), 5)]);
        canvas_block12.canvas_size.set(24);
        canvas_block12.padding.set(7.0 / 4.0 * 2.0);
        canvas_block12.size.set(3);
        canvas_block12.set_palette_from_string("452b3f\n8a5865\ne08d51\nfabf61\nf5eeb0\n2c5e3b\n609c4f\nc6cc54\n78c2d6\n5479b0\n56546e\n839fa6\ne0d3c8\nf05b5b\n8f325f\neb6c98\n");
        Blocks::set_large_canvas(canvas_block12);

        let message_block13 = crate::world::blocks::logic::message_block::MessageBlock::new("reinforced-message");
        message_block13.requirements(crate::type_::category::Category::logic, vec![crate::type_::item_stack::ItemStack::new(crate::content::items::Items::graphite(), 10), crate::type_::item_stack::ItemStack::new(crate::content::items::Items::beryllium(), 5)]);
        message_block13.health.set(100);
        message_block13.crush_fragile.set(true);
        Blocks::set_reinforced_message(message_block13);

        let logic_block14 = crate::world::blocks::logic::logic_block::LogicBlock::new("world-processor");
        logic_block14.requirements_visible(crate::type_::category::Category::logic, crate::world::meta::build_visibility::BuildVisibility::worldProcessorOnly(), vec![]);
        logic_block14.can_overdrive.set(false);
        logic_block14.targetable.set(false);
        logic_block14.instructions_per_tick.set(8);
        logic_block14.force_dark.set(true);
        logic_block14.privileged.set(true);
        logic_block14.size.set(1);
        logic_block14.max_instructions_per_tick.set(1000);
        logic_block14.range.set(f32::MAX);
        Blocks::set_world_processor(logic_block14);

        let memory_block15 = crate::world::blocks::logic::memory_block::MemoryBlock::new("world-cell");
        memory_block15.requirements_visible(crate::type_::category::Category::logic, crate::world::meta::build_visibility::BuildVisibility::worldProcessorOnly(), vec![]);
        memory_block15.targetable.set(false);
        memory_block15.privileged.set(true);
        memory_block15.memory_capacity.set(512);
        memory_block15.force_dark.set(true);
        Blocks::set_world_cell(memory_block15);

        let message_block16 = crate::world::blocks::logic::message_block::MessageBlock::new("world-message");
        message_block16.requirements_visible(crate::type_::category::Category::logic, crate::world::meta::build_visibility::BuildVisibility::worldProcessorOnly(), vec![]);
        message_block16.targetable.set(false);
        message_block16.privileged.set(true);
        Blocks::set_world_message(message_block16);

        let switch_block17 = crate::world::blocks::logic::switch_block::SwitchBlock::new("world-switch");
        switch_block17.requirements_visible(crate::type_::category::Category::logic, crate::world::meta::build_visibility::BuildVisibility::worldProcessorOnly(), vec![]);
        switch_block17.targetable.set(false);
        switch_block17.privileged.set(true);
        Blocks::set_world_switch(switch_block17);

    }
}
