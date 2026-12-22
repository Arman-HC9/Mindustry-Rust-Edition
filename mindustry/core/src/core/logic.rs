// port of: Mindustry-160.8/core/src/mindustry/core/Logic.java

//! Port notes: Java's `Logic implements ApplicationListener` keeps no state: `Logic` is a unit struct; its constructor
//! registers the event listeners. The `@Remote` static methods are plain associated functions executed locally.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::core::game_state::{GameState, State};
use crate::core::perf_counter::PerfCounter;
use crate::ctype::content::ContentT;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::event_type::*;
use crate::game::game_stats::GameStats;
use crate::game::team::Team;
use crate::content::fx::Fx;
use crate::entities::units_class::Units;
use crate::gen_::{Buildingc, Groups};
use crate::vars::Vars;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;

/// Logic module.
/// Handles all logic for entities and waves.
/// Handles game state events.
/// Does not store any game state itself.
///
/// This class should *not* call any outside methods to change state of modules, but instead fire events.
pub struct Logic;

impl Default for Logic {
    fn default() -> Self {
        Self::new()
    }
}

impl Logic {
    /// `Logic()`: registers the event listeners.
    pub fn new() -> Logic {
        Events::on(|event: &BlockDestroyEvent| {
            // skip if rule is off
            if !Vars::state().rules.ghost_blocks {
                return;
            }

            // blocks that get broken are appended to the team's broken block queue
            let tile = &event.tile;
            // skip null entities or un-rebuildables, for obvious reasons
            let Some(build) = tile.build() else { return };
            if !tile.block().rebuildable.get() {
                return;
            }

            build.add_plan(true);
        });

        Events::on(|event: &BlockBuildEndEvent| {
            if !event.breaking {
                Logic::check_overlapping_plans(event.team, &event.tile);

                if std::ptr::eq(event.team, Vars::state().rules.default_team) {
                    Vars::state().stats.placed_block_count.increment(event.tile.block());
                }
            }
        });

        Events::on(|e: &PayloadDropEvent| {
            if let Some(build) = &e.build {
                Logic::check_overlapping_plans(build.team(), &build.tile());
            }
        });

        // when loading a 'damaged' sector, propagate the damage
        Events::on(|e: &SaveLoadEvent| {
            let state = Vars::state();
            if state.is_campaign() {
                state.rules.core_incinerates = true;
                state.rules.can_game_over = true;
                state.rules.allow_edit_rules = false;

                // fresh map has no sector info
                if !e.is_map {
                    if let Some(sector) = &state.rules.sector.0 {
                        sector.info.borrow_mut().write();
                    }
                    let planet = state.get_planet().expect("planet");
                    planet.apply_rules(&mut state.rules);

                    if let Some(sector) = &state.rules.sector.0 {
                        sector.info.borrow_mut().has_core = true;
                    }

                    if let Some(sector) = &state.rules.sector.0 {
                        sector.save_info();
                    }
                }
            }
        });

        Events::on(|_: &PlayEvent| {
            let state = Vars::state();
            // reset weather on play
            let mut sum = 0.0f32;
            let mut random_weather = state.rules.weather.copy();
            random_weather.shuffle();
            for weather in random_weather.iter_mut() {
                weather.cooldown = sum + Mathf::random_f(weather.max_frequency);
                sum += weather.cooldown;
            }
            // the shuffled copy shares the entry objects in Java: write the cooldowns back by identity of the weather
            for (i, w) in random_weather.iter().enumerate() {
                let _ = i;
                for e in state.rules.weather.iter_mut() {
                    if e.weather.is_some() && w.weather.is_some() && std::ptr::addr_eq(e.weather.unwrap(), w.weather.unwrap()) {
                        e.cooldown = w.cooldown;
                    }
                }
            }
            // tick resets on new save play
            state.tick = 0.0;
        });

        Events::on(|_: &WorldLoadEvent| {
            let state = Vars::state();
            if state.is_campaign() {
                // enable building AI on campaign unless the preset disables it
                state.rules.core_incinerates = true;
                state.rules.infinite_resources = false;
                state.rules.allow_edit_rules = false;
                state.rules.allow_edit_world_processors = false;
                state.rules.world_processor_player_link = false;

                let planet = state.get_planet().expect("planet");
                if planet.enemy_infinite_items.get() {
                    state.rules.wave_team.rules().infinite_resources = true;
                    state.rules.wave_team.rules().fill_items = true;
                }
                state.rules.wave_team.rules().build_speed_multiplier *= planet.enemy_build_speed_multiplier.get();

                if planet.enemy_factory_activation_delay.get() > 0.0 && state.rules.wave_team.rules().unit_factory_activation_delay == 0.0 {
                    state.rules.wave_team.rules().unit_factory_activation_delay = planet.enemy_factory_activation_delay.get();
                }
            }

            // save settings
            Core::settings().manual_save();
        });

        // sync research
        Events::on(|e: &UnlockEvent| {
            if Vars::net().server() {
                crate::gen_::call::Call::researched(Some(e.content.as_dyn()));
            }
        });

        Events::on(|e: &SectorCaptureEvent| {
            let state = Vars::state();
            if !Vars::net().client() && state.get_sector().is_some_and(|s| Rc::ptr_eq(&s, &e.sector)) && e.sector.is_being_played() {
                state.rules.wave_team.data().destroy_to_derelict();
            }

            if !e.sector.planet.sector_capture_replacements.borrow().is_empty() {
                let mut any = false;
                // faster mapping, avoids objectmap per-tile
                let mut map: Vec<Option<&'static dyn crate::world::block::BlockT>> = vec![None; Vars::content().blocks().len()];
                for (key, value) in e.sector.planet.sector_capture_replacements.borrow().iter() {
                    if Vars::indexer().is_block_present(*key) {
                        map[key.id.get() as usize] = Some(*value);
                        any = true;
                    }
                }
                if any {
                    for t in Vars::world().tiles().iter() {
                        if let Some(result) = map[t.floor().id.get() as usize] {
                            t.set_floor(crate::world::blocks::environment::floor::Floor::of_block(result));
                        }
                    }
                }
            }

            if !Vars::net().client() {
                if let Some(g) = e.sector.planet.generator.get() {
                    g.on_sector_captured(&e.sector);
                }
            }

            if Logic::check_campaign_stats() {
                state.get_planet().expect("planet").stats().sectors_captured += 1;
            }
        });

        Events::on(|e: &SectorLoseEvent| {
            if !Vars::net().client() {
                if let Some(g) = e.sector.planet.generator.get() {
                    g.on_sector_lost(&e.sector);
                }
            }
        });

        Events::on(|e: &BlockDestroyEvent| {
            let state = Vars::state();
            if let Some(build) = e.tile.build() {
                if build.find_class::<crate::world::blocks::storage::core_block::CoreBuild>().is_some() && build.team().is_ai() && state.rules.core_destroy_clear {
                    let core = build.clone();
                    arc_core::rt::main_post::post(move || {
                        core.team().data().time_destroy(core.x(), core.y(), Vars::state().rules.enemy_core_build_radius);
                    });
                }
            }
        });

        // listen to core changes; if all cores have been destroyed, set to derelict.
        Events::on(|e: &CoreChangeEvent| {
            let core = e.core.clone();
            arc_core::rt::main_post::post(move || {
                let state = Vars::state();
                if state.rules.cleanup_dead_teams
                    && state.rules.pvp
                    && !core.is_added()
                    && !std::ptr::eq(core.team(), Team::derelict())
                    && core.team().cores().is_empty()
                {
                    core.team().data().destroy_to_derelict();
                }
            });
        });

        Events::on(|e: &BlockBuildEndEvent| {
            let state = Vars::state();
            if std::ptr::eq(e.team, state.rules.default_team) || e.unit.as_ref().is_some_and(|u| std::ptr::eq(u.team(), state.rules.default_team)) {
                if e.breaking {
                    state.stats.buildings_deconstructed += 1;
                } else {
                    state.stats.buildings_built += 1;
                }

                if Logic::check_campaign_stats() {
                    let planet = state.get_planet().expect("planet");
                    let mut stats = planet.stats();
                    if e.breaking {
                        stats.buildings_deconstructed.increment(e.tile.block());
                    } else {
                        stats.buildings_built.increment(e.tile.block());
                    }
                }
            }
        });

        Events::on(|e: &BlockDestroyEvent| {
            let state = Vars::state();
            if std::ptr::eq(e.tile.team(), state.rules.default_team) {
                state.stats.buildings_destroyed += 1;

                if Logic::check_campaign_stats() {
                    state.get_planet().expect("planet").stats().buildings_destroyed.increment(e.tile.block());
                }
            } else {
                // ...should derelict blocks count as 'destroyed'? technically, they could be destroyed by the enemy, but that is very rare
                state.stats.destroyed_block_count.increment(e.tile.block());

                if Logic::check_campaign_stats() {
                    state.get_planet().expect("planet").stats().enemy_buildings_destroyed.increment(e.tile.block());
                }
            }
        });

        Events::on(|e: &UnitDestroyEvent| {
            let state = Vars::state();
            if !std::ptr::eq(e.unit.team(), state.rules.default_team) {
                state.stats.enemy_units_destroyed += 1;
            }

            if Logic::check_campaign_stats() {
                let planet = state.get_planet().expect("planet");
                let mut stats = planet.stats();
                if !std::ptr::eq(e.unit.team(), state.rules.default_team) {
                    stats.enemy_units_destroyed.increment(e.unit.type_());
                } else {
                    stats.units_destroyed.increment(e.unit.type_());
                }
            }
        });

        Events::on(|e: &UnitCreateEvent| {
            let state = Vars::state();
            if std::ptr::eq(e.unit.team(), state.rules.default_team) {
                state.stats.units_created += 1;

                if Logic::check_campaign_stats() {
                    state.get_planet().expect("planet").stats().units_produced.increment(e.unit.type_());
                }
            }
        });

        Events::on(|_: &WaveEvent| {
            if Logic::check_campaign_stats() {
                Vars::state().get_planet().expect("planet").stats().waves_lasted += 1;
            }
        });

        Events::on(|_: &GameOverEvent| {
            if Logic::check_campaign_stats() {
                Vars::state().get_planet().expect("planet").stats().sectors_lost += 1;
            }
        });

        Logic
    }

