//! Not a Java test: `DataPatcher` applying patches to vanilla content, new content assets, and undoing everything.
use mindustry::ctype::content_type::ContentType;
use mindustry::mod_::data::content_asset::ContentAsset;
use mindustry::mod_::data::patch_asset::PatchAsset;
use mindustry::mod_::data_manager::DataManager;
use mindustry::mod_::data_patcher::DataPatcher;
use mindustry::vars::Vars;
use mindustry_tests::launch_application;

#[test]
fn data_patcher() {
    launch_application(true);

    let wall = mindustry::world::block::Block::of(mindustry::content::blocks::Blocks::copper_wall());
    let before = wall.health.get();
    let hardness_before = mindustry::content::items::Items::copper().hardness.get();

    let patcher = DataPatcher::new();
    let good = DataManager::wrap(PatchAsset::new(r#"{"name":"test","block":{"copper-wall":{"health":9999}},"item":{"copper":{"hardness":7}}}"#));
    let bad = DataManager::wrap(PatchAsset::new(r#"{"block":{"nonexistent-wall":{"health":1},"copper-wall":{"nothere":1}}}"#));
    let content = DataManager::wrap(ContentAsset::new("test-item.json", ContentType::item, r#"{"color":"ff0000","hardness":2}"#));
    patcher.apply(&[good.clone(), bad.clone()], std::slice::from_ref(&content));

    assert_eq!(wall.health.get(), 9999);
    assert_eq!(mindustry::content::items::Items::copper().hardness.get(), 7);
    assert!(patcher.is_patched(wall));
    assert_eq!(good.borrow().as_any().downcast_ref::<PatchAsset>().unwrap().base.name, "test");
    assert!(!bad.borrow().as_any().downcast_ref::<PatchAsset>().unwrap().warnings.is_empty());
    assert!(Vars::content().get_names_by(ContentType::item).get(&"dp-test-item".to_string()).is_some(), "added item");
    assert_eq!(patcher.get_added_content().len(), 1);

    patcher.unapply();
    assert_eq!(wall.health.get(), before);
    assert_eq!(mindustry::content::items::Items::copper().hardness.get(), hardness_before);
    assert!(!patcher.is_patched(wall));
    assert!(Vars::content().get_names_by(ContentType::item).get(&"dp-test-item".to_string()).is_none(), "item removed");
}
