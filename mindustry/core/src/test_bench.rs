//! A test bench on an empty map (no Java equivalent): every block with what it needs around it, every turret with every ammo in front of enemies, every
//! unit against the same one. `oracle/uicheck/Bench.java` does the same in the original game: the actions `empty`, `benches`, `turrets` and `fights` of
//! the tours (`ui_tour`) are used to compare the simulations (`tools/ui-compare.sh`).

use arc_core::math::geom::point2::Point2;

use crate::content::blocks::Blocks;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content::ContentT;
use crate::ctype::content_type::ContentType;
use crate::game::team::Team;
use crate::io::type_io::JObj;
use crate::type_::item::Item;
use crate::type_::liquid::LiquidT;
use crate::type_::unit_type::UnitType;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::construct_block::ConstructBlock;
use crate::world::blocks::defense::turrets::base_turret::BaseTurret;
use crate::world::blocks::defense::turrets::continuous_liquid_turret::ContinuousLiquidTurret;
use crate::world::blocks::defense::turrets::item_turret::ItemTurret;
use crate::world::blocks::defense::turrets::liquid_turret::LiquidTurret;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::legacy::legacy_block::LegacyBlock;
use crate::world::blocks::logic::logic_block::{LogicBlock, LogicLink};
use crate::world::blocks::production::beam_drill::BeamDrill;
use crate::world::blocks::production::wall_crafter::WallCrafter;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::blocks::units::unit_factory::UnitFactory;
use crate::world::edges::Edges;
use crate::world::tile::Tile;

fn named(name: &str) -> &'static dyn BlockT {
    Vars::content().block_by_name(name).unwrap_or_else(|| panic!("NullPointerException: block {name}"))
}

fn is<T: std::any::Any>(b: &'static dyn BlockT) -> bool {
    (b as &dyn ContentT).find_class::<T>().is_some()
}

/// `empty:<width>,<height>`: a map of sand, with a core of each team in two corners.
pub fn empty(width: i32, height: i32) {
    Vars::logic().reset();
    Vars::state().rules.attack_mode = true;
    Vars::world().load_generator(width, height, |tiles| {
        for x in 0..width {
            for y in 0..height {
                tiles.set(x, y, Tile::new_blocks(x, y, named("sand-floor"), Blocks::air(), Blocks::air()));
            }
        }
        tiles.get(8, 8).unwrap().set_block_rot(named("core-nucleus"), Team::sharded(), 0);
        tiles.get(width - 9, height - 9).unwrap().set_block_rot(named("core-nucleus"), Team::crux(), 0);
    });
    Vars::state().map = Some(crate::maps::map::Map::new_tags(arc_core::struct_::string_map::StringMap::of(&[("name", &"bench")])));
    Vars::logic().play();
    arc_core::math::mathf::Mathf::rand().set_seed(7);
    arc_core::util::time::Time::set_internal_time(1000.0);
}

fn blocks() -> Vec<&'static dyn BlockT> {
    Vars::content().blocks().into_iter().filter(|b| b.has_building() && !b.is_static() && !is::<CoreBlock>(*b) && !is::<ConstructBlock>(*b) && !is::<LegacyBlock>(*b)).collect()
}

/// `benches:<from>,<count>`: blocks with everything they need, in rows.
pub fn benches(from: i32, count: i32) {
    let row = (Vars::world().width() - 36) / 14;
    for (i, b) in blocks().into_iter().skip(from as usize).take(count as usize).enumerate() {
        bench(b, 24 + i as i32 % row * 14, 10 + i as i32 / row * 14, -1);
    }
}

/// `turrets:<from>,<count>`: every turret with every ammo, a wall and units of the other team in front of it.
pub fn turrets(from: i32, count: i32) {
    let mut list = Vec::new();
    for b in Vars::content().blocks() {
        let c = b as &dyn ContentT;
        if c.find_class::<BaseTurret>().is_none() {
            continue;
        }
        let n = if let Some(t) = c.find_class::<ItemTurret>() {
            t.ammo_types.borrow().len()
        } else if let Some(t) = c.find_class::<LiquidTurret>() {
            t.ammo_types.borrow().len()
        } else if let Some(t) = c.find_class::<ContinuousLiquidTurret>() {
            t.ammo_types.borrow().len()
        } else {
            1
        };
        list.extend((0..n).map(|k| (b, k as i32)));
    }
    let row = (Vars::world().width() - 36) / 26;
    let ts = Vars::tilesize;
    for (i, (b, variant)) in list.into_iter().skip(from as usize).take(count as usize).enumerate() {
        let (x, y) = (24 + i as i32 % row * 26, 10 + i as i32 / row * 16);
        bench(b, x, y, variant);
        Vars::world().tile(x + 11, y).unwrap().set_block_rot(named("thorium-wall-large"), Team::crux(), 0);
        UnitTypes::fortress().unit_type().spawn(Team::crux(), ((x + 13) * ts) as f32, ((y + 3) * ts) as f32);
        UnitTypes::zenith().unit_type().spawn(Team::crux(), ((x + 13) * ts) as f32, ((y - 3) * ts) as f32);
    }
}

