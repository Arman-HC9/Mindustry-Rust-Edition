//! Oracle for Pathfinder (golden: oracle/golden/PathfinderOracle.txt): packed tile data, the flowfield costs toward the
//! spawn, next tiles, and a refresh after a tile change. (Java runs a pathfinding thread: here `Pathfinder::update`.)
use std::rc::Rc;

use arc_core::events::Events;
use mindustry::ai::block_indexer::BlockIndexer;
use mindustry::ai::pathfinder::{self, Flowfield, Pathfinder};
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
use mindustry::core::game_state::{GameState, State};
use mindustry::core::world::World;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::game::event_type::Trigger;
use mindustry::game::team::Team;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;
use mindustry::world::block::BlockT;

const GOLDEN: &str = include_str!("../../../oracle/golden/PathfinderOracle.txt");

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

/// `Arrays.hashCode(int[])`
fn array_hash(a: &[i32]) -> i32 {
    a.iter().fold(1i32, |h, v| h.wrapping_mul(31).wrapping_add(*v))
}

fn dump(step: &str, field: &Flowfield, out: &mut Vec<String>) {
    let w = field.complete_weights.borrow();
    let (mut imp, mut sum, mut max) = (0i32, 0i32, 0i32);
    for &v in w.iter() {
        if v == -1 {
            imp += 1;
        } else {
            sum = sum.wrapping_add(v);
            max = max.max(v);
        }
    }
    let mut s = format!(
        "{step}: complete={} len={} impassable={imp} sum={sum} max={max} hash={} targets={} w=",
        field.has_complete_weights(),
        w.len(),
        array_hash(&w),
        if field.has_targets() { 1 } else { 0 }
    );
    for (x, y) in [(0, 0), (5, 5), (25, 20), (44, 34), (45, 35), (10, 30), (30, 10)] {
        s += &format!("{},", w[x + y * 50]);
    }
    out.push(s);
}

fn next(step: &str, field: &Flowfield, out: &mut Vec<String>) {
    let mut s = format!("{step}: next=");
    for (x, y) in [(0, 0), (5, 5), (25, 20), (10, 30), (30, 10), (44, 34), (45, 35)] {
        let t = Vars::world().tile(x, y).unwrap();
        let n = Vars::pathfinder().get_target_tile(Some(&t), field).unwrap();
        let n4 = Vars::pathfinder().get_target_tile_diagonals(Some(&t), field, false).unwrap();
        s += &format!("{},{}/{},{} ", n.x.get(), n.y.get(), n4.x.get(), n4.y.get());
    }
    out.push(s);
}

fn settle() {
    for _ in 0..30 {
        Vars::pathfinder().update();
    }
}

#[test]
fn oracle_pathfinder() {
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
    Vars::set_pathfinder(Pathfinder::new());
    Vars::state().rules.waves = true;
    Vars::state().rules.wave_team = Team::crux();
    Vars::state().set(State::playing);

    Vars::world().load_generator(50, 40, |tiles| {
        tiles.fill();
        // a wall with a gap, a lake, a team block and a damaging floor
        for y in 0..30 {
            if y != 12 {
                tiles.getn(20, y).set_block(Blocks::stone_wall());
            }
        }
        for x in 28..44 {
            tiles.getn(x, 25).set_block(Blocks::stone_wall());
        }
        for x in 5..15 {
            for y in 20..28 {
                tiles.getn(x, y).set_floor(Blocks::deepwater());
            }
        }
        for x in 25..30 {
            for y in 3..8 {
                tiles.getn(x, y).set_floor(Blocks::slag());
            }
        }
        for x in 32..36 {
            tiles.getn(x, 10).set_block_team(Blocks::copper_wall(), Team::sharded());
        }
        for x in 38..42 {
            tiles.getn(x, 12).set_block_team(Blocks::copper_wall(), Team::crux());
        }
        tiles.getn(45, 35).set_overlay(Blocks::spawn());
    });

    let mut out = Vec::new();
    let mut s = String::from("packed:");
    for (x, y) in [(0, 0), (19, 12), (20, 11), (20, 12), (10, 24), (5, 20), (27, 5), (33, 10), (40, 12), (45, 35), (44, 25)] {
        s += &format!(" {:x}", Vars::pathfinder().get(x, y));
    }
    out.push(s);

    let ground = Vars::pathfinder().get_field(Team::sharded(), pathfinder::costGround, pathfinder::fieldCore);
    settle();
    dump("ground", &ground, &mut out);
    next("ground", &ground, &mut out);
    let legs = Vars::pathfinder().get_field(Team::sharded(), pathfinder::costLegs, pathfinder::fieldCore);
    let naval = Vars::pathfinder().get_field(Team::crux(), pathfinder::costNaval, pathfinder::fieldCore);
    let none = Vars::pathfinder().get_field(Team::sharded(), pathfinder::costNone, pathfinder::fieldCore);
    let hover = Vars::pathfinder().get_field(Team::sharded(), pathfinder::costHover, pathfinder::fieldCore);
    settle();
    dump("legs", &legs, &mut out);
    next("legs", &legs, &mut out);
    dump("naval", &naval, &mut out);
    dump("none", &none, &mut out);
    next("none", &none, &mut out);
    dump("hover", &hover, &mut out);
    for c in [pathfinder::costGround, pathfinder::costLegs, pathfinder::costNaval, pathfinder::costNeoplasm, pathfinder::costNone, pathfinder::costHover] {
        let mut t = format!("cost {c}:");
        for (x, y) in [(0, 0), (19, 12), (20, 11), (10, 24), (27, 5), (33, 10), (40, 12)] {
            t += &format!(" {}", pathfinder::cost_type(c)(Team::sharded().id, Vars::pathfinder().get(x, y)));
        }
        out.push(t);
    }

    // close the gap: tile changes mark the fields dirty and refresh them
    let wall: &'static dyn BlockT = Blocks::copper_wall();
    Vars::world().tile(20, 12).unwrap().set_block_team(wall, Team::sharded());
    std::thread::sleep(std::time::Duration::from_millis(150));
    Events::fire_enum(Trigger::afterGameUpdate);
    settle();
    dump("closed", &ground, &mut out);
    next("closed", &ground, &mut out);
    Vars::world().tile(20, 12).unwrap().set_block(Blocks::air());
    std::thread::sleep(std::time::Duration::from_millis(150));
    Events::fire_enum(Trigger::afterGameUpdate);
    settle();
    dump("reopened", &ground, &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
