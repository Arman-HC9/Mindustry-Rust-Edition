//! Oracle for Predict, Units, UnitSorts, UnitType.create/createController and AIController movement
//! (golden: oracle/golden/UnitsPredictOracle.txt).
use std::rc::Rc;

use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string;
use arc_core::util::time::Time;
use mindustry::ai::types::assembler_ai::AssemblerAI;
use mindustry::ai::types::builder_ai::BuilderAI;
use mindustry::ai::types::command_ai::CommandAI;
use mindustry::ai::types::defender_ai::DefenderAI;
use mindustry::ai::types::flying_ai::FlyingAI;
use mindustry::ai::types::flying_follow_ai::FlyingFollowAI;
use mindustry::ai::types::ground_ai::GroundAI;
use mindustry::ai::types::hug_ai::HugAI;
use mindustry::ai::types::logic_ai::LogicAI;
use mindustry::ai::types::missile_ai::MissileAI;
use mindustry::ai::types::suicide_ai::SuicideAI;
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
use mindustry::ctype::content::ContentT;
use mindustry::entities::predict::Predict;
use mindustry::entities::unit_sorts::UnitSorts;
use mindustry::entities::units::ai_controller::AIController;
use mindustry::entities::units::unit_controller::UnitController;
use mindustry::entities::units_class::Units;
use mindustry::game::team::Team;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::unit_type::UnitTypeT;
use mindustry::vars::Vars;

struct DummyNet;
impl NetProvider for DummyNet {
    fn connect_client(&self, _: &str, _: i32, _: Box<dyn FnOnce()>) -> std::io::Result<()> { Ok(()) }
    fn send_client(&self, _: std::sync::Arc<dyn Packet>, _: bool) {}
    fn disconnect_client(&self) {}
    fn discover_servers(&self, _: Rc<dyn Fn(Host)>, _: Box<dyn FnOnce()>) {}
    fn ping_host(&self, _: &str, _: i32, _: Box<dyn FnOnce(Host) + Send>, _: Box<dyn FnOnce(String) + Send>) {}
    fn host_server(&self, _: i32) -> std::io::Result<()> { Ok(()) }
    fn get_connections(&self) -> Vec<std::sync::Arc<dyn NetConnection>> { Vec::new() }
    fn close_server(&self) {}
}

const GOLDEN: &str = include_str!("../../../oracle/golden/UnitsPredictOracle.txt");

fn fmt(f: f32) -> String {
    float_to_string(if f == 0.0 { 0.0 } else { f })
}

fn fmt_vec(v: Vec2) -> String {
    format!("{},{}", fmt(v.x), fmt(v.y))
}

fn ctrl_name(c: Option<Rc<dyn UnitController>>) -> &'static str {
    let Some(c) = c else { return "null" };
    let a = (*c).controller_any();
    if a.is::<CommandAI>() {
        "CommandAI"
    } else if a.is::<GroundAI>() {
        "GroundAI"
    } else if a.is::<FlyingAI>() {
        "FlyingAI"
    } else if a.is::<FlyingFollowAI>() {
        "FlyingFollowAI"
    } else if a.is::<SuicideAI>() {
        "SuicideAI"
    } else if a.is::<DefenderAI>() {
        "DefenderAI"
    } else if a.is::<BuilderAI>() {
        "BuilderAI"
    } else if a.is::<HugAI>() {
        "HugAI"
    } else if a.is::<MissileAI>() {
        "MissileAI"
    } else if a.is::<LogicAI>() {
        "LogicAI"
    } else if a.is::<AssemblerAI>() {
        "AssemblerAI"
    } else {
        "Other"
    }
}

