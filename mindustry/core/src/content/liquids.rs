// port of: Mindustry-160.8/core/src/mindustry/content/Liquids.java

use arc_core::graphics::color::Color;

use crate::content::status_effects::StatusEffects;
use crate::type_::cell_liquid::CellLiquid;
use crate::type_::liquid::{Liquid, LiquidT};

/// `Liquids`
pub struct Liquids;

crate::content_statics! {
    Liquids {
        water water_opt set_water: &'static dyn LiquidT,
        slag slag_opt set_slag: &'static dyn LiquidT,
        oil oil_opt set_oil: &'static dyn LiquidT,
        cryofluid cryofluid_opt set_cryofluid: &'static dyn LiquidT,
        arkycite arkycite_opt set_arkycite: &'static dyn LiquidT,
        gallium gallium_opt set_gallium: &'static dyn LiquidT,
        neoplasm neoplasm_opt set_neoplasm: &'static dyn LiquidT,
        ozone ozone_opt set_ozone: &'static dyn LiquidT,
        hydrogen hydrogen_opt set_hydrogen: &'static dyn LiquidT,
        nitrogen nitrogen_opt set_nitrogen: &'static dyn LiquidT,
        cyanogen cyanogen_opt set_cyanogen: &'static dyn LiquidT,
    }
}

impl Liquids {
    /// `load()`
    pub fn load() {
        let water = Liquid::new_color("water", Color::value_of("596ab8"));
        water.heat_capacity.set(0.4);
        water.effect.set(Some(StatusEffects::wet()));
        water.boil_point.set(0.5);
        water.gas_color.set(Color::grays(0.9));
        water.always_unlocked.set(true);
        Liquids::set_water(water);

        let slag = Liquid::new_color("slag", Color::value_of("ffa166"));
        slag.temperature.set(1.0);
        slag.viscosity.set(0.7);
        slag.effect.set(Some(StatusEffects::melting()));
        slag.light_color.set(*Color::value_of("f0511d").set_a(0.4));
        Liquids::set_slag(slag);

        let oil = Liquid::new_color("oil", Color::value_of("313131"));
        oil.viscosity.set(0.75);
        oil.flammability.set(1.2);
        oil.explosiveness.set(1.2);
        oil.heat_capacity.set(0.7);
        oil.bar_color.set(Some(Color::value_of("6b675f")));
        oil.effect.set(Some(StatusEffects::tarred()));
        oil.boil_point.set(0.65);
        oil.gas_color.set(Color::grays(0.4));
        oil.add_can_stay_on(water);
        Liquids::set_oil(oil);

        let cryofluid = Liquid::new_color("cryofluid", Color::value_of("6ecdec"));
        cryofluid.heat_capacity.set(0.9);
        cryofluid.temperature.set(0.25);
        cryofluid.effect.set(Some(StatusEffects::freezing()));
        cryofluid.light_color.set(*Color::value_of("0097f5").set_a(0.2));
        cryofluid.boil_point.set(0.55);
        cryofluid.gas_color.set(Color::value_of("c1e8f5"));
        Liquids::set_cryofluid(cryofluid);

        let neoplasm = CellLiquid::new_color("neoplasm", Color::value_of("c33e2b"));
        neoplasm.heat_capacity.set(0.4);
        neoplasm.temperature.set(0.54);
        neoplasm.viscosity.set(0.85);
        neoplasm.flammability.set(0.0);
        neoplasm.cap_puddles.set(false);
        neoplasm.spread_target.set(Liquids::water_opt());
        neoplasm.move_through_blocks.set(true);
        neoplasm.incinerable.set(false);
        neoplasm.block_reactive.set(false);
        neoplasm.add_can_stay_on(water);
        neoplasm.add_can_stay_on(oil);
        neoplasm.add_can_stay_on(cryofluid);
        neoplasm.color_from.set(Color::value_of("e8803f"));
        neoplasm.color_to.set(Color::value_of("8c1225"));
        Liquids::set_neoplasm(neoplasm);

        let arkycite = Liquid::new_color("arkycite", Color::value_of("84a94b"));
        arkycite.flammability.set(0.4);
        arkycite.viscosity.set(0.7);
        neoplasm.add_can_stay_on(arkycite);
        Liquids::set_arkycite(arkycite);

        let gallium = Liquid::new_color("gallium", Color::value_of("9a9dbf"));
        gallium.coolant.set(false);
        gallium.hidden.set(true);
        Liquids::set_gallium(gallium);

        let ozone = Liquid::new_color("ozone", Color::value_of("fc81dd"));
        ozone.gas.set(true);
        ozone.bar_color.set(Some(Color::value_of("d699f0")));
        ozone.explosiveness.set(1.0);
        ozone.flammability.set(1.0);
        Liquids::set_ozone(ozone);

        let hydrogen = Liquid::new_color("hydrogen", Color::value_of("9eabf7"));
        hydrogen.gas.set(true);
        hydrogen.flammability.set(1.0);
        Liquids::set_hydrogen(hydrogen);

        let nitrogen = Liquid::new_color("nitrogen", Color::value_of("efe3ff"));
        nitrogen.gas.set(true);
        Liquids::set_nitrogen(nitrogen);

        let cyanogen = Liquid::new_color("cyanogen", Color::value_of("89e8b6"));
        cyanogen.gas.set(true);
        cyanogen.flammability.set(2.0);
        Liquids::set_cyanogen(cyanogen);
    }
}
