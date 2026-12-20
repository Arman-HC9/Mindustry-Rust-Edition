//! Oracle for bullets (golden: oracle/golden/BulletOracle.txt): create, update, collisions, pierce, splash, frags, lightning.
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
use mindustry::entities::bullet::basic_bullet_type::BasicBulletType;
use mindustry::entities::bullet::bullet_type::BulletTypeT;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/BulletOracle.txt");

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
fn oracle_bullet() {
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

    let plain: &'static dyn BulletTypeT = UnitTypes::dagger().weapons.borrow()[0].weapon().bullet.get().unwrap();
    plain.init();
    let splash = BasicBulletType::new_speed_damage(3.0, 10.0);
    splash.splash_damage.set(40.0);
    splash.splash_damage_radius.set(30.0);
    splash.knockback.set(2.0);
    splash.status.set(StatusEffects::burning_opt());
    splash.status_duration.set(60.0);
    splash.lifetime.set(90.0);
    let frag = BasicBulletType::new_speed_damage(2.0, 5.0);
    frag.lifetime.set(12.0);
    splash.frag_bullet.set(Some(frag));
    splash.frag_bullets.set(3);
    splash.frag_random_spread.set(90.0);
    splash.init();
    let pierce = BasicBulletType::new_speed_damage(4.0, 12.0);
    pierce.pierce_cap.set(2);
    pierce.pierce.set(true);
    pierce.pierce_building.set(true);
    pierce.lifetime.set(70.0);
    pierce.lightning.set(2);
    pierce.lightning_length.set(6);
    pierce.lightning_damage.set(8.0);
    pierce.lightning_cone.set(30.0);
    pierce.homing_power.set(0.05);
    pierce.homing_range.set(80.0);
    pierce.weave_mag.set(2.0);
    pierce.weave_scale.set(8.0);
    pierce.drag.set(0.01);
    pierce.init();
    let trailed = BasicBulletType::new_speed_damage(2.0, 4.0);
    trailed.lifetime.set(30.0);
    trailed.accel.set(0.05);
    trailed.rotate_speed.set(1.0);
    trailed.despawn_hit.set(true);
    trailed.splash_damage.set(12.0);
    trailed.splash_damage_radius.set(20.0);
    trailed.init();

    plain.create_angle(None, Team::crux(), 100.0, 80.0, 0.0);
    splash.this().create_angle(None, Team::crux(), 100.0, 100.0, 2.0);
    pierce.this().create_angle(None, Team::crux(), 100.0, 120.0, 0.0);
    trailed.this().create_scl_life(None, Team::crux(), 100.0, 140.0, 5.0, 1.0, 1.2);
    let mut out = Vec::new();
    dump("start", &mut out);
    run(10, "t10", &mut out);
    run(20, "t30", &mut out);
    run(30, "t60", &mut out);
    run(40, "t100", &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