#[test]
fn oracle_units_predict() {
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
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Time::get().delta = 1.0;
    Time::get().time = 100.0;

    let mut out = Vec::new();

    // 1. Predict
    out.push(format!("P0 {}", fmt_vec(Predict::intercept(0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 5.0))));
    out.push(format!("P1 {}", fmt_vec(Predict::intercept(10.0, 20.0, 110.0, 70.0, 1.5, -0.75, 8.0))));
    out.push(format!("P2 {}", fmt_vec(Predict::intercept(0.0, 0.0, 50.0, 25.0, 10.0, 0.0, 10.0))));
    out.push(format!("P3 {}", fmt_vec(Predict::intercept(0.0, 0.0, 50.0, 25.0, 20.0, 0.0, 5.0))));

    let u1 = UnitTypes::flare().create(Team::sharded());
    u1.set(10.0, 20.0);
    u1.update_last_position();
    u1.set(12.0, 21.0);
    u1.update_last_position();

    let u2 = UnitTypes::dagger().create(Team::crux());
    u2.set(60.0, 40.0);
    u2.update_last_position();
    u2.set(61.0, 38.0);
    u2.update_last_position();

    let flare_bullet = UnitTypes::flare().weapons.borrow()[0].bullet.get().unwrap();
    out.push(format!(
        "P4 {}",
        fmt_vec(Predict::intercept_bullet(u1.as_posc().unwrap(), u2.as_posc().unwrap(), flare_bullet))
    ));
    out.push(format!(
        "P5 {}",
        fmt_vec(Predict::intercept_hitbox(u1.as_hitboxc().unwrap(), u2.as_hitboxc().unwrap(), 6.0))
    ));

    // 2. UnitType.create / createController
    Vars::state().rules.waves = true;
    Vars::state().rules.wave_team = Team::crux();
    let types: [&'static dyn UnitTypeT; 7] = [
        UnitTypes::flare(),
        UnitTypes::dagger(),
        UnitTypes::crawler(),
        UnitTypes::oct(),
        UnitTypes::alpha(),
        UnitTypes::quell(),
        UnitTypes::elude(),
    ];
    for ut in types {
        let us = ut.create(Team::sharded());
        let uc = ut.create(Team::crux());
        out.push(format!(
            "C {} sharded={} crux={} elev={} hp={}",
            (ut as &dyn ContentT).find_class::<mindustry::ctype::mappable_content::MappableContent>().unwrap().name,
            ctrl_name(us.controller_opt()),
            ctrl_name(uc.controller_opt()),
            fmt(us.elevation()),
            fmt(us.health())
        ));
    }

    // 3. Units & UnitSorts
    let f1 = UnitTypes::flare().create(Team::crux());
    f1.set(100.0, 100.0);
    f1.set_armor(2.0);
    f1.set_shield(10.0);
    f1.add();

    let d1 = UnitTypes::dagger().create(Team::crux());
    d1.set(130.0, 110.0);
    d1.set_armor(5.0);
    d1.set_shield(2.0);
    d1.add();

    let m1 = UnitTypes::mace().create(Team::crux());
    m1.set(80.0, 90.0);
    m1.set_armor(8.0);
    m1.set_shield(20.0);
    m1.add();

    let s1 = UnitTypes::flare().create(Team::sharded());
    s1.set(95.0, 95.0);
    Vars::state().rules.unit_cap = 10;
    s1.add();

    Vars::state().teams.update_team_stats();

    out.push(format!(
        "CAP sharded={} {} crux={} {}",
        Units::get_cap(Team::sharded()),
        Units::get_string_cap(Team::sharded()),
        Units::get_cap(Team::crux()),
        Units::get_string_cap(Team::crux())
    ));
    out.push(format!(
        "CAN sharded={} crux={}",
        Units::can_create(Team::sharded(), UnitTypes::flare()),
        Units::can_create(Team::crux(), UnitTypes::flare())
    ));
    out.push(format!(
        "INV s1={} f1={} range={}",
        Units::invalidate_target_no_range(s1.as_posc(), Team::sharded(), 0.0, 0.0),
        Units::invalidate_target_no_range(f1.as_posc(), Team::sharded(), 0.0, 0.0),
        Units::invalidate_target(f1.as_posc(), Team::sharded(), 0.0, 0.0, 50.0)
    ));
    let ce = Units::closest_enemy(Team::sharded(), 95.0, 95.0, 200.0, |_| true).unwrap();
    out.push(format!(
        "CE {}",
        (ce.type_() as &dyn ContentT).find_class::<mindustry::ctype::mappable_content::MappableContent>().unwrap().name
    ));
    out.push(format!(
        "CNT {} ANY {} NEAR {}",
        Units::count(70.0, 80.0, 100.0, 100.0, |_| true),
        Units::any(70.0, 80.0, 100.0, 100.0, |_| true),
        Units::near_enemy(Team::sharded(), 70.0, 80.0, 100.0, 100.0)
    ));

    let sorts = [
        UnitSorts::closest(),
        UnitSorts::farthest(),
        UnitSorts::strongest(),
        UnitSorts::weakest(),
        UnitSorts::most_armor(),
        UnitSorts::least_armor(),
        UnitSorts::most_shield(),
        UnitSorts::least_shield(),
        UnitSorts::grouped_default(),
    ];
    for (i, sort) in sorts.iter().enumerate() {
        let best = Units::best_enemy(Team::sharded(), 95.0, 95.0, 200.0, |_| true, &**sort);
        let name = best
            .map(|u| (u.type_() as &dyn ContentT).find_class::<mindustry::ctype::mappable_content::MappableContent>().unwrap().name.as_str())
            .unwrap_or("null");
        out.push(format!("SORT{i} {name}"));
    }

    // 4. AIController movement
    let runner = UnitTypes::flare().create(Team::sharded());
    runner.set(50.0, 50.0);
    runner.set_rotation(0.0);
    let ai = FlyingAI::new();
    runner.set_controller(ai.clone());
    AIController::move_to(&*ai, Some(&Vec2::new(150.0, 100.0)), 20.0);
    runner.update_boosting(false);
    out.push(format!("MOVE vel={} rot={}", fmt_vec(*runner.vel()), fmt(runner.rotation())));
    AIController::circle(&*ai, Some(&Vec2::new(50.0, 50.0)), 40.0);
    out.push(format!("CIRCLE vel={}", fmt_vec(*runner.vel())));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
