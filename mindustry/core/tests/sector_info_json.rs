//! `Sector.saveInfo` / `Sector.loadInfo`: the sector info makes a round trip through the settings (UBJSON).
use arc_core::core::Core;
use arc_core::settings::Settings;
use mindustry::content::items::Items;
use mindustry::content::planets::Planets;
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::game::sector_info::{ExportStat, ItemKey};
use mindustry::vars::Vars;

#[test]
fn sector_info_round_trip() {
    Vars::set_headless(true);
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    ContentLoader::create_base_content();
    Vars::content().initialize(ContentStage::Init);

    let sector = Planets::serpulo().sectors.borrow()[5].clone();
    {
        let mut info = sector.info.borrow_mut();
        info.wave = 12;
        info.attempts = 3;
        info.waves = false;
        info.name = Some("Base Alpha".to_string());
        info.icon = Some("star".to_string());
        info.items.add_amount(Items::copper(), 250);
        let mut stat = ExportStat::new();
        stat.mean = 1.5;
        info.production.put(ItemKey(Items::copper()), stat);
        info.destination = Some(Planets::serpulo().sectors.borrow()[7].clone());
        info.shown = true;
    }
    sector.save_info();
    sector.info.replace(mindustry::game::sector_info::SectorInfo::new());
    assert_eq!(sector.info.borrow().wave, 1);

    sector.load_info();
    let info = sector.info.borrow();
    assert_eq!(info.wave, 12);
    assert_eq!(info.attempts, 3);
    assert!(!info.waves);
    assert_eq!(info.name.as_deref(), Some("Base Alpha"));
    assert_eq!(info.icon.as_deref(), Some("star"));
    assert_eq!(info.items.get(Items::copper()), 250);
    assert!((info.production.get(&ItemKey(Items::copper())).unwrap().mean - 1.5).abs() < 1e-6);
    assert_eq!(info.destination.as_ref().unwrap().id, 7);
    assert!(info.shown);
}
