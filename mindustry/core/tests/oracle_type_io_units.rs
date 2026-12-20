//! Oracle for the TypeIO serializers of unit state (golden: oracle/golden/TypeIOUnitsOracle.txt).
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string as f;
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry::ai::unit_command::UnitCommand;
use mindustry::ai::unit_stance::UnitStance;
use mindustry::content::blocks::Blocks;
use mindustry::content::bullets::Bullets;
use mindustry::content::items::Items;
use mindustry::content::liquids::Liquids;
use mindustry::content::status_effects::StatusEffects;
use mindustry::content::unit_types::UnitTypes;
use mindustry::core::content_loader::ContentLoader;
use mindustry::core::game_state::GameState;
use mindustry::core::world::World;
use mindustry::entities::abilities::ability::AbilityT;
use mindustry::entities::units::build_plan::BuildPlan;
use mindustry::entities::units::status_entry::StatusEntry;
use mindustry::entities::units::unit_controller::UnitController;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::io::type_io::{JObj, TypeIO};
use mindustry::type_::item_stack::ItemStack;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/TypeIOUnitsOracle.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn write_with(f: impl FnOnce(&mut Writes)) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        f(&mut w);
    }
    bytes
}

fn name_of<T: std::ops::Deref>(o: Option<T>, name: impl Fn(&T) -> String) -> String {
    o.as_ref().map_or("null".into(), name)
}