/// `fights:<from>,<count>`: every unit against the same unit of the other team.
pub fn fights(from: i32, count: i32) {
    let list = Vars::content().units().into_iter().filter(|u| !u.internal.get() && !u.hidden.get());
    let row = (Vars::world().width() - 36) / 46;
    let ts = Vars::tilesize;
    for (i, u) in list.skip(from as usize).take(count as usize).enumerate() {
        let (x, y) = (34 + i as i32 % row * 46, 14 + i as i32 / row * 24);
        u.spawn(Team::sharded(), (x * ts) as f32, (y * ts) as f32);
        u.spawn(Team::crux(), ((x + 16) * ts) as f32, ((y + 1) * ts) as f32);
    }
}

/// `scene:<name>`: the blocks of `scenes/<name>.txt`, next to the steps. One line for each: `<block> <x> <y> [<rotation> [<config>]]`, or
/// `team <name>` (for the next lines), `fill <block> <x1> <y1> <x2> <y2> [<rotation> [<config>]]`, `floor|overlay <block> <x1> <y1> <x2> <y2>`,
/// `unit <type> <x> <y>`, `items <x> <y> <item> <amount>`, `liquid <x> <y> <liquid> <amount>`, `config <x> <y> <config>` (once everything is placed).
pub fn scene(file: &std::path::Path) {
    let num = |s: &str| s.parse::<i32>().unwrap();
    let world = Vars::world();
    let item = |s: &str| Vars::content().get_by_name(ContentType::item, Some(s)).and_then(|c| c.find_class::<Item>()).unwrap_or_else(|| panic!("NullPointerException: item {s}"));
    let mut team = Team::sharded();
    let put = |block: &'static dyn BlockT, x: i32, y: i32, team: &'static Team, w: &[&str], i: usize| {
        world.tile(x, y).unwrap().set_block_rot(block, team, w.get(i).map_or(0, |r| num(r)));
        if let Some(c) = w.get(i + 1) {
            world.build(x, y).unwrap().configure_any(Some(config(c, file)));
        }
    };
    for line in std::fs::read_to_string(file).expect("scene").lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.is_empty() || w[0].starts_with('#') {
            continue;
        }
        match w[0] {
            "team" => team = Team::all().iter().copied().flatten().find(|t| *t.name.borrow() == w[1]).unwrap(),
            "fill" => {
                let block = named(w[1]);
                for x in (num(w[2])..=num(w[4])).step_by(block.size.get() as usize) {
                    for y in (num(w[3])..=num(w[5])).step_by(block.size.get() as usize) {
                        put(block, x, y, team, &w, 6);
                    }
                }
            }
            "floor" | "overlay" => {
                for x in num(w[2])..=num(w[4]) {
                    for y in num(w[3])..=num(w[5]) {
                        let tile = world.tile(x, y).unwrap();
                        if w[0] == "floor" { tile.set_floor(named(w[1])) } else { tile.set_overlay(named(w[1])) }
                    }
                }
            }
            "unit" => {
                let ty = Vars::content().get_by_name(ContentType::unit, Some(w[1])).and_then(|c| c.find_class::<UnitType>()).unwrap();
                ty.spawn(team, (num(w[2]) * Vars::tilesize) as f32, (num(w[3]) * Vars::tilesize) as f32);
            }
            "items" => world.build(num(w[1]), num(w[2])).unwrap().items().unwrap().add(item(w[3]), num(w[4])),
            "liquid" => world.build(num(w[1]), num(w[2])).unwrap().liquids().unwrap().add(liquid(w[3]), num(w[4]) as f32),
            "config" => world.build(num(w[1]), num(w[2])).unwrap().configure_any(Some(config(w[3], file))),
            _ => put(named(w[0]), num(w[1]), num(w[2]), team, &w, 3),
        }
    }
}

fn liquid(name: &str) -> &'static dyn LiquidT {
    Vars::content().liquids().into_iter().find(|l| l.liquid().mappable.name == name).unwrap_or_else(|| panic!("NullPointerException: liquid {name}"))
}

