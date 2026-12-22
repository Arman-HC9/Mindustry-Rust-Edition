// port of: Mindustry-160.8/tests/src/test/java/power/PowerTests.java

//! Tests code related to the power system in general, but not specific blocks.
//! All tests are run with a fixed delta of 0.5 so delta considerations can be tested as well.
//! Any power amount (produced, consumed, buffered) should be affected by Time.delta() but status should not!

#[path = "power_test_fixture.rs"]
mod power_test_fixture;

use arc_core::util::time::Time;
use mindustry::core::game_state::GameState;
use mindustry::vars::Vars;
use mindustry::world::blocks::power::power_graph::PowerGraph;
use power_test_fixture::*;

const FLOAT_ROUNDING_ERROR: f32 = arc_core::math::mathf::FLOAT_ROUNDING_ERROR;

/// Tests the status of a single consumer after a single update of the power graph which contains a single producer.
/// Assumption: When the consumer requests zero power, status does not change. Default is 0.0f.
fn direct_consumer_satisfaction_is_as_expected() {
    simulate_direct_consumption(0.0, 1.0, 0.0, "0.0 produced, 1.0 consumed (no power available)");
    simulate_direct_consumption(0.0, 0.0, 0.0, "0.0 produced, 0.0 consumed (no power anywhere)");
    simulate_direct_consumption(1.0, 0.0, 1.0, "1.0 produced, 0.0 consumed (no power requested)");
    simulate_direct_consumption(1.0, 1.0, 1.0, "1.0 produced, 1.0 consumed (stable consumption)");
    simulate_direct_consumption(0.5, 1.0, 0.5, "0.5 produced, 1.0 consumed (power shortage)");
    simulate_direct_consumption(1.0, 0.5, 1.0, "1.0 produced, 0.5 consumed (power excess)");
    simulate_direct_consumption(0.09, 0.09 - FLOAT_ROUNDING_ERROR / 10.0, 1.0, "floating point inaccuracy (stable consumption)");
}

fn simulate_direct_consumption(produced_power: f32, required_power: f32, expected_satisfaction: f32, parameter_description: &str) {
    let producer_tile = create_fake_tile(0, 0, create_fake_producer_block(produced_power));
    set_production_efficiency(&producer_tile, 1.0);
    let direct_consumer_tile = create_fake_tile(0, 1, create_fake_direct_consumer(required_power));

    let power_graph = PowerGraph::new();
    power_graph.add(producer_tile.build().as_ref());
    power_graph.add(direct_consumer_tile.build().as_ref());

    let all: Vec<_> = power_graph.all.borrow().iter().cloned().collect();
    for build in all {
        build.update_consumption();
    }

    let delta = Time::get().delta;
    assert_near(produced_power * delta, power_graph.get_power_produced(), FLOAT_ROUNDING_ERROR, parameter_description);
    assert_near(required_power * delta, power_graph.get_power_needed(), FLOAT_ROUNDING_ERROR, parameter_description);

    // Update and check for the expected power status of the consumer
    power_graph.update();
    assert_near(
        expected_satisfaction,
        power_status(&direct_consumer_tile),
        FLOAT_ROUNDING_ERROR,
        &format!("{parameter_description}: Satisfaction of direct consumer did not match"),
    );
}

