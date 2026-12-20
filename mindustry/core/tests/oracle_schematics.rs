//! Oracle for the .msch format (golden: oracle/golden/SchematicsOracle.txt): the loadouts read from base64, and a
//! schematic with configs written (inflated payload, the deflate bytes differ from Java's zlib) and read back.
use std::io::Read;

use arc_core::math::geom::point2::Point2;
use arc_core::rt::zip::InflaterInputStream;
use arc_core::struct_::string_map::StringMap;
use mindustry::content::blocks::Blocks;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::core::content_loader::ContentLoader;
use mindustry::game::schematic::{Schematic, Stile};
use mindustry::game::schematics::Schematics;
use mindustry::io::type_io::JObj;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/SchematicsOracle.txt");

fn desc(o: Option<&JObj>) -> String {
    match o {
        None => "null".into(),
        Some(JObj::Point2(p)) => format!("point{},{}", p.x, p.y),
        Some(JObj::Point2Array(a)) => format!("points[{}]", a.iter().map(|p| format!("{},{};", p.x, p.y)).collect::<String>()),
        Some(JObj::Content(c)) => format!("content:{}", mindustry::ctype::mappable_content::mappable(*c).name),
        Some(_) => "other".into(),
    }
}

fn print(s: &Schematic, out: &mut Vec<String>) {
    let tags: String = s.tags.entries().map(|(k, v)| format!("{k}={v};")).collect();
    let text = format!("schematic {}x{} tags={} labels=[{}] tiles={}", s.width, s.height, tags, s.labels.join(", "), s.tiles.len());
    out.extend(text.lines().map(String::from));
    for t in &s.tiles {
        out.push(format!("  {} {},{} {} r{}", t.block.name, t.x, t.y, desc(t.config.as_ref()), t.rotation));
    }
}

#[test]
fn oracle_schematics() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    mindustry::ai::unit_command::UnitCommand::load_all();
    Items::load();
    mindustry::ai::unit_stance::UnitStance::load_all();
    mindustry::content::status_effects::StatusEffects::load();
    Liquids::load();
    mindustry::content::bullets::Bullets::load();
    mindustry::content::unit_types::UnitTypes::load();
    Blocks::load();
    let loadouts = [
        "bXNjaAF4nGNgZmBmZmDJS8xNZZDJKCkpKLbS16/MLy0p1UtK1XcNi/Q3cKwwyqkyYOBOSS1OLsosKMnMz2NgYGDLSUxKzSlmYIqOZWTgSs4vStUtzkgsSgFKMYIQkAAAhSEXTA==",
        "bXNjaAF4nGNgYWBhZmDJS8xNZWBNSk3MK2bgTkktTi7KLCjJzM9jYGBgy0lMSs0pZmCKjmVk4E/OL0rVTcsvzUtJhMozghCQAACx6RHB",
        "bXNjaAF4nA3CwQ2AIBAEwAXFjxRBA1ZkfCDcgwh3BiTG7iUzMDATZvaFYGOK7pPuLpYXa6QWarqfJAxVsGR/Um7Q+6Fgg1TauIdMvQFQgB7wAza8E4M=",
        "bXNjaAF4nGNgYWBhZmDJS8xNZWBNzMsEUtwpqcXJRZkFJZn5eQyClfmlCin5Cnn5JQqpFZnFJVwMbDmJSak5xQxM0bGMDDzJ+UWpukmJxWDVDAyMIAQkACMdFqE=",
    ];
    let mut out = Vec::new();
    for l in loadouts {
        print(&Schematics::read_base64(l), &mut out);
    }

    let item = |i: &'static mindustry::type_::item::Item| Some(JObj::Content(i));
    let tiles = vec![
        Stile::new(Blocks::sorter(), 0, 0, item(Items::copper()), 0),
        Stile::new(Blocks::item_bridge(), 1, 0, Some(JObj::Point2(Point2::new(3, 0))), 0),
        Stile::new(Blocks::power_node(), 2, 1, Some(JObj::Point2Array(vec![Point2::new(1, 1), Point2::new(-2, 0)])), 0),
        Stile::new(Blocks::conveyor(), 3, 2, None, 3),
        Stile::new(Blocks::unloader(), 4, 2, item(Items::silicon()), 0),
        Stile::new(Blocks::liquid_source(), 5, 2, Some(JObj::Content(Liquids::water())), 0),
        Stile::new(Blocks::conveyor(), 6, 2, None, 1),
    ];
    let mut tags = StringMap::new();
    tags.put("name".into(), "Test schematic".into());
    tags.put("description".into(), "a \"quoted\" description".into());
    let mut s = Schematic::new(tiles, tags, 7, 3);
    s.labels.push("logistics".into());
    s.labels.push("two words".into());
    let mut all = Vec::new();
    Schematics::write(&mut s, &mut all).unwrap();
    out.push(format!("header {}", all[..5].iter().map(|b| format!("{b:02x}")).collect::<String>()));
    let mut payload = Vec::new();
    InflaterInputStream::new(&all[5..]).read_to_end(&mut payload).unwrap();
    out.push(format!("payload {}", payload.iter().map(|b| format!("{b:02x}")).collect::<String>()));
    print(&Schematics::read(&mut &all[..]).unwrap(), &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
}
