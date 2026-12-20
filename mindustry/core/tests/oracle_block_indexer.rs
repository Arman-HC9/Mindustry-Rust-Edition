//! Oracle for BlockIndexer and WaveSpawner on a small world (golden: oracle/golden/BlockIndexerOracle.txt): ores, flags,
//! enemies, damaged buildings, queries and tile changes.
use std::rc::Rc;

use arc_core::rt::java::float_to_string as f;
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
use mindustry::entities::units_class::Units;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::type_::item::Item;
use mindustry::type_::status_effect::StatusEffect;
use mindustry::vars::Vars;
use mindustry::world::block::BlockT;
use mindustry::world::meta::block_flag::BlockFlag;
use mindustry::world::tile::Tile;

const GOLDEN: &str = include_str!("../../../oracle/golden/BlockIndexerOracle.txt");

fn at_b(b: Option<Rc<dyn Buildingc>>) -> String {
    b.map_or("null".to_string(), |b| format!("{}@{},{}", b.block().name, b.tile_x(), b.tile_y()))
}

fn at_t(t: Option<Rc<Tile>>) -> String {
    t.map_or("null".to_string(), |t| format!("{},{}", t.x.get(), t.y.get()))
}

fn dump(step: &str, out: &mut Vec<String>) {
    let idx = Vars::indexer();
    let mut s = format!("{step}: present=");
    for i in idx.get_all_present_ores().iter() {
        s += &format!("{},", i.name);
    }
    for i in [Items::copper(), Items::lead(), Items::beryllium(), Items::sand()] {
        s += &format!(" {}[{},{}]", i.name, idx.has_ore(i), idx.has_wall_ore(i));
    }
    let blocks: [&'static dyn BlockT; 6] = [Blocks::copper_wall(), Blocks::duo(), Blocks::mender(), Blocks::ore_copper(), Blocks::router(), Blocks::spawn()];
    s += " blocks=";
    for b in blocks {
        s += &idx.is_block_present(b).to_string();
    }
    out.push(s);
    for team in [Team::sharded(), Team::crux()] {
        let d = team.data();
        let mut t = format!("  {}: buildings={} cap={} types=", team.name.borrow(), d.buildings.borrow().len(), d.unit_cap.get());
        for b in [Blocks::copper_wall(), Blocks::duo(), Blocks::mender(), Blocks::router()] {
            t += &format!("{},", d.get_count(b));
        }
        t += " flags=";
        for flag in BlockFlag::all.iter() {
            t += &format!("{},", idx.get_flagged(team, *flag).size());
        }
        t += " enemy=";
        for flag in BlockFlag::all.iter() {
            t += &format!("{},", idx.get_enemy(team, *flag).size());
        }
        t += &format!(" damaged={}", idx.get_damaged(team).size());
        out.push(t);
    }
}

#[test]
fn oracle_block_indexer() {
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
    Vars::set_indexer(BlockIndexer::new());
    Vars::set_spawner(WaveSpawner::new());
    Vars::state().rules.waves = true;
    Vars::state().rules.wave_team = Team::crux();

    Vars::world().load_generator(60, 50, |tiles| {
        tiles.fill();
        for (x, y) in [(3, 3), (4, 3), (45, 10), (22, 41), (23, 41), (58, 48)] {
            tiles.getn(x, y).set_overlay(Blocks::ore_copper());
        }
        for (x, y) in [(30, 30), (31, 30), (2, 47)] {
            tiles.getn(x, y).set_overlay(Blocks::ore_lead());
        }
        tiles.getn(10, 10).set_floor(Blocks::sand());
        for (x, y) in [(12, 12), (13, 12), (50, 40)] {
            tiles.getn(x, y).set_block(Blocks::stone_wall());
            tiles.getn(x, y).set_overlay(Blocks::wall_ore_beryllium());
        }
        tiles.getn(5, 25).set_overlay(Blocks::spawn());
        tiles.getn(40, 8).set_overlay(Blocks::spawn());
        let builds: [(&'static dyn BlockT, i32, i32, &'static Team); 9] = [
            (Blocks::copper_wall(), 20, 20, Team::sharded()),
            (Blocks::copper_wall(), 21, 20, Team::sharded()),
            (Blocks::duo(), 22, 22, Team::sharded()),
            (Blocks::mender(), 25, 25, Team::sharded()),
            (Blocks::router(), 26, 25, Team::sharded()),
            (Blocks::copper_wall(), 40, 30, Team::crux()),
            (Blocks::duo(), 41, 32, Team::crux()),
            (Blocks::duo(), 43, 32, Team::crux()),
            (Blocks::mender(), 38, 28, Team::crux()),
        ];
        for (b, x, y, team) in builds {
            tiles.getn(x, y).set_block_team(b, team);
        }
    });
    let mut out = Vec::new();
    dump("loaded", &mut out);

    let idx = Vars::indexer();
    let mut s = String::from("ores:");
    for (x, y) in [(0.0f32, 0.0f32), (200.0, 200.0), (400.0, 100.0), (160.0, 330.0), (470.0, 390.0)] {
        for i in [Items::copper(), Items::lead(), Items::sand()] {
            s += &format!(" {}", at_t(idx.find_closest_ore(x, y, i)));
        }
        s += &format!(" {} |", at_t(idx.find_closest_wall_ore(x, y, Items::beryllium())));
    }
    out.push(s);

    let sp = Vars::spawner();
    let mut s = format!(
        "spawns: n={} ground={} flyer={} first={} list=",
        sp.count_spawns(),
        sp.count_ground_spawns(),
        sp.count_flyer_spawns(),
        at_t(sp.get_first_spawn())
    );
    for t in sp.get_spawns().iter() {
        s += &format!("{},{};", t.x.get(), t.y.get());
    }
    out.push(format!("{s} hasSpawns={}", Vars::state().has_spawns()));

    let mut s = String::from("queries:");
    for team in [Team::sharded(), Team::crux()] {
        for (x, y) in [(160.0f32, 160.0f32), (320.0, 240.0), (200.0, 200.0)] {
            s += &format!(" {}", at_b(idx.find_tile(team, x, y, 80.0, |_| true)));
            s += &format!(" {}", at_b(idx.find_tile_priority(team, x, y, 400.0, |_| true, true)));
            s += &format!(" {}", at_b(idx.find_enemy_tile(team, x, y, 400.0, |_| true)));
            s += &format!(" {}", at_b(idx.find_closest_flag(x, y, team, BlockFlag::turret)));
        }
        s += " |";
    }
    out.push(s);
    let mut s = String::from("each:");
    for (x, y) in [(160.0f32, 160.0f32), (320.0, 240.0)] {
        let mut seen = Vec::new();
        idx.all_buildings(x, y, 150.0, |b| seen.push(at_b(Some(b.clone()))));
        s += &format!(" all={}", seen.join(","));
        let mut seen = Vec::new();
        let any = idx.each_block(Some(Team::crux()), x, y, 200.0, |_| true, |b| seen.push(at_b(Some(b.clone()))));
        s += &format!(" crux={}{}", any, seen.join(","));
    }
    out.push(s);
    out.push(format!(
        "targets: {} | {}",
        Units::closest_target_any(Team::crux(), 160.0, 160.0, 300.0).map_or("null".to_string(), |t| t.java_to_string()),
        at_b(Units::find_damaged_tile(Team::sharded(), 0.0, 0.0))
    ));

    // damage
    let duo = Vars::world().build(22, 22).unwrap();
    duo.damage(10.0);
    dump("damaged", &mut out);
    out.push(format!("damagedTile {} health {}", at_b(Units::find_damaged_tile(Team::sharded(), 0.0, 0.0)), f(duo.health())));
    duo.heal();
    dump("healed", &mut out);

    // tile changes (events not generating)
    let world = Vars::world();
    world.tile(20, 20).unwrap().set_block(Blocks::air());
    world.tile(30, 30).unwrap().set_block_team(Blocks::copper_wall(), Team::sharded());
    world.tile(3, 3).unwrap().set_block(Blocks::stone_wall());
    world.tile(12, 12).unwrap().set_block(Blocks::air());
    world.tile(13, 12).unwrap().set_overlay(Blocks::air());
    world.tile(40, 30).unwrap().set_team(Team::sharded());
    dump("changed", &mut out);
    let mut s = String::from("ores2:");
    for i in [Items::copper(), Items::lead(), Items::beryllium()] {
        let i: &'static Item = i;
        s += &format!(" {} {}", at_t(idx.find_closest_ore(0.0, 0.0, i)), at_t(idx.find_closest_wall_ore(0.0, 0.0, i)));
    }
    out.push(s);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
