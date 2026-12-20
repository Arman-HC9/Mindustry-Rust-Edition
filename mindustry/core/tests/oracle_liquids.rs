//! Oracle for Liquids.load() after StatusEffects.load() (golden: oracle/golden/LiquidsOracle.txt): fields before and
//! after init().
use arc_core::rt::java::float_to_string as f;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::ContentExt;
use mindustry::type_::cell_liquid::CellLiquid;
use mindustry::type_::liquid::LiquidT;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/LiquidsOracle.txt");

fn line(l: &'static dyn LiquidT) -> String {
    let mut stay: Vec<&'static dyn LiquidT> = l.can_stay_on.borrow().clone();
    stay.sort_by_key(|x| x.id.get());
    let mut s = format!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} [{}]",
        l.id.get(),
        l.name,
        l.gas.get(),
        l.color.get(),
        l.gas_color.get(),
        l.bar_color.get().map_or("null".to_string(), |c| c.to_string()),
        l.light_color.get(),
        f(l.flammability.get()),
        f(l.temperature.get()),
        f(l.heat_capacity.get()),
        f(l.viscosity.get()),
        f(l.explosiveness.get()),
        l.block_reactive.get(),
        l.coolant.get(),
        l.move_through_blocks.get(),
        l.incinerable.get(),
        l.effect.get().map_or("null".to_string(), |e| e.name.clone()),
        l.particle_effect.get().id,
        f(l.particle_spacing.get()),
        f(l.boil_point.get()),
        l.cap_puddles.get(),
        l.vapor_effect.get().id,
        l.hidden.get(),
        stay.iter().map(|x| x.name.clone()).collect::<Vec<_>>().join(",")
    );
    if let Some(c) = (l as &dyn mindustry::ctype::content::ContentT).find_class::<CellLiquid>() {
        s += &format!(
            " cell {} {} {} {} {} {} {} {}",
            c.color_from.get(),
            c.color_to.get(),
            c.cells.get(),
            c.spread_target.get().map_or("null".to_string(), |t| t.name.clone()),
            f(c.max_spread.get()),
            f(c.spread_conversion.get()),
            f(c.spread_damage.get()),
            f(c.remove_scaling.get())
        );
    }
    s
}

#[test]
fn oracle_liquids() {
    Vars::set_content(ContentLoader::new());
    StatusEffects::load();
    Liquids::load();
    let all = Vars::content().liquids();
    let mut out: Vec<String> = all.iter().map(|l| line(*l)).collect();
    for l in &all {
        l.init();
    }
    out.push("init".into());
    out.extend(all.iter().map(|l| line(*l)));
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out, golden);
}
