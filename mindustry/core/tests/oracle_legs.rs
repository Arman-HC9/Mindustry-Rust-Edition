//! Oracle for the leg geometry (golden: oracle/golden/LegsOracle.txt): resetLegs, legAngle, legOffset, InverseKinematics.
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string as f;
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
use mindustry::graphics::inverse_kinematics::InverseKinematics;
use mindustry::type_::unit_type::UnitTypeT;
use mindustry::vars::Vars;

const GOLDEN: &str = include_str!("../../../oracle/golden/LegsOracle.txt");

#[test]
fn oracle_legs() {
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
    let types: [&'static dyn UnitTypeT; 7] =
        [UnitTypes::corvus(), UnitTypes::atrax(), UnitTypes::merui(), UnitTypes::cleroi(), UnitTypes::anthicus(), UnitTypes::tecta(), UnitTypes::collaris()];
    for ty in types {
        let u = LegsUnit::create();
        u.set_team(Team::sharded());
        u.set_type(ty);
        u.set(12.5, -7.0);
        u.set_rotation(33.0);
        let is_atrax = std::ptr::addr_eq(ty as *const dyn UnitTypeT, UnitTypes::atrax() as *const dyn UnitTypeT);
        for base in [0.0f32, 47.0] {
            u.set_base_rotation(base);
            u.reset_legs_length(if is_atrax { 1.0 } else { ty.leg_length.get() });
            let legs = u.legs().clone();
            let mut s = format!("{} base={} n={}:", ty.name, f(base), legs.len());
            for (i, l) in legs.iter().enumerate() {
                let off = u.leg_offset(i as i32);
                s += &format!(
                    " [{},{} {},{} a={} o={},{}]",
                    f(l.joint.x),
                    f(l.joint.y),
                    f(l.base.x),
                    f(l.base.y),
                    f(u.leg_angle(i as i32)),
                    f(off.x),
                    f(off.y)
                );
            }
            out.push(s);
        }
    }
    let cases: [[f32; 4]; 4] = [[10.0, 10.0, 5.0, 5.0], [4.0, 6.0, -3.0, 8.0], [2.0, 2.0, 10.0, 0.0], [7.0, 3.0, 0.5, -0.25]];
    for c in cases {
        for side in [true, false] {
            let mut r = Vec2::new(0.0, 0.0);
            let ok = InverseKinematics::solve_side(c[0], c[1], &Vec2::new(c[2], c[3]), side, &mut r);
            out.push(format!("ik {} {},{}", ok, f(r.x), f(r.y)));
        }
    }

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