fn config(s: &str, file: &std::path::Path) -> JObj {
    let (kind, v) = s.split_once(':').unwrap();
    let num = |s: &str| s.parse::<i32>().unwrap();
    let point = |s: &str| {
        let (x, y) = s.split_once(',').unwrap();
        Point2::new(num(x), num(y))
    };
    let content = |ty: ContentType| Vars::content().get_by_name(ty, Some(v)).unwrap_or_else(|| panic!("NullPointerException: {v}")).as_dyn();
    match kind {
        "item" => JObj::Content(content(ContentType::item)),
        "liquid" => JObj::Content(liquid(v)),
        "block" => JObj::Content(named(v)),
        "unit" => JObj::Content(content(ContentType::unit)),
        "point" => JObj::Point2(point(v)),
        "points" => JObj::Point2Array(v.split(';').map(point).collect()),
        "int" => JObj::Int(num(v)),
        "bool" => JObj::Bool(v == "true"),
        "text" => JObj::Str(v.replace('_', " ")),
        // a processor: the code of the file, linked to the buildings of the points
        "code" => {
            let mut c = v.split(';');
            let code = std::fs::read_to_string(file.with_file_name(c.next().unwrap())).expect("code");
            let links = c.map(|l| {
                let l: Vec<&str> = l.split(',').collect();
                LogicLink::new(num(l[1]), num(l[2]), l[0].to_string(), true)
            });
            JObj::Bytes(LogicBlock::compress_str(&code, &links.collect::<Vec<_>>()))
        }
        _ => panic!("config {s}"),
    }
}

/// A block with sources of what it accepts around it (only the item or liquid number `variant`, if it is not -1).
fn bench(block: &'static dyn BlockT, x: i32, y: i32, variant: i32) {
    let world = Vars::world();
    let tile = world.tile(x, y).unwrap();
    let team = Team::sharded();
    let bs = block.size.get();
    if is::<BeamDrill>(block) || is::<WallCrafter>(block) {
        for dx in 0..3 {
            for dy in -bs..=bs {
                let wall = world.tile(x + bs / 2 + 1 + dx, y + dy).unwrap();
                wall.set_block(named("sand-wall"));
                wall.set_overlay(named("ore-wall-beryllium"));
            }
        }
    }
    // the first floor on which it can be placed (ores, water, vents…)
    for floor in Vars::content().blocks() {
        if block.can_place_on(&tile, team, 0) {
            break;
        }
        if is::<Floor>(floor) && !floor.is_overlay() && !floor.is_air() {
            tile.get_linked_tiles_as(block, |t| t.set_floor(floor));
        }
    }
    tile.set_block_rot(block, team, 0);
    let Some(build) = tile.build() else { return };
    if let Some(f) = (block as &dyn ContentT).find_class::<UnitFactory>() {
        let unit = f.plans.borrow()[0].unit.expect("NullPointerException: UnitPlan.unit");
        build.configure_any(Some(JObj::Content(unit)));
    }

    let edges = Edges::get_edges(bs);
    let size = bs.min(3) as usize;
    let mut edge = 0;
    let items: Vec<&'static Item> = Vars::content().items().into_iter().filter(|i| build.accept_item(&build, i)).collect();
    let liquids: Vec<&'static dyn LiquidT> = Vars::content().liquids().into_iter().filter(|l| build.accept_liquid(&build, *l)).collect();
    let max_items = if items.len() > 6 { 2 } else { items.len().min(size * 2) };
    let max_liquids = liquids.len().min(if liquids.len() > 3 { 1 } else { size });
    let liquid_ammo = variant != -1 && (is::<LiquidTurret>(block) || is::<ContinuousLiquidTurret>(block));
    let place = |edge: usize, block: &str, config: Option<JObj>| {
        let p: &Point2 = &edges[edge];
        let tile = world.tile(build.tile().x.get() as i32 + p.x, build.tile().y.get() as i32 + p.y).unwrap();
        tile.set_block_rot(named(block), build.team(), 0);
        if config.is_some() {
            tile.build().unwrap().configure_any(config);
        }
    };
    for i in 0..max_items {
        if variant == -1 || i == 0 {
            let item = items[if variant == -1 || liquid_ammo { i } else { variant as usize % items.len() }];
            place(edge, "item-source", Some(JObj::Content(item)));
            edge += 1;
        }
    }
    for i in 0..max_liquids {
        if variant == -1 || i == 0 {
            let liquid = liquids[if liquid_ammo { variant as usize % liquids.len() } else { i }];
            place(edge, "liquid-source", Some(JObj::Content(liquid)));
            edge += 1;
        }
    }
    if block.consumes_power.get() {
        place(edge, "power-source", None);
        edge += 1;
    } else if block.outputs_power.get() {
        place(edge, "battery", None);
        edge += 1;
    }
    if edge < edges.len() - 1 {
        place(edges.len() - 1, "item-void", None);
        place(edges.len() - 2, "liquid-void", None);
    }
}