    /// `checkCampaignStats()`
    fn check_campaign_stats() -> bool {
        Vars::state().is_campaign() && !Vars::net().client()
    }

    /// `checkOverlappingPlans(Team team, Tile tile)`
    fn check_overlapping_plans(team: &'static Team, tile: &Rc<Tile>) {
        let data = team.data();
        let mut r1 = Rect::default();
        let bounds = *tile.block().bounds(tile.x.get() as i32, tile.y.get() as i32, &mut r1);
        data.plans.borrow_mut().retain_mut(|b| {
            let mut r2 = Rect::default();
            if bounds.overlaps(b.block.bounds(b.x as i32, b.y as i32, &mut r2)) {
                b.removed.set(true);
                false
            } else {
                true
            }
        });
    }

    /// Adds starting items, resets wave time, and sets state to playing.
    /// `play()`
    pub fn play(&self) {
        let state = Vars::state();
        state.set(State::playing);
        // grace period of 2x wave time before game starts
        state.wavetime = (if state.rules.initial_wave_spacing <= 0.0 { state.rules.wave_spacing * 2.0 } else { state.rules.initial_wave_spacing })
            * (if state.is_campaign() { state.get_planet().expect("planet").campaign_rules.borrow().difficulty.wave_time_multiplier() } else { 1.0 });
        state.stats = GameStats::default();
        Events::fire(&PlayEvent);

        // add starting items
        let sector_flag = state
            .rules
            .sector
            .as_ref()
            .is_some_and(|s| !s.planet.allow_launch_loadout.get() || s.preset.get().is_some_and(|p| p.add_starting_items.get()));
        if !state.is_campaign() || sector_flag {
            for team in state.teams.get_active() {
                if team.has_core() {
                    let entity = team.core().expect("core");
                    let items = entity.items();
                    let items = items.as_ref().unwrap();
                    items.clear();

                    for stack in state.rules.loadout.iter() {
                        // make sure to cap storage
                        let cap = crate::world::blocks::storage::core_block::CoreBuild::of(&*entity).storage_capacity.get();
                        items.add(stack.item, stack.amount.min(cap - items.get(stack.item)));
                    }
                }
            }
        }

        // heal all cores on game start
        for team in state.teams.get_active() {
            for entity in team.cores.borrow().iter() {
                entity.heal();
            }
        }
    }

