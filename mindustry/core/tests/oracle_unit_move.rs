//! Oracle for unit movement (golden: oracle/golden/UnitMoveOracle.txt): a dagger (MechUnit) and a flare (UnitEntity).
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string as f;
use arc_core::util::time::Time;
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
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::type_::unit_type::UnitTypeT;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/UnitMoveOracle.txt");

fn print(step: &str, u: &dyn Unitc, out: &mut Vec<String>) {
    let vel = *u.vel();
    let mut s = format!(
        "{step}: rot={} vel={},{} speed={} x={} y={}",
        f(u.rotation()),
        f(vel.x),
        f(vel.y),
        f(u.speed()),
        f(u.x()),
        f(u.y())
    );
    if let Some(m) = u.as_mechc() {
        s += &format!(" base={} walked={}", f(m.base_rotation()), m.walked());
    }
    out.push(s);
}

#[test]
fn oracle_unit_move() {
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
    let types: [&'static dyn UnitTypeT; 2] = [UnitTypes::dagger(), UnitTypes::flare()];
    for ty in types {
        let is_dagger = std::ptr::addr_eq(ty as *const dyn UnitTypeT, UnitTypes::dagger() as *const dyn UnitTypeT);
        let u: std::rc::Rc<dyn Unitc> = if is_dagger { MechUnit::create() } else { UnitEntity::create() };
        u.set_team(Team::sharded());
        u.set_type(ty);
        u.set_elevation(if ty.flying.get() { 1.0 } else { 0.0 });
        u.heal();
        print(&ty.name, &*u, &mut out);
        let moves: [[f32; 3]; 6] = [[1.0, 0.0, 1.0], [0.0, 2.0, 1.0], [-3.0, 1.0, 0.5], [0.0, 0.0, 2.0], [0.0001, 0.0, 1.0], [5.0, -5.0, 3.0]];
        for m in moves {
            Time::get().delta = m[2];
            u.rotate_move(Vec2::new(m[0], m[1]));
            print(&format!("rotateMove {},{}", f(m[0]), f(m[1])), &*u, &mut out);
            u.move_at(Vec2::new(m[1], m[0]));
            print("moveAt", &*u, &mut out);
            u.approach(Vec2::new(m[0] * 0.5, m[1]));
            print("approach", &*u, &mut out);
            u.look_at_xy(m[0] * 10.0, m[1] * 10.0);
            print("lookAt", &*u, &mut out);
        }
        u.wobble();
        print("wobble", &*u, &mut out);
        u.update_boosting(true);
        print("boost", &*u, &mut out);
        out.push(format!(
            "pref={} grounded={} flying={} drown={}",
            f(u.pref_rotation()),
            u.is_grounded(),
            u.is_flying(),
            u.drown_floor().map_or("null".to_string(), |f| f.name.clone())
        ));
        if let Some(m) = u.as_mechc() {
            for t in [0.0f32, 1.0, 3.5, 7.0, 9.9, 12.0, 15.5, 20.0, 33.3, 100.0] {
                m.set_walk_time(t);
                out.push(format!("walk {} {} {}", f(t), f(m.walk_extend(false)), f(m.walk_extend(true))));
            }
        }
    }

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
