// port of: Mindustry-160.8/tests/src/test/java/power/DirectConsumerTests.java

//! Tests for direct power consumers.

#[path = "power_test_fixture.rs"]
mod power_test_fixture;

use std::cell::Cell;

use mindustry::content::items::Items;
use mindustry::type_::item_stack::ItemStack;
use mindustry::vars::Vars;
use mindustry::core::game_state::GameState;
use mindustry::world::blocks::power::power_graph::PowerGraph;
use mindustry::world::blocks::production::generic_crafter::GenericCrafter;
use power_test_fixture::*;

thread_local! {
    static FAKES: Cell<i32> = const { Cell::new(0) };
}

/// `noPowerRequestedWithNoItems()`
fn no_power_requested_with_no_items() {
    test_unit_factory(0, 0, 0.08, 0.08, 1.0);
}

/// `noPowerRequestedWithInsufficientItems()`
fn no_power_requested_with_insufficient_items() {
    test_unit_factory(30, 0, 0.08, 0.08, 1.0);
    test_unit_factory(0, 30, 0.08, 0.08, 1.0);
}

/// `powerRequestedWithSufficientItems()`
fn power_requested_with_sufficient_items() {
    test_unit_factory(30, 30, 0.08, 0.08, 1.0);
}

/// `testUnitFactory(int siliconAmount, int leadAmount, float producedPower, float requestedPower, float expectedSatisfaction)`
fn test_unit_factory(silicon_amount: i32, lead_amount: i32, produced_power: f32, requested_power: f32, expected_satisfaction: f32) {
    let fakes = FAKES.with(|f| f.replace(f.get() + 1));
    let factory = GenericCrafter::new(&format!("fakefactory{fakes}"));
    factory.has_power.set(true);
    factory.has_items.set(true);
    factory.consume_power(requested_power);
    factory.consume_items(vec![ItemStack::new(Items::silicon(), 30), ItemStack::new(Items::lead(), 30)]);
    let ct = create_fake_tile(0, 0, factory);
    (ct.block().vt().init)(ct.block());
    let build = ct.build().unwrap();
    build.items().as_mut().unwrap().add(Items::silicon(), silicon_amount);
    build.items().as_mut().unwrap().add(Items::lead(), lead_amount);

    let producer_tile = create_fake_tile(2, 0, create_fake_producer_block(produced_power));
    set_production_efficiency(&producer_tile, 1.0);

    let graph = PowerGraph::new();
    graph.add(producer_tile.build().as_ref());
    graph.add(Some(&build));

    build.update();
    graph.update();

    assert_eq!(expected_satisfaction, power_status(&ct));
}

#[test]
fn direct_consumer_tests() {
    initialize_dependencies();
    // @BeforeAll init()
    Vars::set_state(GameState::new());

    no_power_requested_with_no_items();
    no_power_requested_with_insufficient_items();
    power_requested_with_sufficient_items();
}