    /// `reset()`
    pub fn reset(&self) {
        Groups::clear();
        Time::clear();
        Events::fire(&ResetEvent);
        *Vars::world().tiles.borrow_mut() = Rc::new(Tiles::new(0, 0));

        Vars::state().data.unload();
        let prev = Vars::state().get_state();
        // recreate gamestate - sets state to menu
        Vars::set_state(GameState::new());
        // fire change event, since it was technically changed
        Events::fire(&StateChangeEvent { from: prev, to: State::menu });

        Core::settings().manual_save();
    }

    /// `skipWave()`
    pub fn skip_wave(&self) {
        self.run_wave();
    }

    /// `runWave()`
    pub fn run_wave(&self) {
        Vars::spawner().spawn_enemies();
        let state = Vars::state();
        state.wave += 1;
        state.wavetime = state.rules.wave_spacing
            * (if state.is_campaign() { state.get_planet().expect("planet").campaign_rules.borrow().difficulty.wave_time_multiplier() } else { 1.0 });

        Events::fire(&WaveEvent);
    }

    /// `checkGameState()`
    fn check_game_state(&self) {
        let state = Vars::state();
        // campaign maps do not have a 'win' state!
        if state.is_campaign() {
            // gameover only when cores are dead
            if state.teams.player_cores().is_empty() && !state.game_over {
                state.game_over = true;
                Events::fire(&GameOverEvent { winner: state.rules.wave_team });
            }

            // check if there are no enemy spawns
            if state.rules.waves && Vars::spawner().count_spawns() + state.teams.cores(state.rules.wave_team).len() as i32 <= 0 {
                // if yes, waves get disabled
                state.rules.waves = false;
            }

            // if there's a "win" wave and no enemies are present, win automatically
            if (state.rules.waves && (state.enemies == 0 && state.rules.win_wave > 0 && state.wave >= state.rules.win_wave && !Vars::spawner().is_spawning()))
                || (state.rules.attack_mode && !state.rules.wave_team.is_alive())
            {
                let preset = state.rules.sector.as_ref().and_then(|s| s.preset.get());
                if preset.is_some_and(|p| p.attack_after_waves.get()) && !state.rules.attack_mode {
                    // activate attack mode to destroy cores after waves are done.
                    state.rules.attack_mode = true;
                    state.rules.waves = false;
                    crate::gen_::call::Call::set_rules(state.rules.clone());
                } else {
                    crate::gen_::call::Call::sector_capture();
                }
            }
        } else if !state.rules.attack_mode && state.teams.player_cores().is_empty() && !state.game_over {
            state.game_over = true;
            Events::fire(&GameOverEvent { winner: state.rules.wave_team });
        } else if state.rules.attack_mode {
            // count # of teams alive
            let count_alive = state.teams.get_active().iter().filter(|t| t.is_alive() && !std::ptr::eq(t.team, Team::derelict())).count();

            if (count_alive <= 1 || (!state.rules.pvp && state.rules.default_team.core().is_none())) && !state.game_over {
                // find team that won
                let left = state.teams.get_active().into_iter().find(|t| t.is_alive() && !std::ptr::eq(t.team, Team::derelict()));
                Events::fire(&GameOverEvent { winner: left.map_or(Team::derelict(), |l| l.team) });
                state.game_over = true;
            }
        } else if !state.game_over
            && state.rules.waves
            && (state.enemies == 0 && state.rules.win_wave > 0 && state.wave >= state.rules.win_wave && !Vars::spawner().is_spawning())
        {
            state.game_over = true;
            Events::fire(&GameOverEvent { winner: state.rules.default_team });
        }
    }

