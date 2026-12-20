//! Oracle for bullets (golden: oracle/golden/BulletTypesOracle.txt): create, update, collisions, pierce, splash, frags, lightning.
use std::rc::Rc;

use arc_core::rt::java::float_to_string as f;
use arc_core::math::mathf::Mathf;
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
use mindustry::entities::bullet::artillery_bullet_type::ArtilleryBulletType;
use mindustry::entities::bullet::basic_bullet_type::BasicBulletType;
use mindustry::entities::bullet::continuous_laser_bullet_type::ContinuousLaserBulletType;
use mindustry::entities::bullet::emp_bullet_type::EmpBulletType;
use mindustry::entities::bullet::flak_bullet_type::FlakBulletType;
use mindustry::entities::bullet::laser_bullet_type::LaserBulletType;
use mindustry::entities::bullet::lightning_bullet_type::LightningBulletType;
use mindustry::entities::bullet::liquid_bullet_type::LiquidBulletType;
use mindustry::entities::bullet::multi_bullet_type::MultiBulletType;
use mindustry::entities::bullet::point_bullet_type::PointBulletType;
use mindustry::entities::bullet::rail_bullet_type::RailBulletType;
use mindustry::entities::bullet::sap_bullet_type::SapBulletType;
use mindustry::entities::bullet::shrapnel_bullet_type::ShrapnelBulletType;
use mindustry::entities::bullet::bullet_type::BulletTypeT;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/BulletTypesOracle.txt");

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

fn dump(step: &str, out: &mut Vec<String>) {
    let mut s = format!("{step}: bullets={} |", Groups::bullet().size());
    Groups::bullet().each(|b| {
        let vel = *b.vel();
        s += &format!(
            " {}/{}@{},{} t={}/{} d={} v={},{} p={}",
            b.type_().id.get(),
            b.team().id,
            f(b.x()),
            f(b.y()),
            f(b.time()),
            f(b.lifetime()),
            f(b.damage()),
            f(vel.x),
            f(vel.y),
            b.collided().size
        );
    });
    out.push(s);
    let mut s = String::from("  things:");
    for t in [Team::sharded(), Team::crux()] {
        for b in t.data().buildings.borrow().iter() {
            s += &format!(" {}/{}@{},{}={}", b.block().name, t.id, b.tile_x(), b.tile_y(), f(b.health()));
        }
    }
    Groups::unit().each(|u| {
        let uv = *u.vel();
        s += &format!(" {}/{}={} @{},{} v={},{} st=", u.type_().name, u.team().id, f(u.health()), f(u.x()), f(u.y()), f(uv.x), f(uv.y));
        for c in Vars::content().get_by(ContentType::status).iter() {
            let e = c.find_class::<StatusEffect>().unwrap();
            if u.has_effect(e) {
                s += &format!("{};", e.name);
            }
        }
    });
    out.push(s);
}

fn run(ticks: i32, name: &str, out: &mut Vec<String>) {
    for _ in 0..ticks {
        Time::update();
        Groups::update();
        Groups::unit().update();
        Groups::bullet().update();
    }
    dump(name, out);
}