#[test]
fn oracle_type_io_units() {
    Vars::set_headless(true);
    Vars::set_content(ContentLoader::new());
    UnitCommand::load_all();
    Items::load();
    UnitStance::load_all();
    StatusEffects::load();
    Liquids::load();
    Bullets::load();
    UnitTypes::load();
    Blocks::load();
    Vars::set_state(GameState::new());
    Vars::set_world(World::new());
    let mut out = Vec::new();

    // abilities
    let nova = UnitTypes::nova();
    let ab: Vec<Rc<dyn AbilityT>> = nova.abilities.borrow().iter().enumerate().map(|(i, a)| {
        let c = a.copy();
        c.data.set(i as f32 * 1.5 + 0.25);
        c
    }).collect();
    let bytes = write_with(|w| TypeIO::write_abilities(w, &ab));
    out.push(format!("abilities {} {}", ab.len(), hex(&bytes)));
    let back = TypeIO::read_abilities_mut(&mut Reads::new(DataInputStream::new(&bytes[..])), Vec::new());
    out.push(format!("read-abilities {}{}", back.len(), back.iter().map(|a| format!(" {}={}", a.simple_name(), f(a.data.get()))).collect::<String>()));
    let same: Vec<Rc<dyn AbilityT>> = nova.abilities.borrow().iter().map(|a| a.copy()).collect();
    let ptrs: Vec<*const ()> = same.iter().map(|a| Rc::as_ptr(a) as *const ()).collect();
    let back = TypeIO::read_abilities_mut(&mut Reads::new(DataInputStream::new(&bytes[..])), same);
    let is_same = back.iter().map(|a| Rc::as_ptr(a) as *const ()).collect::<Vec<_>>() == ptrs;
    out.push(format!("read-abilities-same {}{}", is_same, back.iter().map(|a| format!(" {}", f(a.data.get()))).collect::<String>()));

    // mounts
    let u = MechUnit::create();
    u.set_type(UnitTypes::scepter());
    let mounts = u.mounts().clone();
    for (i, m) in mounts.iter().enumerate() {
        let mut m = m.borrow_mut();
        m.aim_x = i as f32 * 3.0;
        m.aim_y = (-(i as i32)) as f32;
        m.shoot = i % 2 == 0;
        m.rotate = i % 3 == 0;
    }
    let bytes = write_with(|w| TypeIO::write_mounts(w, &mounts));
    out.push(format!("mounts {} {}", mounts.len(), hex(&bytes)));
    let u2 = MechUnit::create();
    u2.set_type(UnitTypes::scepter());
    let m2 = u2.mounts().clone();
    TypeIO::read_mounts_mut(&mut Reads::new(DataInputStream::new(&bytes[..])), m2.clone());
    out.push(format!(
        "read-mounts{}",
        m2.iter().map(|m| {
            let m = m.borrow();
            format!(" {},{},{},{}", f(m.aim_x), f(m.aim_y), m.shoot, m.rotate)
        }).collect::<String>()
    ));

    // statuses
    let mut e1 = StatusEntry::new();
    e1.set(StatusEffects::burning(), 123.5);
    let mut e2 = StatusEntry::new();
    e2.set(StatusEffects::dynamic(), f32::INFINITY);
    e2.speed_multiplier = 2.0;
    e2.armor_override = 4.0;
    e2.drag_multiplier = 0.5;
    let mut e3 = StatusEntry::new();
    e3.set(StatusEffects::dynamic(), 10.0);
    let bytes = write_with(|w| {
        for e in [&e1, &e2, &e3] {
            TypeIO::write_status(w, e);
        }
    });
    out.push(format!("statuses {}", hex(&bytes)));
    let mut rd = Reads::new(DataInputStream::new(&bytes[..]));
    for _ in 0..3 {
        let e = TypeIO::read_status(&mut rd);
        out.push(format!(
            "read-status {} {} {} {} {} {} {} {} {}",
            e.effect.unwrap().name,
            f(e.time),
            f(e.damage_multiplier),
            f(e.health_multiplier),
            f(e.speed_multiplier),
            f(e.reload_multiplier),
            f(e.build_speed_multiplier),
            f(e.drag_multiplier),
            f(e.armor_override)
        ));
    }

    // misc
    let bytes = write_with(|w| {
        TypeIO::write_items(w, &ItemStack::new(Items::silicon(), 12));
        TypeIO::write_item(w, None);
        TypeIO::write_item(w, Some(Items::thorium()));
        TypeIO::write_tile(w, None);
        TypeIO::write_team(w, Some(Team::crux()));
        TypeIO::write_team(w, None);
        TypeIO::write_vec2(w, Some(&Vec2::new(1.5, -2.0)));
        TypeIO::write_vec2(w, None);
        TypeIO::write_stance(w, Some(UnitStance::hold_fire()));
        TypeIO::write_stance(w, None);
        TypeIO::write_command(w, Some(UnitCommand::rebuild_command()));
        TypeIO::write_command(w, None);
        TypeIO::write_block(w, Some(Blocks::duo()));
        TypeIO::write_block(w, None);
        TypeIO::write_unit_type(w, UnitTypes::poly());
        TypeIO::write_color(w, &Color::rgbaf(0.25, 0.5, 0.75, 1.0));
        TypeIO::write_entity(w, None);
        TypeIO::write_building(w, None);
    });
    out.push(format!("misc {}", hex(&bytes)));
    let mut rd = Reads::new(DataInputStream::new(&bytes[..]));
    let mut st = ItemStack::new(Items::copper(), 1);
    TypeIO::read_items_mut(&mut rd, &mut st);
    let mut s = format!("read-misc {} {}", st.item.name, st.amount);
    s += &format!(" {}", name_of(TypeIO::read_item(&mut rd), |i| i.name.clone()));
    s += &format!(" {}", TypeIO::read_item(&mut rd).unwrap().name);
    s += &format!(" {}", if TypeIO::read_tile(&mut rd).is_none() { "null" } else { "tile" });
    s += &format!(" {} {}", TypeIO::read_team(&mut rd).id, TypeIO::read_team(&mut rd).id);
    s += &format!(" {} {}", TypeIO::read_vec2(&mut rd), TypeIO::read_vec2(&mut rd));
    s += &format!(" {} {}", TypeIO::read_stance(&mut rd).name, TypeIO::read_stance(&mut rd).name);
    s += &format!(" {} {}", TypeIO::read_command(&mut rd).unwrap().name, name_of(TypeIO::read_command(&mut rd), |c| c.name.clone()));
    s += &format!(" {} {}", TypeIO::read_block(&mut rd).unwrap().name, name_of(TypeIO::read_block(&mut rd), |b| b.name.clone()));
    s += &format!(" {}", TypeIO::read_unit_type(&mut rd).unwrap().name);
    s += &format!(" {}", TypeIO::read_color(&mut rd));
    s += &format!(" {}", if TypeIO::read_entity(&mut rd).is_none() { "null" } else { "entity" });
    s += &format!(" {}", if TypeIO::read_building(&mut rd).is_none() { "null" } else { "building" });
    out.push(s);

    // plans
    let p1 = Rc::new(BuildPlan::new(3, 4, 1, Some(Blocks::conveyor())));
    let p2 = Rc::new(BuildPlan::new_config(5, 6, 2, Some(Blocks::sorter()), Some(JObj::Content(Items::copper()))));
    let p3 = Rc::new(BuildPlan::new_empty());
    p3.x.set(7);
    p3.y.set(-2);
    p3.breaking.set(true);
    p3.rotation.set(-1);
    let bytes = write_with(|w| {
        TypeIO::write_plans(w, Some(&[p1, p2, p3]));
        TypeIO::write_plans(w, None);
    });
    out.push(format!("plans {}", hex(&bytes)));

    // controller: a player
    let player = Player::create();
    let c: Rc<dyn UnitController> = player;
    let bytes = write_with(|w| TypeIO::write_controller(w, Some(&c)));
    out.push(format!("controller {}", &hex(&bytes)[..2]));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