    /// `sectorCapture()` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "SectorCaptureCallPacket")]
    pub fn sector_capture() {
        let state = Vars::state();
        // the sector has been conquered - waves get disabled
        state.rules.waves = false;

        let Some(sector) = state.rules.sector.0.clone() else {
            // disable attack mode
            state.rules.attack_mode = false;
            return;
        };

        let initial = !sector.info.borrow().was_captured;

        sector.info.borrow_mut().was_captured = true;

        // fire capture event
        Events::fire(&SectorCaptureEvent { sector, initial_capture: initial });

        // disable attack mode
        state.rules.attack_mode = false;

        // map is over, no more world processor objective stuff
        state.rules.disable_world_processors = true;
        state.markers.clear(); // TODO: should this optional?

        crate::gen_::call::Call::clear_objectives();
        // save, just in case
        if !Vars::headless() && !Vars::net().client() {
            if let Some(sector) = state.rules.sector.0.clone() {
                crate::game::saves::Saves::instance().save_sector(&sector);
            }
        }
    }

    /// `updateGameOver(Team winner)` (`@Remote(called = Loc.both)`)
    #[mindustry_attrs::remote(called = both, packet = "UpdateGameOverCallPacket")]
    pub fn update_game_over(winner: Option<&'static Team>) {
        let winner = winner.expect("NullPointerException: winner");
        let state = Vars::state();
        state.game_over = true;
        if !Vars::headless() {
            state.won = Vars::player_opt().is_some_and(|p| std::ptr::eq(p.team(), winner));
        }
    }

