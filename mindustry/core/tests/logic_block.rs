//! LogicBlock: compressed config round trip and save round trip (code, variables, wait state, accumulator).
use arc_core::core::Core;
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::settings::Settings;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use mindustry::content::blocks::Blocks;
use mindustry::core::content_loader::ContentLoader;
use mindustry::game::team::Team;
use mindustry::io::type_io::JObj;
use mindustry::logic::l_var::LObj;
use mindustry::vars::Vars;
use mindustry::world::blocks::logic::logic_block::{LogicBlock, LogicBuild};

#[test]
fn logic_block_round_trip() {
    Vars::set_headless(true);
    Core::set_files(std::sync::Arc::new(arc_core::mock::mock_files::MockFiles::new()));
    arc_core::rt::jfile::add_classpath_root(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets").to_string());
    Core::set_settings(Settings::new());
    Vars::set_content(ContentLoader::new());
    Vars::set_logic_vars(mindustry::logic::global_vars::GlobalVars::new());
    ContentLoader::create_base_content();
    Vars::content().init();
    Core::set_app(Box::new(arc_core::mock::mock_application::MockApplication::new()));
    Vars::init_state();

    let block = Blocks::micro_processor();
    let build = block.new_building().create(block, Team::sharded());
    let lb = LogicBuild::of(&*build);

    lb.update_code("set a 5\nprint \"hi\"\nop add b a 2.5\nwait 3\nset c b");
    assert_eq!(*lb.code.borrow(), "set a 5\nprint \"hi\"\nop add b a 2.5\nwait 3\nset c b");
    {
        let mut e = lb.executor.borrow_mut();
        for _ in 0..4 {
            e.run_once();
        }
    }
    lb.accumulator.set(2.5);

    // config round trip
    let Some(JObj::Bytes(cfg)) = LogicBuild::config(&*build) else { panic!("config") };
    let build2 = block.new_building().create(block, Team::sharded());
    LogicBuild::of(&*build2).read_compressed(&cfg, true);
    assert_eq!(*LogicBuild::of(&*build2).code.borrow(), *lb.code.borrow());
    let Some(JObj::Bytes(cfg2)) = LogicBuild::config(&*build2) else { panic!("config2") };
    assert_eq!(cfg, cfg2);
    let moved = LogicBlock::point_config(block, Some(JObj::Bytes(cfg.clone())), &mut |_| {});
    assert!(matches!(moved, Some(JObj::Bytes(_))));

    // save round trip
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        LogicBuild::write(&*build, &mut w);
    }
    let build3 = block.new_building().create(block, Team::sharded());
    {
        let mut r = Reads::new(DataInputStream::new(&bytes[..]));
        LogicBuild::read_revision(&*build3, &mut r, 5);
    }
    LogicBuild::after_read_all(&*build3);
    let lb3 = LogicBuild::of(&*build3);
    assert_eq!(*lb3.code.borrow(), *lb.code.borrow());
    assert!((lb3.accumulator.get() - 2.5).abs() < 1e-6);
    let get = |l: &LogicBuild, n: &str| l.executor.borrow().vars.iter().find(|v| v.borrow().name == n).map(|v| v.borrow().clone());
    for n in ["a", "b", "@counter"] {
        let (x, y) = (get(lb, n).unwrap(), get(lb3, n).unwrap());
        assert_eq!(x.numval, y.numval, "{n}");
    }
    assert!(get(lb3, "c").is_some_and(|c| c.isobj && c.objval.is_none()));
    let _ = LObj::Str("".into());
}
