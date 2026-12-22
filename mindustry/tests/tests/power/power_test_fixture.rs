// port of: Mindustry-160.8/tests/src/test/java/power/PowerTestFixture.java

//! This provides objects commonly used by power related unit tests.
//! Note: All tests which use this will run with a fixed delta of 0.5!

use std::rc::Rc;

use arc_core::util::log::Log;
use arc_core::util::time::Time;
use mindustry::content::blocks::Blocks;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::vars::Vars;
use mindustry::world::block::{Block, BlockT};
use mindustry::world::blocks::power::battery::{Battery, BatteryBuild};
use mindustry::world::blocks::power::power_block::PowerBlock;
use mindustry::world::blocks::power::power_generator::{GeneratorBuild, PowerGenerator};
use mindustry::world::blocks::power::power_graph::PowerGraph;
use mindustry::world::tile::Tile;

/// `System.nanoTime()` in the block names: unique names.
fn unique() -> i64 {
    arc_core::util::time::Time::nanos()
}

/// `@BeforeAll initializeDependencies()`
pub fn initialize_dependencies() {
    Vars::set_headless(true);

    let make = Vars::content_opt().is_none();

    arc_core::core::Core::set_files(std::sync::Arc::new(arc_core::mock::mock_files::MockFiles));

    if make {
        Vars::set_content(ContentLoader::new());
    }
    Vars::set_tree(Rc::new(mindustry::core::file_tree::FileTree::new()));
    if make {
        ContentLoader::create_base_content();
    }
    // after the content here: the Rust Rules constructor reads Items.copper (null for the Java loadout at this point)
    Vars::set_state(GameState::new());
    if Vars::world_opt().is_none() {
        Vars::set_world(World::new());
    }
    Log::set_use_colors(false);
    Time::set_delta_provider(|| 0.5);
}

/// `createFakeProducerBlock(float producedPower)`
pub fn create_fake_producer_block(produced_power: f32) -> &'static PowerGenerator {
    let b = PowerGenerator::new(&format!("fakegen{}", unique()));
    let outer: &'static dyn BlockT = b;
    *b.build_type.borrow_mut() = Some(Rc::new(move || GeneratorBuild::create(outer)));
    b.power_production.set(produced_power);
    b
}

/// `createFakeBattery(float capacity)`
pub fn create_fake_battery(capacity: f32) -> &'static Battery {
    let b = Battery::new(&format!("fakebattery{}", unique()));
    let outer: &'static dyn BlockT = b;
    *b.build_type.borrow_mut() = Some(Rc::new(move || BatteryBuild::create(outer)));
    b.consume_power_buffered(capacity);
    b
}

/// `createFakeDirectConsumer(float powerPerTick)`
pub fn create_fake_direct_consumer(power_per_tick: f32) -> &'static dyn BlockT {
    let b = PowerBlock::new(&format!("fakedirectconsumer{}", unique()));
    *b.build_type.borrow_mut() = Some(Rc::new(|| Building::create_new() as Rc<dyn Buildingc>));
    b.consume_power(power_per_tick);
    b
}

/// Creates a fake tile on the given location using the given block.
/// `createFakeTile(int x, int y, Block block)`
pub fn create_fake_tile(x: i32, y: i32, block: &'static dyn BlockT) -> Rc<Tile> {
    let tile = Tile::new(x, y);

    // workaround since init() is not called for custom blocks
    if block.consumers.borrow().is_empty() {
        (block.vt().init)(block);
    }

    // Using the Tile(int, int, byte, byte) constructor would require us to register any fake block or tile we create.
    // Since this part shall not be part of the test and would require more work anyway, we manually set the block and
    // floor (reflection in Java) and then simulate part of what the changed() method does.
    tile.block.set(block);
    tile.floor.set(Blocks::sand());

    // Simulate the "changed" method. Calling it through reflections would require half the game to be initialized.
    let build = block.new_building().init(tile.clone(), Team::sharded(), false, 0);
    tile.set_build(Some(build.clone()));
    if block.has_power.get() {
        PowerGraph::new().add(Some(&build));
    }

    // Assign incredibly high health so the block does not get destroyed on e.g. burning Blast Compound
    block.health.set(100000);
    build.set_health(100000.0);

    tile
}

/// `((GeneratorBuild)tile.build).productionEfficiency = value`
pub fn set_production_efficiency(tile: &Tile, value: f32) {
    let b = tile.build().unwrap();
    GeneratorBuild::of(&*b).production_efficiency.set(value);
}

/// `tile.build.power.status`
pub fn power_status(tile: &Tile) -> f32 {
    tile.build().unwrap().power().as_ref().unwrap().status.get()
}

/// `assertEquals(expected, actual, delta, message)`
pub fn assert_near(expected: f32, actual: f32, delta: f32, message: &str) {
    assert!((expected - actual).abs() <= delta, "{message}: expected {expected}, got {actual}");
}

#[allow(dead_code)]
fn _block_used(_: &Block) {}
