//! Not a Java test: the mod loader on a folder mod and a zip mod placed in the mods directory before the game starts
//! (`Mods.load`: metadata, dependencies, ordering, states, `getModStrings`/`getIncompatibility`).
use mindustry::mod_::mods::ModState;
use mindustry::vars::Vars;
use mindustry_tests::launch_application;

#[test]
fn mods_smoke() {
    let data = std::env::temp_dir().join(format!("mindustry_test_data_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&data);
    let mods = data.join("mods");
    std::fs::create_dir_all(mods.join("alpha")).unwrap();
    std::fs::write(mods.join("alpha").join("mod.hjson"), "name: Alpha Mod\nversion: 1.2\nminGameVersion: 140\ndisplayName: \"[red]Alpha\"\nauthor: me\nsomething_unknown: 3\n").unwrap();
    std::fs::create_dir_all(mods.join("beta")).unwrap();
    std::fs::write(mods.join("beta").join("mod.json"), r#"{"name":"beta","dependencies":["alpha-mod"],"minGameVersion":"146"}"#).unwrap();
    std::fs::create_dir_all(mods.join("gamma")).unwrap();
    std::fs::write(mods.join("gamma").join("mod.json"), r#"{"name":"gamma","dependencies":["missing"],"minGameVersion":"146"}"#).unwrap();
    std::fs::create_dir_all(mods.join("notamod")).unwrap();

    launch_application(false);

    let list = Vars::mods().list();
    let names: Vec<String> = list.iter().map(|m| m.name.clone()).collect();
    assert_eq!(names, vec!["alpha-mod", "beta", "gamma"], "{names:?}");
    let by = |n: &str| list.iter().find(|m| m.name == n).unwrap().clone();
    assert_eq!(by("alpha-mod").state.get(), ModState::enabled);
    assert_eq!(by("alpha-mod").meta.display_name.as_deref(), Some("Alpha"));
    assert_eq!(by("alpha-mod").meta.version.as_deref(), Some("1.2"));
    assert_eq!(by("beta").state.get(), ModState::enabled);
    assert_eq!(by("gamma").state.get(), ModState::missingDependencies);
    assert!(by("beta").dependencies.borrow()[0].is_some());
    let ordered: Vec<String> = Vars::mods().ordered_mods().iter().map(|m| m.name.clone()).collect();
    assert_eq!(ordered, vec!["alpha-mod", "beta"]);

    assert_eq!(Vars::mods().get_mod_strings(), vec!["alpha-mod:1.2", "beta:0"]);
    let mut extra = vec!["alpha-mod:1.2".to_string(), "other:1".to_string()];
    let missing = Vars::mods().get_incompatibility(&mut extra);
    assert_eq!(missing, vec!["beta:0"]);
    assert_eq!(extra, vec!["other:1"]);

    Vars::mods().set_enabled(&by("beta"), false);
    assert_eq!(by("beta").state.get(), ModState::disabled);
    assert_eq!(Vars::mods().get_mod_strings(), vec!["alpha-mod:1.2"]);
    assert!(Vars::mods().requires_reload());
}
