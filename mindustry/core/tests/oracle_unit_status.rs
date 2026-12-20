//! Oracle for the status and damage components of a unit (golden: oracle/golden/UnitStatusOracle.txt): a flare
//! (`UnitEntity`) with status transitions, the dynamic status, removal and shield/armor damage.
use std::rc::Rc;

use arc_core::rt::java::float_to_string as f;
use arc_core::util::time::Time;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects as S;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/UnitStatusOracle.txt");

fn print(unit: &Rc<UnitEntity>, step: &str, out: &mut Vec<String>) {
    let mut s = format!("{step}:");
    for e in unit.statuses().iter() {
        s += &format!(" {}={}", e.effect.unwrap().name, f(e.time));
    }
    s += &format!(" | health={} shield={} hit={} dead={}", f(unit.health()), f(unit.shield()), f(unit.hit_time()), unit.dead());
    out.push(s);
}

#[test]
fn oracle_unit_status() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    S::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    // after the content: the default rules read Items.copper (null in Java at that point, a panic here)
    Vars::set_state(GameState::new());
    let all: Vec<&'static StatusEffect> =
        Vars::content().get_by(ContentType::status).iter().map(|c| c.find_class::<StatusEffect>().unwrap()).collect();
    for e in &all {
        e.init();
    }
    Time::get().delta = 1.0;

    // `UnitTypes.flare.create(Team.sharded)` (UnitType.create: constructor, team, setType, elevation, heal)
    let unit = UnitEntity::create();
    unit.set_team(Team::sharded());
    unit.set_type(UnitTypes::flare());
    unit.set_elevation(if UnitTypes::flare().flying.get() { 1.0 } else { 0.0 });
    unit.heal();

    let mut out = Vec::new();
    print(&unit, "created", &mut out);
    unit.apply_duration(S::burning(), 100.0);
    print(&unit, "burning100", &mut out);
    unit.apply_duration(S::burning(), 60.0);
    print(&unit, "burning60", &mut out);
    unit.apply_duration(S::wet(), 50.0);
    print(&unit, "wet50", &mut out);
    unit.apply_duration(S::wet(), 200.0);
    print(&unit, "wet200", &mut out);
    unit.apply_duration(S::shocked(), 10.0);
    print(&unit, "shocked", &mut out);
    unit.apply_duration(S::tarred(), 120.0);
    print(&unit, "tarred", &mut out);
    unit.apply_duration(S::melting(), 30.0);
    print(&unit, "melting", &mut out);
    unit.apply_duration(S::none(), 30.0);
    print(&unit, "none", &mut out);
    unit.apply(S::boss());
    print(&unit, "boss", &mut out);
    out.push(format!(
        "isBoss={} immune={} dur={} {}",
        unit.is_boss(),
        unit.is_immune(S::wet()),
        f(unit.get_duration(S::tarred())),
        f(unit.get_duration(S::wet()))
    ));
    unit.status_speed(2.5);
    unit.status_armor(3.0);
    unit.status_damage_multiplier(1.5);
    unit.status_reload_multiplier(0.5);
    unit.status_max_health(140.0);
    unit.status_drag(0.5);
    unit.status_build_speed(2.0);
    print(&unit, "dynamic", &mut out);
    out.push(format!(
        "before-update: speed={} dmg={} hp={} reload={} build={} drag={} armor={} disarmed={} color={}",
        f(unit.speed_multiplier()),
        f(unit.damage_multiplier()),
        f(unit.health_multiplier()),
        f(unit.reload_multiplier()),
        f(unit.build_speed_multiplier()),
        f(unit.drag_multiplier()),
        f(unit.armor_override()),
        unit.disarmed(),
        unit.status_color()
    ));
    let mut has = String::from("  has:");
    for e in &all {
        if unit.has_effect(e) {
            has += &format!(" {}", e.name);
        }
    }
    out.push(has);
    unit.set_duration(S::wet(), 0.0);
    print(&unit, "unwet", &mut out);
    unit.set_duration(S::tarred(), 7.0);
    print(&unit, "tarred7", &mut out);
    unit.unapply(S::melting());
    print(&unit, "unmelt", &mut out);

    unit.set_health(70.0);
    unit.set_shield(20.0);
    unit.set_hit_time(0.0);
    unit.damage(5.0);
    print(&unit, "dmg5", &mut out);
    unit.damage(30.0);
    print(&unit, "dmg30", &mut out);
    unit.set_armor(4.0);
    unit.damage_pierce_effect(3.0, false);
    print(&unit, "pierce3", &mut out);
    unit.damage_armor_mult_effect(10.0, 2.0, true);
    print(&unit, "armormult", &mut out);
    unit.status_armor(-1.0);
    unit.damage(8.0);
    print(&unit, "armor4", &mut out);
    unit.clear_statuses();
    print(&unit, "cleared", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