    /// `gameOver(Team winner)` (`@Remote(called = Loc.both)`)
    #[mindustry_attrs::remote(called = both, packet = "GameOverCallPacket")]
    pub fn game_over(winner: Option<&'static Team>) {
        let winner = winner.expect("NullPointerException: winner");
        let state = Vars::state();
        state.stats.waves_lasted = state.wave;
        state.won = Vars::player_opt().is_some_and(|p| std::ptr::eq(p.team(), winner));
        arc_core::util::time::Time::run_task(60.0 * 3.0, move || {
            if let Some(r) = Vars::ui().restart.borrow().as_ref() {
                r.show_winner(Some(winner));
            }
        });
        Vars::net_client().set_quiet();
    }

    /// called when the remote server researches something
    /// `researched(Content content)`
    #[mindustry_attrs::remote(packet = "ResearchedCallPacket")]
    pub fn researched(content: Option<&'static dyn ContentT>) {
        let Some(content) = content.and_then(|c| c.as_unlockable()) else { return };
        let was = content.unlocked_now_host();
        Vars::state().rules.researched.add(crate::ctype::unlockable_content::researched_key(content.as_dyn()));

        if !was {
            Events::fire(&UnlockEvent { content });
        }
    }

    /// `dispose()`
    pub fn dispose(&self) {
        // save the settings before quitting
        if let Some(ns) = Vars::net_server_opt() {
            ns.admins().force_save();
        }
        Core::settings().manual_save();
    }

