//! Oracle for the JSON form of the map generation filters (golden: oracle/golden/FilterJsonOracle.txt): class tags, the fields that
//! differ from a default instance, reading with unknown blocks/fields, the fallbacks of `Maps.readFilters`.
use std::rc::Rc;

use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::io::json_io::JsonIO;
use mindustry::maps::filters::core_spawn_filter::CoreSpawnFilter;
use mindustry::maps::filters::enemy_spawn_filter::EnemySpawnFilter;
use mindustry::maps::filters::generate_filter::GenerateFilterT;
use mindustry::maps::filters::mirror_filter::MirrorFilter;
use mindustry::maps::filters::noise_filter::NoiseFilter;
use mindustry::maps::filters::ore_filter::OreFilter;
use mindustry::maps::filters::scatter_filter::ScatterFilter;
use mindustry::maps::maps::Maps;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/FilterJsonOracle.txt");

#[test]
fn oracle_filter_json() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    mindustry::ai::unit_command::UnitCommand::load_all();
    Items::load();
    mindustry::ai::unit_stance::UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();
    let maps = Maps::new();
    let mut out: Vec<String> = Vec::new();
    let defaults = maps.read_filters(None);

    let all: Vec<Rc<dyn GenerateFilterT>> = Maps::all_filter_types().iter().map(|p| p()).collect();
    out.push(format!("all json {}", JsonIO::write_filters(&all)));

    let n = NoiseFilter::new();
    n.base.seed.set(7);
    n.scl.set(12.5);
    n.threshold.set(0.25);
    n.octaves.set(4.0);
    n.floor.set(Blocks::ice());
    n.block.set(Blocks::air());
    n.target.set(Blocks::stone());
    let m = MirrorFilter::new();
    m.angle.set(90);
    m.rotate.set(true);
    m.axis_x.set(0.25);
    m.axis_y.set(1.0);
    let s = ScatterFilter::new();
    s.chance.set(0.1);
    s.flooronto.set(Blocks::sand());
    s.block.set(Blocks::sand_boulder());
    let o = OreFilter::new();
    o.ore.set(Blocks::ore_coal());
    o.threshold.set(0.9);
    o.scl.set(30.0);
    let c = CoreSpawnFilter::new();
    c.amount.set(3);
    let some: Vec<Rc<dyn GenerateFilterT>> = vec![Rc::new(n), Rc::new(m), Rc::new(s), Rc::new(o), Rc::new(EnemySpawnFilter::new()), Rc::new(c)];
    let t2 = JsonIO::write_filters(&some);
    out.push(format!("some json {t2}"));
    let r2 = maps.read_filters(Some(&t2));
    out.push(format!("some back {} {}", r2.len(), JsonIO::write_filters(&r2) == t2));
    for f in &r2 {
        out.push(format!("  {} seed={}", f.class_name(), f.filter().seed.get()));
    }

    let hand = "[{class:scatter,chance:0.015,flooronto:stone,block:boulder},{class:scatter,flooronto:nosuchblock},{class:enemySpawn},{class:coreSpawn,unknownfield:3,amount:2},{class:noise,scl:1e2,seed:5}]";
    let r3 = maps.read_filters(Some(hand));
    out.push(format!("hand {} {}", r3.len(), JsonIO::write_filters(&r3)));

    for bad in ["{}", "[]", "[{class:nosuchfilter}]", "garbage{"] {
        let r = maps.read_filters(Some(bad));
        out.push(format!("bad {bad} -> {}", if r.len() == defaults.len() { "default".to_string() } else { r.len().to_string() }));
    }

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, line) in out.iter().enumerate() {
        assert_eq!(Some(line.as_str()), golden.get(i).copied(), "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
