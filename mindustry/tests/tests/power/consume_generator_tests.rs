// port of: Mindustry-160.8/tests/src/test/java/power/ConsumeGeneratorTests.java

//! This class tests generators which can process items, liquids or both.
//! All tests are run with a fixed delta of 0.5 so delta considerations can be tested as well.
//! Any expected power amount (produced, consumed, buffered) should be affected by fakeDelta but status should not!

#[path = "power_test_fixture.rs"]
mod power_test_fixture;

use std::rc::Rc;

use arc_core::util::time::Time;
use mindustry::content::items::Items;
use mindustry::ctype::content::ContentT;
use mindustry::content::liquids::Liquids;
use mindustry::core::game_state::GameState;
use mindustry::game::rules::Rules;
use mindustry::gen_::*;
use mindustry::type_::item::Item;
use mindustry::type_::liquid::LiquidT;
use mindustry::vars::Vars;
use mindustry::world::block::BlockT;
use mindustry::world::blocks::power::consume_generator::{ConsumeGenerator, ConsumeGeneratorBuild};
use mindustry::world::blocks::power::power_generator::GeneratorBuild;
use mindustry::world::consumers::consume_item_flammable::ConsumeItemFlammable;
use mindustry::world::consumers::consume_liquid_flammable::ConsumeLiquidFlammable;
use power_test_fixture::*;

const FAKE_ITEM_DURATION: f32 = 60.0; //ticks
const MAXIMUM_LIQUID_USAGE: f32 = 1.0;

/// `InputType`
#[derive(Clone, Copy, Debug, PartialEq)]
enum InputType {
    Items,
    Liquids,
}

/// `createGenerator(InputType inputType)`, returns the `ConsumeGeneratorBuild` (the Java field `build`).
fn create_generator(input_type: InputType) -> Rc<dyn Buildingc> {
    Vars::set_state(GameState::new());
    Vars::state().rules = Rules::default();
    let generator = ConsumeGenerator::new(&format!("fakegen{}", arc_core::util::time::Time::nanos()));
    generator.power_production.set(0.1);
    generator.item_duration.set(FAKE_ITEM_DURATION);
    let outer: &'static dyn BlockT = generator;
    *generator.build_type.borrow_mut() = Some(Rc::new(move || ConsumeGeneratorBuild::create(outer)));
    generator.liquid_capacity.set(100.0);

    if input_type != InputType::Liquids {
        generator.consume(ConsumeItemFlammable::new(0.2));
    }

    if input_type != InputType::Items {
        generator.consume(ConsumeLiquidFlammable::new(0.2, MAXIMUM_LIQUID_USAGE));
    }

    (generator.vt().init)(generator);
    let tile = create_fake_tile(0, 0, generator);
    tile.build().unwrap()
}

fn production_efficiency(build: &Rc<dyn Buildingc>) -> f32 {
    GeneratorBuild::of(&**build).production_efficiency.get()
}

/// Tests the consumption and efficiency when being supplied with liquids.
/// `generatorWorksProperlyWithLiquidInput()`
fn generator_works_properly_with_liquid_input() {
    // Execute all tests for the case where only liquids are accepted and for the case where liquids and items are accepted (but supply only liquids)
    let input_types_to_be_tested = [
        InputType::Liquids,
        //InputType.any
    ];

    //TODO test with different delta values.
    let deltas = [2.0f32, 1.0, 0.5];

    for d in deltas {
        for input_type in input_types_to_be_tested {
            simulate_liquid_consumption(d, input_type, Liquids::oil(), 0.0, "No liquids provided");
            simulate_liquid_consumption(d, input_type, Liquids::oil(), MAXIMUM_LIQUID_USAGE / 4.0, "Low oil provided");
            simulate_liquid_consumption(d, input_type, Liquids::oil(), MAXIMUM_LIQUID_USAGE * 1.0, "Sufficient oil provided");
            simulate_liquid_consumption(d, input_type, Liquids::oil(), MAXIMUM_LIQUID_USAGE * 2.0, "Excess oil provided");
            // Note: The generator will decline any other liquid since it's not flammable
        }
    }
}

