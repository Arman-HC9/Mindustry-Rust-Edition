//! Oracle for Teams/TeamData (golden: oracle/golden/TeamsOracle.txt): unit counts, updateTeamStats, clusters, AI flags.
use std::rc::Rc;

use arc_core::util::time::Time;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/TeamsOracle.txt");

fn print(step: &str, out: &mut Vec<String>) {
    let mut s = format!("{step}:");
    for t in [Team::sharded(), Team::crux(), Team::malis()] {
        let d = t.data();
        s += &format!(
            " {}[count={} flare={} dagger={} units={} byType={} active={} ai={} onlyAi={}]",
            t.name.borrow(),
            d.unit_count.get(),
            d.count_type(UnitTypes::flare()),
            d.count_type(UnitTypes::dagger()),
            d.units.borrow().len(),
            d.get_units(UnitTypes::dagger()).map_or("null".to_string(), |u| u.len().to_string()),
            d.active(),
            t.is_ai(),
            t.is_only_ai()
        );
    }
    let teams = &Vars::state().teams;
    s += &format!(" bosses={} present=", teams.bosses.borrow().len());
    for p in teams.present.borrow().iter() {
        s += &format!("{},", p.team.name.borrow());
    }
    s += " active=";
    for p in teams.active.borrow().iter() {
        s += &format!("{},", p.team.name.borrow());
    }
    out.push(s);
}

#[test]
fn oracle_teams() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Time::get().time = 50.0;
    let mut out = Vec::new();

    print("start", &mut out);
    let mut units: Vec<Rc<dyn Unitc>> = Vec::new();
    for i in 0..6 {
        let u: Rc<dyn Unitc> = if i % 2 == 0 { UnitEntity::create() } else { MechUnit::create() };
        u.set_team(Team::crux());
        u.set_type(if i % 2 == 0 { UnitTypes::flare() } else { UnitTypes::dagger() });
        u.set(i as f32 * 40.0, i as f32 * 25.0);
        u.set_elevation(if i % 2 == 0 { 1.0 } else { 0.0 });
        units.push(u);
    }
    units[1].apply(StatusEffects::boss());
    for u in &units {
        u.add();
    }
    print("added", &mut out);
    Vars::state().teams.update_team_stats();
    print("stats", &mut out);
    let d = Team::crux().data();
    out.push(format!("clusters {} {} {} {}", d.get_clustered(0.0, 0.0), d.get_clustered(40.0, 25.0), d.get_clustered(120.0, 75.0), d.get_clustered(200.0, 125.0)));
    units[3].remove();
    units[0].remove();
    print("removed", &mut out);
    Vars::state().rules.waves = true;
    Vars::state().teams.update_active(Team::malis());
    Vars::state().teams.update_team_stats();
    print("waves", &mut out);
    d.update_count(Some(UnitTypes::flare()), -10);
    print("negative", &mut out);
    let teams = &Vars::state().teams;
    out.push(format!(
        "interact {} {} core={} enemy={}",
        teams.can_interact(Team::sharded(), Team::derelict()),
        teams.can_interact(Team::sharded(), Team::crux()),
        if teams.closest_core(0.0, 0.0, Team::crux()).is_none() { "null" } else { "core" },
        if teams.closest_enemy_core(0.0, 0.0, Team::sharded()).is_none() { "null" } else { "core" }
    ));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
