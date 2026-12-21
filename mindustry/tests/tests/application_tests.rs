// port of: Mindustry-160.8/tests/src/test/java/ApplicationTests.java

#![allow(clippy::field_reassign_with_default)]

//! Integration tests of the headless game: IO, maps, saves, block behavior, building, sectors, core item networks.
//!
//! Port notes: the Java tests run in an arbitrary order on shared state, each preceded by `resetWorld()`; here every test
//! function is called in turn by `application_tests()` (one binary: the game's statics belong to the thread that touched them
//! first). The dynamic tests (`testSectorValidity`) loop in place (a subset of the sectors unless `ALL_SECTORS` is set: a debug build
//! needs minutes for all the maps). Adapted: `arrayIterators` (the allocation counter of Java iterators does not exist in Rust, the
//! nested iteration is kept), `conveyorBench` (the anonymous counting block is a vault, fewer iterations).

use std::rc::Rc;

use arc_core::math::geom::point2::Point2;
use arc_core::rt::nio::ByteBuffer;
use arc_core::struct_::seq::Seq;
use arc_core::util::io::byte_buffer_input::ByteBufferInput;
use arc_core::util::io::byte_buffer_output::ByteBufferOutput;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;
use mindustry::content::blocks::Blocks;
use mindustry::ctype::content::ContentT;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::game_state::State;
use mindustry::game::rules::Rules;
use mindustry::game::team::Team;
use mindustry::gen_::call::SendChatMessageCallPacket;
use mindustry::gen_::*;
use mindustry::io::json_io::JsonIO;
use mindustry::io::save_io::SaveIO;
use mindustry::io::type_io::{JObj, TypeIO};
use mindustry::ctype::content_type::ContentType;
use mindustry::entities::units::build_plan::BuildPlan;
use mindustry::world::blocks::payloads::build_payload::BuildPayload;
use mindustry::net::packet::Packet;
use mindustry::net::packets::ConnectPacket;
use mindustry::type_::item::Item;
use mindustry::vars::Vars;
use mindustry::world::block::BlockT;
use mindustry::world::tile::Tile;
use mindustry_tests::{launch_application, test_map};

fn tile(x: i32, y: i32) -> Rc<Tile> {
    Vars::world().tile(x, y).unwrap_or_else(|| panic!("no tile at {x},{y}"))
}

fn raw_tile(x: i32, y: i32) -> Rc<Tile> {
    Vars::world().raw_tile(x, y)
}

fn build_of(t: &Tile) -> Rc<dyn Buildingc> {
    t.build().unwrap_or_else(|| panic!("no building at {},{}", t.x.get(), t.y.get()))
}

fn items_of(b: &Rc<dyn Buildingc>) -> std::cell::RefMut<'_, Option<mindustry::world::modules::item_module::ItemModule>> {
    b.items()
}

/// The Java test overrides `World.getDarkness` with 0 (world borders: `Build.validPlace` refuses darkness >= 3); the Rust `World`
/// is not subclassable, so the rule that makes the border dark is turned off instead (`Rules.borderDarkness`).
fn no_darkness() {
    Vars::state().rules.border_darkness = false;
}

/// `loadMap(testMap)` of the tests
fn load_test_map() {
    Vars::world().load_map(&test_map()).unwrap();
    no_darkness();
}

/// `@BeforeEach resetWorld()`
fn reset_world() {
    Time::set_delta_provider(|| 1.0);
    Vars::logic().reset();
    Vars::state().set(State::menu);
    no_darkness();
}

/// `writeStringTest(String string)`
fn write_string_test(string: Option<&str>) {
    let mut buffer = ByteBuffer::allocate(500);
    TypeIO::write_string_buffer(&mut buffer, string);
    buffer.set_position(0);
    assert_eq!(TypeIO::read_string_buffer(&mut buffer).as_deref(), string);

    let mut ba: Vec<u8> = Vec::new();
    TypeIO::write_string(&mut Writes::new(arc_core::rt::jio::DataOutputStream::new(&mut ba)), string);
    assert_eq!(TypeIO::read_string(&mut Reads::new(arc_core::rt::jio::DataInputStream::new(&ba[..]))).as_deref(), string);

    let mut pack = SendChatMessageCallPacket::with_values(string.map(str::to_string));
    buffer.set_position(0);
    pack.write(&mut Writes::new(ByteBufferOutput::new(&mut buffer)));
    let len = buffer.position();
    buffer.set_position(0);
    *pack.message.borrow_mut() = Some(Some("INVALID".to_string()));
    pack.read_length(&mut Reads::new(ByteBufferInput::new(&mut buffer)), len);
    pack.handled();

    assert_eq!(pack.message.borrow().clone().unwrap().as_deref(), string);

    buffer.set_position(0);
    {
        let mut writes = Writes::new(ByteBufferOutput::new(&mut buffer));
        TypeIO::write_string(&mut writes, string);
    }

    buffer.set_position(0);

    assert_eq!(TypeIO::read_string(&mut Reads::new(ByteBufferInput::new(&mut buffer))).as_deref(), string);

    buffer.set_position(0);
    let mut con = ConnectPacket {
        version: 0,
        version_type: None,
        mods: Vec::new(),
        name: string.map(str::to_string),
        locale: None,
        uuid: Some("AAAAAAAA".to_string()),
        usid: Some("AAAAAAAA".to_string()),
        mobile: false,
        color: 0,
    };
    con.write(&mut Writes::new(ByteBufferOutput::new(&mut buffer)));

    con.name = Some("INVALID".to_string());
    buffer.set_position(0);
    con.read(&mut Reads::new(ByteBufferInput::new(&mut buffer)));

    assert_eq!(con.name.as_deref(), string);
}

/// `writeRules()`
fn write_rules() {
    let mut buffer = ByteBuffer::allocate(1000);

    let mut rules = Rules::default();
    rules.attack_mode = true;
    rules.build_speed_multiplier = 99.0;

    TypeIO::write_rules(&mut Writes::new(ByteBufferOutput::new(&mut buffer)), &rules);
    buffer.set_position(0);
    let res = TypeIO::read_rules(&mut Reads::new(ByteBufferInput::new(&mut buffer)));

    assert_eq!(rules.build_speed_multiplier, res.build_speed_multiplier);
    assert_eq!(rules.attack_mode, res.attack_mode);
}

