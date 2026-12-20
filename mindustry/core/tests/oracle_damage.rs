//! Oracle for Damage (golden: oracle/golden/DamageOracle.txt): radius damage on units and buildings (rays, multiblocks,
//! complete), status in a radius, damageUnits, armor.
use std::rc::Rc;

use arc_core::rt::java::float_to_string as f;
use arc_core::util::time::Time;
use mindustry::ai::block_indexer::BlockIndexer;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::ai::wave_spawner::WaveSpawner;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::entities::damage::Damage;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::type_::unit_type::UnitTypeT;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/DamageOracle.txt");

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

fn dump(step: &str, units: &[Rc<dyn Unitc>], out: &mut Vec<String>) {
    let mut s = format!("{step}:");
    for t in [Team::sharded(), Team::crux(), Team::derelict()] {
        for b in t.data().buildings.borrow().iter() {
            s += &format!(" {}/{}@{},{}={}", b.block().name, t.id, b.tile_x(), b.tile_y(), f(b.health()));
        }
    }
    out.push(s);
    let mut s = String::from("  units:");
    for u in units {
        let vel = *u.vel();
        s += &format!(" {}/{}={},{} v={},{} st=", u.type_().name, u.team().id, f(u.health()), f(u.shield()), f(vel.x), f(vel.y));
        for c in Vars::content().get_by(ContentType::status).iter() {
            let e = c.find_class::<StatusEffect>().unwrap();
            if u.has_effect(e) {
                s += &format!("{};", e.name);
            }
        }
    }
    out.push(s);
}

#[test]
fn oracle_damage() {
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
    for c in Vars::content().get_by(ContentType::status).iter() {
        c.find_class::<StatusEffect>().unwrap().init();
    }
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::state().rules.disable_unit_cap = true;

    Vars::world().load_generator(40, 30, |tiles| {
        tiles.fill();
        for (x, y) in [(10, 10), (11, 10), (12, 10), (10, 11), (10, 12), (13, 13)] {
            tiles.getn(x, y).set_block_team(Blocks::copper_wall(), Team::sharded());
        }
        tiles.getn(20, 15).set_block_team(Blocks::copper_wall_large(), Team::sharded());
        tiles.getn(22, 10).set_block_team(Blocks::copper_wall(), Team::crux());
        tiles.getn(8, 20).set_block_team(Blocks::titanium_wall(), Team::derelict());
    });
    let types: [&'static dyn UnitTypeT; 5] = [UnitTypes::dagger(), UnitTypes::flare(), UnitTypes::dagger(), UnitTypes::flare(), UnitTypes::mace()];
    let teams = [Team::sharded(), Team::sharded(), Team::crux(), Team::crux(), Team::sharded()];
    let pos = [(90.0f32, 90.0f32), (100.0, 100.0), (96.0, 100.0), (110.0, 96.0), (170.0, 130.0)];
    let mut units: Vec<Rc<dyn Unitc>> = Vec::new();
    for i in 0..5 {
        let u: Rc<dyn Unitc> = if types[i].flying.get() { UnitEntity::create() } else { MechUnit::create() };
        u.set_team(teams[i]);
        u.set_type(types[i]);
        u.set(pos[i].0, pos[i].1);
        u.set_elevation(if types[i].flying.get() { 1.0 } else { 0.0 });
        u.heal();
        u.add();
        units.push(u);
    }
    Vars::state().teams.update_team_stats();
    let mut out = Vec::new();
    dump("start", &units, &mut out);

    Damage::damage_team(Some(Team::crux()), 90.0, 90.0, 40.0, 30.0);
    Time::update();
    dump("radius", &units, &mut out);
    Damage::damage_air_ground(Some(Team::crux()), 100.0, 100.0, 60.0, 10.0, true, false);
    Time::update();
    dump("air only", &units, &mut out);
    Damage::damage_air_ground(Some(Team::crux()), 100.0, 100.0, 60.0, 30.0, false, true);
    Time::update();
    dump("ground only", &units, &mut out);
    Damage::damage_complete(Some(Team::crux()), 96.0, 96.0, 40.0, 20.0, true);
    Time::update();
    dump("complete", &units, &mut out);
    Damage::damage_team(Some(Team::crux()), 164.0, 124.0, 30.0, 60.0);
    Time::update();
    dump("multiblock", &units, &mut out);
    Damage::damage_team(None, 90.0, 90.0, 25.0, 10.0);
    Time::update();
    dump("any team", &units, &mut out);
    Damage::status(Some(Team::crux()), 96.0, 96.0, 80.0, StatusEffects::burning(), 120.0, true, true);
    let dagger = UnitTypes::dagger();
    Damage::damage_units(Some(Team::sharded()), 100.0, 100.0, 40.0, 15.0, |u| std::ptr::addr_eq(u.type_() as *const dyn UnitTypeT, dagger as *const dyn UnitTypeT), |_| {});
    dump("status+units", &units, &mut out);
    out.push(format!("armor {} {} {}", f(Damage::apply_armor(10.0, 3.0)), f(Damage::apply_armor(10.0, 30.0)), f(Damage::apply_armor(0.5, 0.0))));
    out.push(format!(
        "absorber {}",
        Damage::find_absorber(Team::crux(), 0.0, 0.0, 300.0, 300.0).map_or("null".to_string(), |b| b.block().name.clone())
    ));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
