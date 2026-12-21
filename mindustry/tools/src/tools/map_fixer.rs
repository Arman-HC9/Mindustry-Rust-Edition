// port of: Mindustry-160.8/tools/src/mindustry/tools/MapFixer.java

//! `MapFixer`: checks and fixes the maps of `maps/`: names, banned blocks, objectives text, processors, wave counter...

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::log::Log;
use mindustry::content::blocks::Blocks;
use mindustry::game::map_objectives::TimerObjective;
use mindustry::io::map_io::MapIO;
use mindustry::maps::map::Map;
use mindustry::vars::Vars;

use crate::tools::headless_setup;

/// `main(String[] args)`
pub fn main() {
    Log::set_use_colors(false);

    // (`Reflect.set(Maps.class, "useDefaultFolder"/"defaultMapNames", ...)`: the maps are read from the folder directly below)
    headless_setup::setup();
    fix_map_names();
}

fn abs(f: &Fi) -> String {
    f.absolute_path()
}

/// `fixMapNames()`
fn fix_map_names() {
    let root = Core::files().local("maps");
    let mut files: Vec<Fi> = Vec::new();
    root.walk(&mut |f| files.push(f));

    for f in files {
        if f.extension() != Vars::mapExtension {
            continue;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fix_map(&f)));
        if r.is_err() {
            Log::err("Failed to fix map @", &[&f.path()]);
            std::process::exit(1);
        }
    }

    std::process::exit(0);
}

fn fix_map(f: &Fi) {
    let name = f.path().replace(".msav", "").replace("maps/", "");
    let map: Rc<Map> = match MapIO::create_map(f, false) {
        Ok(m) => m,
        Err(_) => return,
    };

    let is_hidden = f.path().contains("/hidden/");

    let preset = Vars::content().sectors().into_iter().find(|s| s.generator.borrow().as_ref().and_then(|g| g.map.as_ref()).is_some_and(|m| abs(&m.file) == abs(f)));
    let Some(preset) = preset else { return };

    // uniquely broken (TODO: remove and fix 263)
    if preset.planet.get().is_some_and(|p| std::ptr::eq(p, mindustry::content::planets::Planets::serpulo())) && preset.sector.borrow().as_ref().is_some_and(|s| s.id == 263) {
        return;
    }

    let target_name = if preset.require_unlock.get() { preset.unlockable.localized_name.borrow().clone() } else { f.name_without_extension() };

    Vars::editor().begin_edit_map(&map);
    let mut changed = false;
    let state = Vars::state();
    let _ = name;

    if !state.rules.banned_blocks.is_empty() {
        Log::warn("@: Banned blocks found: @", &[&map.name(), &state.rules.banned_blocks.size()]);

        if is_hidden {
            state.rules.banned_blocks.clear();
            changed = true;
        }
    }
    if !state.rules.banned_units.is_empty() {
        Log::warn("@: Banned units found: @", &[&map.name(), &state.rules.banned_units.size()]);

        if is_hidden {
            state.rules.banned_units.clear();
            changed = true;
        }
    }

    if state.rules.infinite_resources {
        Log::warn("@: infinite resources enabled!", &[&map.name()]);
        state.rules.infinite_resources = false;
        changed = true;
    }

    if state.rules.instant_build {
        Log::warn("@: instant building enabled!", &[&map.name()]);
        state.rules.instant_build = false;
        changed = true;
    }

    let sharded = mindustry::game::team::Team::sharded();
    if !arc_core::math::mathf::Mathf::equal(state.rules.unit_cost(sharded), 1.0) || !arc_core::math::mathf::Mathf::equal(state.rules.unit_build_speed(sharded), 1.0) {
        Log::warn("@: unit build speed/cost multipliers are not 1! (Values for cost | build speed: @ | @)", &[&map.name(), &state.rules.unit_cost(sharded), &state.rules.unit_build_speed(sharded)]);
    }

    // unlocalized check
    {
        let mut unlocalized: Vec<String> = Vec::new();
        for m in state.rules.objectives.all.iter() {
            if let Some(t) = m.borrow_mut().downcast_mut::<TimerObjective>() {
                if let Some(text) = t.text.clone().filter(|_| !t.hidden) {
                    if !text.is_empty() && !text.contains('@') {
                        unlocalized.push(text.clone());
                        if is_hidden {
                            changed = true;
                            t.hidden = true;
                        }
                    }
                }
            }
        }
        if !unlocalized.is_empty() {
            Log::warn("@: Unlocalized objectives: @", &[&map.name(), &unlocalized.iter().map(|t| format!("'{t}'")).collect::<Vec<_>>().join(", ")]);
        }
    }

    // 'escelating' typo check
    {
        let mut typos: Vec<String> = Vec::new();
        for m in state.rules.objectives.all.iter() {
            if let Some(t) = m.borrow_mut().downcast_mut::<TimerObjective>() {
                if !t.hidden && t.text.as_deref().is_some_and(|x| !x.is_empty() && x.trim() == "@objective.enemyescelating") {
                    typos.push(t.text.clone().unwrap_or_default());
                    t.text = Some("@objective.enemyescalating".to_string());
                    changed = true;
                }
            }
        }
        if !typos.is_empty() {
            Log::warn("@: Typo in objective: @", &[&map.name(), &typos.iter().map(|t| format!("'{t}'")).collect::<Vec<_>>().join(", ")]);
        }
    }

    // world processors: suspicious prints
    for team in state.teams.get_active() {
        for build in team.get_buildings(Blocks::world_processor()) {
            let Some(lb) = build.find_class::<mindustry::world::blocks::logic::logic_block::LogicBuild>() else { continue };
            let mut prints_found = false;
            for inst in lb.executor.borrow().instructions.iter() {
                if let Some(p) = inst.as_print() {
                    let text = p.value.borrow().obj().map(|o| o.java_to_string());
                    if let Some(text) = text.filter(|t| !t.starts_with('@')) {
                        Log::info("@: suspicious processor print: @", &[&map.name(), &text]);
                        prints_found = true;
                    }
                }
            }
            if prints_found && is_hidden {
                let code = lb.code.borrow().split('\n').filter(|b| !b.starts_with("message") && !b.starts_with("print")).collect::<Vec<_>>().join("\n");
                *lb.code.borrow_mut() = code;
                changed = true;
            }
        }
    }

    if state.wave > 1 {
        Log::warn("@: Wave is @, but should be 1.", &[&map.name(), &state.wave]);
        state.wave = 1;
        changed = true;
    }

    if !state.rules.revealed_blocks.is_empty() {
        Log::info("@: Clearing revealed blocks: @", &[&map.name(), &state.rules.revealed_blocks.size()]);
        state.rules.revealed_blocks.clear();
        changed = true;
    }

    if map.name() != target_name {
        Log::info("Changed name: '@' -> '@'", &[&map.name(), &target_name]);
        map.tags.borrow_mut().put("name".to_string(), target_name.clone());
        changed = true;
    }

    if is_hidden && !state.rules.attack_mode && state.rules.win_wave <= 1 {
        Log::warn("@: Attack mode not enabled.", &[&map.name()]);
        state.rules.attack_mode = true;
        changed = true;
    }

    if changed {
        MapIO::write_map(f, &map).unwrap_or_else(|e| panic!("{e}"));
    }
}
