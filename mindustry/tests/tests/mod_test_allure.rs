// port of: Mindustry-160.8/tests/src/test/java/ModTestAllure.java

//! Grabs a version-locked allure-mod commit and makes sure its content is parsed correctly. This mod was chosen because it is written solely
//! in (h)json, it is probably the mod with the most json (a lot of classes), and it is popular.
//!
//! Needs the network, so it is not run by default: `cargo test -p mindustry-tests --test mod_test_allure -- --ignored --nocapture`
//! (`MOD_TEST_FILE=<zip>` uses a local copy of the archive).

#[path = "generic_mod_test.rs"]
mod generic_mod_test;

use generic_mod_test::{check_existence, grab_mod};
use mindustry::ctype::content_type::ContentType;
use mindustry::gen_::Groups;
use mindustry::type_::unit_type::UnitType;
use mindustry::vars::Vars;

#[test]
#[ignore = "downloads a mod"]
fn begin() {
    // As of September 5 2026, the Allure repository has been deleted or made private: this is an archived commit.
    grab_mod("https://github.com/JasonP01/AllureMod/archive/b6e3d4b831b6c8f81d8d366560029aec8759de89.zip");
    check_existence("allure");

    let content = Vars::content().get_by_name(ContentType::unit, Some("allure-0b11-exodus")).expect("A mod unit must be loaded.");
    let type_ = content.find_class::<UnitType>().expect("UnitType");
    assert!(!type_.weapons.borrow().is_empty(), "A mod unit must have a weapon.");

    let map = Vars::maps().load_internal_map("serpulo/groundZero");
    Vars::world().load_map(&map).unwrap_or_else(|e| panic!("{e}"));

    let unit = type_.spawn_default(0.0, 0.0);

    // check for crash
    unit.update();

    assert!(unit.health() > 0.0, "Unit must be spawned and alive.");
    assert!(Groups::unit().size() > 0, "Unit must be spawned and alive.");

    // just an extra sanity check
    let modded = Vars::content().units().iter().filter(|u| u.minfo.borrow().mod_.is_some()).count();
    println!("Modded units: {modded}");
    let failed = Vars::mods().list()[0].errored_content.borrow().len();
    println!("Content that failed to load: {failed}");
}
