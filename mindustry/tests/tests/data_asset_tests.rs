// port of: Mindustry-160.8/tests/src/test/java/DataAssetTests.java
use std::rc::Rc;

use mindustry::ctype::content::ContentT;
use mindustry::ctype::content_type::ContentType;
use mindustry::game::team::Team;
use mindustry::mod_::data::content_asset::ContentAsset;
use mindustry::mod_::data_manager::DataManager;
use mindustry::vars::Vars;
use mindustry_tests::launch_application;

fn find(type_: ContentType, name: &str) -> Option<&'static dyn ContentT> {
    Vars::content().get_by_name(type_, Some(&format!("dp-{name}")))
}

fn load_content(type_: ContentType, name: &str, data: &str) {
    Vars::state().data.load(vec![DataManager::wrap(ContentAsset::new(&format!("{name}.json"), type_, data))]);
}

fn warnings() -> Vec<String> {
    let first = Vars::state().data.get_content()[0].clone();
    let b = first.borrow();
    b.as_any().downcast_ref::<ContentAsset>().unwrap().warnings.clone()
}

fn reset() {
    Vars::logic().reset();
}

fn basic_item() {
    let total_items = Vars::content().items().len();

    load_content(ContentType::item, "testitem", "name: 'Test Item'\nhardness: 10\n");

    let it = find(ContentType::item, "testitem").expect("item loaded");
    let item = it.find_class::<mindustry::type_::item::Item>().unwrap();
    assert_eq!(item.hardness.get(), 10);
    assert_eq!(item.localized_name.borrow().as_str(), "Test Item");

    reset();

    assert_eq!(total_items, Vars::content().items().len(), "Item content must be properly reset");
    assert!(find(ContentType::item, "testitem").is_none(), "Item must be properly removed from map");
}

fn basic_unit() {
    load_content(
        ContentType::unit,
        "testunit",
        "name: 'Test Unit'\ntype: tank\nweapons: [\n    {\n        mirror: true\n        bullet: {\n            damage: 10\n            type: Laser\n            length: 1000\n        }\n    }\n]\n",
    );

    let it = find(ContentType::unit, "testunit").expect("unit loaded");
    let unit = mindustry::type_::unit_type::UnitType::of(it);
    let created = unit.create(Team::sharded());
    assert!(created.as_tankc().is_some(), "must be a TankUnit");
    assert_eq!(unit.localized_name.borrow().as_str(), "Test Unit");
    assert_eq!(unit.weapons.borrow().len(), 2);
}

fn no_content_added_with_error() {
    load_content(ContentType::block, "badblock", "name: 'This will explode'\ntype: Bad\n");

    assert!(find(ContentType::block, "badblock").is_none(), "Content should not be loaded when an error occurs");
    assert_eq!(warnings().len(), 1, "{:?}", warnings());
}

fn no_null_fields_allowed() {
    load_content(ContentType::block, "badblock", "name: 'This will explode'\nflags: null\n");

    assert!(find(ContentType::block, "badblock").is_none(), "Content should not be loaded when an error occurs");
    assert_eq!(warnings().len(), 1, "{:?}", warnings());
    assert!(format!("{:?}", warnings()).contains("null"), "Warnings must contain mention of field being null: {:?}", warnings());
}

#[test]
fn data_asset_tests() {
    launch_application(false);
    let _: Option<Rc<()>> = None;

    for (name, f) in [("basic_item", basic_item as fn()), ("basic_unit", basic_unit), ("no_content_added_with_error", no_content_added_with_error), ("no_null_fields_allowed", no_null_fields_allowed)] {
        reset();
        eprintln!("--- {name}");
        f();
        reset();
    }
}
