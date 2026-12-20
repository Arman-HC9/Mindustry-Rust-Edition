//! Oracle for the generated entity IO (golden: oracle/golden/EntityIOOracle.txt): write() and writeSync() bytes.
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::rt::jio::DataOutputStream;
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
use mindustry::entities::units::build_plan::BuildPlan;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::io::type_io::JObj;
use mindustry::type_::item_stack::ItemStack;
use mindustry::type_::unit_type::UnitTypeT;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/EntityIOOracle.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn dump(name: &str, e: &dyn Syncc, out: &mut Vec<String>) {
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        Entityc::write(e, &mut w);
    }
    out.push(format!("{name} write {}", hex(&bytes)));
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        e.write_sync(&mut w);
    }
    out.push(format!("{name} sync {}", hex(&bytes)));
}

fn setup(u: &dyn Unitc, ty: &'static dyn UnitTypeT, x: f32) {
    u.set_team(Team::crux());
    u.set_type(ty);
    u.set_controller(mindustry::ai::types::ground_ai::GroundAI::new());
    u.set(x, -3.0);
    u.set_rotation(45.0);
    u.set_health(50.0);
    u.set_shield(3.0);
    u.set_elevation(if ty.flying.get() { 1.0 } else { 0.0 });
    u.vel().set_xy(0.5, -0.25);
    u.set_flag(2.5);
    u.set_spawned_by_core(true);
    u.set_stack(ItemStack::new(Items::silicon(), 3));
    u.apply_duration(StatusEffects::burning(), 100.0);
    u.status_speed(2.0);
    u.aim(10.0, 20.0);
    u.set_is_shooting(true);
    u.set_update_building(false);
}

#[test]
fn oracle_entity_io() {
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

    let flare = UnitEntity::create();
    setup(&*flare, UnitTypes::flare(), 12.5);
    dump("flare", &*flare, &mut out);

    let dagger = MechUnit::create();
    setup(&*dagger, UnitTypes::dagger(), 7.0);
    dagger.set_base_rotation(30.0);
    dagger.plans().push_back(Rc::new(BuildPlan::new(3, 4, 1, Some(Blocks::conveyor()))));
    dagger.plans().push_back(Rc::new(BuildPlan::new_config(5, 6, 0, Some(Blocks::sorter()), Some(JObj::Content(Items::copper())))));
    dump("dagger", &*dagger, &mut out);

    let elude = ElevationMoveUnit::create();
    setup(&*elude, UnitTypes::elude(), 1.0);
    dump("elude", &*elude, &mut out);

    let atrax = LegsUnit::create();
    setup(&*atrax, UnitTypes::atrax(), -4.0);
    dump("atrax", &*atrax, &mut out);

    let p = Player::create();
    p.set_name("abc".into());
    p.set_color(Color::value_of("ff8800"));
    p.set_admin(true);
    p.set(8.0, 9.0);
    p.set_mouse_x(1.5);
    p.set_mouse_y(-2.5);
    p.set_player_team(Team::blue());
    p.set_typing(true);
    p.set_selected_block(Some(Blocks::duo()));
    p.set_selected_rotation(2);
    p.set_last_command(Some(UnitCommand::mine_command()));
    dump("player", &*p, &mut out);

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
