//! Oracle for Rules through JsonIO (golden: oracle/golden/RulesOracle.txt).
#![allow(clippy::field_reassign_with_default)]
use arc_core::rt::reflect::{FromValue, ToValue, Value};
use mindustry::content::items::Items;
use mindustry::core::content_loader::ContentLoader;
use mindustry::game::rules::Rules;
use mindustry::game::team::Team;
use mindustry::io::json_io::JsonIO;
use mindustry::type_::item_stack::ItemStack;
use mindustry::vars::Vars;
use mindustry::world::meta::attribute::Attribute;

const GOLDEN: &str = include_str!("../../../oracle/golden/RulesOracle.txt");

fn without_unported(java: &str) -> String {
    java.to_string()
}

fn rules_of(v: &Value) -> Rules {
    Rules::from_value(v)
}

#[test]
fn oracle_rules() {
    Vars::set_content(ContentLoader::new());
    Items::load();
    let golden: Vec<&str> = GOLDEN.lines().collect();

    assert_eq!(JsonIO::write(&Rules::default().to_value()), without_unported(golden[0]));

    let mut r = Rules::default();
    r.wave_team = Team::blue();
    r.default_team = Team::get(77);
    r.teams.get(Team::green()).cheat = true;
    r.teams.get(Team::derelict()).unit_health_multiplier = 2.5;
    r.tags.put("name".into(), "test \"map\"".into());
    r.tags.put("b".into(), "c".into());
    r.objective_flags.add("flagA".into());
    r.objective_flags.add("flagB".into());
    r.attributes.set(Attribute::heat(), 2.0);
    r.attributes.set(Attribute::water(), -0.5);
    r.loadout = ItemStack::list(&[(Items::lead(), 5), (Items::silicon(), 300)]).into();
    r.mission = Some("go".into());
    r.ambient_light.set(0.25, 0.5, 0.75, 0.125);
    r.wave_spacing = 123.456;
    r.unit_cap = 42;
    r.fog = true;
    let s = JsonIO::write(&r.to_value());
    assert_eq!(s, without_unported(golden[1]));

    // read back the Java JSON
    let mut back = rules_of(&JsonIO::read(<Rules as arc_core::rt::reflect::HasClass>::class(), golden[1]));
    assert_eq!(JsonIO::write(&back.to_value()), without_unported(golden[2]));
    let line = format!(
        "{} {} {} {}",
        arc_core::rt::java::float_to_string(back.unit_health(Team::derelict())),
        arc_core::rt::java::float_to_string(back.unit_health(Team::sharded())),
        arc_core::rt::java::float_to_string(back.build_radius(Team::derelict())),
        arc_core::rt::java::float_to_string(back.build_radius(Team::green()))
    );
    assert_eq!(line, golden[3]);
}