/// Tests the status of a single direct consumer after a single update of the power graph which contains a single
/// producer and a single battery. The used battery is created with a maximum capacity of 100 and receives ten power
/// per tick.
fn battery_capacity_is_as_expected() {
    // Note: expectedBatteryCapacity is currently adjusted to a delta of 0.5!
    simulate_direct_consumption_with_battery(10.0, 0.0, 0.0, 5.0, 0.0, "Empty battery, no consumer");
    simulate_direct_consumption_with_battery(10.0, 0.0, 94.999, 99.999, 0.0, "Battery almost full after update, no consumer");
    simulate_direct_consumption_with_battery(10.0, 0.0, 100.0, 100.0, 0.0, "Full battery, no consumer");
    simulate_direct_consumption_with_battery(0.0, 0.0, 0.0, 0.0, 0.0, "No producer, no consumer, empty battery");
    simulate_direct_consumption_with_battery(0.0, 0.0, 100.0, 100.0, 0.0, "No producer, no consumer, full battery");
    simulate_direct_consumption_with_battery(0.0, 10.0, 0.0, 0.0, 0.0, "No producer, empty battery");
    simulate_direct_consumption_with_battery(0.0, 10.0, 100.0, 95.0, 1.0, "No producer, full battery");
    simulate_direct_consumption_with_battery(0.0, 10.0, 2.5, 0.0, 0.5, "No producer, low battery");
    simulate_direct_consumption_with_battery(5.0, 10.0, 5.0, 2.5, 1.0, "Producer + Battery = Consumed");
}

fn simulate_direct_consumption_with_battery(
    produced_power: f32,
    requested_power: f32,
    initial_battery_capacity: f32,
    expected_battery_capacity: f32,
    expected_satisfaction: f32,
    parameter_description: &str,
) {
    let power_graph = PowerGraph::new();

    if produced_power > 0.0 {
        let producer_tile = create_fake_tile(0, 0, create_fake_producer_block(produced_power));
        set_production_efficiency(&producer_tile, 1.0);
        power_graph.add(producer_tile.build().as_ref());
    }
    let mut direct_consumer_tile = None;
    if requested_power > 0.0 {
        let t = create_fake_tile(0, 1, create_fake_direct_consumer(requested_power));
        power_graph.add(t.build().as_ref());
        direct_consumer_tile = Some(t);
    }
    let max_capacity = 100.0f32;
    let battery_tile = create_fake_tile(0, 2, create_fake_battery(max_capacity));
    battery_tile.build().unwrap().power().as_mut().unwrap().status.set(initial_battery_capacity / max_capacity);

    power_graph.add(battery_tile.build().as_ref());

    let all: Vec<_> = power_graph.all.borrow().iter().cloned().collect();
    for build in all {
        build.update_consumption();
    }

    power_graph.update();

    assert_near(
        expected_battery_capacity / max_capacity,
        power_status(&battery_tile),
        FLOAT_ROUNDING_ERROR,
        &format!("{parameter_description}: Expected battery status did not match"),
    );
    if let Some(t) = direct_consumer_tile {
        assert_near(expected_satisfaction, power_status(&t), FLOAT_ROUNDING_ERROR, &format!("{parameter_description}: Satisfaction of direct consumer did not match"));
    }
}

/// Makes sure a direct consumer stops working after power production is set to zero.
fn direct_consumption_stops_with_no_power() {
    let producer_tile = create_fake_tile(0, 0, create_fake_producer_block(10.0));
    set_production_efficiency(&producer_tile, 1.0);
    let consumer_tile = create_fake_tile(0, 1, create_fake_direct_consumer(5.0));

    let power_graph = PowerGraph::new();
    power_graph.add(producer_tile.build().as_ref());
    power_graph.add(consumer_tile.build().as_ref());
    power_graph.update();

    assert_near(1.0, power_status(&consumer_tile), FLOAT_ROUNDING_ERROR, "");

    power_graph.remove_list(&producer_tile.build().unwrap());
    power_graph.add(consumer_tile.build().as_ref());
    power_graph.update();

    assert_near(0.0, power_status(&consumer_tile), FLOAT_ROUNDING_ERROR, "");
    if let Some(cp) = consumer_tile.block().cons_power.get() {
        assert_eq!(0.0, cp.efficiency(&*consumer_tile.build().unwrap()));
    }
}

#[test]
fn power_tests() {
    initialize_dependencies();
    // @BeforeAll init()
    Vars::set_state(GameState::new());

    // PowerGraphTests
    direct_consumer_satisfaction_is_as_expected();
    battery_capacity_is_as_expected();
    direct_consumption_stops_with_no_power();
}
