//! Items.load() and Liquid.init(), as Java.
use mindustry::content::items::Items;
use mindustry::core::content_loader::{ContentLoader, ContentStage};
use mindustry::ctype::content::same;
use mindustry::ctype::content_type::ContentType;
use mindustry::type_::item_stack::ItemStack;
use mindustry::type_::liquid::Liquid;
use mindustry::type_::liquid_stack::LiquidStack;
use mindustry::vars::Vars;

#[test]
fn load_items() {
    Vars::set_content(ContentLoader::new());
    Items::load();
    let c = Vars::content();
    assert_eq!(c.get_by(ContentType::item).len(), 22);
    assert_eq!(Items::copper().id.get(), 0);
    assert_eq!(Items::dormant_cyst().id.get(), 21);
    assert_eq!(Items::phase_fabric().name, "phase-fabric");
    assert!(Items::copper().always_unlocked.get());
    assert_eq!(Items::coal().color.get(), arc_core::graphics::color::Color::value_of("272727"));
    assert_eq!(Items::serpulo_items().len(), 16);
    let only: Vec<String> = Items::erekir_only_items().iter().map(|i| i.name.clone()).collect();
    assert_eq!(only, ["beryllium", "tungsten", "oxide", "carbide", "fissile-matter", "dormant-cyst"]);
    assert!(same(ItemStack::new_nullable(None, 2).item, Items::copper()));

    let ozone = Liquid::new_color("ozone", arc_core::graphics::color::Color::value_of("fc81dd"));
    ozone.gas.set(true);
    let water = Liquid::new_color("water", arc_core::graphics::color::Color::value_of("596ab8"));
    c.initialize(ContentStage::Init);
    assert_eq!(ozone.boil_point.get(), -1.0);
    assert_eq!(ozone.color.get().a, 0.6);
    assert_eq!(ozone.bar_color().a, 1.0);
    assert_eq!(water.boil_point.get(), 2.0);
    assert_eq!(water.id.get(), 1);
    assert!(water.can_extinguish());
    assert_eq!(LiquidStack::new(water.this(), 1.5).to_string(), "LiquidStack{liquid=water, amount=1.5}");
}
