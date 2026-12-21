// no Java equivalent: a diagnostic for save files

//! `mindustry-tools run-save <file> [ticks]`: loads a save with the headless game and simulates it (`Logic.update` with a delta of one
//! tick), and reports the first panic with its location.

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::time::Time;
use mindustry::core::game_state::State;
use mindustry::io::save_io::SaveIO;
use mindustry::vars::Vars;

use crate::tools::headless_setup;

/// `run-save`
pub fn main(args: &[String]) {
    let Some(path) = args.first() else {
        eprintln!("usage: run-save <file> [ticks]");
        std::process::exit(2);
    };
    let ticks: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(600);
    headless_setup::setup();
    Core::set_graphics(Box::new(arc_core::mock::mock_graphics::MockGraphics::new()));
    if let Err(e) = SaveIO::load(&Fi::new(path)) {
        println!("{path}: LOAD FAILED {}", e.0);
        std::process::exit(1);
    }
    Time::set_delta_provider(|| 1.0);
    Vars::state().set(State::playing);
    for tick in 0..ticks {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Vars::logic().update()));
        if r.is_err() {
            println!("{path}: PANIC at tick {tick}");
            std::process::exit(1);
        }
    }
    println!("{path}: ran {ticks} ticks");
    std::process::exit(0);
}