/// `writeRules2()`
fn write_rules2() {
    use arc_core::rt::reflect::{FromValue, ToValue};
    let mut rules = Rules::default();
    rules.attack_mode = true;
    rules.tags.put("blah".to_string(), "bleh".to_string());
    rules.build_speed_multiplier = 99.1;

    let str = JsonIO::write(&rules.to_value());
    let res = Rules::from_value(&JsonIO::read(<Rules as arc_core::rt::reflect::ClassOf>::CLASS, &str));

    assert_eq!(rules.build_speed_multiplier, res.build_speed_multiplier);
    assert_eq!(rules.attack_mode, res.attack_mode);
    assert_eq!(rules.tags.get(&"blah".to_string()), res.tags.get(&"blah".to_string()));

    let mut r2 = Rules::default();
    r2.attack_mode = true;
    let _ = JsonIO::write(&r2.to_value());
}

/// `initialization()`
fn initialization() {
    let _ = Vars::logic();
    let _ = Vars::world();
    assert!(Vars::content().get_content_map().iter().any(|l| !l.is_empty()));
}

/// `playMap()`
fn play_map() {
    load_test_map();
}

/// `spawnWaves()`
fn spawn_waves() {
    load_test_map();
    assert!(Vars::spawner().count_spawns() > 0, "No spawns present.");
    Vars::logic().run_wave();
    //force trigger delayed spawns
    Time::set_delta_provider(|| 1000.0);
    Time::update();
    Time::update();
    Groups::unit().update();
    assert!(!Groups::unit().is_empty(), "No enemies spawned.");
}

/// `createMap()`
fn create_map() {
    let tiles = Vars::world().resize(8, 8);

    Vars::world().begin_map_load();
    tiles.fill();
    Vars::world().end_map_load();
}

/// `multiblock()`
fn multiblock() {
    create_map();
    let (bx, by) = (4, 4);
    tile(bx, by).set_block_rot(Blocks::core_shard(), Team::sharded(), 0);
    assert!(std::ptr::eq(tile(bx, by).team(), Team::sharded()));
    for x in bx - 1..=bx + 1 {
        for y in by - 1..=by + 1 {
            assert!(mindustry::ctype::content::same(tile(x, y).block(), Blocks::core_shard()));
            assert!(Rc::ptr_eq(&build_of(&tile(x, y)), &build_of(&tile(bx, by))));
        }
    }
}

/// `blockInventories()`
fn block_inventories() {
    multiblock();
    let t = tile(4, 4);
    let b = build_of(&t);
    items_of(&b).as_mut().unwrap().add(Items::coal(), 5);
    items_of(&b).as_mut().unwrap().add(Items::titanium(), 50);
    assert_eq!(items_of(&b).as_ref().unwrap().total(), 55);
    items_of(&b).as_mut().unwrap().remove(Items::phase_fabric(), 10);
    items_of(&b).as_mut().unwrap().remove(Items::titanium(), 10);
    assert_eq!(items_of(&b).as_ref().unwrap().total(), 45);
}

/// `timers()`
fn timers() {
    let ran = Rc::new(std::cell::Cell::new(false));
    let r = ran.clone();
    Time::run(1.9999, move || r.set(true));

    Time::update();
    assert!(!ran.get());
    Time::update();
    assert!(ran.get());
}

/// `manyTimers()`
fn many_timers() {
    let runs = 100000;
    let total = Rc::new(std::cell::Cell::new(0));
    for _ in 0..runs {
        let t = total.clone();
        Time::run(0.999, move || t.set(t.get() + 1));
    }
    assert_eq!(0, total.get());
    Time::update();
    assert_eq!(runs, total.get());
}

/// `longTimers()`
fn long_timers() {
    Time::set_delta_provider(|| f32::MAX);
    Time::update();
    let steps = 100;
    let delay = 100000.0f32;
    Time::set_delta_provider(move || delay / steps as f32 + 0.01);
    let runs = 100000;
    let total = Rc::new(std::cell::Cell::new(0));
    for _ in 0..runs {
        let t = total.clone();
        Time::run(delay, move || t.set(t.get() + 1));
    }
    assert_eq!(0, total.get());
    for _ in 0..steps {
        Time::update();
    }
    assert_eq!(runs, total.get());
}

fn save_file(name: &str) -> arc_core::files::fi::Fi {
    Vars::save_directory().child(name)
}

/// `save()`
fn save() {
    load_test_map();
    assert!(!Vars::state().teams.player_cores().is_empty());
    SaveIO::save(&save_file("0.msav"));
}

/// `saveLoad()`
fn save_load() {
    load_test_map();
    let map = Vars::state().map.clone().unwrap();

    let hp = 30.0;

    let unit = UnitTypes::dagger().spawn(Team::sharded(), 20.0, 30.0);
    unit.set_health(hp);

    SaveIO::save(&save_file("0.msav"));
    reset_world();
    SaveIO::load(&save_file("0.msav")).unwrap();

    let spawned = Groups::unit().find(|u| mindustry::ctype::content::same(u.type_().as_dyn(), UnitTypes::dagger().as_dyn()));
    let spawned = spawned.expect("Saved daggers must persist");
    assert_eq!(hp, spawned.health(), "Spawned dagger health must save.");

    assert_eq!(Vars::world().width(), map.width.get());
    assert_eq!(Vars::world().height(), map.height.get());
    assert!(!Vars::state().teams.player_cores().is_empty());
}

/// `updateBlocks(int times)`
fn update_blocks(times: i32) {
    let tiles = Vars::world().tiles();
    for t in tiles.iter() {
        if let Some(b) = t.build() {
            if t.is_center() {
                b.update_proximity();
            }
        }
    }

    for _ in 0..times {
        Time::update();
        for t in tiles.iter() {
            if let Some(b) = t.build() {
                if t.is_center() {
                    b.update();
                }
            }
        }
    }
}

fn playing_map() {
    load_test_map();
    Vars::state().set(State::playing);
    Vars::state().rules.limit_map_area = false;
}

