//! A test bench on an empty map (no Java equivalent): every block with what it needs around it, every turret with every ammo in front of enemies, every
//! unit against the same one. `oracle/uicheck/Bench.java` does the same in the original game: the actions `empty`, `benches`, `turrets` and `fights` of
//! the tours (`ui_tour`) are used to compare the simulations (`tools/ui-compare.sh`).

use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::reflect::ToValue;

use crate::content::blocks::Blocks;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content::ContentT;
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::entities::units::build_plan::BuildPlan;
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
    // (nothing of the last scene: the entities that wait for their pool would take ids)
    crate::gen_::Groups::update_pooling();
    crate::entities::entity_group::reset_last_id();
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
    crate::logic::global_vars::GlobalVars::with_rand(|r| r.set_seed(7));
    arc_core::util::time::Time::set_internal_time(1000.0);
    // (the effects out of the view are not created: the view must be the same)
    let renderer = Vars::renderer();
    renderer.camerascale.set(4.0);
    for f in [&renderer.shake_intensity, &renderer.shake_time, &renderer.shake_reduction] {
        f.set(0.0);
    }
    renderer.set_scale(4.0);
    arc_core::core::Core::camera().position.set_xy(64.0, 64.0);
}

/// `effects:<from>,<count>`: every effect, with the data that it draws.
pub fn effects(from: i32, count: i32) {
    use crate::content::fx::{Fx, ShieldBreakData};
    use crate::gen_::{Posc, Unitc};
    use arc_core::rt::java::AnyObj;
    use std::rc::Rc;
    let ts = Vars::tilesize;
    for (i, e) in crate::entities::effect_class::Effect::all().iter().enumerate().skip(from as usize).take(count as usize) {
        let k = i as i32 - from;
        let (x, y) = (((20 + k % 12 * 9) * ts) as f32, ((6 + k / 12 * 8) * ts) as f32);
        let f = e.effect();
        crate::ui_tour::event(format!("effect {i} lifetime={} clip={} layer={} delay={} rotation={} follow={}{}", f.lifetime.get(), f.clip.get(), f.layer.get(), f.start_delay.get(), f.base_rotation.get(), f.follow_parent.get(), f.rot_with_parent.get()));
        let is = |list: &[&'static crate::entities::effect_class::Effect]| list.iter().any(|f| f.id == e.effect().id);
        let to = Vec2::new(x + 32.0, y + 24.0);
        let dagger = || UnitTypes::dagger().unit_type();
        let block = |name: &str| named(name);
        let data: Option<AnyObj> = if is(&[Fx::unit_control(), Fx::unit_despawn(), Fx::unit_shield_break()]) {
            let unit: Rc<dyn Unitc> = dagger().create(Team::sharded());
            Posc::set(&*unit, x, y);
            Some(Rc::new(unit))
        } else if is(&[Fx::block_crash(), Fx::core_build_block(), Fx::upgrade_core(), Fx::heal_block_full()]) {
            Some(Rc::new(block("scatter")))
        } else if is(&[Fx::unit_spawn(), Fx::unit_assemble()]) {
            Some(crate::entities::effect_class::content_data(dagger()))
        } else if is(&[Fx::unit_spirit(), Fx::item_transfer(), Fx::point_beam(), Fx::regen_suppress_seek(), Fx::chain_lightning(), Fx::chain_emp()]) {
            Some(Rc::new(to))
        } else if is(&[Fx::lightning()]) {
            Some(Rc::new(arc_core::struct_::seq::Seq::with([Vec2::new(x, y), Vec2::new(x + 16.0, y + 9.0), Vec2::new(x + 25.0, y - 4.0), Vec2::new(x + 40.0, y + 12.0)])))
        } else if is(&[Fx::payload_deposit()]) {
            Some(Rc::new(crate::world::blocks::units::unit_assembler::YeetData::new(to, dagger().this())))
        } else if is(&[Fx::unit_wreck()]) {
            Some(Rc::new(dagger().full_icon.borrow().clone().unwrap()))
        } else if is(&[Fx::drop_item()]) {
            Some(crate::entities::effect_class::content_data(crate::content::items::Items::copper()))
        } else if is(&[Fx::lancer_laser_shoot_smoke()]) {
            Some(Rc::new(40.0f32))
        } else if is(&[Fx::shield_break()]) {
            Some(Rc::new(ShieldBreakData { sides: 6, rotation: 15.0 }))
        } else if is(&[Fx::leg_destroy()]) {
            Some(Rc::new(crate::entities::leg_destroy_data::LegDestroyData::new(Vec2::new(x, y), to, block("duo").region.borrow().clone())))
        } else if is(&[Fx::debug_line()]) {
            Some(Rc::new(vec![Vec2::new(x, y), to]))
        } else if is(&[Fx::debug_rect()]) {
            Some(Rc::new(arc_core::math::geom::rect::Rect::new(x, y, 30.0, 20.0)))
        } else {
            None
        };
        e.effect().at_full(x, y, 25.0, crate::graphics::pal::Pal::accent, data);
    }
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
/// What the player does: `be <unit> <x> <y>` (controls a new unit), `move <x> <y>`, `plan <block> <x> <y> [<rotation> [<config>]]`, `break <x> <y>`,
/// `mine <x> <y>`, `request <x> <y> <item> <amount>`, `deposit <x> <y>`, `drop <angle>`, `pickup <x> <y>`, `pickunit`, `unload`, `tap <x> <y>`,
/// `rotate <x> <y> <true|false>`, `control <x> <y>`, `leave`; for all the units of the team: `command <x> <y> [queue]`, `attack <x> <y>`, `order <command>`,
/// `stance <stance> <true|false>`; `rally <x> <y> <to x> <to y>` for a factory.
/// The world: `weather <name> <intensity %> <duration>`, `status <effect> <duration>` (for all the units), `rule <name> <value>`. One line alone: the action `do:<line>`.
pub fn scene(file: &std::path::Path) {
    TEAM.set(None);
    for l in std::fs::read_to_string(file).expect("scene").lines().map(|l| l.trim()).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        line(l, file);
    }
}

thread_local! {
    /// the team of the next blocks (that of the player if there is none)
    static TEAM: std::cell::Cell<Option<&'static Team>> = const { std::cell::Cell::new(None) };
}

/// A line of a scene.
pub fn line(line: &str, file: &std::path::Path) {
    use crate::gen_::Call;
    let num = |s: &str| s.parse::<i32>().unwrap();
    let world = Vars::world();
    let ts = Vars::tilesize;
    let item = |s: &str| Vars::content().get_by_name(ContentType::item, Some(s)).and_then(|c| c.find_class::<Item>()).unwrap_or_else(|| panic!("NullPointerException: item {s}"));
    let unit_type = |s: &str| Vars::content().get_by_name(ContentType::unit, Some(s)).and_then(|c| c.find_class::<UnitType>()).unwrap_or_else(|| panic!("NullPointerException: unit {s}"));
    let team = TEAM.get().unwrap_or(Team::sharded());
    let put = |block: &'static dyn BlockT, x: i32, y: i32, w: &[&str], i: usize| {
        world.tile(x, y).unwrap().set_block_rot(block, team, w.get(i).map_or(0, |r| num(r)));
        if let Some(c) = w.get(i + 1) {
            world.build(x, y).unwrap().configure_any(Some(config(c, file)));
        }
    };
    let w: Vec<&str> = line.split_whitespace().collect();
    let place = match (w.get(1).and_then(|s| s.parse::<i32>().ok()), w.get(2).and_then(|s| s.parse::<i32>().ok())) {
        (Some(x), Some(y)) => Some((x, y)),
        _ => None,
    };
    let (x1, y1) = place.unwrap_or((0, 0));
    let at = place.and_then(|(x, y)| world.build(x, y));
    let player = Some(Vars::player());
    let units = || -> Vec<i32> { team.data().units.borrow().iter().filter(|u| u.is_commandable()).map(|u| u.id()).collect() };
    let my_unit = || Vars::player().unit().expect("NullPointerException: player.unit");
    match w[0] {
        "be" => {
            let unit = unit_type(w[1]).spawn(Vars::player().team(), (num(w[2]) * ts) as f32, (num(w[3]) * ts) as f32);
            Call::unit_control(player, Some(unit));
        }
        "move" => crate::gen_::Posc::set(&*my_unit(), (x1 * ts) as f32, (y1 * ts) as f32),
        "plan" => {
            let plan = BuildPlan::new_config(num(w[2]), num(w[3]), w.get(4).map_or(0, |r| num(r)), Some(named(w[1])), w.get(5).map(|c| config(c, file)));
            my_unit().add_build(std::rc::Rc::new(plan));
        }
        "break" => my_unit().add_build(std::rc::Rc::new(BuildPlan::new_remove(x1, y1))),
        "mine" => my_unit().set_mine_tile(world.tile(x1, y1)),
        "request" => Call::request_item(player, at, Some(item(w[3])), num(w[4])),
        "deposit" => Call::transfer_inventory(player, at),
        "drop" => Call::drop_item(num(w[1]) as f32),
        "pickup" => Call::request_build_payload(player, at),
        "pickunit" => Vars::control().input().try_pickup_payload(),
        "unload" => {
            if Vars::player().unit().is_some_and(|u| u.as_payloadc().is_some()) {
                Call::request_drop_payload(player.clone(), player.as_ref().unwrap().x(), player.as_ref().unwrap().y());
            }
        }
        "tap" => Call::tile_tap(player, world.tile(x1, y1)),
        "trace" => {
            // the program of a processor, an instruction at a time
            let at = at.unwrap();
            let l = at.find_class::<crate::world::blocks::logic::logic_block::LogicBuild>().expect("ClassCastException: trace");
            let mut before = String::new();
            for k in 0..num(w[3]) {
                let line = l.executor.borrow().counter.as_ref().unwrap().borrow().numval as i32;
                {
                    let mut e = l.executor.borrow_mut();
                    e.run_once();
                    e.yield_ = false;
                }
                let after = crate::ui_tour::logic_vars(l);
                crate::ui_tour::event(format!("trace {x1},{y1} {k} line {line}{}", if after == before { String::new() } else { format!(" {after}") }));
                before = after;
            }
        }
        "rotate" => Call::rotate_block(player, at, w[3] == "true"),
        "control" => Call::building_control_select(player, at),
        "leave" => Call::unit_clear(player),
        "possess" => {
            let (x, y) = ((x1 * ts) as f32, (y1 * ts) as f32);
            let mut closest: Option<std::rc::Rc<dyn crate::gen_::Unitc>> = None;
            for u in crate::gen_::Groups::unit().iter() {
                if std::ptr::eq(u.team(), Vars::player().team()) && !u.is_player() && closest.as_ref().is_none_or(|c| u.dst_xy(x, y) < c.dst_xy(x, y)) {
                    closest = Some(u.clone());
                }
            }
            Call::unit_control(player, closest);
        }
        "command" => Call::command_units(player, units(), None, None, Some(Vec2::new((x1 * ts) as f32, (y1 * ts) as f32)), w.len() > 3, true),
        "attack" => Call::command_units(player, units(), at, None, None, false, true),
        "order" => Call::set_unit_command(player, units(), Vars::content().unit_commands().into_iter().find(|c| c.mappable.name == w[1])),
        "stance" => Call::set_unit_stance(player, units(), Vars::content().unit_stances().into_iter().find(|c| c.mappable.name == w[1]), w[2] == "true"),
        "weather" => {
            Vars::content().get_by_name(ContentType::weather, Some(w[1])).and_then(|c| c.as_dyn().find_class::<crate::type_::weather_class::Weather>()).expect("NullPointerException: weather").create_full(num(w[2]) as f32 / 100.0, num(w[3]) as f32);
        }
        "status" => {
            let effect = Vars::content().get_by_name(ContentType::status, Some(w[1])).and_then(|c| c.find_class::<crate::type_::status_effect::StatusEffect>()).expect("NullPointerException: status");
            for u in crate::gen_::Groups::unit().iter() {
                u.apply_duration(effect, num(w[2]) as f32);
            }
        }
        "rule" => {
            use arc_core::rt::reflect::{Reflect, Value};
            let rules = &mut Vars::state().rules;
            let value = match rules.get_field(w[1]) {
                Value::Bool(_) => Value::Bool(w[2] == "true"),
                Value::Int(_) => Value::Int(num(w[2])),
                _ => Value::Float(w[2].parse().unwrap()),
            };
            rules.set_field(w[1], value);
        }
        "rally" => Call::command_building(player, vec![at.expect("NullPointerException: rally").pos()], Some(Vec2::new((num(w[3]) * ts) as f32, (num(w[4]) * ts) as f32))),
        "team" => TEAM.set(Team::all().iter().copied().flatten().find(|t| *t.name.borrow() == w[1])),
        "fill" => {
            let block = named(w[1]);
            for x in (num(w[2])..=num(w[4])).step_by(block.size.get() as usize) {
                for y in (num(w[3])..=num(w[5])).step_by(block.size.get() as usize) {
                    put(block, x, y, &w, 6);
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
            unit_type(w[1]).spawn(team, (num(w[2]) * ts) as f32, (num(w[3]) * ts) as f32);
        }
        "items" => at.unwrap().items().unwrap().add(item(w[3]), num(w[4])),
        "liquid" => at.unwrap().liquids().unwrap().add(liquid(w[3]), num(w[4]) as f32),
        "config" => at.unwrap().configure_any(Some(config(w[3], file))),
        _ => put(named(w[0]), num(w[1]), num(w[2]), &w, 3),
    }
}

/// `gen:<planet>,<from>,<step>[,rules|tiles]`: generates the sectors `from`, `from + step`… and writes a line for each, with the hashes of the tiles and of the rules.
pub fn generate(sector: &std::rc::Rc<crate::type_::sector::Sector>, details: &str) -> String {
    Vars::logic().reset();
    arc_core::math::mathf::Mathf::rand().set_seed(7);
    let name = format!("sector {}-{}", sector.planet.name, sector.id);
    let mut params = crate::world::world_params::WorldParams::new();
    params.save_info = false;
    let world = Vars::world();
    if arc_core::rt::throwable::try_catch(|| world.load_sector_params(sector, &params)).is_err() {
        return format!("{name} failed");
    }
    const SEED: i64 = 0xcbf29ce484222325u64 as i64;
    let mix = |hash: i64, value: i32| (hash ^ value as i64).wrapping_mul(0x100000001b3);
    let (mut floor, mut overlay, mut block, mut build, mut builds) = (SEED, SEED, SEED, SEED, 0);
    for t in world.tiles().iter() {
        floor = mix(floor, t.floor_id() as i32);
        overlay = mix(overlay, t.overlay_id() as i32);
        block = mix(block, t.block_id() as i32);
        if let Some(b) = t.build().filter(|_| t.is_center()) {
            builds += 1;
            build = mix(mix(mix(build, t.pos()), b.team().id), b.rotation());
            if let Some(items) = b.items() {
                for item in Vars::content().items() {
                    build = mix(build, items.get(item));
                }
            }
        }
    }
    let rules = crate::io::json_io::JsonIO::write(&Vars::state().rules.to_value());
    let hash = rules.encode_utf16().fold(SEED, |h, c| mix(h, c as i32));
    let info = sector.info.borrow();
    let resources: Vec<String> = info.resources.iter().map(|c| c.unlockable_part().mappable.name.clone()).collect();
    format!(
        "{name} {}x{} floor={floor:016x} overlay={overlay:016x} block={block:016x} builds={builds}:{build:016x} rules={hash:016x} rand={:016x} resources={}{}",
        world.width(),
        world.height(),
        arc_core::math::mathf::Mathf::rand().get_state(0),
        resources.join(","),
        match details {
            "rules" => format!(" {rules}"),
            // the floor, the overlay and the block of each tile
            "tiles" => world.tiles().iter().map(|t| format!(" {},{},{}", t.floor_id(), t.overlay_id(), t.block_id())).collect(),
            _ => String::new(),
        }
    )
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
