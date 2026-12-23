// port of: Mindustry-160.8/core/src/mindustry/core/Control.java


//! Port notes: `Control implements ApplicationListener, Loadable`; its state is interior-mutable and it is reached by
//! `Vars::control()`; the launcher drives it through closures (as `ServerLauncher` does for the server modules).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::audio::audio_source::AudioSource;
use arc_core::core::Core;
use arc_core::scene::element::ElementExt as _;
use arc_core::events::Events;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::util::interval::Interval;
use arc_core::util::time::Time;

use crate::audio::sound_control::SoundControl;
use crate::core::game_state::State;
use crate::game::attack_indicators::AttackIndicators;
use crate::game::event_type::{BuildDamageEvent, GameOverEvent, PlayEvent, ResetEvent, SaveLoadEvent, SaveWriteEvent, Trigger, WaveEvent, WorldLoadEvent};
use crate::game::rules::Rules;
use crate::game::saves::Saves;
use crate::gen_::{Entityc, Playerc, Sounds};
use crate::input::binding::Binding;
use crate::input::input_handler::InputHandler;
use crate::maps::map::Map;
use crate::vars::Vars;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::event_type::{RulesLoadEvent, SectorLaunchEvent};
use crate::game::teams::BlockPlan;
use crate::game::team::Team;
use crate::gen_::Buildingc;
use crate::maps::sector_damage::SectorDamage;
use crate::net::world_reloader::WorldReloader;
use crate::type_::sector::Sector;
use crate::world::build_::Build;
use crate::world::blocks::power::power_graph::PowerGraph;
use crate::world::world_params::WorldParams;
use arc_core::util::log::Log;

/// `Control`
pub struct Control {
    /// `lastDamagedCore`
    pub last_damaged_core: RefCell<Option<Rc<dyn crate::gen_::Buildingc>>>,
    pub saves: Rc<Saves>,
    pub sound: Rc<SoundControl>,
    /// `input` (created by `createPlayer()` in `loadSync()`, once the content exists)
    pub input: RefCell<Option<Rc<InputHandler>>>,
    pub indicators: RefCell<AttackIndicators>,
    to_be_placed: RefCell<Vec<Rc<dyn Buildingc>>>,
    to_be_placed_configs: RefCell<Vec<(Rc<dyn Buildingc>, Option<crate::io::type_io::JObj>)>>,

    timer: RefCell<Interval>,
    hiscore: Cell<bool>,
    was_paused: Cell<bool>,
    background_paused: Cell<bool>,
}

