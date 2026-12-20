//! `Planet.saveRules/loadRules/saveStats/loadStats`: the campaign rules and stats make a round trip through the settings.
use arc_core::core::Core;
use arc_core::settings::Settings;
use mindustry::content::planets::Planets;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::game::difficulty::Difficulty;
use mindustry::vars::Vars;

#[test]
fn campaign_rules_and_stats_round_trip() {
    Vars::set_headless(true);
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    ContentLoader::create_base_content();
    Vars::content().initialize(ContentStage::Init);

    let planet = Planets::serpulo();
    {
        let mut r = planet.campaign_rules.borrow_mut();
        r.difficulty = Difficulty::hard;
        r.fog = true;
        r.sector_invasion = true;
    }
    planet.save_rules();
    *planet.campaign_rules.borrow_mut() = mindustry::game::campaign_rules::CampaignRules::default();
    planet.load_rules();
    {
        let r = planet.campaign_rules.borrow();
        assert!(r.difficulty == Difficulty::hard);
        assert!(r.fog && r.sector_invasion && !r.hide_spawns);
    }

    {
        let mut s = planet.stats();
        s.playtime = 123456;
        s.sectors_captured = 4;
        s.units_produced.put(UnitTypes::dagger(), 7);
    }
    planet.save_stats();
    *planet.stats() = mindustry::game::campaign_stats::CampaignStats::new();
    planet.load_stats();
    let s = planet.stats();
    assert_eq!(s.playtime, 123456);
    assert_eq!(s.sectors_captured, 4);
    assert_eq!(s.units_produced.get(UnitTypes::dagger(), 0), 7);
}