/// `simulateLiquidConsumption(float delta, InputType inputType, Liquid liquid, float availableLiquidAmount, String parameterDescription)`
fn simulate_liquid_consumption(delta: f32, input_type: InputType, liquid: &'static dyn LiquidT, available_liquid_amount: f32, parameter_description: &str) {
    Time::set_delta_provider(move || delta);

    let expected_consumption_per_tick = (MAXIMUM_LIQUID_USAGE * Time::get().delta).min(available_liquid_amount);
    let expected_efficiency = expected_consumption_per_tick / (MAXIMUM_LIQUID_USAGE * Time::get().delta);
    let expected_output_efficiency = expected_efficiency * liquid.flammability.get();
    //it should either consume:
    //- the maximum amount used (maximumLiquidUsage) multiplied by speed (delta), or
    //- the maximum available amount (availableLiquidAmount), since that's a hard cap
    let expected_remaining_liquid_amount = (available_liquid_amount - expected_consumption_per_tick).max(0.0);

    let build = create_generator(input_type);
    // (`acceptLiquid(null, liquid)`: the source is unused by the default implementation, the build itself stands in for null)
    assert!(build.accept_liquid(&build, liquid), "{input_type:?} | {parameter_description}: Liquids which will be declined by the generator don't need to be tested - The code won't be called for those cases.");

    build.liquids().as_mut().unwrap().add(liquid, available_liquid_amount);

    // Perform an update on the generator once - This should use up any resource up to the maximum liquid usage
    build.update();

    //reset
    Time::set_delta_provider(|| 0.5);

    assert_eq!(expected_efficiency, build.efficiency(), "{input_type:?} | {parameter_description}: Base input efficiency mismatch.");
    assert_eq!(expected_remaining_liquid_amount, build.liquids().as_ref().unwrap().get(liquid), "{input_type:?} | {parameter_description}: Remaining liquid amount mismatch.");
    assert_eq!(expected_output_efficiency, production_efficiency(&build), "{input_type:?} | {parameter_description}: Output production efficiency mismatch.");
}

/// Tests the consumption and efficiency when being supplied with items.
/// `generatorWorksProperlyWithItemInput()`
fn generator_works_properly_with_item_input() {
    // Execute all tests for the case where only items are accepted and for the case where liquids and items are accepted (but supply only items)
    let input_types_to_be_tested = [
        InputType::Items,
        //InputType.any
    ];

    for input_type in input_types_to_be_tested {
        simulate_item_consumption(input_type, Items::coal(), 0, "No items provided");
        simulate_item_consumption(input_type, Items::coal(), 1, "Sufficient coal provided");
        simulate_item_consumption(input_type, Items::coal(), 10, "Excess coal provided");
        simulate_item_consumption(input_type, Items::blast_compound(), 1, "Blast compound provided");
        simulate_item_consumption(input_type, Items::spore_pod(), 1, "Biomatter provided");
        simulate_item_consumption(input_type, Items::pyratite(), 1, "Pyratite provided");
    }
}

/// `simulateItemConsumption(InputType inputType, Item item, int amount, String parameterDescription)`
fn simulate_item_consumption(input_type: InputType, item: &'static Item, amount: i32, parameter_description: &str) {
    let expected_efficiency = if amount > 0 { item.flammability.get() } else { 0.0 };
    let expected_remaining_item_amount = (amount - 1).max(0);

    let build = create_generator(input_type);
    assert!(build.accept_item(&build, item), "{input_type:?} | {parameter_description}: Items which will be declined by the generator don't need to be tested - The code won't be called for those cases.");

    if amount > 0 {
        build.items().as_mut().unwrap().add(item, amount);
    }

    // Perform an update on the generator once - This should use up one or zero items - dependent on if the item is accepted and available or not.
    build.update();

    assert_eq!(expected_remaining_item_amount, build.items().as_ref().unwrap().get(item), "{input_type:?} | {parameter_description}: Remaining item amount mismatch.");
    assert_eq!(expected_efficiency, production_efficiency(&build), "{input_type:?} | {parameter_description}: Efficiency mismatch.");
}

/// Makes sure the efficiency stays equal during the item duration.
/// `efficiencyRemainsConstantWithinItemDuration_ItemsOnly()`
fn efficiency_remains_constant_within_item_duration_items_only() {
    test_item_duration(InputType::Items);
}

/// `testItemDuration(InputType inputType)`
fn test_item_duration(input_type: InputType) {
    let build = create_generator(input_type);

    // Burn a single coal and test for the duration
    build.items().as_mut().unwrap().add(Items::coal(), 1);
    //first frame update for some setup (consume checking is delayed)
    build.update();

    let expected_efficiency = production_efficiency(&build);

    let mut current_duration = 0.0f32;
    loop {
        current_duration += Time::get().delta;
        if current_duration > FAKE_ITEM_DURATION {
            break;
        }
        build.update();
        assert_eq!(expected_efficiency, production_efficiency(&build), "Duration: {current_duration}");
    }
    build.update();
    assert_eq!(0.0, production_efficiency(&build), "Duration: {current_duration}");
}

#[test]
fn consume_generator_tests() {
    initialize_dependencies();
    // @BeforeAll init()
    Vars::set_state(GameState::new());

    generator_works_properly_with_liquid_input();
    generator_works_properly_with_item_input();
    efficiency_remains_constant_within_item_duration_items_only();
}
