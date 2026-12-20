// port of: Mindustry-160.8/core/src/mindustry/content/Items.java

use std::cell::RefCell;

use arc_core::graphics::color::Color;
use arc_core::rt::global::Global;

use crate::ctype::content::same;
use crate::type_::item::Item;

pub struct Items;

crate::content_statics! {
    Items {
        scrap scrap_opt set_scrap: &'static Item,
        copper copper_opt set_copper: &'static Item,
        lead lead_opt set_lead: &'static Item,
        graphite graphite_opt set_graphite: &'static Item,
        coal coal_opt set_coal: &'static Item,
        titanium titanium_opt set_titanium: &'static Item,
        thorium thorium_opt set_thorium: &'static Item,
        silicon silicon_opt set_silicon: &'static Item,
        plastanium plastanium_opt set_plastanium: &'static Item,
        phase_fabric phase_fabric_opt set_phase_fabric: &'static Item,
        surge_alloy surge_alloy_opt set_surge_alloy: &'static Item,
        spore_pod spore_pod_opt set_spore_pod: &'static Item,
        sand sand_opt set_sand: &'static Item,
        blast_compound blast_compound_opt set_blast_compound: &'static Item,
        pyratite pyratite_opt set_pyratite: &'static Item,
        metaglass metaglass_opt set_metaglass: &'static Item,
        beryllium beryllium_opt set_beryllium: &'static Item,
        tungsten tungsten_opt set_tungsten: &'static Item,
        oxide oxide_opt set_oxide: &'static Item,
        carbide carbide_opt set_carbide: &'static Item,
        fissile_matter fissile_matter_opt set_fissile_matter: &'static Item,
        dormant_cyst dormant_cyst_opt set_dormant_cyst: &'static Item
    }
}