    /// `updateEntities()`
    fn update_entities(&self) {
        let editor = Vars::state().is_editor();

        PerfCounter::entityUpdate.begin();

        PerfCounter::entityMisc.begin();
        Groups::update_pooling();
        Vars::collisions().update_physics(&*Groups::bullet());
        Vars::collisions().update_physics(&*Groups::unit());
        Groups::player().update();
        Groups::effect().update();
        if !editor {
            Groups::all().update();
        }
        PerfCounter::entityMisc.end();

        PerfCounter::unitUpdate.begin();
        if editor {
            Groups::unit().update_filter(|u| u.is_player() || u.spawned_by_core());
        } else {
            Groups::unit().update();
        }
        PerfCounter::unitUpdate.end();

        PerfCounter::powerUpdate.begin();
        if !editor {
            Groups::power_graph().update();
        }
        PerfCounter::powerUpdate.end();

        PerfCounter::buildingUpdate.begin();
        if !editor {
            Groups::build().update();
        }
        PerfCounter::buildingUpdate.end();

        PerfCounter::bulletUpdate.begin();
        if !editor {
            Groups::bullet().update();
            Vars::collisions().collide_group(&*Groups::bullet());
        }
        PerfCounter::bulletUpdate.end();

        PerfCounter::entityUpdate.end();
    }

