// port of: Mindustry-160.8/tests/src/test/java/GenericModTest.java

//! The helpers of the tests that load a real mod (the base class of the Java tests): included by them as a module, no test of its own.
#![allow(dead_code)]

use mindustry::vars::Vars;
use mindustry_tests::{launch_application, test_data_folder};

/// `grabMod(String url)`: grabs a mod and puts it in the mod folder. `MOD_TEST_FILE=<zip>` uses a file that is already there.
pub fn grab_mod(url: &str) {
    // clear older mods
    let _ = std::fs::remove_dir_all(test_data_folder());
    let mods = test_data_folder().join("mods");
    std::fs::create_dir_all(&mods).unwrap();
    let target = mods.join(format!("test_mod.{}", if url.ends_with("jar") { "jar" } else { "zip" }));

    if let Some(file) = std::env::var_os("MOD_TEST_FILE") {
        std::fs::copy(file, &target).expect("MOD_TEST_FILE");
    } else {
        let out = target.clone();
        arc_core::util::http::Http::get(url).timeout(20000).block(move |mut response| {
            std::fs::write(&out, response.get_result()).expect("write the mod");
            Ok(())
        });
        assert!(target.exists(), "the mod could not be downloaded: {url}");
    }

    launch_application(false);
}

/// `checkExistence(String modName)`
pub fn check_existence(mod_name: &str) {
    let mods = Vars::mods();
    assert!(!mods.list().is_empty(), "At least one mod must be loaded.");
    assert_eq!(mod_name, mods.list()[0].name, "{mod_name} must be loaded.");
}
