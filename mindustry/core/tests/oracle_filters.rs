//! Oracle for the map generation filters (golden: oracle/golden/FiltersOracle.txt): ten filters applied in sequence
//! on a 48x40 world, every tile after each filter.
use std::rc::Rc;

use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::maps::filters::blend_filter::BlendFilter;
use mindustry::maps::filters::clear_filter::ClearFilter;
use mindustry::maps::filters::distort_filter::DistortFilter;
use mindustry::maps::filters::generate_filter::{GenerateFilterT, GenerateInput};
use mindustry::maps::filters::median_filter::MedianFilter;
use mindustry::maps::filters::mirror_filter::MirrorFilter;
use mindustry::maps::filters::noise_filter::NoiseFilter;
use mindustry::maps::filters::ore_filter::OreFilter;
use mindustry::maps::filters::ore_median_filter::OreMedianFilter;
use mindustry::maps::filters::river_noise_filter::RiverNoiseFilter;
use mindustry::maps::filters::scatter_filter::ScatterFilter;
use mindustry::maps::filters::spawn_path_filter::SpawnPathFilter;
use mindustry::maps::filters::terrain_filter::TerrainFilter;
use mindustry::vars::Vars;
use mindustry::world::tile::Tile;

const GOLDEN: &str = include_str!("../../../oracle/golden/FiltersOracle.txt");

#[test]
fn oracle_filters() {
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
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    let (w, h) = (48, 40);
    Vars::world().load_generator(w, h, |tiles| {
        for x in 0..w {
            for y in 0..h {
                let floor = if (x * 7 + y * 3) % 11 == 0 { Blocks::sand() } else { Blocks::stone() };
                let wall = if (x + y) % 13 == 0 { Blocks::stone_wall() } else { Blocks::air() };
                tiles.set(x, y, Tile::new_blocks(x, y, floor, Blocks::air(), wall));
            }
        }
    });
    let tiles = Vars::world().tiles();

    let terrain = TerrainFilter::new();
    terrain.base.seed.set(5);
    let noise = NoiseFilter::new();
    noise.base.seed.set(3);
    noise.target.set(Blocks::stone());
    noise.floor.set(Blocks::darksand());
    let ore = OreFilter::new();
    ore.base.seed.set(7);
    ore.threshold.set(0.6);
    let scatter = ScatterFilter::new();
    scatter.base.seed.set(9);
    scatter.block.set(Blocks::boulder());
    scatter.chance.set(0.05);
    let distort = DistortFilter::new();
    distort.base.seed.set(11);
    let river = RiverNoiseFilter::new();
    river.base.seed.set(13);
    river.scl.set(20.0);
    river.threshold.set(0.2);
    river.threshold2.set(0.4);
    let clear = ClearFilter::new();
    clear.target.set(Blocks::boulder());

    let mirror = MirrorFilter::new();
    mirror.angle.set(30);
    let mirror2 = MirrorFilter::new();
    mirror2.angle.set(90);
    mirror2.axis_x.set(0.3);
    let mirror3 = MirrorFilter::new();
    mirror3.rotate.set(true);

    let path = SpawnPathFilter::new();
    path.block.set(Blocks::stone_wall());
    path.radius.set(2);

    tiles.getn(5, 5).set_overlay(Blocks::spawn());
    tiles.getn(40, 30).set_overlay(Blocks::spawn());
    tiles.getn(20, 36).set_overlay(Blocks::spawn());
    tiles.getn(24, 20).set_block_team(Blocks::core_shard(), mindustry::game::team::Team::sharded());

    let filters: Vec<Rc<dyn GenerateFilterT>> = vec![
        Rc::new(terrain),
        Rc::new(noise),
        Rc::new(ore),
        Rc::new(scatter),
        Rc::new(distort),
        Rc::new(MedianFilter::new()),
        Rc::new(BlendFilter::new()),
        Rc::new(OreMedianFilter::new()),
        Rc::new(river),
        Rc::new(clear),
        Rc::new(mirror),
        Rc::new(mirror2),
        Rc::new(mirror3),
        Rc::new(path),
    ];
    let mut input = GenerateInput::new();
    let mut out = Vec::new();
    for f in &filters {
        let t2 = tiles.clone();
        input.begin(w, h, Rc::new(move |x, y| t2.getn(x, y)));
        f.apply(&tiles, &mut input);
        out.push(format!("# {} buffered={} post={} icon={}", f.simple_name(), f.is_buffered(), f.is_post(), f.icon()));
        for y in 0..h {
            let row: Vec<String> = (0..w)
                .map(|x| {
                    let t = tiles.getn(x, y);
                    format!("{}/{}/{}", t.block_id(), t.floor_id(), t.overlay_id())
                })
                .collect();
            out.push(row.join(" "));
        }
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
}
