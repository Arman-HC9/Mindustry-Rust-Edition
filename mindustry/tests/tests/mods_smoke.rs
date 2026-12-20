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
    // JSON content of the mod
    std::fs::create_dir_all(mods.join("alpha/content/items")).unwrap();
    std::fs::write(mods.join("alpha/content/items/crystal.json"), r#"{"name":"Crystal","description":"A test item","color":"ff00aa","hardness":3,"cost":2.5,"flammability":0.4,"unknown_thing":1}"#).unwrap();
    std::fs::create_dir_all(mods.join("alpha/content/blocks")).unwrap();
    std::fs::write(
        mods.join("alpha/content/blocks/crystal-wall.json"),
        r#"{"type":"Wall","name":"Crystal Wall","health":777,"size":2,"requirements":["alpha-mod-crystal/6","copper/2"],"category":"defense","chanceDeflect":10,"flashColor":"ffffff","lightningChance":0.25}"#,
    )
    .unwrap();
    std::fs::write(
        mods.join("alpha/content/blocks/crystal-press.json"),
        r#"{"type":"GenericCrafter","name":"Crystal Press","size":2,"health":300,"requirements":["copper/10"],"category":"crafting",
           "craftTime":42,"outputItem":"alpha-mod-crystal/2","consumes":{"item":"copper","power":1.5,"liquid":"water/0.1"},
           "drawer":{"type":"DrawMulti","drawers":[{"type":"DrawDefault"},{"type":"DrawGlowRegion","color":"ff0000"}]}}"#,
    )
    .unwrap();
    std::fs::write(
        mods.join("alpha/content/blocks/crystal-turret.json"),
        r#"{"type":"ItemTurret","name":"Crystal Turret","health":500,"size":2,"requirements":["copper/20","alpha-mod-crystal/5"],"category":"turret",
           "range":120,"reload":20,"shoot":{"type":"ShootSpread","shots":3,"spread":5},
           "ammoTypes":{"copper":{"type":"BasicBulletType","speed":2.5,"damage":9},"alpha-mod-crystal":{"type":"BasicBulletType","speed":3,"damage":15,"lifetime":60}},
           "research":{"parent":"duo","requirements":["copper/50"],"objectives":["scatter"]}}"#,
    )
    .unwrap();
    std::fs::create_dir_all(mods.join("alpha/content/sectors")).unwrap();
    std::fs::write(mods.join("alpha/content/sectors/test-zone.json"), r#"{"sector":221,"planet":"serpulo","captureWave":12,"difficulty":3,"rules":{"waveSpacing":1234}}"#).unwrap();
    std::fs::create_dir_all(mods.join("alpha/maps/serpulo")).unwrap();
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets/maps/serpulo/groundZero.msav"), mods.join("alpha/maps/serpulo/alpha-mod-test-zone.msav")).unwrap();
    std::fs::create_dir_all(mods.join("alpha/content/teams")).unwrap();
    std::fs::write(mods.join("alpha/content/teams/red-team.json"), r#"{"team":"crux","name":"Red"}"#).unwrap();
    std::fs::create_dir_all(mods.join("alpha/scripts")).unwrap();
    std::fs::write(
        mods.join("alpha/scripts/main.js"),
        r#"const util = require("util");
print("hello from " + modName);
Blocks.duo.health = 321;
Items.copper.cost = 3.5;
globalThis.__result = [Blocks.duo.health, Items.copper.name, Items.copper.hardness, Blocks.copperWall.name, util.twice(21), Vars.content.getByName(ContentType.item, "lead").name].join(",");
Events.on(EventType.WorldLoadEvent, () => { Blocks.duo.health = 555; });"#,
    )
    .unwrap();
    std::fs::write(mods.join("alpha/scripts/util.js"), "module.exports = { twice: x => x * 2 };").unwrap();
    std::fs::create_dir_all(mods.join("alpha/content/units")).unwrap();
    std::fs::write(
        mods.join("alpha/content/units/walker.json"),
        r#"{"type":"mech","name":"Walker","health":456,"speed":0.7,"hitSize":9,"controller":"GroundAI",
           "weapons":[{"name":"gun","reload":12,"x":4,"bullet":{"type":"BasicBulletType","speed":3,"damage":11,"lifetime":50,"hitEffect":"hitBulletSmall"}}]}"#,
    )
    .unwrap();
    std::fs::create_dir_all(mods.join("alpha/content/statuses")).unwrap();
    std::fs::write(mods.join("alpha/content/statuses/glowing.json"), r#"{"color":"00ff00","speedMultiplier":1.5,"damage":-0.5,"permanent":true}"#).unwrap();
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

    // the content of the enabled mod was parsed
    use mindustry::ctype::content_type::ContentType;
    let content = Vars::content();
    assert!(!Vars::mods().has_content_errors(), "content errors: {:?}", by("alpha-mod").errored_content.borrow().iter().map(|c| c.content().minfo.borrow().error.clone()).collect::<Vec<_>>());
    let item = content.get_by_name(ContentType::item, Some("alpha-mod-crystal")).expect("mod item");
    let item = item.find_class::<mindustry::type_::item::Item>().unwrap();
    assert_eq!(item.hardness.get(), 3);
    assert!((item.cost.get() - 2.5).abs() < 1e-6 && (item.flammability.get() - 0.4).abs() < 1e-6);
    assert_eq!(item.color.get().to_string(), "ff00aaff");
    assert!(std::rc::Rc::ptr_eq(item.minfo.borrow().mod_.as_ref().unwrap(), &by("alpha-mod")));
    assert!(arc_core::core::Core::bundle().has("item.alpha-mod-crystal.name"));
    let wall = content.get_by_name(ContentType::block, Some("alpha-mod-crystal-wall")).expect("mod block");
    let w = wall.find_class::<mindustry::world::blocks::defense::wall::Wall>().expect("a Wall");
    assert_eq!(w.health.get(), 777);
    assert_eq!(w.size.get(), 2);
    assert!((w.chance_deflect.get() - 10.0).abs() < 1e-6 && (w.lightning_chance.get() - 0.25).abs() < 1e-6);
    assert_eq!(w.requirements.borrow().len(), 2);
    assert_eq!(w.requirements.borrow()[0].amount, 6);
    assert!(std::ptr::eq(w.requirements.borrow()[0].item, item));
    assert_eq!(w.category.get(), mindustry::type_::category::Category::defense);
    assert!(std::ptr::eq(w.build_visibility.get(), mindustry::world::meta::build_visibility::BuildVisibility::shown()));
    let status = content.get_by_name(ContentType::status, Some("alpha-mod-glowing")).expect("mod status");
    let st = status.find_class::<mindustry::type_::status_effect::StatusEffect>().unwrap();
    assert!((st.speed_multiplier.get() - 1.5).abs() < 1e-6 && st.permanent.get());

    let press = content.get_by_name(ContentType::block, Some("alpha-mod-crystal-press")).expect("mod crafter");
    let gc = press.find_class::<mindustry::world::blocks::production::generic_crafter::GenericCrafter>().expect("a GenericCrafter");
    assert!((gc.craft_time.get() - 42.0).abs() < 1e-6);
    let out = gc.output_item.borrow().clone().expect("outputItem");
    assert_eq!(out.amount, 2);
    assert!(std::ptr::eq(out.item, item));
    assert_eq!(gc.consume_builder.borrow().len(), 3, "item + power + liquid consumers");
    let unit = content.get_by_name(ContentType::unit, Some("alpha-mod-walker")).expect("mod unit");
    let ut = mindustry::type_::unit_type::UnitType::of(unit);
    assert!((ut.health.get() - 456.0).abs() < 1e-6 && (ut.speed.get() - 0.7).abs() < 1e-6);
    assert_eq!(ut.weapons.borrow().len(), 2, "the weapon is mirrored by init()");
    assert!(ut.constructor.get().is_some());
    assert!((ut.weapons.borrow()[0].weapon().reload.get() - 24.0).abs() < 1e-6);
    assert_eq!(ut.weapons.borrow()[0].weapon().name.borrow().as_str(), "alpha-mod-gun");

    let tur = content.get_by_name(ContentType::block, Some("alpha-mod-crystal-turret")).expect("mod turret");
    eprintln!("turret error: {:?}", tur.content().minfo.borrow().error);
    let it = tur.find_class::<mindustry::world::blocks::defense::turrets::item_turret::ItemTurret>().expect("an ItemTurret");
    assert_eq!(it.ammo_types.borrow().len(), 2);
    assert!(std::ptr::eq(it.ammo_types.borrow()[1].0, item));
    assert!((it.ammo_types.borrow()[1].1.bullet_type().damage.get() - 15.0).abs() < 1e-6);
    assert!((it.range.get() - 120.0).abs() < 1e-6);
    // research: a tech node under `duo`, with the requirements and objective given
    let node = mindustry::content::tech_tree::TechTree::all().into_iter().find(|n| std::ptr::eq(n.content.as_dyn() as *const _ as *const u8, tur as *const _ as *const u8)).expect("tech node of the turret");
    assert_eq!(node.parent.get().map(|p| p.content.as_mappable().unwrap().name.clone()).as_deref(), Some("duo"));
    assert_eq!(node.requirements.borrow().len(), 1);
    assert_eq!(node.requirements.borrow()[0].amount, 50);
    assert!(node.objectives.borrow().iter().any(|o| o.as_research().is_some_and(|r| r.content.as_mappable().unwrap().name == "scatter")));

    let zone = content.get_by_name(ContentType::sector, Some("alpha-mod-test-zone")).expect("mod sector");
    let z = zone.find_class::<mindustry::type_::sector_preset::SectorPreset>().unwrap();
    assert_eq!(z.capture_wave.get(), 12);
    assert!((z.difficulty.get() - 3.0).abs() < 1e-6);
    assert!(z.sector.borrow().is_some());
    let mut rules = mindustry::game::rules::Rules::default();
    (z.rules.borrow().clone())(&mut rules);
    assert!((rules.wave_spacing - 1234.0).abs() < 1e-6, "rules JSON applied: {}", rules.wave_spacing);
    let team = content.get_by_name(ContentType::team, Some("alpha-mod-red-team")).expect("mod team entry");
    assert_eq!(team.find_class::<mindustry::type_::team_entry::TeamEntry>().unwrap().team.name.borrow().as_str(), "crux");

    // the script of the mod ran (QuickJS bindings): content fields written through the same tables as JSON mods
    assert!(!Vars::mods().get_scripts().has_errored());
    let duo = mindustry::content::blocks::Blocks::duo();
    assert_eq!(duo.health.get(), 321);
    assert!((mindustry::content::items::Items::copper().cost.get() - 3.5).abs() < 1e-6);
    assert_eq!(Vars::mods().get_scripts().run_console("__result"), "321,copper,1,copper-wall,42,lead");
    assert_eq!(Vars::mods().get_scripts().run_console("Blocks.duo.size + 1"), "2");
    assert_eq!(Vars::mods().get_scripts().run_console("typeof nothing"), "undefined");
    assert!(Vars::mods().get_scripts().run_console("nothing.x").contains("not defined"));
    arc_core::events::Events::fire(&mindustry::game::event_type::WorldLoadEvent);
    assert_eq!(duo.health.get(), 555, "Events.on handler ran");
}

