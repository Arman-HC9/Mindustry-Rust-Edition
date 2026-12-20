//! Oracle for UnitCommand/UnitStance (golden: oracle/golden/UnitCommandsOracle.txt).
use mindustry::ai::item_unit_stance::ItemUnitStance;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::items::Items;
use mindustry::core::content_loader::ContentLoader;
use mindustry::ctype::content::{ContentExt, ContentT};
use mindustry::ctype::content_type::ContentType;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/UnitCommandsOracle.txt");

#[test]
fn oracle_unit_commands() {
    Vars::set_content(ContentLoader::new());
    Items::load();
    UnitCommand::load_all();
    UnitStance::load_all();
    let stances: Vec<&'static dyn ContentT> = Vars::content().get_by(ContentType::unitStance).clone();
    for c in &stances {
        c.init();
    }
    let mut out = Vec::new();
    let commands: Vec<&'static dyn ContentT> = Vars::content().get_by(ContentType::unitCommand).clone();
    for c in commands {
        let u = UnitCommand::of(c);
        let ex: String = u.extra_stances.borrow().iter().map(|s| format!("{},", s.name)).collect();
        out.push(format!(
            "{} {} {} {}{}{}{}{}{} {} [{}] {}",
            u.id.get(),
            c.to_string_(),
            u.icon,
            u.switch_to_move.get(),
            u.draw_target.get(),
            u.reset_target.get(),
            u.snap_to_building.get(),
            u.exact_arrival.get(),
            u.refresh_on_select.get(),
            u.keybind.borrow().as_ref().map_or("null".to_string(), |k| k.name.clone()),
            ex,
            u.get_emoji()
        ));
    }
    for c in stances {
        let s = UnitStance::of(c);
        let mut b = String::new();
        for i in 0..40 {
            b.push(if s.incompatible_stance_bits.borrow().get(i) { '1' } else { '0' });
        }
        b.push(' ');
        for i in 0..12 {
            b.push(if s.incompatible_command_bits.borrow().get(i) { '1' } else { '0' });
        }
        let class = if c.find_class::<ItemUnitStance>().is_some() { "ItemUnitStance" } else { "UnitStance" };
        out.push(format!(
            "{} {} {} {} {} {} {} {} {}",
            s.id.get(),
            c.to_string_(),
            s.icon.borrow(),
            s.toggle.get(),
            s.keybind.borrow().as_ref().map_or("null".to_string(), |k| k.name.clone()),
            b,
            class,
            s.is_compatible(Some(UnitCommand::repair_command())),
            s.get_emoji()
        ));
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
}