static LISTS: Global<RefCell<[Vec<&'static Item>; 3]>> = Global::lazy(|| RefCell::new([Vec::new(), Vec::new(), Vec::new()]));

impl Items {
    /// `serpuloItems`
    pub fn serpulo_items() -> Vec<&'static Item> {
        LISTS.get().borrow()[0].clone()
    }

    /// `erekirItems`
    pub fn erekir_items() -> Vec<&'static Item> {
        LISTS.get().borrow()[1].clone()
    }

    /// `erekirOnlyItems`
    pub fn erekir_only_items() -> Vec<&'static Item> {
        LISTS.get().borrow()[2].clone()
    }

    pub fn load() {
        let copper = Item::new_color("copper", Color::value_of("d99d73"));
        copper.hardness.set(1);
        copper.cost.set(0.5);
        copper.always_unlocked.set(true);
        Items::set_copper(copper);

        let lead = Item::new_color("lead", Color::value_of("8c7fa9"));
        lead.hardness.set(1);
        lead.cost.set(0.7);
        Items::set_lead(lead);

        let metaglass = Item::new_color("metaglass", Color::value_of("ebeef5"));
        metaglass.cost.set(1.5);
        Items::set_metaglass(metaglass);

        let graphite = Item::new_color("graphite", Color::value_of("b2c6d2"));
        graphite.cost.set(1.0);
        Items::set_graphite(graphite);

        let sand = Item::new_color("sand", Color::value_of("f7cba4"));
        sand.low_priority.set(true);
        sand.buildable.set(false);
        //needed to show up as requirement
        sand.always_unlocked.set(true);
        Items::set_sand(sand);

        let coal = Item::new_color("coal", Color::value_of("272727"));
        coal.explosiveness.set(0.2);
        coal.flammability.set(1.0);
        coal.hardness.set(2);
        coal.buildable.set(false);
        Items::set_coal(coal);

        let titanium = Item::new_color("titanium", Color::value_of("8da1e3"));
        titanium.hardness.set(3);
        titanium.cost.set(1.0);
        Items::set_titanium(titanium);

        let thorium = Item::new_color("thorium", Color::value_of("f9a3c7"));
        thorium.explosiveness.set(0.2);
        thorium.hardness.set(4);
        thorium.radioactivity.set(1.0);
        thorium.cost.set(1.1);
        thorium.health_scaling.set(0.2);
        Items::set_thorium(thorium);

        let scrap = Item::new_color("scrap", Color::value_of("777777"));
        scrap.cost.set(0.5);
        Items::set_scrap(scrap);

        let silicon = Item::new_color("silicon", Color::value_of("53565c"));
        silicon.cost.set(0.8);
        Items::set_silicon(silicon);

        let plastanium = Item::new_color("plastanium", Color::value_of("cbd97f"));
        plastanium.flammability.set(0.1);
        plastanium.explosiveness.set(0.2);
        plastanium.cost.set(1.3);
        plastanium.health_scaling.set(0.1);
        Items::set_plastanium(plastanium);

        let phase_fabric = Item::new_color("phase-fabric", Color::value_of("f4ba6e"));
        phase_fabric.cost.set(1.3);
        phase_fabric.radioactivity.set(0.6);
        phase_fabric.health_scaling.set(0.25);
        Items::set_phase_fabric(phase_fabric);

        let surge_alloy = Item::new_color("surge-alloy", Color::value_of("f3e979"));
        surge_alloy.cost.set(1.2);
        surge_alloy.charge.set(0.75);
        surge_alloy.health_scaling.set(0.25);
        Items::set_surge_alloy(surge_alloy);

        let spore_pod = Item::new_color("spore-pod", Color::value_of("7457ce"));
        spore_pod.flammability.set(1.15);
        spore_pod.buildable.set(false);
        Items::set_spore_pod(spore_pod);

        let blast_compound = Item::new_color("blast-compound", Color::value_of("ff795e"));
        blast_compound.flammability.set(0.4);
        blast_compound.explosiveness.set(1.2);
        blast_compound.buildable.set(false);
        Items::set_blast_compound(blast_compound);

        let pyratite = Item::new_color("pyratite", Color::value_of("ffaa5f"));
        pyratite.flammability.set(1.4);
        pyratite.explosiveness.set(0.4);
        pyratite.buildable.set(false);
        Items::set_pyratite(pyratite);

        let beryllium = Item::new_color("beryllium", Color::value_of("3a8f64"));
        beryllium.hardness.set(3);
        beryllium.cost.set(1.2);
        beryllium.health_scaling.set(0.6);
        Items::set_beryllium(beryllium);

        let tungsten = Item::new_color("tungsten", Color::value_of("768a9a"));
        tungsten.hardness.set(5);
        tungsten.cost.set(1.5);
        tungsten.health_scaling.set(0.8);
        Items::set_tungsten(tungsten);

        let oxide = Item::new_color("oxide", Color::value_of("e4ffd6"));
        oxide.cost.set(1.2);
        oxide.health_scaling.set(0.5);
        Items::set_oxide(oxide);

        let carbide = Item::new_color("carbide", Color::value_of("89769a"));
        carbide.cost.set(1.4);
        carbide.health_scaling.set(1.1);
        Items::set_carbide(carbide);

        let fissile_matter = Item::new_color("fissile-matter", Color::value_of("5e988d"));
        fissile_matter.radioactivity.set(1.5);
        fissile_matter.hidden.set(true);
        Items::set_fissile_matter(fissile_matter);

        let dormant_cyst = Item::new_color("dormant-cyst", Color::value_of("df824d"));
        dormant_cyst.flammability.set(0.1);
        dormant_cyst.hidden.set(true);
        Items::set_dormant_cyst(dormant_cyst);

        let mut lists = LISTS.get().borrow_mut();
        lists[0].extend([Items::scrap(), Items::copper(), Items::lead(), Items::graphite(), Items::coal(), Items::titanium(), Items::thorium(), Items::silicon(), Items::plastanium(), Items::phase_fabric(), Items::surge_alloy(), Items::spore_pod(), Items::sand(), Items::blast_compound(), Items::pyratite(), Items::metaglass()]);
        lists[1].extend([Items::graphite(), Items::thorium(), Items::silicon(), Items::phase_fabric(), Items::surge_alloy(), Items::sand(), Items::beryllium(), Items::tungsten(), Items::oxide(), Items::carbide(), Items::fissile_matter(), Items::dormant_cyst()]);
        //erekirOnlyItems.addAll(erekirItems).removeAll(serpuloItems)
        let erekir_only: Vec<&'static Item> = lists[1].iter().copied().filter(|i| !lists[0].iter().any(|s| same(*s, *i))).collect();
        lists[2].extend(erekir_only);
    }
}