#[test]
fn oracle_bullet_types() {
    Vars::set_headless(true);
    arc_core::core::Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    arc_core::core::Core::set_audio(arc_core::mock::mock_audio::MockAudio::new());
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
    Groups::init();
    Vars::set_net(Net::new(Box::new(DummyNet)));
    Vars::set_collisions(mindustry::entities::entity_collisions::EntityCollisions::new());
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::state().rules.disable_unit_cap = true;
    Time::get().delta = 1.0;
    Mathf::rand().set_seed(77);

    Vars::world().load_generator(40, 30, |tiles| {
        tiles.fill();
        tiles.getn(20, 10).set_block_team(Blocks::copper_wall(), Team::sharded());
        tiles.getn(20, 12).set_block_team(Blocks::copper_wall(), Team::sharded());
        tiles.getn(25, 15).set_block_team(Blocks::copper_wall_large(), Team::sharded());
    });
    let teams = [Team::sharded(), Team::sharded(), Team::crux()];
    let pos = [(230.0f32, 100.0f32), (236.0, 140.0), (120.0, 230.0)];
    for i in 0..3 {
        let u = MechUnit::create();
        u.set_team(teams[i]);
        u.set_type(UnitTypes::dagger());
        u.set(pos[i].0, pos[i].1);
        u.set_elevation(0.0);
        u.heal();
        u.add();
    }
    Vars::state().teams.update_team_stats();

    let mut all: Vec<&'static dyn BulletTypeT> = Vec::new();
    let laser = LaserBulletType::new_damage(20.0);
    all.push(laser.this());
    let shrapnel = ShrapnelBulletType::new();
    shrapnel.length.set(120.0);
    shrapnel.damage.set(15.0);
    all.push(shrapnel.this());
    let sap = SapBulletType::new();
    sap.length.set(150.0);
    sap.damage.set(10.0);
    all.push(sap.this());
    let rail = RailBulletType::new();
    rail.length.set(250.0);
    rail.damage.set(40.0);
    rail.pierce_damage_factor.set(0.5);
    rail.pierce_cap.set(3);
    all.push(rail.this());
    let point = PointBulletType::new();
    point.speed.set(110.0);
    point.damage.set(30.0);
    point.lifetime.set(1.2);
    all.push(point.this());
    let lightning = LightningBulletType::new();
    lightning.damage.set(10.0);
    lightning.lightning_length.set(8);
    all.push(lightning.this());
    let flak = FlakBulletType::new_speed_damage(4.0, 5.0);
    all.push(flak.this());
    let artillery = ArtilleryBulletType::new_speed_damage(2.0, 3.0);
    artillery.splash_damage.set(30.0);
    artillery.splash_damage_radius.set(30.0);
    artillery.lifetime.set(60.0);
    all.push(artillery.this());
    let emp = EmpBulletType::new();
    emp.speed.set(3.0);
    emp.damage.set(10.0);
    emp.radius.set(60.0);
    emp.lifetime.set(60.0);
    all.push(emp.this());
    let cont = ContinuousLaserBulletType::new_damage(10.0);
    cont.length.set(120.0);
    all.push(cont.this());
    let liquid = LiquidBulletType::new_liquid(Some(Liquids::water()));
    all.push(liquid.this());
    let m1 = BasicBulletType::new_speed_damage(2.0, 3.0);
    all.push(m1.this());
    let m2 = BasicBulletType::new_speed_damage(3.0, 4.0);
    all.push(m2.this());
    let multi = MultiBulletType::new_repeat_bullets(2, vec![m1.this(), m2.this()]);
    all.push(multi.this());
    for t in &all {
        t.init();
    }

    laser.this().create_angle(None, Team::crux(), 100.0, 80.0, 0.0);
    shrapnel.this().create_angle(None, Team::crux(), 100.0, 96.0, 0.0);
    sap.this().create_angle(None, Team::crux(), 100.0, 100.0, 0.0);
    rail.this().create_angle(None, Team::crux(), 100.0, 124.0, 0.0);
    point.this().create_angle(None, Team::crux(), 100.0, 140.0, 0.0);
    lightning.this().create_angle(None, Team::crux(), 100.0, 60.0, 0.0);
    flak.this().create_angle(None, Team::crux(), 100.0, 100.0, 0.0);
    artillery.this().create_angle(None, Team::crux(), 100.0, 140.0, 0.0);
    emp.this().create_angle(None, Team::crux(), 100.0, 92.0, 0.0);
    cont.this().create_angle(None, Team::crux(), 100.0, 96.0, 0.0);
    liquid.this().create_angle(None, Team::crux(), 100.0, 88.0, 0.0);
    multi.this().create_angle(None, Team::crux(), 100.0, 70.0, 0.0);
    let mut out = Vec::new();
    dump("start", &mut out);
    run(5, "t5", &mut out);
    run(10, "t15", &mut out);
    run(15, "t30", &mut out);
    run(30, "t60", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
