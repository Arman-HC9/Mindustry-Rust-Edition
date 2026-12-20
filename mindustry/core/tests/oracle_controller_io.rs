//! Oracle for TypeIO.writeController/readController and EntityIO round-trip with AI controllers
//! (golden: oracle/golden/ControllerIOOracle.txt).
use std::rc::Rc;

use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::java::float_to_string;
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry::ai::types::assembler_ai::AssemblerAI;
use mindustry::ai::types::command_ai::{CommandAI, CommandPos};
use mindustry::ai::types::ground_ai::GroundAI;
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
use mindustry::entities::units::unit_controller::UnitController;
use mindustry::game::team::Team;
use mindustry::gen_::*;
use mindustry::io::type_io::TypeIO;
use mindustry::net::host::Host;
use mindustry::net::net::{Net, NetProvider};
use mindustry::net::net_connection::NetConnection;
use mindustry::net::packet::Packet;
use mindustry::vars::Vars;

struct DummyNet;
impl NetProvider for DummyNet {
    fn connect_client(&self, _: &str, _: i32, _: Box<dyn FnOnce()>) -> std::io::Result<()> { Ok(()) }
    fn send_client(&self, _: std::sync::Arc<dyn Packet>, _: bool) {}
    fn disconnect_client(&self) {}
    fn discover_servers(&self, _: Rc<dyn Fn(Host)>, _: Box<dyn FnOnce()>) {}
    fn ping_host(&self, _: &str, _: i32, _: Box<dyn FnOnce(Host) + Send>, _: Box<dyn FnOnce(String) + Send>) {}
    fn host_server(&self, _: i32) -> std::io::Result<()> { Ok(()) }
    fn get_connections(&self) -> Vec<std::sync::Arc<dyn NetConnection>> { Vec::new() }
    fn close_server(&self) {}
}

const GOLDEN: &str = include_str!("../../../oracle/golden/ControllerIOOracle.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn ctrl_name(c: &dyn UnitController) -> &'static str {
    let a = c.controller_any();
    if a.is::<AssemblerAI>() {
        "AssemblerAI"
    } else if a.is::<GroundAI>() {
        "GroundAI"
    } else if a.is::<CommandAI>() {
        "CommandAI"
    } else {
        "Other"
    }
}

#[test]
fn oracle_controller_io() {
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
    Vars::set_net(Net::new(Box::new(DummyNet)));

    let mut out = Vec::new();

    // 1. CommandAI with targetPos, unit attackTarget, command, queue, stances
    let target_unit = UnitTypes::flare().create(Team::crux());
    target_unit.set_id(42);
    target_unit.add();

    let cmd_unit = UnitTypes::dagger().create(Team::sharded());
    cmd_unit.set(10.0, 20.0);
    let cmd = CommandAI::new();
    cmd_unit.set_controller(cmd.clone());
    cmd.command.set(Some(UnitCommand::mine_command()));
    *cmd.target_pos.borrow_mut() = Some(Vec2::new(12.5, -3.25));
    *cmd.attack_target.borrow_mut() = Some(target_unit.clone() as Rc<dyn Teamc>);
    cmd.command_queue_pos(CommandPos::Unit(target_unit));
    cmd.command_queue_pos(CommandPos::Vec(Vec2::new(99.0, 88.0)));
    cmd.set_stance(UnitStance::patrol());
    cmd.set_stance(UnitStance::ram());

    let mut cmd_bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut cmd_bytes));
        let ctrl_rc: Rc<dyn UnitController> = cmd;
        TypeIO::write_controller(&mut w, Some(&ctrl_rc));
    }
    out.push(format!("CMD write {}", hex(&cmd_bytes)));

    let read_back = {
        let mut r = Reads::new(DataInputStream::new(&cmd_bytes[..]));
        TypeIO::read_controller(&mut r, None).unwrap()
    };
    read_back.after_read(&*cmd_unit);
    let rcmd = (*read_back).controller_any().downcast_ref::<CommandAI>().unwrap();
    let tp = rcmd.target_pos.borrow().unwrap();
    let at_id = rcmd
        .attack_target
        .borrow()
        .as_ref()
        .and_then(|t| t.as_unitc().map(|u| u.id().to_string()))
        .unwrap_or_else(|| "null".to_string());
    out.push(format!(
        "CMD read cmd={} tp={},{} q={} patrol={} ram={} target={}",
        rcmd.command.get().unwrap().name,
        float_to_string(tp.x),
        float_to_string(tp.y),
        rcmd.command_queue.borrow().len(),
        rcmd.has_stance_self(Some(UnitStance::patrol())),
        rcmd.has_stance_self(Some(UnitStance::ram())),
        at_id
    ));

    // 2. AssemblerAI
    let mut asm_bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut asm_bytes));
        let ctrl_rc: Rc<dyn UnitController> = AssemblerAI::new();
        TypeIO::write_controller(&mut w, Some(&ctrl_rc));
    }
    out.push(format!("ASM write {}", hex(&asm_bytes)));
    let asm_read = {
        let mut r = Reads::new(DataInputStream::new(&asm_bytes[..]));
        TypeIO::read_controller(&mut r, None).unwrap()
    };
    out.push(format!("ASM read {}", ctrl_name(&*asm_read)));

    // 3. GroundAI fallback
    let mut gnd_bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut gnd_bytes));
        let ctrl_rc: Rc<dyn UnitController> = GroundAI::new();
        TypeIO::write_controller(&mut w, Some(&ctrl_rc));
    }
    out.push(format!("GND write {}", hex(&gnd_bytes)));
    let gnd_read = {
        let mut r = Reads::new(DataInputStream::new(&gnd_bytes[..]));
        TypeIO::read_controller(&mut r, None).unwrap()
    };
    out.push(format!("GND read {}", ctrl_name(&*gnd_read)));

    // 4. Full EntityIO write + read on flare with CommandAI
    let full = UnitTypes::flare().create(Team::sharded());
    full.set(30.0, 40.0);
    let full_cmd = CommandAI::new();
    full.set_controller(full_cmd.clone());
    full_cmd.command.set(Some(UnitCommand::assist_command()));
    *full_cmd.target_pos.borrow_mut() = Some(Vec2::new(5.0, 6.0));
    full_cmd.set_stance(UnitStance::boost());

    let mut full_bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut full_bytes));
        Entityc::write(&*full, &mut w);
    }
    out.push(format!("FULL write {}", hex(&full_bytes)));

    let full_read_ent = EntityMapping::map(full.class_id()).unwrap()();
    {
        let mut r = Reads::new(DataInputStream::new(&full_bytes[..]));
        Entityc::read(&*full_read_ent, &mut r);
    }
    let full_read = full_read_ent.rc_unitc().unwrap();
    let full_read_ctrl = full_read.controller();
    let full_read_cmd = (*full_read_ctrl).controller_any().downcast_ref::<CommandAI>().unwrap();
    out.push(format!(
        "FULL read x={} y={} cmd={} boost={}",
        float_to_string(full_read.x()),
        float_to_string(full_read.y()),
        full_read_cmd.command.get().unwrap().name,
        full_read_cmd.has_stance_self(Some(UnitStance::boost()))
    ));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (o, g)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(o, g, "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
