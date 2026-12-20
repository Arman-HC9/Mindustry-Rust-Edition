//! The schematics manager: add/remove/load files, loadouts cache, plans, base64 round trip.
use std::rc::Rc;

use arc_core::files::fi::Fi;
use mindustry::content::blocks::Blocks;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::core::content_loader::ContentLoader;
use mindustry::game::schematics::Schematics;
use mindustry::vars::Vars;

#[test]
fn schematics_manager() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    mindustry::ai::unit_command::UnitCommand::load_all();
    Items::load();
    mindustry::ai::unit_stance::UnitStance::load_all();
    mindustry::content::status_effects::StatusEffects::load();
    Liquids::load();
    mindustry::content::bullets::Bullets::load();
    mindustry::content::unit_types::UnitTypes::load();
    Blocks::load();
    mindustry::content::loadouts::Loadouts::load();

    let dir = std::env::temp_dir().join(format!("schem-mgr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    Vars::set_schematic_directory(Some(Fi::new(&format!("{}/", dir.display()))));

    let mgr = Schematics::new();
    mgr.load();
    assert!(mgr.all().is_empty());
    // the four basic loadouts are default loadouts of their cores
    let shard = Blocks::core_shard();
    assert!(mgr.get_default_loadout(shard).is_some());
    assert_eq!(Schematics::get_max_launch_size(shard), shard.size.get() + 10);

    // add a copy of the shard loadout as a custom schematic
    let base = mindustry::content::loadouts::Loadouts::basic_shard();
    let mut copy = base.copy_data();
    copy.tags.put("name".to_string(), "my test".to_string());
    let added = mgr.add(copy);
    assert!(added.file.as_ref().unwrap().exists());
    assert_eq!(mgr.all().len(), 1);
    assert_eq!(mgr.get_loadouts(shard).len(), 2);

    // a second manager reads it back from the directory
    let mgr2 = Schematics::new();
    mgr2.load();
    assert_eq!(mgr2.all().len(), 1);
    assert_eq!(mgr2.all()[0].name(), "my test");

    // base64 round trip
    let mut again = added.copy_data();
    let b64 = mgr.write_base64(&mut again);
    assert!(b64.starts_with("bXNjaAB") || b64.starts_with("bXNjaAF"));
    let back = Schematics::read_base64(&b64);
    assert_eq!(back.tiles.len(), added.tiles.len());

    // plans are centered on x,y
    let plans = mgr.to_plans_check_hidden(&added, 50, 50, false);
    assert_eq!(plans.len(), added.tiles.len());

    mgr.remove(&Rc::clone(&added));
    assert!(mgr.all().is_empty());
    assert!(!added.file.as_ref().unwrap().exists());
    let _ = std::fs::remove_dir_all(&dir);
}
