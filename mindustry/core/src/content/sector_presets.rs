// port of: Mindustry-160.8/core/src/mindustry/content/SectorPresets.java

use crate::content::planets::Planets;
use crate::maps::sector_submissions::SectorSubmissions;
use crate::type_::sector_preset::SectorPreset;

pub struct SectorPresets;

crate::content_statics! {
    SectorPresets {
        ground_zero ground_zero_opt set_ground_zero: &'static SectorPreset,
        salt_flats salt_flats_opt set_salt_flats: &'static SectorPreset,
        testing_grounds testing_grounds_opt set_testing_grounds: &'static SectorPreset,
        frozen_forest frozen_forest_opt set_frozen_forest: &'static SectorPreset,
        biomass_facility biomass_facility_opt set_biomass_facility: &'static SectorPreset,
        tainted_woods tainted_woods_opt set_tainted_woods: &'static SectorPreset,
        cratered_battleground cratered_battleground_opt set_cratered_battleground: &'static SectorPreset,
        ruinous_shores ruinous_shores_opt set_ruinous_shores: &'static SectorPreset,
        perilous_harbor perilous_harbor_opt set_perilous_harbor: &'static SectorPreset,
        facility32m facility32m_opt set_facility32m: &'static SectorPreset,
        windswept_islands windswept_islands_opt set_windswept_islands: &'static SectorPreset,
        stained_mountains stained_mountains_opt set_stained_mountains: &'static SectorPreset,
        extraction_outpost extraction_outpost_opt set_extraction_outpost: &'static SectorPreset,
        coastline coastline_opt set_coastline: &'static SectorPreset,
        weathered_channels weathered_channels_opt set_weathered_channels: &'static SectorPreset,
        naval_fortress naval_fortress_opt set_naval_fortress: &'static SectorPreset,
        frontier frontier_opt set_frontier: &'static SectorPreset,
        fungal_pass fungal_pass_opt set_fungal_pass: &'static SectorPreset,
        infested_canyons infested_canyons_opt set_infested_canyons: &'static SectorPreset,
        atolls atolls_opt set_atolls: &'static SectorPreset,
        sunken_pier sunken_pier_opt set_sunken_pier: &'static SectorPreset,
        mycelial_bastion mycelial_bastion_opt set_mycelial_bastion: &'static SectorPreset,
        overgrowth overgrowth_opt set_overgrowth: &'static SectorPreset,
        tar_fields tar_fields_opt set_tar_fields: &'static SectorPreset,
        impact0078 impact0078_opt set_impact0078: &'static SectorPreset,
        desolate_rift desolate_rift_opt set_desolate_rift: &'static SectorPreset,
        nuclear_complex nuclear_complex_opt set_nuclear_complex: &'static SectorPreset,
        littoral_shipyard littoral_shipyard_opt set_littoral_shipyard: &'static SectorPreset,
        planetary_terminal planetary_terminal_opt set_planetary_terminal: &'static SectorPreset,
        onset onset_opt set_onset: &'static SectorPreset,
        aegis aegis_opt set_aegis: &'static SectorPreset,
        lake lake_opt set_lake: &'static SectorPreset,
        intersect intersect_opt set_intersect: &'static SectorPreset,
        atlas atlas_opt set_atlas: &'static SectorPreset,
        split split_opt set_split: &'static SectorPreset,
        basin basin_opt set_basin: &'static SectorPreset,
        marsh marsh_opt set_marsh: &'static SectorPreset,
        peaks peaks_opt set_peaks: &'static SectorPreset,
        ravine ravine_opt set_ravine: &'static SectorPreset,
        caldera caldera_opt set_caldera: &'static SectorPreset,
        stronghold stronghold_opt set_stronghold: &'static SectorPreset,
        crevice crevice_opt set_crevice: &'static SectorPreset,
        siege siege_opt set_siege: &'static SectorPreset,
        crossroads crossroads_opt set_crossroads: &'static SectorPreset,
        karst karst_opt set_karst: &'static SectorPreset,
        origin origin_opt set_origin: &'static SectorPreset,
    }
}