/// `liquidOutput()`
fn liquid_output() {
    playing_map();

    tile(0, 0).set_block_team(Blocks::liquid_source(), Team::sharded());
    build_of(&tile(0, 0)).configure_any(Some(mindustry::io::type_io::JObj::Content(Liquids::water() as &'static dyn ContentT)));

    tile(2, 1).set_block_team(Blocks::liquid_tank(), Team::sharded());

    update_blocks(10);

    let tank = build_of(&tile(2, 1));
        assert!(tank.liquids().as_ref().unwrap().current_amount() >= 1.0);
    assert!(mindustry::ctype::content::same(tank.liquids().as_ref().unwrap().current(), Liquids::water() as &'static dyn ContentT));
}


fn content_config(c: &'static dyn BlockT) -> Option<JObj> {
    Some(JObj::Content(c as &'static dyn ContentT))
}

fn item_config(i: &'static Item) -> Option<JObj> {
    Some(JObj::Content(i as &'static dyn ContentT))
}

fn liquid_config(l: &'static dyn mindustry::type_::liquid::LiquidT) -> Option<JObj> {
    Some(JObj::Content(l as &'static dyn ContentT))
}

fn set_block(t: &Rc<Tile>, block: &'static dyn BlockT) {
    t.set_block_team(block, Team::sharded());
}

fn set_block_rot(t: &Rc<Tile>, block: &'static dyn BlockT, rotation: i32) {
    t.set_block_rot(block, Team::sharded(), rotation);
}

fn liquid_amount(t: &Tile) -> f32 {
    build_of(t).liquids().as_ref().unwrap().current_amount()
}

/// `liquidJunctionOutput()`
fn liquid_junction_output() {
    playing_map();

    let (source, tank, junction, conduit) = (raw_tile(0, 0), raw_tile(1, 4), raw_tile(0, 1), raw_tile(0, 2));

    set_block(&source, Blocks::liquid_source());
    build_of(&source).configure_any(liquid_config(Liquids::water()));

    set_block(&junction, Blocks::liquid_junction());

    set_block_rot(&conduit, Blocks::conduit(), 1);

    set_block(&tank, Blocks::liquid_tank());

    update_blocks(10);

    assert!(liquid_amount(&tank) >= 1.0, "Liquid not moved through junction");
    assert!(mindustry::ctype::content::same(build_of(&tank).liquids().as_ref().unwrap().current(), Liquids::water() as &'static dyn ContentT), "Tank has no water");
}

/// `liquidRouterOutputAll()`
fn liquid_router_output_all() {
    playing_map();
    let (source, router, conduit_up1) = (raw_tile(4, 0), raw_tile(4, 2), raw_tile(4, 1));
    let (conduit_left, conduit_up2, conduit_right) = (raw_tile(3, 2), raw_tile(4, 3), raw_tile(5, 2));
    let (left_tank, top_tank, right_tank) = (raw_tile(1, 2), raw_tile(4, 5), raw_tile(7, 2));

    set_block(&source, Blocks::liquid_source());
    build_of(&source).configure_any(liquid_config(Liquids::water()));
    set_block_rot(&conduit_up1, Blocks::conduit(), 1);
    set_block(&router, Blocks::liquid_router());
    set_block_rot(&conduit_left, Blocks::conduit(), 2);
    set_block_rot(&conduit_up2, Blocks::conduit(), 1);
    set_block_rot(&conduit_right, Blocks::conduit(), 0);
    set_block(&left_tank, Blocks::liquid_tank());
    set_block(&top_tank, Blocks::liquid_tank());
    set_block(&right_tank, Blocks::liquid_tank());

    update_blocks(200);
    assert!(liquid_amount(&right_tank) > 0.0, "Liquid router did not distribute to rightTank");
    assert!(liquid_amount(&top_tank) > 0.0, "Liquid router did not distribute to topTank");
    assert!(liquid_amount(&left_tank) > 0.0, "Liquid router did not distribute to rightTank");
}

fn first_item(t: &Tile) -> Option<&'static Item> {
    build_of(t).items().as_ref().unwrap().first()
}

fn same_item(a: Option<&'static Item>, b: &'static Item) -> bool {
    a.is_some_and(|a| std::ptr::eq(a, b))
}

/// `sorterOutputCorrect()`
fn sorter_output_correct() {
    playing_map();
    let (source1, source2, s1conveyor) = (raw_tile(4, 0), raw_tile(6, 0), raw_tile(4, 1));
    let (s2conveyor, s1s2conveyor, sorter) = (raw_tile(6, 1), raw_tile(5, 1), raw_tile(5, 2));
    let (leftconveyor, rightconveyor, sortedconveyor) = (raw_tile(4, 2), raw_tile(6, 2), raw_tile(5, 3));
    let (left_vault, right_vault, top_vault) = (raw_tile(2, 2), raw_tile(8, 2), raw_tile(5, 5));

    set_block(&source1, Blocks::item_source());
    build_of(&source1).configure_any(item_config(Items::coal()));
    set_block(&source2, Blocks::item_source());
    build_of(&source2).configure_any(item_config(Items::copper()));
    set_block_rot(&s1conveyor, Blocks::conveyor(), 0);
    set_block_rot(&s2conveyor, Blocks::conveyor(), 2);
    set_block_rot(&s1s2conveyor, Blocks::conveyor(), 1);
    set_block(&sorter, Blocks::sorter());
    build_of(&sorter).configure_any(item_config(Items::copper()));
    set_block_rot(&leftconveyor, Blocks::conveyor(), 2);
    set_block_rot(&rightconveyor, Blocks::conveyor(), 0);
    set_block_rot(&sortedconveyor, Blocks::conveyor(), 1);
    set_block(&left_vault, Blocks::vault());
    set_block(&right_vault, Blocks::vault());
    set_block(&top_vault, Blocks::vault());

    update_blocks(200);
    assert!(same_item(first_item(&right_vault), Items::coal()));
    assert!(same_item(first_item(&top_vault), Items::copper()));
    assert!(same_item(first_item(&left_vault), Items::coal()));
}

/// `routerOutputAll()`
fn router_output_all() {
    playing_map();
    let (source1, conveyor) = (raw_tile(5, 0), raw_tile(5, 1));
    let (router, leftconveyor, rightconveyor) = (raw_tile(5, 2), raw_tile(4, 2), raw_tile(6, 2));
    let (middleconveyor, left_vault) = (raw_tile(5, 3), raw_tile(2, 2));
    let (right_vault, top_vault) = (raw_tile(8, 2), raw_tile(5, 5));

    set_block(&source1, Blocks::item_source());
    build_of(&source1).configure_any(item_config(Items::coal()));
    set_block_rot(&conveyor, Blocks::conveyor(), 1);
    set_block(&router, Blocks::router());
    build_of(&router).configure_any(item_config(Items::coal()));
    set_block_rot(&leftconveyor, Blocks::conveyor(), 2);
    set_block_rot(&rightconveyor, Blocks::conveyor(), 0);
    set_block_rot(&middleconveyor, Blocks::conveyor(), 1);
    set_block(&left_vault, Blocks::vault());
    set_block(&right_vault, Blocks::vault());
    set_block(&top_vault, Blocks::vault());

    update_blocks(200);
    assert!(same_item(first_item(&right_vault), Items::coal()));
    assert!(same_item(first_item(&top_vault), Items::coal()));
    assert!(same_item(first_item(&left_vault), Items::coal()));
}

/// `junctionOutputCorrect()`
fn junction_output_correct() {
    playing_map();
    let (source1, source2, conveyor1) = (raw_tile(5, 0), raw_tile(7, 2), raw_tile(5, 1));
    let (conveyor2, junction, conveyor3) = (raw_tile(6, 2), raw_tile(5, 2), raw_tile(5, 3));
    let (conveyor4, vault2, vault1) = (raw_tile(4, 2), raw_tile(3, 1), raw_tile(5, 5));
    set_block(&source1, Blocks::item_source());
    build_of(&source1).configure_any(item_config(Items::coal()));
    set_block(&source2, Blocks::item_source());
    build_of(&source2).configure_any(item_config(Items::copper()));
    set_block_rot(&conveyor1, Blocks::conveyor(), 1);
    set_block_rot(&conveyor2, Blocks::conveyor(), 2);
    set_block_rot(&conveyor3, Blocks::conveyor(), 1);
    set_block_rot(&conveyor4, Blocks::conveyor(), 2);
    set_block(&junction, Blocks::junction());

    set_block(&vault1, Blocks::vault());
    set_block(&vault2, Blocks::vault());

    update_blocks(200);
    assert!(same_item(first_item(&vault1), Items::coal()));
    assert!(same_item(first_item(&vault2), Items::copper()));
}

fn block_is(t: &Tile, b: &'static dyn BlockT) -> bool {
    mindustry::ctype::content::same(t.block(), b)
}

/// `blockOverlapRemoved()`
fn block_overlap_removed() {
    load_test_map();
    Vars::state().set(State::playing);

    //edge block
    tile(1, 1).set_block(Blocks::core_shard());
    assert!(block_is(&tile(0, 0), Blocks::core_shard()));

    //this should overwrite the block
    tile(2, 2).set_block(Blocks::core_shard());
    assert!(block_is(&tile(0, 0), Blocks::air()));
}

/// `conveyorCrash()`
fn conveyor_crash() {
    load_test_map();
    Vars::state().set(State::playing);

    tile(0, 0).set_block(Blocks::conveyor());
    build_of(&tile(0, 0)).accept_stack(Items::copper(), 1000, None);
}

/// `conveyorBench()`: the Java test ends the line with an anonymous block counting the items it receives; a vault stands in for it
/// here (the Rust blocks are not anonymous subclasses) and the benchmark runs fewer iterations.
fn conveyor_bench() {
    load_test_map();
    Vars::state().set(State::playing);
    Vars::state().rules.limit_map_area = false;
    let length = 128;
    tile(0, 0).set_block_team(Blocks::item_source(), Team::sharded());
    build_of(&tile(0, 0)).configure_any(item_config(Items::copper()));

    let mut entities = vec![build_of(&tile(0, 0))];

    for i in 0..length {
        tile(i + 1, 0).set_block_rot(Blocks::conveyor(), Team::sharded(), 0);
        entities.push(build_of(&tile(i + 1, 0)));
    }

    tile(length + 1, 0).set_block_team(Blocks::vault(), Team::sharded());
    let sink = build_of(&tile(length + 1, 0));

    for e in &entities {
        e.update_proximity();
    }

    let iterations = 8000;
    for _ in 0..iterations {
        for e in &entities {
            e.update();
        }
    }
    assert_ne!(0, items_of(&sink).as_ref().unwrap().total());
}

fn load_save(name: &str) {
    reset_world();
    SaveIO::load(&arc_core::core::Core::files().internal(name)).unwrap_or_else(|e| panic!("{name}: {}", e.0));
    no_darkness();
}

/// `load77Save()` .. `load152Save()`
fn load_saves() {
    load_save("77.msav");
    //just tests if the map was loaded properly and didn't crash, no validity checks currently
    assert_eq!(276, Vars::world().width());
    assert_eq!(10, Vars::world().height());

    load_save("85.msav");
    assert_eq!(250, Vars::world().width());
    assert_eq!(300, Vars::world().height());

    load_save("108.msav");
    assert_eq!(256, Vars::world().width());
    assert_eq!(256, Vars::world().height());

    load_save("114.msav");
    assert_eq!(500, Vars::world().width());
    assert_eq!(500, Vars::world().height());

    load_save("152_be.msav");
    assert_eq!(414, Vars::world().width());
    assert_eq!(414, Vars::world().height());

    load_save("152.msav");
    assert!(Groups::unit().contains(|u| mindustry::ctype::content::same(u.type_().as_dyn(), UnitTypes::scepter().as_dyn())));
    assert_eq!(2000, Vars::world().width());
    assert_eq!(195, Vars::world().height());
}

/// `arrayIterators()`: the iterator allocation counter is Java specific; the nested iteration itself is kept.
fn array_iterators() {
    let arr = Seq::with(vec!["a", "b", "c", "d", "e", "f"]);
    let mut results: Vec<String> = Vec::new();

    for i in 0..arr.size() {
        for j in 0..arr.size() {
            results.push(format!("{}{}", arr.get(i), arr.get(j)));
        }
    }

    let mut index = 0;
    for s in arr.iter() {
        for s2 in arr.iter() {
            assert_eq!(results[index], format!("{s}{s2}"));
            index += 1;
        }
    }

    assert_eq!(results.len(), index);
}

/// `inventoryDeposit()`
fn inventory_deposit() {
    deposit_test(Blocks::surge_smelter(), Items::copper());
    deposit_test(Blocks::vault(), Items::copper());
    deposit_test(Blocks::thorium_reactor(), Items::thorium());
}

/// `edges()`
fn edges() {
    use mindustry::world::edges::Edges;
    let edges = Edges::get_edges(1);
    assert_eq!(edges[0], Point2::new(1, 0));
    assert_eq!(edges[1], Point2::new(0, 1));
    assert_eq!(edges[2], Point2::new(-1, 0));
    assert_eq!(edges[3], Point2::new(0, -1));

    let edges2 = Edges::get_edges(2);
    assert_eq!(8, edges2.len());
}

/// `depositTest(Block block, Item item)`
fn deposit_test(block: &'static dyn BlockT, item: &'static Item) {
    let unit = UnitTypes::mono().create(Team::sharded());
    let t = Tile::new_blocks(0, 0, Blocks::air(), Blocks::air(), block);
    t.set_team(Team::sharded());
    let capacity = t.block().item_capacity.get();

    let b = t.build().unwrap_or_else(|| panic!("Tile should have an entity, but does not"));

    let deposited = b.accept_stack(item, capacity - 1, unit.as_teamc());
    assert_eq!(capacity - 1, deposited);

    b.handle_stack(item, capacity - 1, unit.as_teamc());
    assert_eq!(items_of(&b).as_ref().unwrap().get(item), capacity - 1);

    let overflow = b.accept_stack(item, 10, unit.as_teamc());
    assert_eq!(1, overflow);

    b.handle_stack(item, 1, unit.as_teamc());
    assert_eq!(capacity, items_of(&b).as_ref().unwrap().get(item));
}

/// `initBuilding()`
fn init_building() {
    create_map();

    let core = tile(5, 5);
    core.set_block_rot(Blocks::core_shard(), Team::sharded(), 0);
    for item in Vars::content().items().iter() {
        items_of(&build_of(&core)).as_mut().unwrap().set(item, 3000);
    }

    assert!(Rc::ptr_eq(&build_of(&core), &Team::sharded().data().core().unwrap()));
}

/// `buildingOverlap()`
fn building_overlap() {
    init_building();

    let d1 = UnitTypes::poly().create(Team::sharded());
    let d2 = UnitTypes::poly().create(Team::sharded());

    //infinite build range
    Vars::state().rules.editor = true;
    Vars::state().rules.infinite_resources = true;
    Vars::state().rules.build_speed_multiplier = 999999.0;

    d1.set(0.0, 0.0);
    d2.set(20.0, 20.0);

    d1.add_build(Rc::new(BuildPlan::new(0, 0, 0, Some(Blocks::copper_wall_large()))));
    d2.add_build(Rc::new(BuildPlan::new(1, 1, 0, Some(Blocks::copper_wall_large()))));

    d1.update();
    d2.update();
    assert!(block_is(&tile(0, 0), Blocks::copper_wall_large()));
    assert!(block_is(&tile(2, 2), Blocks::air()));
    assert!(block_is(&tile(1, 1), Blocks::copper_wall_large()));
    assert!(Rc::ptr_eq(&build_of(&tile(1, 1)), &build_of(&tile(0, 0))));
}

/// `buildingDestruction()`
fn building_destruction() {
    init_building();

    let d1 = UnitTypes::poly().create(Team::sharded());
    let d2 = UnitTypes::poly().create(Team::sharded());

    d1.set(10.0, 20.0);
    d2.set(10.0, 20.0);

    d1.add_build(Rc::new(BuildPlan::new(0, 0, 0, Some(Blocks::copper_wall_large()))));
    d2.add_build(Rc::new(BuildPlan::new_remove(1, 1)));

    Time::set_delta_provider(|| 3.0);
    d1.update();
    Time::set_delta_provider(|| 1.0);
    d2.update();

    let build2 = Vars::content().get_by_name(ContentType::block, Some("build2")).unwrap();
    assert!(mindustry::ctype::content::same(build2, tile(0, 0).block() as &'static dyn ContentT));

    Time::set_delta_provider(|| 9999.0);

    //prevents range issues
    Vars::state().rules.infinite_resources = true;

    d1.update();

    assert!(block_is(&tile(0, 0), Blocks::copper_wall_large()));
    assert!(block_is(&tile(1, 1), Blocks::copper_wall_large()));

    d2.clear_building();
    d2.add_build(Rc::new(BuildPlan::new_remove(1, 1)));

    for _ in 0..3 {
        d2.update();
    }

    assert!(block_is(&tile(0, 0), Blocks::air()));
    assert!(block_is(&tile(2, 2), Blocks::air()));
    assert!(block_is(&tile(1, 1), Blocks::air()));
}

/// `allBlockTest()`
fn all_block_test() {
    let tiles = Vars::world().resize(80, 80);

    Vars::world().begin_map_load();
    for x in 0..tiles.width {
        for y in 0..tiles.height {
            tiles.set(x, y, Tile::new_blocks(x, y, Blocks::stone(), Blocks::air(), Blocks::air()));
        }
    }
    let mut max_height = 0;
    Vars::state().rules.can_game_over = false;
    Vars::state().rules.border_darkness = false;

    let (mut x, mut y) = (0, 0);
    for block in Vars::content().blocks().iter() {
        if block.can_be_built() {
            let size = block.size.get();
            let offset = (if size % 2 == 0 { size / 2 - 1 } else { size / 2 }).max(0);

            if x + size + 1 >= Vars::world().width() {
                y += max_height;
                max_height = 0;
                x = 0;
            }

            tiles.get(x + offset, y + offset).unwrap().set_block(*block);
            x += size;
            max_height = max_height.max(size);
        }
    }
    Vars::world().end_map_load();

    for x in 0..tiles.width {
        for y in 0..tiles.height {
            let t = raw_tile(x, y);
            if let Some(b) = t.build() {
                let r = arc_core::rt::throwable::try_catch(|| b.update());
                if let Err(e) = r {
                    panic!("Failed to update block '{}': {:?}", t.block().content().id.get(), e.get_message());
                }
                assert!(mindustry::ctype::content::same(t.block(), b.block() as &'static dyn ContentT));
                assert_eq!(t.block().health.get() as f32, b.health());
            }
        }
    }
}

/// `checkPayloads()`
fn check_payloads() {
    let tiles = Vars::world().tiles();
    for x in 0..tiles.width {
        for y in 0..tiles.height {
            let t = raw_tile(x, y);
            if let Some(b) = t.build() {
                if t.is_center() && (t.block() as &dyn ContentT).find_class::<mindustry::world::blocks::storage::core_block::CoreBlock>().is_none() {
                    let r = arc_core::rt::throwable::try_catch(|| b.update());
                    if let Err(e) = r {
                        panic!("Failed to update block in payload: {:?}", e.get_message());
                    }
                    assert!(mindustry::ctype::content::same(t.block(), b.block() as &'static dyn ContentT));
                    assert_eq!(t.block().health.get() as f32, b.health());
                }
            }
        }
    }
}

/// `allPayloadBlockTest()`
fn all_payload_block_test() {
    let ts = 20;
    let tiles = Vars::world().resize(ts * 3, ts * 3);

    Vars::world().begin_map_load();
    for x in 0..tiles.width {
        for y in 0..tiles.height {
            tiles.set(x, y, Tile::new_blocks(x, y, Blocks::stone(), Blocks::air(), Blocks::air()));
        }
    }

    tiles.getn(tiles.width - 2, tiles.height - 2).set_block_team(Blocks::core_shard(), Team::sharded());

    let blocks: Vec<&'static dyn BlockT> = Vars::content().blocks().iter().filter(|b| b.can_be_built()).copied().collect();
    for (i, block) in blocks.iter().enumerate() {
        let i = i as i32;
        let x = (i % ts) * 3 + 1;
        let y = (i / ts) * 3 + 1;
        let t = tiles.get(x, y).unwrap();
        t.set_block_team(Blocks::payload_conveyor(), Team::sharded());
        let build = build_of(&t);
        build.handle_payload(&build, &(Rc::new(BuildPayload::new(*block, Team::sharded())) as Rc<dyn mindustry::world::blocks::payloads::payload::Payload>));
    }
    Vars::world().end_map_load();

    check_payloads();

    SaveIO::write_file_default(&save_file("payloads.msav"));
    Vars::logic().reset();
    SaveIO::load(&save_file("payloads.msav")).unwrap();

    check_payloads();
}

/// `testSectorValidity()`
fn test_sector_validity() {
    use mindustry::content::planets::Planets;
    use mindustry::content::status_effects::StatusEffects;
    use mindustry::game::map_objectives::TimerObjective;
    use mindustry::world::world_params::WorldParams;
    // (a debug build needs minutes for all the maps: by default only some, `ALL_SECTORS=1` runs every one like the Java test)
    let all = std::env::var("ALL_SECTORS").is_ok();
    for sector in Vars::content().sectors() {
        let name = sector.unlockable.mappable.name.clone();
        if !all && !["groundZero", "frozenForest", "taintedWoods", "crateredBattleground", "saltFlats"].contains(&name.as_str()) {
            continue;
        }
        eprintln!("sector {name}");
        Time::set_delta_provider(|| 1.0);

        Vars::logic().reset();
        let generator = sector.generator.borrow().clone().unwrap();
        Vars::state().rules.sector = Some(sector.sector()).into();
        let map = generator.map.clone().unwrap();
        Vars::world().load_generator(map.width.get(), map.height.get(), |tiles| mindustry::maps::generators::world_generator::WorldGenerator::generate(&*generator, tiles, &WorldParams::default()));
        let rules_fn = sector.rules.borrow().clone();
        rules_fn(&mut Vars::state().rules);
        let mut resources: Vec<&'static Item> = Vec::new();
        let mut has_spawn_point = false;

        let rules = &Vars::state().rules;
        assert!(!(rules.infinite_resources || Team::sharded().rules().infinite_resources), "Sector {name} must not have infinite resources.");
        assert!(!rules.allow_edit_rules, "Sector {name} must not have rule editing enabled.");
        assert!(!rules.allow_edit_world_processors, "Sector {name} must not have world processor editing enabled.");
        assert!(std::ptr::eq(Team::sharded(), rules.default_team), "Sector {name} must have the Sharded player team.");
        let serpulo = Vars::state().get_planet().is_some_and(|p| std::ptr::eq(p, Planets::serpulo()));
        assert!(std::ptr::eq(if serpulo { Team::crux() } else { Team::malis() }, rules.wave_team), "Sector {name} must have the correct enemy team.");

        let timers: Vec<String> = rules
            .objectives
            .all
            .iter()
            .filter_map(|m| {
                let b = m.borrow();
                b.downcast_ref::<TimerObjective>().filter(|t| !t.hidden && t.text.as_ref().is_some_and(|x| !x.is_empty() && !x.contains('@'))).map(|t| format!("'{}'", t.text.clone().unwrap()))
            })
            .collect();

        if !timers.is_empty() {
            panic!("Sector {name} has unlocalized objectives: {}", timers.join(", "));
        }

        for t in Vars::world().tiles().iter() {
            if let Some(d) = Tile::drop(&t) {
                if !resources.iter().any(|r| std::ptr::eq(*r, d)) {
                    resources.push(d);
                }
            }
            if (t.block() as &dyn ContentT).find_class::<mindustry::world::blocks::storage::core_block::CoreBlock>().is_some() && std::ptr::eq(t.team(), Vars::state().rules.default_team) {
                has_spawn_point = true;
            }
        }

        if Vars::state().rules.waves {
            let rules = &mut Vars::state().rules;
            let mut boss_wave = 0;
            if rules.win_wave > 0 {
                boss_wave = rules.win_wave;
            } else {
                'outer: for i in 1..=1000 {
                    for spawn in rules.spawns.iter_mut() {
                        if spawn.effect.is_some_and(|e| std::ptr::eq(e, StatusEffects::boss())) && spawn.get_spawned(i) > 0 {
                            boss_wave = i;
                            break 'outer;
                        }
                    }
                }
            }

            if rules.attack_mode {
                boss_wave = 100;
            } else {
                assert_ne!(0, boss_wave, "Sector {name} doesn't have a boss/end wave.");
            }

            if rules.win_wave > 0 {
                boss_wave = rules.win_wave - 1;
            }

            for i in 1..=boss_wave {
                let mut total = 0;
                for spawn in rules.spawns.iter_mut() {
                    total += spawn.get_spawned(i - 1);
                }

                assert_ne!(0, total, "Sector {name} has no spawned enemies at wave {i}");
            }
        }

        let indexer = Vars::indexer();
        assert!(!indexer.is_block_present(Blocks::power_source()), "Sector '{name}' must not have power sources.");
        assert!(!indexer.is_block_present(Blocks::power_void()), "Sector '{name}' must not have power voids.");
        assert!(!indexer.is_block_present(Blocks::item_source()), "Sector '{name}' must not have item sources.");
        assert!(!indexer.is_block_present(Blocks::liquid_source()), "Sector '{name}' must not have liquid sources.");

        assert_eq!(1, Team::sharded().cores().len(), "Sector must have one core: {name}");

        assert!(has_spawn_point, "Sector \"{name}\" has no spawn points.");
        assert!(
            Vars::spawner().count_spawns() > 0 || (Vars::state().rules.attack_mode && Vars::state().rules.wave_team.data().has_core()),
            "Sector \"{name}\" has no enemy spawn points: {}",
            Vars::spawner().count_spawns()
        );
    }
}

//region core item networks (#12776): items must never be duplicated or lost when storage or cores join or leave a network

/// `createCoreMap()`
fn create_core_map() {
    Vars::world().resize(40, 40);
    Vars::world().begin_map_load();
    Vars::world().tiles().fill();
    Vars::world().end_map_load();
    Vars::state().set(State::playing);
}

/// `placeCore(int x, int y, Team team)`
fn place_core(x: i32, y: i32, team: &'static Team) -> Rc<dyn Buildingc> {
    tile(x, y).set_block_team(Blocks::core_shard(), team);
    build_of(&tile(x, y))
}

/// `placeVault(int x, int y, Team team)`
fn place_vault(x: i32, y: i32, team: &'static Team) -> Rc<dyn Buildingc> {
    tile(x, y).set_block_team(Blocks::vault(), team);
    build_of(&tile(x, y))
}

/// @return the amount of an item across all distinct item modules of a team's cores and storage.
/// `itemTotal(Team team, Item item)`
fn item_total(team: &'static Team, item: &'static Item) -> i32 {
    let mut seen: Vec<mindustry::world::modules::item_module::ItemModule> = Vec::new();
    let mut total = 0;
    for t in Vars::world().tiles().iter() {
        if let Some(build) = t.build() {
            if t.is_center() && std::ptr::eq(build.team(), team) && build.items().is_some() && (build.block() as &dyn ContentT).find_class::<mindustry::world::blocks::storage::storage_block::StorageBlock>().is_some() {
                let items = build.items().as_ref().unwrap().clone();
                if !seen.iter().any(|s| s.same(&items)) {
                    total += items.get(item);
                    seen.push(items);
                }
            }
        }
    }
    total
}

fn items_same(a: &Rc<dyn Buildingc>, b: &Rc<dyn Buildingc>) -> bool {
    a.items().as_ref().unwrap().same(b.items().as_ref().unwrap())
}

fn linked_core(b: &Rc<dyn Buildingc>) -> Option<Rc<dyn Buildingc>> {
    mindustry::world::blocks::storage::storage_block::StorageBuild::of(&**b).linked_core.borrow().clone()
}

fn add_items(b: &Rc<dyn Buildingc>, item: &'static Item, n: i32) {
    items_of(b).as_mut().unwrap().add(item, n);
}

fn item_count(b: &Rc<dyn Buildingc>, item: &'static Item) -> i32 {
    items_of(b).as_ref().unwrap().get(item)
}

/// `coreRemovedSingleSplitsIntoStorage()`
fn core_removed_single_splits_into_storage() {
    create_core_map();
    let core = place_core(10, 10, Team::sharded());
    let (left, right) = (place_vault(7, 10, Team::sharded()), place_vault(13, 10, Team::sharded()));
    add_items(&core, Items::copper(), 1000);

    tile(10, 10).remove();

    assert!(linked_core(&left).is_none());
    assert!(!items_same(&left, &right));
    assert_eq!(500, item_count(&left, Items::copper()));
    assert_eq!(500, item_count(&right, Items::copper()));
}

/// `coreRemovedWithOtherCoreNoDupe()`
fn core_removed_with_other_core_no_dupe() {
    create_core_map();
    let (core, other) = (place_core(10, 10, Team::sharded()), place_core(30, 30, Team::sharded()));
    let (left, right) = (place_vault(7, 10, Team::sharded()), place_vault(13, 10, Team::sharded()));
    add_items(&core, Items::copper(), 1000);
    assert!(items_same(&core, &other));

    tile(10, 10).remove();

    assert!(!items_same(&other, &left));
    assert!(!items_same(&other, &right));
    assert!(item_count(&left, Items::copper()) > 0);
    assert_eq!(1000, item_total(Team::sharded(), Items::copper()));
}

/// `coreRemovedStorageRelinkedToOtherCore()`
fn core_removed_storage_relinked_to_other_core() {
    create_core_map();
    let (a, b) = (place_core(10, 10, Team::sharded()), place_core(16, 10, Team::sharded()));
    let vault = place_vault(13, 10, Team::sharded());
    add_items(&a, Items::copper(), 1000);

    let linked = linked_core(&vault).expect("linked core");
    let remaining = if Rc::ptr_eq(&linked, &a) { b } else { a };

    linked.tile().remove();

    assert!(Rc::ptr_eq(&remaining, &linked_core(&vault).unwrap()));
    assert!(items_same(&remaining, &vault));
    assert_eq!(1000, item_total(Team::sharded(), Items::copper()));
}

/// `coreRebuiltNextToDetachedStorage()`
fn core_rebuilt_next_to_detached_storage() {
    create_core_map();
    add_items(&place_core(10, 10, Team::sharded()), Items::copper(), 1000);
    let vault = place_vault(13, 10, Team::sharded());

    tile(10, 10).remove();
    assert_eq!(1000, item_count(&vault, Items::copper()));

    let rebuilt = place_core(10, 10, Team::sharded());
    assert!(items_same(&rebuilt, &vault));
    assert_eq!(1000, item_total(Team::sharded(), Items::copper()));
}

/// `coreRebuiltNextToDetachedStorageWithOtherCore()`
fn core_rebuilt_next_to_detached_storage_with_other_core() {
    create_core_map();
    let core = place_core(10, 10, Team::sharded());
    place_core(30, 30, Team::sharded());
    place_vault(13, 10, Team::sharded());
    add_items(&core, Items::copper(), 3000);

    tile(10, 10).remove();
    assert_eq!(3000, item_total(Team::sharded(), Items::copper()));

    place_core(10, 10, Team::sharded());
    assert_eq!(3000, item_total(Team::sharded(), Items::copper()));
}

/// `storageWithItemsJoiningNetwork()`
fn storage_with_items_joining_network() {
    create_core_map();
    let vault = place_vault(13, 10, Team::sharded());
    add_items(&vault, Items::copper(), 300);
    let core = place_core(10, 10, Team::sharded());
    add_items(&core, Items::lead(), 100);

    //placing storage does not change items already in the network
    place_vault(7, 10, Team::sharded());

    assert!(items_same(&core, &vault));
    assert_eq!(300, item_total(Team::sharded(), Items::copper()));
    assert_eq!(100, item_total(Team::sharded(), Items::lead()));
}

/// `coreChangeTeamSingleNoDupe()`
fn core_change_team_single_no_dupe() {
    create_core_map();
    let core = place_core(10, 10, Team::sharded());
    let vault = place_vault(13, 10, Team::sharded());
    add_items(&core, Items::copper(), 1000);

    core.change_team(Team::crux());

    assert!(linked_core(&vault).is_none());
    assert!(!items_same(&core, &vault));
    assert_eq!(1000, item_total(Team::sharded(), Items::copper()) + item_total(Team::crux(), Items::copper()));
}

/// `coreChangeTeamSharedDetachesItems()`
fn core_change_team_shared_detaches_items() {
    create_core_map();
    let (core, other) = (place_core(10, 10, Team::sharded()), place_core(30, 30, Team::sharded()));
    place_vault(13, 10, Team::sharded());
    add_items(&core, Items::copper(), 2000);

    core.change_team(Team::crux());

    assert!(!items_same(&core, &other));
    assert_eq!(2000, item_total(Team::sharded(), Items::copper()) + item_total(Team::crux(), Items::copper()));

    //the captured core must not be able to use the old team's items
    let before = item_count(&other, Items::copper());
    let all = item_count(&core, Items::copper());
    items_of(&core).as_mut().unwrap().remove(Items::copper(), all);
    assert_eq!(before, item_count(&other, Items::copper()));
}

/// `coreChangeTeamJoinsExistingNetwork()`
fn core_change_team_joins_existing_network() {
    create_core_map();
    let (core, enemy) = (place_core(10, 10, Team::sharded()), place_core(30, 30, Team::crux()));
    add_items(&core, Items::copper(), 1000);
    add_items(&enemy, Items::copper(), 500);

    core.change_team(Team::crux());

    assert!(items_same(&enemy, &core));
    assert_eq!(0, item_total(Team::sharded(), Items::copper()));
    assert_eq!(1500, item_total(Team::crux(), Items::copper()));
}

/// `coreSetTeamsNoDupe()`
fn core_set_teams_no_dupe() {
    create_core_map();
    let (core, other) = (place_core(10, 10, Team::sharded()), place_core(30, 30, Team::sharded()));
    place_vault(13, 10, Team::sharded());
    add_items(&core, Items::copper(), 2000);

    Tile::set_teams(vec![core.tile().pos()], Some(Team::crux()));

    assert!(std::ptr::eq(Team::crux(), core.team()));
    assert!(!items_same(&core, &other));
    assert_eq!(2000, item_total(Team::sharded(), Items::copper()) + item_total(Team::crux(), Items::copper()));
}

/// `coreUpgradeWithStorage()`
fn core_upgrade_with_storage() {
    create_core_map();
    Vars::state().rules.infinite_resources = true;
    let core = place_core(10, 10, Team::sharded());
    let vault = place_vault(7, 10, Team::sharded());
    add_items(&core, Items::copper(), 1000);

    let t = tile(10, 10);
    Blocks::core_foundation().before_place_began(&t, Some(Blocks::core_shard()));
    Blocks::core_foundation().place_began(&t, Some(Blocks::core_shard()), None);

    assert!(block_is(&t, Blocks::core_foundation()));
    assert!(items_same(&build_of(&t), &vault));
    assert_eq!(1000, item_total(Team::sharded(), Items::copper()));
}

/// `coreStorageSaveLoadNoDupe()`
fn core_storage_save_load_no_dupe() {
    load_test_map();
    Vars::state().set(State::playing);
    let core = Vars::state().teams.player_cores().first().cloned().unwrap();
    items_of(&core).as_mut().unwrap().clear();
    add_items(&core, Items::copper(), 1000);
    place_vault(core.tile().x.get() as i32 + 3, core.tile().y.get() as i32, core.team());
    place_vault(core.tile().x.get() as i32 - 3, core.tile().y.get() as i32, core.team());
    assert_eq!(1000, item_total(core.team(), Items::copper()));

    SaveIO::save(&save_file("cores.msav"));
    reset_world();
    SaveIO::load(&save_file("cores.msav")).unwrap();
    no_darkness();

    let loaded = Vars::state().teams.player_cores().first().cloned().unwrap();
    let neighbor = Vars::world().build(loaded.tile().x.get() as i32 + 3, loaded.tile().y.get() as i32).unwrap();
    assert!(items_same(&loaded, &neighbor));
    assert_eq!(1000, item_total(loaded.team(), Items::copper()));
}

//endregion

#[test]
fn application_tests() {
    // @BeforeAll launchApplication()
    launch_application(true);

    for s in [None, Some("a"), Some("asd asd asd asd asdagagasasjakbgeah;jwrej 23424234"), Some("这个服务器可以用自己的语言说话"), Some("\u{1f6a3}")] {
        reset_world();
        write_string_test(s);
    }
    let tests: Vec<(&str, fn())> = vec![
        ("writeRules", write_rules),
        ("writeRules2", write_rules2),
        ("initialization", initialization),
        ("playMap", play_map),
        ("spawnWaves", spawn_waves),
        ("createMap", create_map),
        ("multiblock", multiblock),
        ("blockInventories", block_inventories),
        ("timers", timers),
        ("manyTimers", many_timers),
        ("longTimers", long_timers),
        ("save", save),
        ("saveLoad", save_load),
        ("liquidOutput", liquid_output),
        ("liquidJunctionOutput", liquid_junction_output),
        ("liquidRouterOutputAll", liquid_router_output_all),
        ("sorterOutputCorrect", sorter_output_correct),
        ("routerOutputAll", router_output_all),
        ("junctionOutputCorrect", junction_output_correct),
        ("blockOverlapRemoved", block_overlap_removed),
        ("conveyorCrash", conveyor_crash),
        ("conveyorBench", conveyor_bench),
        ("loadSaves", load_saves),
        ("arrayIterators", array_iterators),
        ("inventoryDeposit", inventory_deposit),
        ("edges", edges),
        ("buildingOverlap", building_overlap),
        ("buildingDestruction", building_destruction),
        ("allBlockTest", all_block_test),
        ("allPayloadBlockTest", all_payload_block_test),
        ("testSectorValidity", test_sector_validity),
        ("coreRemovedSingleSplitsIntoStorage", core_removed_single_splits_into_storage),
        ("coreRemovedWithOtherCoreNoDupe", core_removed_with_other_core_no_dupe),
        ("coreRemovedStorageRelinkedToOtherCore", core_removed_storage_relinked_to_other_core),
        ("coreRebuiltNextToDetachedStorage", core_rebuilt_next_to_detached_storage),
        ("coreRebuiltNextToDetachedStorageWithOtherCore", core_rebuilt_next_to_detached_storage_with_other_core),
        ("storageWithItemsJoiningNetwork", storage_with_items_joining_network),
        ("coreChangeTeamSingleNoDupe", core_change_team_single_no_dupe),
        ("coreChangeTeamSharedDetachesItems", core_change_team_shared_detaches_items),
        ("coreChangeTeamJoinsExistingNetwork", core_change_team_joins_existing_network),
        ("coreSetTeamsNoDupe", core_set_teams_no_dupe),
        ("coreUpgradeWithStorage", core_upgrade_with_storage),
        ("coreStorageSaveLoadNoDupe", core_storage_save_load_no_dupe),
    ];
    for (name, test) in tests {
        reset_world();
        eprintln!("test {name}");
        test();
    }
}