impl Control {
    /// `new Control()`
    pub fn new() -> Rc<Control> {
        let saves = Saves::new();
        let this = Rc::new(Control {
            last_damaged_core: RefCell::new(None),
            saves,
            sound: SoundControl::new(),
            input: RefCell::new(None),
            indicators: RefCell::new(AttackIndicators::new()),
            to_be_placed: RefCell::new(Vec::new()),
            to_be_placed_configs: RefCell::new(Vec::new()),
            timer: RefCell::new(Interval::with_capacity(2)),
            hiscore: Cell::new(false),
            was_paused: Cell::new(false),
            background_paused: Cell::new(false),
        });

        std::mem::forget(Events::on(|e: &BuildDamageEvent| {
            if std::ptr::eq(e.build.team(), Vars::player().team()) {
                Vars::control().indicators.borrow_mut().add(e.build.tile_x(), e.build.tile_y());
            }
        }));

        // show dialog saying that mod loading was skipped.
        std::mem::forget(Events::on(|_: &crate::game::event_type::ClientLoadEvent| {
            if Vars::mods().skip_mod_loading() && !Vars::mods().list().is_empty() {
                Time::run_task(4.0, || Vars::ui().show_info("@mods.initfailed"));
            }
            Vars::control().check_auto_unlocks();
        }));

        std::mem::forget(Events::on(|event: &crate::game::event_type::StateChangeEvent| {
            if (event.from == State::playing && event.to == State::menu) || (event.from == State::menu && event.to != State::menu) {
                Time::run_task(5.0, || Vars::platform().update_rpc());
            }
        }));

        std::mem::forget(Events::on(|_: &PlayEvent| {
            let player = Vars::player();
            if let Some(team) = Vars::net_server().assign_team(&player) {
                player.set_player_team(team);
            }
            player.add();

            Vars::state().set(State::playing);
        }));

        std::mem::forget(Events::on(|_: &WorldLoadEvent| {
            let player = Vars::player();
            if Mathf::zero(player.x()) && Mathf::zero(player.y()) {
                if let Some(core) = player.best_core() {
                    player.set_x(core.x());
                    player.set_y(core.y());
                    Core::camera().position.set_xy(core.x(), core.y());
                }
            } else {
                Core::camera().position.set_xy(player.x(), player.y());
            }
        }));

        std::mem::forget(Events::on(|_: &SaveLoadEvent| {
            Vars::control().input().check_unit();
        }));

        std::mem::forget(Events::on(|_: &ResetEvent| {
            let c = Vars::control();
            Vars::player().reset();
            c.indicators.borrow_mut().clear();
            c.to_be_placed.borrow_mut().clear();
            c.to_be_placed_configs.borrow_mut().clear();

            c.hiscore.set(false);
            c.saves.reset_save();
        }));

        std::mem::forget(Events::on(|_: &WaveEvent| {
            let state = Vars::state();
            if let Some(map) = &state.map {
                if map.get_high_score() < state.wave {
                    Vars::control().hiscore.set(true);
                    map.set_high_score(state.wave);
                }
            }

            Sounds::waveSpawn().play();
        }));

        std::mem::forget(Events::on(|event: &GameOverEvent| {
            let state = Vars::state();
            state.stats.waves_lasted = state.wave;
            let cam = Core::camera().position;
            crate::entities::effect_class::Effect::shake_xy(5.0, 6.0, cam.x, cam.y);
            // the restart dialog can show info for any number of scenarios
            crate::gen_::Call::game_over(Some(event.winner));
        }));

        // add player when world loads regardless
        std::mem::forget(Events::on(|_: &WorldLoadEvent| {
            let player = Vars::player();
            player.add();
            // make player admin on any load when hosting
            if Vars::net().active() && Vars::net().server() {
                player.set_admin(true);
            }
        }));

        // autohost for pvp maps
        std::mem::forget(Events::on(|_: &WorldLoadEvent| {
            arc_core::rt::main_post::post(|| {
                let state = Vars::state();
                if state.rules.pvp && !Vars::net().active() && !state.rules.pause_disabled && !state.is_editor() && !editor_shown() {
                    match Vars::net().host(Vars::port) {
                        Ok(()) => Vars::player().set_admin(true),
                        Err(e) => {
                            Vars::ui().show_exception("@server.error", e);
                            Vars::state().set(State::menu);
                        }
                    }
                }
            });
        }));

        std::mem::forget(Events::on(|e: &crate::game::event_type::UnlockEvent| {
            if UnlockableExt::show_unlock(e.content) {
                if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
                    h.show_unlock(e.content);
                }
            }

            Vars::control().check_auto_unlocks();

            if e.content.as_dyn().find_class::<crate::type_::sector_preset::SectorPreset>().is_some() {
                for node in crate::content::tech_tree::TechTree::all() {
                    let obj = node.objectives.borrow();
                    let is_this = |o: &Rc<dyn crate::game::objectives::Objective>| o.as_sector_complete().is_some_and(|sec| std::ptr::addr_eq(sec.preset as *const _, e.content as *const _));
                    if !node.content.unlocked() && obj.iter().any(is_this) && !obj.iter().any(|o| !o.complete()) {
                        if let (Some(h), Some(ic)) = (Vars::ui().hudfrag.borrow().as_ref(), node.content.ui_icon.borrow().clone()) {
                            h.show_toast_size(Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&ic)), Vars::iconLarge, &Core::bundle().get("available"));
                        }
                    }
                }
            }
        }));

        std::mem::forget(Events::on(|e: &crate::game::event_type::SectorCaptureEvent| {
            Core::app().post(Box::new(|| Vars::control().check_auto_unlocks()));

            if !Vars::net().client() && e.sector.preset.get().is_some_and(|p| p.is_last_sector.get()) && e.initial_capture {
                let planet = e.sector.planet;
                Time::run(60.0 * 2.0, move || {
                    if let Some(c) = Vars::ui().campaign_complete.borrow().as_ref() {
                        c.show(planet);
                    }
                });
            }
        }));

        // delete save on campaign game over
        std::mem::forget(Events::on(|_: &GameOverEvent| {
            let state = Vars::state();
            if state.is_campaign() && !Vars::net().client() && !Vars::headless() {
                // save gameover state immediately
                if let Some(cur) = Vars::control().saves.get_current() {
                    cur.save();
                }
            }
        }));

        std::mem::forget(Events::run(Trigger::newGame, || {
            let player = Vars::player();
            let Some(core) = player.best_core() else { return };

            Core::camera().position.set_xy(core.x(), core.y());
            player.set_x(core.x());
            player.set_y(core.y());

            let mut core_delay = 0.0f32;
            let launch = crate::world::blocks::storage::core_block::CoreLaunch::new(core.clone());
            if !Core::settings().get_bool("skipcoreanimation") && !Vars::state().rules.pvp {
                use crate::world::blocks::launch_animator::LaunchAnimator;
                core_delay = launch.launch_duration();
                // delay player respawn so animation can play.
                player.set_death_timer(crate::entities::comp::player_comp::PlayerComp::deathDelay - launch.launch_duration());
                // TODO this sounds pretty bad due to conflict
                if Core::settings().get_int("musicvol") > 0 {
                    // TODO what to do if another core with different music is already playing?
                    if let Some(music) = launch.land_music() {
                        music.stop();
                        music.play();
                        music.set_volume(Core::settings().get_int("musicvol") as f32 / 100.0);
                    }
                }

                Vars::renderer().show_landing(launch);
            }

            let state = Vars::state();
            if state.is_campaign() {
                if let Some(sector) = state.rules.sector.0.clone() {
                    if sector.info.borrow().import_rate_cache.is_some() {
                        crate::type_::sector::Sector::refresh_import_rates(&sector, sector.planet);
                    }

                    // don't run when hosting, that doesn't really work.
                    if sector.planet.prebuild_base.get() {
                        let control = Vars::control();
                        control.to_be_placed.borrow_mut().clear();
                        let units_per_tick = 2.0f32;
                        let build_radius = state.rules.enemy_core_build_radius * 1.5;

                        // TODO if the save is unloaded or map is hosted, these blocks do not get built.
                        let mut any_builds = false;
                        let mut max_delay = 0.0f32;

                        let team_data = state.rules.default_team.data();
                        for build in team_data.buildings.borrow().iter() {
                            // some blocks need to be configured later once everything is built
                            if build.block().delay_landing_config.get() {
                                control.to_be_placed_configs.borrow_mut().push((build.clone(), build.config()));
                            }
                        }

                        let builds: Vec<Rc<dyn Buildingc>> = team_data.buildings.borrow().clone();
                        for build in builds {
                            if build.find_class::<crate::world::blocks::storage::core_block::CoreBuild>().is_none() && !build.block().privileged.get() {
                                let ccore = build.closest_core();

                                if let Some(ccore) = ccore {
                                    any_builds = true;

                                    if !Vars::net().active() && !state.rules.pause_disabled {
                                        build.picked_up();
                                        build.tile().remove();

                                        control.to_be_placed.borrow_mut().push(build.clone());
                                        let delay = Posc_dst(&*build, &*ccore) / units_per_tick + core_delay;
                                        max_delay = max_delay.max(delay);

                                        let b2 = build.clone();
                                        Time::run(delay, move || {
                                            if !b2.tile().build().is_some_and(|x| Rc::ptr_eq(&x, &b2)) {
                                                Vars::control().place_land_build(&b2);

                                                let control = Vars::control();
                                                let mut placed = control.to_be_placed.borrow_mut();
                                                if let Some(i) = placed.iter().position(|x| Rc::ptr_eq(x, &b2)) {
                                                    // (an unordered list)
                                                    placed.swap_remove(i);
                                                }
                                            }
                                        });
                                    } else {
                                        // when already hosting, instantly build everything. this looks bad but it's better than a desync
                                        crate::content::fx::Fx::core_build_block().at_rot_data(build.x(), build.y(), 0.0, Some(Rc::new(build.block()) as arc_core::rt::java::AnyObj));
                                        build.block().place_effect.get().at_rot(build.x(), build.y(), build.block().size.get() as f32);
                                    }
                                }
                            }
                        }

                        if any_builds {
                            Time::run(max_delay + 1.0, || Vars::control().configure_placed());
                            for ccore in team_data.cores.borrow().iter() {
                                let (cx, cy) = (ccore.x(), ccore.y());
                                Time::run(core_delay, move || {
                                    crate::content::fx::Fx::core_build_shockwave().at_rot(cx, cy, build_radius);
                                });
                            }
                        }
                    }
                }
            }
        }));

        std::mem::forget(Events::on(|_: &SaveWriteEvent| {
            if !Vars::net().client() && Vars::state().is_campaign() {
                if let Some(p) = Vars::state().get_planet() {
                    p.save_stats();
                }
            }
            Vars::control().force_place_all();
        }));
        std::mem::forget(Events::on(|_: &crate::game::event_type::HostEvent| Vars::control().force_place_all()));
        std::mem::forget(Events::on(|_: &crate::game::event_type::HostEvent| {
            Vars::state().set(State::playing);
        }));

        this
    }

    /// `input`
    pub fn input(&self) -> Rc<InputHandler> {
        self.input.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: control.input is null"))
    }

    /// `input` (nullable)
    pub fn input_opt(&self) -> Option<Rc<InputHandler>> {
        self.input.borrow().clone()
    }

    /// `loadAsync()`
    pub fn load_async(&self) {
        use crate::vars::Vars as V;
        arc_core::graphics::g2d::draw::Draw::set_scl(1.0 / Core::atlas().find("scale_marker").width as f32);

        Core::input().set_catch(KeyCode::back, true);

        use arc_core::settings::SettingValue;
        Core::settings().defaults(vec![
            ("ip", SettingValue::Str("localhost".into())),
            ("color-0", SettingValue::Int(V::playerColors[8].rgba())),
            ("name", SettingValue::Str(String::new())),
            ("lastBuild", SettingValue::Int(0)),
        ]);

        self.saves.load();
    }

    /// `loadSync()`
    pub fn load_sync(&self) {
        self.create_player();
    }

    /// `createPlayer()`
    pub fn create_player(&self) {
        let player = crate::gen_::Player::create();
        player.set_name(Core::settings().get_string("name").unwrap_or_default());

        let mut locale = Core::settings().get_string("locale").unwrap_or_default();
        if locale == "default" {
            locale = arc_core::rt::locale::Locale::get_default().to_string();
        }
        player.set_locale(locale);

        let mut color = arc_core::graphics::color::Color::default();
        color.set_rgba8888(Core::settings().get_int("color-0"));
        player.set_color(color);
        Vars::set_player(Some(player.clone()));

        let input = if Vars::mobile() { crate::input::mobile_input::MobileInput::new() } else { crate::input::desktop_input::DesktopInput::new() };
        *self.input.borrow_mut() = Some(input);

        if Vars::state().is_game() {
            player.add();
        }

        Events::on(|_: &crate::game::event_type::ClientLoadEvent| {
            Control::add_input(&Vars::control().input());
        });
    }

    /// `setInput(InputHandler newInput)`
    pub fn set_input(&self, new_input: Rc<InputHandler>) {
        let block = InputHandler::block();
        let old = self.input();
        old.remove_base();
        *self.input.borrow_mut() = Some(new_input.clone());
        InputHandler::set_block(block);
        Self::add_input(&new_input);
    }

    /// `input.add()` (the processors of the subclass: `DesktopInput` or `MobileInput`)
    fn add_input(input: &Rc<InputHandler>) {
        if input.sub.borrow().as_ref().is_some_and(|s| s.clone().downcast::<crate::input::mobile_input::MobileInput>().is_ok()) {
            crate::input::mobile_input::MobileInput::add(input);
        } else {
            crate::input::desktop_input::DesktopInput::add(input);
        }
    }

    /// `playMap(Map map, Rules rules)`
    pub fn play_map(&self, map: Rc<Map>, rules: Rules) {
        self.play_map_playtest(map, rules, false);
    }

    /// `playMap(Map map, Rules rules, boolean playtest)`
    pub fn play_map_playtest(&self, map: Rc<Map>, rules: Rules, playtest: bool) {
        Vars::ui().load_and(move || {
            Vars::logic().reset();
            let _ = Vars::world().load_map_checked(&map, &rules);
            let mut rules = rules.clone();
            {
                let old_rules = &Vars::state().rules;
                rules.retain_content_fields(old_rules);
            }
            let state = Vars::state();
            state.rules = rules;
            if playtest {
                state.playtesting_map = Some(map.clone());
            }
            state.rules.sector = None.into();
            state.rules.editor = false;
            Events::fire(&crate::game::event_type::RulesLoadEvent { from_save: false });
            Vars::logic().play();
            if Core::settings().get_bool("savecreate") && !Vars::world().is_invalid_map() && !playtest {
                Vars::control().saves.add_save(&format!("{} {}", map.name(), arc_core::rt::date::simple_date_format("MMM dd h:mm", arc_core::rt::date::current_time_millis())));
            }
            Events::fire_enum(Trigger::newGame);

            // booted out of map, resume editing
            if Vars::world().is_invalid_map() && playtest {
                let current = Core::scene().get_dialog();
                let editor = Vars::ui().editor.borrow().clone();
                if let Some(editor) = editor {
                    editor.resume_after_playtest(&map);
                }
                if let Some(current) = current {
                    let weak = Rc::downgrade(&current);
                    current.update(Rc::new(move || {
                        if let Some(d) = weak.upgrade() {
                            d.to_front();
                        }
                    }));
                }
            }
        });
    }

    /// `forcePlaceAll()`
    fn force_place_all(&self) {
        // force set buildings when a save is done or map is hosted, to prevent desyncs
        let all: Vec<Rc<dyn Buildingc>> = self.to_be_placed.borrow().clone();
        for build in &all {
            self.place_land_build(build);
        }

        self.configure_placed();
        self.to_be_placed.borrow_mut().clear();
    }

    /// `configurePlaced()`
    fn configure_placed(&self) {
        let all: Vec<_> = std::mem::take(&mut *self.to_be_placed_configs.borrow_mut());
        for (build, config) in all {
            build.configure_any(config);
        }
    }

    /// `placeLandBuild(Building build)`
    fn place_land_build(&self, build: &Rc<dyn Buildingc>) {
        let b = build.clone();
        build.tile().set_block_prov(build.block(), build.team(), build.rotation(), &move || b.clone());
        build.dropped();

        crate::content::fx::Fx::core_build_block().at_rot_data(build.x(), build.y(), 0.0, Some(Rc::new(build.block()) as arc_core::rt::java::AnyObj));
        build.block().place_effect.get().at_rot(build.x(), build.y(), build.block().size.get() as f32);
    }

    /// Automatically unlocks things with no requirements and no locked parents.
    /// `checkAutoUnlocks()`
    pub fn check_auto_unlocks(&self) {
        if Vars::net().client() {
            return;
        }

        for node in crate::content::tech_tree::TechTree::all() {
            if !node.content.unlocked() && node.parent.get().is_none_or(|p| p.content.unlocked()) && node.requirements.borrow().is_empty() && !node.objectives.borrow().iter().any(|o| !o.complete()) {
                node.content.unlock();
            }
        }
    }

    /// `playSector(Sector sector)`
    pub fn play_sector_only(&self, sector: Rc<Sector>) {
        self.play_sector(Some(sector.clone()), sector);
    }

    /// `playSector(@Nullable Sector origin, Sector sector)`
    pub fn play_sector(&self, origin: Option<Rc<Sector>>, sector: Rc<Sector>) {
        self.play_sector_reloader(origin, sector, Rc::new(WorldReloader::new()));
    }

    /// `playSector(@Nullable Sector origin, Sector sector, WorldReloader reloader)`
    fn play_sector_reloader(&self, origin: Option<Rc<Sector>>, sector: Rc<Sector>, reloader: Rc<WorldReloader>) {
        Vars::ui().load_and(move || {
            let control = Vars::control();
            if control.saves.get_current().is_some() && Vars::state().is_game() {
                control.saves.get_current().unwrap().save();
                control.saves.reset_save();
            }

            if let Some(p) = sector.preset.get() {
                crate::ctype::unlockable_content::UnlockableExt::quiet_unlock(p);
            }

            if let Some(planet_dialog) = Vars::ui().planet.borrow().as_ref() {
                planet_dialog.hide();
            }
            let slot = sector.save.borrow().clone();
            sector.planet.set_last_sector(&sector);

            let clear_save = sector.planet.clear_sector_on_lose.get() || sector.planet.campaign_rules.borrow().clear_sector_on_lose;

            if let Some(slot) = slot.filter(|_| !Vars::clear_sectors() && (!clear_save || sector.info.borrow().has_core)) {
                let had_no_core = !sector.info.borrow().has_core;
                reloader.begin();
                // pass in a sector context to make absolutely sure the correct sector is written; it may differ from what's in the meta due to remapping.
                match slot.load_context(Vars::world().make_sector_context(sector.clone())) {
                    Ok(()) => {
                        slot.set_autosave(true);
                        {
                            let state = Vars::state();
                            state.rules.sector = Some(sector.clone()).into();
                            state.rules.cloud_color = sector.planet.land_cloud_color.get();
                        }

                        // if there is no base, simulate a new game and place the right loadout at the spawn position
                        if Vars::state().rules.default_team.cores().is_empty() || had_no_core {
                            // don't carry over the spawn position and plans if the sector preset name or map size changed
                            if clear_save || sector.info.borrow().spawn_position == 0 || !sector.info.borrow().sector_data_matches(&sector) {
                                control.play_new_sector(origin.clone(), sector.clone(), reloader.clone());
                            } else {
                                let spawn_pos = sector.info.borrow().spawn_position;

                                // set spawn for sector damage to use
                                let Some(spawn) = Vars::world().tile_pos(spawn_pos) else {
                                    control.play_new_sector(origin.clone(), sector.clone(), reloader.clone());
                                    return;
                                };
                                let state = Vars::state();
                                spawn.set_block_team(sector.planet.default_core.get().expect("defaultCore"), state.rules.default_team);

                                // apply damage to simulate the sector being lost
                                SectorDamage::apply(1.0);

                                // save the plans and buildings from the previous save; they will be used to re-populate the sector
                                let previous_plans: Vec<BlockPlan> = state.rules.default_team.data().plans.borrow().iter().cloned().collect();
                                let previous_buildings: Vec<Rc<dyn Buildingc>> = state.rules.default_team.data().buildings.borrow().clone();
                                let previous_derelicts: Vec<Rc<dyn Buildingc>> = Team::derelict().data().buildings.borrow().clone();

                                Vars::logic().reset();

                                // now, load a fresh save; the old one was only used to grab previous building data
                                let mut params = WorldParams::new();
                                params.core_position_override = spawn_pos;
                                control.play_new_sector_params(origin.clone(), sector.clone(), reloader.clone(), params, Some(Box::new(move || {
                                    let state = Vars::state();
                                    let team_data = state.rules.default_team.data();

                                    // all the derelicts from the new save have to be removed.
                                    let generated: Vec<Rc<dyn Buildingc>> = Team::derelict().data().buildings.borrow().clone();
                                    for g in generated {
                                        g.tile().remove();
                                    }

                                    // retain old derelicts from the previous save.
                                    for build in &previous_derelicts {
                                        let tile = Vars::world().tile(build.tile_x(), build.tile_y());
                                        if let Some(tile) = tile {
                                            if tile.build().is_none() && Build::valid_place_full(build.block(), Team::derelict(), build.tile_x(), build.tile_y(), build.rotation(), false, false) {
                                                let b = build.clone();
                                                tile.set_block_prov(build.block(), Team::derelict(), build.rotation(), &move || b.clone());
                                            }
                                        }
                                    }

                                    // all the derelict power graphs are invalid
                                    for build in &previous_buildings {
                                        if let Some(power) = build.power() {
                                            power.set_graph(PowerGraph::new());
                                            power.links.clear();
                                        }
                                    }

                                    // copy over all buildings from the previous save, retaining config and health, and making them derelict
                                    for build in &previous_buildings {
                                        let tile = Vars::world().tile(build.tile_x(), build.tile_y());
                                        if let Some(tile) = tile {
                                            if tile.build().is_none() && Build::valid_place_full(build.block(), state.rules.default_team, build.tile_x(), build.tile_y(), build.rotation(), false, false) {
                                                build.add_plan_ignore(false, true);
                                                let b = build.clone();
                                                tile.set_block_prov(build.block(), state.rules.default_team, build.rotation(), &move || b.clone());
                                                build.change_team(Team::derelict());
                                                // TODO: call pickedUp too? this may screw up power networks in a major way as they refer to potentially deleted entities
                                                build.dropped();
                                            }
                                        }
                                    }

                                    for build in &previous_buildings {
                                        if build.is_valid() {
                                            build.update_proximity();
                                        }
                                    }

                                    // carry over all previous plans that don't already have the corresponding block at their position
                                    for plan in previous_plans {
                                        let build = Vars::world().build(plan.x as i32, plan.y as i32);
                                        let present = build.is_some_and(|b| {
                                            std::ptr::addr_eq(b.block() as *const _, plan.block as *const _) && b.tile_x() == plan.x as i32 && b.tile_y() == plan.y as i32 && !std::ptr::eq(b.team(), state.rules.wave_team)
                                        });
                                        if !present {
                                            team_data.plans.borrow_mut().push_back(plan);
                                        }
                                    }
                                })));

                                Core::app().post(Box::new(|| {
                                    // blocks placed after WorldLoadEvent didn't queue an update, so fix that.
                                    Vars::renderer().minimap.update_all();
                                }));
                            }
                        } else {
                            Events::fire(&RulesLoadEvent { from_save: true });
                            Vars::state().set(State::playing);
                            reloader.end();
                        }
                    }
                    Err(e) => {
                        Log::err("@", &[&e]);
                        *sector.save.borrow_mut() = None;
                        Time::run_task(10.0, || Vars::ui().show_error_message("@save.corrupted"));
                        slot.delete();
                        control.play_sector(origin.clone(), sector.clone());
                    }
                }
                if let Some(planet_dialog) = Vars::ui().planet.borrow().as_ref() {
                    planet_dialog.hide();
                }
            } else {
                control.play_new_sector(origin.clone(), sector.clone(), reloader.clone());
            }
        });
    }

    /// `playNewSector(@Nullable Sector origin, Sector sector, WorldReloader reloader)`
    pub fn play_new_sector(&self, origin: Option<Rc<Sector>>, sector: Rc<Sector>, reloader: Rc<WorldReloader>) {
        self.play_new_sector_params(origin, sector, reloader, WorldParams::new(), None);
    }

    /// `playNewSector(@Nullable Sector origin, Sector sector, WorldReloader reloader, WorldParams params, @Nullable Runnable beforePlay)`
    pub fn play_new_sector_params(&self, origin: Option<Rc<Sector>>, sector: Rc<Sector>, reloader: Rc<WorldReloader>, params: WorldParams, before_play: Option<Box<dyn FnOnce()>>) {
        reloader.begin();
        Vars::world().load_sector_params(&sector, &params);
        Vars::state().rules.sector = Some(sector.clone()).into();
        {
            let mut info = sector.info.borrow_mut();
            info.origin = origin.clone();
            info.destination = origin;
            info.attempts += 1;
        }

        if let Some(b) = before_play {
            b();
        }

        Events::fire(&RulesLoadEvent { from_save: false });
        Vars::logic().play();
        Vars::control().saves.save_sector(&sector);
        Events::fire(&SectorLaunchEvent { sector: sector.clone() });
        Events::fire_enum(Trigger::newGame);
        reloader.end();
        Vars::state().set(State::playing);
    }

    /// `isHighScore()`
    pub fn is_high_score(&self) -> bool {
        self.hiscore.get()
    }

    /// `dispose()`
    pub fn dispose(&self) {
        use arc_core::audio::audio_source::AudioSource;
        // try to save when exiting
        if let Some(cur) = self.saves.get_current() {
            let state = Vars::state();
            if cur.is_autosave() && !Vars::net().client() && !state.is_menu() && !state.game_over {
                crate::io::save_io::SaveIO::save(&cur.file.borrow());
                Core::settings().force_save();
                arc_core::util::log::Log::info("Saved on exit.", &[]);
            }
        }

        let mut all = arc_core::struct_::seq::Seq::new();
        Core::assets().get_all(arc_core::assets::asset_descriptor::AssetType::of::<std::sync::Arc<arc_core::audio::music::Music>>(), &mut all);
        for a in all.iter() {
            if let Ok(m) = a.clone().downcast::<std::sync::Arc<arc_core::audio::music::Music>>() {
                m.stop();
            }
        }

        Vars::net().dispose();
    }

    /// `pause()`
    pub fn pause(&self) {
        let state = Vars::state();
        if Core::settings().get_bool_or("backgroundpause", true) && !Vars::net().active() && !state.rules.pause_disabled {
            self.background_paused.set(true);
            self.was_paused.set(state.is(State::paused));
            if state.is(State::playing) {
                state.set(State::paused);
            }
        }
    }

    /// `resume()`
    pub fn resume(&self) {
        let state = Vars::state();
        if state.is(State::paused) && !self.was_paused.get() && Core::settings().get_bool_or("backgroundpause", true) && !Vars::net().active() && !state.rules.pause_disabled {
            state.set(State::playing);
        }
        self.background_paused.set(false);
    }

    /// `init()`
    pub fn init(&self) {
        Vars::platform().update_rpc();

        // display UI scale changed dialog
        if Core::settings().get_bool_or("uiscalechanged", false) {
            arc_core::rt::main_post::post(|| arc_core::rt::main_post::post(Self::show_scale_changed));
        }
    }

    /// The `uiscalechanged` dialog of `init()`: the scale is reset when nobody confirms it.
    fn show_scale_changed() {
        let dialog = crate::ui::dialogs::base_dialog::BaseDialog::new("@confirm");
        dialog.set_fill_parent(true);

        let countdown = Cell::new(60.0f32 * 11.0);
        let weak = Rc::downgrade(&dialog);
        let exit: Rc<dyn Fn()> = Rc::new(move || {
            Core::settings().put("uiscale", 100);
            Core::settings().put("uiscalechanged", false);
            if let Some(d) = weak.upgrade() {
                d.hide();
            }
            Core::app().exit();
        });

        let exit2 = exit.clone();
        dialog
            .cont
            .label(Rc::new(move || {
                if countdown.get() <= 0.0 {
                    exit2();
                }
                countdown.set(countdown.get() - Time::get().delta);
                Core::bundle().format("uiscale.reset", &[arc_core::rt::message_format::FmtArg::from((countdown.get() / 60.0) as i32)])
            }))
            .pad(10.0)
            .expand()
            .center();

        dialog.buttons.defaults().size_wh(200.0, 60.0);
        dialog.buttons.button("@uiscale.cancel", Some(exit));

        let weak = Rc::downgrade(&dialog);
        dialog.buttons.button(
            "@ok",
            Some(Rc::new(move || {
                Core::settings().put("uiscalechanged", false);
                if let Some(d) = weak.upgrade() {
                    d.hide();
                }
            })),
        );

        dialog.show();
    }

    /// `update()`
    pub fn update(&self) {
        // this happens on Android and nobody knows why
        if !Core::has_assets() {
            return;
        }

        self.saves.update();

        // update and load any requested assets
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Core::assets().update();
        }));

        let input = self.input();
        (input.vt.get().update_state)(&input);

        self.sound.update();

        if Core::input().key_tap_bind(&Binding::fullscreen()) {
            let full = Core::settings().get_bool("fullscreen");
            Core::graphics().set_fullscreen(!full);
            Core::settings().put("fullscreen", !full);
        }

        let player = Vars::player();
        if player.x().is_nan() || player.y().is_nan() {
            player.set_x(0.0);
            player.set_y(0.0);
            if !player.dead() {
                if let Some(u) = player.unit() {
                    u.kill();
                }
            }
        }
        let camera = Core::camera();
        if camera.position.x.is_nan() {
            camera.position.x = Vars::world().unit_width() as f32 / 2.0;
        }
        if camera.position.y.is_nan() {
            camera.position.y = Vars::world().unit_height() as f32 / 2.0;
        }

        if !Core::scene().has_keyboard() && Core::input().key_tap_bind(&Binding::performance_metrics()) {
            Core::settings().toggle("showperformance");
        }

        let state = Vars::state();
        if state.is_game() {
            (input.vt.get().update)(&input);
            input.update_select_quadtree();
            if !state.is_paused() {
                self.indicators.borrow_mut().update();
            }

            // auto-update rpc every 5 seconds
            if self.timer.borrow_mut().get_id(0, 60.0 * 5.0) {
                Vars::platform().update_rpc();
            }

            // unlock core items
            if !Vars::net().client() && state.is_campaign() {
                if let Some(core) = state.rules.default_team.core() {
                    if let Some(items) = core.items().as_ref() {
                        let mut all: Vec<&'static crate::type_::item::Item> = Vec::new();
                        items.each(|i, _| all.push(i));
                        for i in all {
                            crate::ctype::unlockable_content::UnlockableExt::unlock(i);
                        }
                    }
                }
            }

            if self.background_paused.get() && Core::settings().get_bool("backgroundpause") && !Vars::net().active() && !state.rules.pause_disabled {
                state.set(State::paused);
            }

            let renderer = Vars::renderer();
            // cannot launch while paused
            if state.is_paused() && renderer.is_cutscene() {
                state.set(State::playing);
            }

            if !Vars::net().client()
                && Core::input().key_tap_bind(&Binding::pause())
                && !(state.is_campaign() && state.after_game_over)
                && !renderer.is_cutscene()
                && !Core::scene().has_dialog()
                && !Core::scene().has_keyboard()
                && !Vars::ui().restart.borrow().as_ref().is_some_and(|r| r.is_shown())
                && (state.is(State::paused) || state.is(State::playing))
            {
                if state.rules.pause_disabled {
                    if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
                        h.show_pause_disabled();
                    }
                } else {
                    state.set(if state.is_paused() { State::playing } else { State::paused });
                }
            }

            if state.is_campaign() && state.after_game_over {
                state.set(State::paused);
            }

            let menu_pressed = if Vars::mobile() { Core::input().key_tap(arc_core::input::key_code::KeyCode::back) } else { Core::input().key_tap_bind(&Binding::menu()) };
            let minimap_shown = Vars::ui().minimapfrag.borrow().as_ref().is_some_and(|m| m.shown());
            if menu_pressed && !Vars::ui().restart.borrow().as_ref().is_some_and(|r| r.is_shown()) && !minimap_shown {
                let chat = Vars::ui().chatfrag.borrow().clone();
                if chat.as_ref().is_some_and(|c| c.shown()) {
                    chat.unwrap().hide();
                } else {
                    let paused = Vars::ui().paused.borrow().clone();
                    if let Some(p) = paused {
                        if !p.is_shown() && !Core::scene().has_dialog() {
                            p.show();
                            if !Vars::net().active() && !state.rules.pause_disabled {
                                state.set(State::paused);
                            }
                        }
                    }
                }
            }

            if !Vars::mobile() && Core::input().key_tap_bind(&Binding::screenshot()) && !Core::scene().has_field() && !Core::scene().has_keyboard() {
                Vars::renderer().take_map_screenshot();
            }
        } else {
            // this runs in the menu
            if !state.is_paused() {
                Time::update();
            }

            let scene = Core::scene();
            let root = scene.root();
            let last_is_dialog = root.as_group().is_some_and(|g| g.get_children().peek().find_class::<arc_core::scene::ui::dialog::Dialog>().is_some());
            let nonempty = root.as_group().is_some_and(|g| g.get_children().size() > 0);
            if !scene.has_dialog() && nonempty && !last_is_dialog && Core::input().key_tap(arc_core::input::key_code::KeyCode::back) {
                Vars::platform().hide();
            }
        }
    }
}

/// `Position.dst(Position)`
#[allow(non_snake_case)]
fn Posc_dst(a: &dyn Buildingc, b: &dyn Buildingc) -> f32 {
    arc_core::math::mathf::Mathf::dst(a.x(), a.y(), b.x(), b.y())
}

/// `ui.editor.isShown()`
pub(crate) fn editor_shown() -> bool {
    Vars::ui().editor.borrow().as_ref().is_some_and(|e| e.is_shown())
}