impl SectorPresets {
    pub fn load() {
        // region serpulo

        let p = SectorPreset::new("groundZero", Planets::serpulo(), 15);
        p.always_unlocked.set(true);
        p.add_starting_items.set(true);
        p.capture_wave.set(10);
        p.difficulty.set(1.0);
        p.override_launch_defaults.set(true);
        p.no_lighting.set(true);
        p.start_wave_time_multiplier.set(3.0);
        Self::set_ground_zero(p);

        let p = SectorPreset::new("saltFlats", Planets::serpulo(), 101);
        p.difficulty.set(5.0);
        Self::set_salt_flats(p);

        let p = SectorPreset::new("testingGrounds", Planets::serpulo(), 3);
        p.difficulty.set(7.0);
        p.capture_wave.set(33);
        Self::set_testing_grounds(p);

        let p = SectorPreset::new("frozenForest", Planets::serpulo(), 86);
        p.capture_wave.set(15);
        p.difficulty.set(2.0);
        Self::set_frozen_forest(p);

        let p = SectorPreset::new("biomassFacility", Planets::serpulo(), 81);
        p.capture_wave.set(20);
        p.difficulty.set(3.0);
        Self::set_biomass_facility(p);

        let p = SectorPreset::new("taintedWoods", Planets::serpulo(), 221);
        p.capture_wave.set(33);
        p.difficulty.set(5.0);
        Self::set_tainted_woods(p);

        let p = SectorPreset::new("crateredBattleground", Planets::serpulo(), 18);
        p.capture_wave.set(20);
        p.difficulty.set(2.0);
        Self::set_cratered_battleground(p);

        let p = SectorPreset::new("ruinousShores", Planets::serpulo(), 213);
        p.capture_wave.set(30);
        p.difficulty.set(3.0);
        Self::set_ruinous_shores(p);

        let p = SectorPreset::new("perilousHarbor", Planets::serpulo(), 47);
        p.difficulty.set(4.0);
        Self::set_perilous_harbor(p);

        let p = SectorPreset::new("facility32m", Planets::serpulo(), 64);
        p.capture_wave.set(25);
        p.difficulty.set(4.0);
        Self::set_facility32m(p);

        let p = SectorPreset::new("windsweptIslands", Planets::serpulo(), 246);
        p.capture_wave.set(30);
        p.difficulty.set(4.0);
        Self::set_windswept_islands(p);

        let p = SectorPreset::new("stainedMountains", Planets::serpulo(), 20);
        p.capture_wave.set(30);
        p.difficulty.set(3.0);
        Self::set_stained_mountains(p);

        let p = SectorPreset::new("extractionOutpost", Planets::serpulo(), 165);
        p.difficulty.set(5.0);
        Self::set_extraction_outpost(p);

        let p = SectorPreset::new("coastline", Planets::serpulo(), 108);
        p.capture_wave.set(30);
        p.difficulty.set(5.0);
        Self::set_coastline(p);

        let p = SectorPreset::new("weatheredChannels", Planets::serpulo(), 39);
        p.capture_wave.set(40);
        p.difficulty.set(9.0);
        Self::set_weathered_channels(p);

        let p = SectorPreset::new("navalFortress", Planets::serpulo(), 216);
        p.difficulty.set(8.0);
        Self::set_naval_fortress(p);

        let p = SectorPreset::new("frontier", Planets::serpulo(), 50);
        p.difficulty.set(4.0);
        Self::set_frontier(p);

        let p = SectorPreset::new("fungalPass", Planets::serpulo(), 21);
        p.difficulty.set(2.0);
        Self::set_fungal_pass(p);

        let p = SectorPreset::new("infestedCanyons", Planets::serpulo(), 210);
        p.difficulty.set(4.0);
        Self::set_infested_canyons(p);

        let p = SectorPreset::new("atolls", Planets::serpulo(), 1);
        p.difficulty.set(7.0);
        Self::set_atolls(p);

        let p = SectorPreset::new("sunkenPier", Planets::serpulo(), -1);
        p.capture_wave.set(50);
        p.difficulty.set(8.0);
        Self::set_sunken_pier(p);

        let p = SectorPreset::new("mycelialBastion", Planets::serpulo(), 260);
        p.difficulty.set(8.0);
        Self::set_mycelial_bastion(p);

        let p = SectorPreset::new("overgrowth", Planets::serpulo(), 134);
        p.difficulty.set(5.0);
        Self::set_overgrowth(p);

        let p = SectorPreset::new("tarFields", Planets::serpulo(), 23);
        p.capture_wave.set(40);
        p.difficulty.set(5.0);
        Self::set_tar_fields(p);

        let p = SectorPreset::new("impact0078", Planets::serpulo(), 227);
        p.capture_wave.set(45);
        p.difficulty.set(7.0);
        Self::set_impact0078(p);

        let p = SectorPreset::new("desolateRift", Planets::serpulo(), 123);
        p.capture_wave.set(18);
        p.difficulty.set(8.0);
        Self::set_desolate_rift(p);

        let p = SectorPreset::new("nuclearComplex", Planets::serpulo(), 130);
        p.capture_wave.set(50);
        p.difficulty.set(7.0);
        Self::set_nuclear_complex(p);

        let p = SectorPreset::new("littoralShipyard", Planets::serpulo(), 204);
        p.difficulty.set(9.0);
        Self::set_littoral_shipyard(p);

        let p = SectorPreset::new("planetaryTerminal", Planets::serpulo(), 93);
        p.difficulty.set(10.0);
        p.is_last_sector.set(true);
        Self::set_planetary_terminal(p);

        SectorSubmissions::register_sectors();

        let p = SectorPreset::new("onset", Planets::erekir(), 10);
        p.always_unlocked.set(true);
        p.difficulty.set(1.0);
        Self::set_onset(p);

        let p = SectorPreset::new("aegis", Planets::erekir(), 88);
        p.difficulty.set(3.0);
        Self::set_aegis(p);

        let p = SectorPreset::new("lake", Planets::erekir(), 41);
        p.difficulty.set(4.0);
        Self::set_lake(p);

        let p = SectorPreset::new("intersect", Planets::erekir(), 36);
        p.difficulty.set(5.0);
        p.capture_wave.set(9);
        p.attack_after_waves.set(true);
        Self::set_intersect(p);

        let p = SectorPreset::new("atlas", Planets::erekir(), 14);
        p.difficulty.set(5.0);
        Self::set_atlas(p);

        let p = SectorPreset::new("split", Planets::erekir(), 19);
        p.difficulty.set(2.0);
        Self::set_split(p);

        let p = SectorPreset::new("basin", Planets::erekir(), 29);
        p.difficulty.set(6.0);
        Self::set_basin(p);

        let p = SectorPreset::new("marsh", Planets::erekir(), 25);
        p.difficulty.set(4.0);
        Self::set_marsh(p);

        let p = SectorPreset::new("peaks", Planets::erekir(), 30);
        p.difficulty.set(3.0);
        Self::set_peaks(p);

        let p = SectorPreset::new("ravine", Planets::erekir(), 39);
        p.difficulty.set(4.0);
        p.capture_wave.set(24);
        Self::set_ravine(p);

        let p = SectorPreset::new("caldera-erekir", Planets::erekir(), 43);
        p.difficulty.set(4.0);
        Self::set_caldera(p);

        let p = SectorPreset::new("stronghold", Planets::erekir(), 18);
        p.difficulty.set(7.0);
        Self::set_stronghold(p);

        let p = SectorPreset::new("crevice", Planets::erekir(), 3);
        p.difficulty.set(6.0);
        p.capture_wave.set(46);
        Self::set_crevice(p);

        let p = SectorPreset::new("siege", Planets::erekir(), 58);
        p.difficulty.set(8.0);
        Self::set_siege(p);

        let p = SectorPreset::new("crossroads", Planets::erekir(), 37);
        p.difficulty.set(7.0);
        Self::set_crossroads(p);

        let p = SectorPreset::new("karst", Planets::erekir(), 5);
        p.difficulty.set(9.0);
        p.capture_wave.set(10);
        Self::set_karst(p);

        let p = SectorPreset::new("origin", Planets::erekir(), 12);
        p.difficulty.set(10.0);
        p.is_last_sector.set(true);
        Self::set_origin(p);

    }
}
