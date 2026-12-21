// no Java equivalent: a diagnostic that simulates games without a window

//! `mindustry-tools run-save <spec> [ticks]`: loads a game with the headless game and simulates it (`Logic.update` with a delta of one
//! tick), and reports the first panic. `<spec>` is a save file, `map:<file.msav>` (a new game on that map) or `sector:<preset name>`
//! (a new game on that campaign sector). `WAVE_EVERY=<n>` launches a wave every n ticks, to put the defenses and the units to work.

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::time::Time;
use mindustry::core::game_state::State;
use mindustry::io::map_io::MapIO;
use mindustry::io::save_io::SaveIO;
use mindustry::type_::sector_preset::SectorPreset;
use mindustry::vars::Vars;

use crate::tools::headless_setup;

/// Starts the game described by `spec`.
fn start(spec: &str) -> Result<(), String> {
    if let Some(path) = spec.strip_prefix("map:") {
        let map = MapIO::create_map(&Fi::new(path), false).map_err(|e| e.to_string())?;
        let map = std::rc::Rc::new(map);
        let rules = map.rules();
        Vars::logic().reset();
        Vars::world().load_map_checked(&map, &rules).map_err(|e| e.to_string())?;
        Vars::state().rules = rules;
        Vars::logic().play();
    } else if let Some(name) = spec.strip_prefix("sector:") {
        let preset = Vars::content()
            .sectors()
            .into_iter()
            .find(|s| s.unlockable.mappable.name == name)
            .ok_or_else(|| format!("no sector preset '{name}'"))?;
        let preset: &SectorPreset = preset;
        Vars::logic().reset();
        Vars::world().load_sector(&preset.sector.borrow().clone().ok_or("preset without sector")?);
        Vars::logic().play();
    } else {
        SaveIO::load(&Fi::new(spec)).map_err(|e| e.0.to_string())?;
        Vars::state().set(State::playing);
    }
    Ok(())
}

/// `run-save`
pub fn main(args: &[String]) {
    let Some(spec) = args.first() else {
        eprintln!("usage: run-save <save|map:file|sector:name> [ticks]");
        std::process::exit(2);
    };
    let ticks: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(600);
    let wave_every: u32 = std::env::var("WAVE_EVERY").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    headless_setup::setup();
    Core::set_graphics(Box::new(arc_core::mock::mock_graphics::MockGraphics::new()));
    if let Err(e) = start(spec) {
        println!("{spec}: LOAD FAILED {e}");
        std::process::exit(1);
    }
    Time::set_delta_provider(|| 1.0);
    for tick in 0..ticks {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if wave_every > 0 && tick % wave_every == wave_every - 1 {
                Vars::logic().skip_wave();
            }
            Vars::logic().update();
        }));
        if r.is_err() {
            println!("{spec}: PANIC at tick {tick}");
            std::process::exit(1);
        }
    }
    println!("{spec}: ran {ticks} ticks");
    std::process::exit(0);
}