    /// `update()`
    pub fn update(&self) {
        PerfCounter::frame.end();
        PerfCounter::frame.begin();

        PerfCounter::stateUpdate.begin();

        Events::fire_enum(Trigger::update);
        Vars::universe().update_global();

        if Core::settings().modified() && !Vars::state().is_playing() {
            if let Some(ns) = Vars::net_server_opt() {
                ns.admins().force_save();
            }
            Core::settings().force_save();
        }

        let state = Vars::state();
        let run_state_check = !Vars::net().client() && !Vars::world().is_invalid_map() && !state.is_editor() && state.rules.can_game_over;

        if state.is_game() {
            if !Vars::net().client() {
                let wave_team = state.rules.wave_team;
                state.enemies = Groups::unit().count(|u| std::ptr::eq(u.team(), wave_team) && u.is_enemy());
            }

            if !state.is_paused() {
                Events::fire_enum(Trigger::beforeGameUpdate);

                let delta = Core::graphics().get_delta_time();
                state.tick += if delta.is_nan() || delta.is_infinite() { 0.0 } else { (delta * 60.0) as f64 };
                state.update_id += 1;
                state.teams.update_team_stats();

                crate::maps::map_preview_loader::MapPreviewLoader::check_previews();
                if let Some(sector) = Vars::state().rules.sector.0.clone() {
                    crate::type_::sector::Sector::update_info(&sector);
                }

                if Vars::state().rules.fog {
                    Vars::fog_control().update();
                }

                if state.is_campaign() {
                    Vars::universe().update();
                }
                Time::update();

                Vars::logic_vars().update();

                // weather is serverside
                if !Vars::net().client() && !state.is_editor() {
                    self.update_weather();

                    for data in state.teams.get_active() {
                        let rules = data.team.rules();
                        if rules.fill_items && !data.cores.borrow().is_empty() {
                            let core = data.cores.borrow()[0].clone();
                            for i in Vars::content().items() {
                                if i.is_on_planet(Vars::state().get_planet()) && !i.is_hidden() {
                                    core.items().as_ref().unwrap().set(i, core.get_maximum_accepted(i));
                                }
                            }
                        }
                        // does not work on PvP so built-in attack maps can have it on by default without issues
                        if rules.build_ai && !state.rules.pvp {
                            if data.build_ai.borrow().is_none() {
                                *data.build_ai.borrow_mut() = Some(Rc::new(crate::ai::base_builder_ai::BaseBuilderAI::new(data.team)));
                            }
                            let ai = data.build_ai.borrow().clone().unwrap();
                            ai.update();
                        }
                        if rules.rts_ai {
                            if data.rts_ai.borrow().is_none() {
                                *data.rts_ai.borrow_mut() = Some(Rc::new(crate::ai::rts_ai::RtsAI::new(data.team)));
                            }
                            let ai = data.rts_ai.borrow().clone().unwrap();
                            ai.update();
                        }

                        // spawn units for prebuild AI cores
                        if rules.prebuild_ai && !state.is_editor() {
                            let cores: Vec<_> = data.cores.borrow().clone();
                            for core in cores {
                                let ty = (core.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::storage::core_block::CoreBlock>().and_then(|c| c.unit_type.get()).expect("unitType");
                                let units = data.get_units(ty);
                                if units.is_none_or(|u| !u.iter().any(|u| u.flag() == core.pos() as f64)) {
                                    let unit = ty.spawn_pos(data.team, &*core);
                                    unit.set_flag(core.pos() as f64);
                                    unit.add();
                                    Units::notify_unit_spawn(&unit);
                                    Fx::spawn().at(unit.x(), unit.y());
                                }
                            }
                        }
                    }
                }

                if !state.is_editor() {
                    Vars::state().rules.objectives.update();
                }

                if state.rules.waves && state.rules.wave_timer && !state.game_over && !self.is_waiting_wave() {
                    state.wavetime = (state.wavetime - Time::get().delta).max(0.0);
                }

                if !Vars::net().client() && state.wavetime <= 0.0 && state.rules.waves {
                    self.run_wave();
                }

                // apply weather attributes
                state.env_attrs.clear();
                state.env_attrs.add(&mut state.rules.attributes);
                for w in Groups::weather().iter().collect::<Vec<_>>() {
                    if let Some(weather) = w.weather() {
                        state.env_attrs.add_scl(&mut weather.attrs.borrow_mut(), w.opacity());
                    }
                }

                self.update_entities();

                Events::fire_enum(Trigger::afterGameUpdate);
            }

            if run_state_check {
                self.check_game_state();
            }
        }
        else if Vars::net_server_opt().is_some_and(|ns| ns.is_waiting_for_players()) && run_state_check {
            self.check_game_state();
        }

        PerfCounter::stateUpdate.end_subtract(PerfCounter::entityUpdate.latest_value_ns());

        // the pathfinding "thread" of Java (`Pathfinder.run()`) runs one iteration per frame
        if let Some(pathfinder) = Vars::pathfinder_opt() {
            pathfinder.update();
            if let Some(cp) = Vars::control_path_opt() {
                cp.update();
            }
        }
    }

    /// `updateWeather()`
    pub fn update_weather(&self) {
        let state = Vars::state();
        state.rules.weather.remove_all_by(|w| w.weather.is_none());

        for i in 0..state.rules.weather.size() as usize {
            let entry = &mut Vars::state().rules.weather.items[i];
            // update cooldown
            entry.cooldown -= Time::get().delta;

            // create new event when not active
            let weather = entry.weather.expect("weather");
            if (entry.cooldown < 0.0 || entry.always) && !weather.is_active() {
                let duration = if entry.always { f32::INFINITY } else { Mathf::random_range(entry.min_duration, entry.max_duration) };
                entry.cooldown = duration + Mathf::random_range(entry.min_frequency, entry.max_frequency);
                let intensity = entry.intensity;
                let mut v = Vec2::default();
                v.set_to_random_direction();
                crate::gen_::call::Call::create_weather(Some(weather), intensity, duration, v.x, v.y);
            }
        }
    }

    /// @return whether the wave timer is paused due to enemies
    /// `isWaitingWave()`
    pub fn is_waiting_wave(&self) -> bool {
        let state = Vars::state();
        (state.rules.wait_enemies || (state.wave >= state.rules.win_wave && state.rules.win_wave > 0)) && state.enemies > 0
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn Buildingc) {}
