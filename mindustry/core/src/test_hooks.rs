//! The hooks of the scripted tests (no Java equivalent): environment variables that open a screen, start a map, place blocks… and write a
//! screenshot, see "Scripted gameplay tests" in CLAUDE.md. Nothing here runs without those variables. The tour of all the screens is `ui_tour`.

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::util::log::Log;

use crate::vars::Vars;

/// The frame counters of the test hooks.
#[derive(Default)]
pub struct TestHooks {
    shot_frames: i32,
    game_frame: i32,
}

impl TestHooks {
    /// the first frame of the game when the test scripts are relative to it (`ARC_INPUT_START`), 0 otherwise (`i32::MAX` before the game starts)
    fn frame_origin(&self) -> i32 {
        if std::env::var_os("ARC_INPUT_START").is_none() {
            0
        } else if self.game_frame > 0 {
            self.game_frame
        } else {
            i32::MAX / 2
        }
    }

    /// Called for each frame of the loading screen.
    pub fn loading(&mut self) {
        // test hook (no Java equivalent): `MINDUSTRY_LOAD_SHOT=<png>` writes the loading screen after 6 loading frames and exits
        if let Some(path) = std::env::var_os("MINDUSTRY_LOAD_SHOT") {
            self.shot_frames += 1;
            if self.shot_frames == 6 {
                let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                let pixels = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
                let pm = arc_core::graphics::pixmap::Pixmap::new(w, h);
                pm.pixels.as_mut_slice().copy_from_slice(&pixels);
                arc_core::graphics::pixmap_io::PixmapIO::write_png(&Fi::new(&path.to_string_lossy()), &pm);
                Core::app().exit();
            }
        }
    }

    /// Called after each frame of the game.
    pub fn frame(&mut self) {
        crate::ui_tour::frame();

        // test hook (no Java equivalent): `MINDUSTRY_SCREENSHOT=<png>` writes a frame after 300 frames and exits
        if let Some(path) = std::env::var_os("MINDUSTRY_SCREENSHOT") {
            self.shot_frames += 1;
            // `MINDUSTRY_TEST_SHOW=<custom|database|info:<block>|play:<map>>` opens a dialog / starts a map at frame 30 (to look at it in the frame)
            if self.shot_frames == 30 {
                if let Some(what) = std::env::var_os("MINDUSTRY_TEST_SHOW") {
                    let what = what.to_string_lossy().to_string();
                    match what.as_str() {
                        "settings" => Vars::ui().settings.borrow().as_ref().unwrap().show(),
                        "schematics" => Vars::ui().schematics.borrow().as_ref().unwrap().show(),
                        "loaddialog" => Vars::ui().load.borrow().as_ref().unwrap().show(),
                        "custom" => Vars::ui().custom.borrow().as_ref().unwrap().show(),
                        "planet" => {
                            let p = Vars::ui().planet.borrow().clone().unwrap();
                            p.show();
                        }
                        "groundzero" => {
                            Vars::universe().clear_loadout_info();
                            Vars::control().play_sector_only(crate::content::sector_presets::SectorPresets::ground_zero().sector());
                        }
                        w if w.starts_with("preset:") => {
                            // test hook: play a sector preset by name (e.g. `preset:onset`)
                            let p = Vars::content().get_by_name(crate::ctype::content_type::ContentType::sector, Some(&w[7..])).expect("preset");
                            let p = p.find_class::<crate::type_::sector_preset::SectorPreset>().expect("SectorPreset");
                            Vars::universe().clear_loadout_info();
                            Vars::control().play_sector_only(p.sector());
                        }
                        "mods" => Vars::ui().mods.borrow().as_ref().unwrap().show(),
                        "modbrowser" => Vars::ui().mods.borrow().as_ref().unwrap().browser.borrow().as_ref().unwrap().show(),
                        "editor" => {
                            Vars::ui().editor.borrow().as_ref().unwrap().show();
                            // test hook: pre-select the block drawn by the editor (`MINDUSTRY_TEST_DRAWBLOCK=<name>`)
                            if let Ok(name) = std::env::var("MINDUSTRY_TEST_DRAWBLOCK") {
                                if let Some(b) = Vars::content().block_by_name(&name) {
                                    Vars::editor().draw_block.set(b);
                                }
                            }
                        }
                        "editorgen" => {
                            let e = Vars::ui().editor.borrow().clone().unwrap();
                            e.show();
                            let g = e.get_generate_dialog();
                            let g2 = g.clone();
                            g.show(Rc::new(move |f| g2.apply_to_editor(f)));
                        }
                        "editorinfo" => {
                            let e = Vars::ui().editor.borrow().clone().unwrap();
                            e.show();
                            e.get_info_dialog().show();
                        }
                        "objectives" => {
                            // test hook: the objectives dialog with a few sample objectives
                            let d = crate::editor::map_objectives_dialog::MapObjectivesDialog::new();
                            let a = crate::game::map_objectives::ResearchObjective::default().into_obj();
                            let t = crate::game::map_objectives::TimerObjective::default().into_obj();
                            let f = crate::game::map_objectives::FlagObjective::default().into_obj();
                            crate::game::map_objectives::with_objective(&t, |o| o.parents_mut().push(a.clone()));
                            d.show_objectives(vec![a, t, f], std::rc::Rc::new(|_| {}));
                            std::mem::forget(d);
                        }
                        "objedit" => {
                            // test hook: the field editor of an objective (`MINDUSTRY_TEST_OBJ=quad|text|timer`)
                            use crate::game::map_objectives as mo;
                            let which = std::env::var("MINDUSTRY_TEST_OBJ").unwrap_or_default();
                            let obj = match which.as_str() {
                                "quad" => mo::QuadMarker::default().into_obj(),
                                "text" => mo::ShapeTextMarker::default().into_obj(),
                                _ => mo::TimerObjective::default().into_obj(),
                            };
                            let dialog = crate::ui::dialogs::base_dialog::BaseDialog::new("@editor.objectives");
                            let o = obj.clone();
                            dialog.cont.pane_cons(move |t| {
                                crate::editor::map_objectives_dialog::build_object(t, &crate::editor::map_objectives_dialog::type_name_of(&o), &o);
                            });
                            dialog.add_close_button();
                            dialog.show();
                        }
                        "assets" => {
                            // test hook: the map assets dialog with a sample patch and content (`MINDUSTRY_TEST_ASSETS=content|patch`)
                            use crate::mod_::data::{content_asset::ContentAsset, patch_asset::PatchAsset};
                            use crate::mod_::data_manager::DataManager;
                            let data = &Vars::state().data;
                            data.add_asset(crate::mod_::data::data_asset_type::DataAssetType::patch, DataManager::wrap(PatchAsset::new(r#"{"name":"sample","block":{"copper-wall":{"health":900}}}"#)));
                            data.add_asset(crate::mod_::data::data_asset_type::DataAssetType::content, DataManager::wrap(ContentAsset::new("test-item.json", crate::ctype::content_type::ContentType::item, r#"{"color":"ff0000"}"#)));
                            data.reload_content(false);
                            let d = crate::editor::data::map_assets_dialog::MapAssetsDialog::new();
                            d.show();
                            if std::env::var("MINDUSTRY_TEST_ASSETS").as_deref() == Ok("content") {
                                crate::editor::data::map_assets_dialog::MapAssetsDialog::change_type(&d, crate::mod_::data::data_asset_type::DataAssetType::content);
                            }
                            std::mem::forget(d);
                        }
                        "editormaps" => Vars::ui().maps.borrow().as_ref().unwrap().show(),
                        "logic" => {
                            let code = "set x 10\nop add x x 1\nprint \"hi\"\ndraw clear 0 0 0\nradar enemy any any distance turret1 1 result\njump 0 notEqual x false\nucontrol move 0 0 0 0 0\nsensor r block1 @copper\nend\n";
                            let l = Vars::ui().logic.borrow().clone().unwrap();
                            l.show(code, Vec::new(), None, false, std::rc::Rc::new(|_| {}));
                        }
                        "menubuilder" => {
                            // test hook: a MenuBuilder dialog parsed from the UI DSL
                            let dsl = "table {\n  background: black6\n  margin: 8\n  label: \"[accent]Menu builder\" { style: outlineLabel growX: true colspan: 2 }\n  row\n  field: \"name\" { id: nm hint: type growX: true }\n  slider { id: sl min: 0 max: 10 step: 1 defaultValue: 4 width: 160 }\n  row\n  check: \"flag\" { id: fl checked: true }\n  image: copper { size: 32 }\n  row\n  button: \"OK\" { clicked: ok growX: true }\n  button: \"Cancel\" { clicked: cancel growX: true }\n}";
                            let b = crate::ui::builder::ui_dsl_parser::UiDslParser::parse(dsl).0;
                            // (Menus.menuBuilder hides its dialog at once without a network connection: build into a plain dialog)
                            let d = crate::ui::dialogs::base_dialog::BaseDialog::new("DSL test");
                            crate::ui::builder::ui_tree_builder::UiTreeBuilder::build_listener(&d.cont, &b, Some(Rc::new(|r| Vars::ui().show_info(&r.to_string()))));
                            d.add_close_button();
                            d.show();
                            std::mem::forget(d);
                        }
                        "research" => Vars::ui().research.borrow().as_ref().unwrap().show(),
                        "database" => Vars::ui().database.borrow().as_ref().unwrap().show(),
                        w if w.starts_with("info:") => {
                            let b = Vars::content().get_by_name(crate::ctype::content_type::ContentType::block, Some(&w[5..])).expect("block");
                            Vars::ui().content.borrow().as_ref().unwrap().show(b.as_unlockable().expect("unlockable"));
                        }
                        w if w.starts_with("join:") => {
                            let (ip, port) = w[5..].split_once(':').map_or((&w[5..], 6567), |(i, p)| (i, p.parse().unwrap_or(6567)));
                            if Vars::player().name().trim().is_empty() {
                                Vars::player().set_name("rustclient".to_string());
                            }
                            Vars::ui().join.borrow().as_ref().unwrap().connect_to(ip, port);
                        }
                        // `slot:<save name>`: loads a save slot like the load dialog; `sector:<planet>-<id>`: plays a campaign sector
                        w if w.starts_with("slot:") => {
                            let slots = Vars::control().saves.get_save_slots();
                            let Some(slot) = slots.iter().find(|s| s.get_name() == w[5..] || s.file.borrow().name() == w[5..]).cloned() else {
                                let names: Vec<String> = slots.iter().map(|s| format!("{} ({})", s.get_name(), s.file.borrow().name())).collect();
                                panic!("no save slot '{}', available: {}", &w[5..], names.join(", "));
                            };
                            Vars::ui().load_and(move || match slot.load() {
                                Ok(()) => {
                                    Vars::state().rules.editor = false;
                                    Vars::state().rules.sector = None.into();
                                    Vars::state().set(crate::core::game_state::State::playing);
                                }
                                Err(e) => Log::err("@", &[&e]),
                            });
                        }
                        w if w.starts_with("sector:") => {
                            let (planet, id) = w[7..].split_once('-').expect("planet-id");
                            let planet = Vars::content().planets().into_iter().find(|p| p.name == planet).expect("planet");
                            let sector = planet.sectors.borrow()[id.parse::<usize>().expect("id")].clone();
                            Vars::control().play_sector_only(sector);
                        }
                        w if w.starts_with("play:") => {
                            let map = Vars::maps().by_name(&w[5..]).expect("map");
                            // (a playtest does not create a save slot: the test runs must not fill the saves directory)
                            Vars::control().play_map_playtest(map.clone(), map.rules(), true);
                        }
                        _ => {}
                    }
                }
            }
            // `ARC_INPUT_START=<file>`: touched when a game starts, so that the input script frames count from there
            if let Some(f) = std::env::var_os("ARC_INPUT_START") {
                if Vars::state().is_game() && !std::path::Path::new(&f).exists() {
                    let _ = std::fs::write(&f, "go");
                    self.game_frame = self.shot_frames;
                }
            }
            // `MINDUSTRY_TEST_SKIPLAND=1`: ends the landing cutscene and respawns the player at frame 70
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_SKIPLAND").is_some() {
                Vars::renderer().land_time.set(0.0);
                Vars::player().set_death_timer(crate::entities::comp::player_comp::PlayerComp::deathDelay);
            }
            // `MINDUSTRY_TEST_WAVE=<n>`: runs n waves at game frame 60
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 {
                if let Some(n) = std::env::var("MINDUSTRY_TEST_WAVE").ok().and_then(|f| f.parse::<i32>().ok()) {
                    for _ in 0..n {
                        Vars::logic().run_wave();
                    }
                    Log::info("@", &[&format!("[wave] wave={} enemies={} units={}", Vars::state().wave, Vars::state().enemies, crate::gen_::Groups::unit().size())]);
                }
            }
            // `MINDUSTRY_TEST_ORE=1`: prints the screen position of the closest copper ore tile of the core at game frame 50
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 120 && std::env::var_os("MINDUSTRY_TEST_ORE").is_some() {
                if let Some(core) = Vars::player().core() {
                    let mut best: Option<(f32, f32, f32)> = None;
                    let mut best_tile: Option<Rc<crate::world::tile::Tile>> = None;
                    for dx in -30..30 {
                        for dy in -30..30 {
                            if let Some(t) = Vars::world().tile(core.tile_x() + dx, core.tile_y() + dy) {
                                if crate::world::tile::Tile::drop(&t).is_some_and(|d| d.mappable.name == "copper") && t.block().is_air() {
                                    let d = ((dx * dx + dy * dy) as f32).sqrt();
                                    if best.is_none_or(|b| d < b.0) {
                                        best = Some((d, t.worldx(), t.worldy()));
                                        best_tile = Some(t.clone());
                                    }
                                }
                            }
                        }
                    }
                    if let (Some(t), Some(u)) = (best_tile.clone(), Vars::player().unit()) {
                                                    Log::info("@", &[&format!("[mine?] valid_mine={} result={:?} accepts={} floor_unmineable={} overlay_unmineable={} can_mine={} unit=({:.0},{:.0}) tile=({:.0},{:.0}) range={}", u.valid_mine(Some(&t)), u.get_mine_result(Some(&t)).map(|i| i.mappable.name.clone()), u.get_mine_result(Some(&t)).is_some_and(|i| u.accepts_item(i)), t.floor().player_unmineable.get(), t.overlay().player_unmineable.get(), Vars::control().input().can_mine(&t), u.x(), u.y(), t.worldx(), t.worldy(), u.type_().mine_range.get())]);
                    }
                    if let Some((d, wx, wy)) = best {
                        let mut v = arc_core::math::geom::vec2::Vec2::new(wx, wy);
                        Core::camera().project(&mut v);
                        Log::info("@", &[&format!("[ore] copper at dist={d:.1} screen=({:.0},{:.0})", v.x, Core::graphics().get_height() as f32 - v.y)]);
                    }
                }
            }
            // `MINDUSTRY_TEST_DEMO=1`: places a few blocks around the core and spawns enemy units at game frame 40
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_DEMO").is_some() {
                if let Some(core) = Vars::player().core() {
                    let team = Vars::player().team();
                    let (cx, cy) = (core.tile_x(), core.tile_y());
                    let place = |dx: i32, dy: i32, name: &str, rot: i32| {
                        if let (Some(t), Some(b)) = (Vars::world().tile(cx + dx, cy + dy), Vars::content().block_by_name(name)) {
                            t.set_block_rot(b, team, rot);
                        }
                    };
                    for i in 0..5 {
                        place(4 + i, 4, "conveyor", 0);
                    }
                    place(-5, 5, "duo", 0);
                    place(-5, -5, "duo", 0);
                    place(6, -4, "mechanical-drill", 0);
                    place(0, 7, "copper-wall", 0);
                    place(1, 7, "copper-wall", 0);
                    place(-8, 0, "combustion-generator", 0);
                    place(-8, 3, "power-node", 0);
                    place(8, 0, "scatter", 0);
                    place(-2, -9, "ground-factory", 0);
                    if let Some(b) = Vars::world().tile(cx - 2, cy - 9).and_then(|t| t.build()) {
                        if let Some(d) = Vars::content().get_by_name(crate::ctype::content_type::ContentType::unit, Some("dagger")) {
                            b.configure_any(Some(crate::io::type_io::JObj::Content(d)));
                        }
                    }
                    for (i, name) in ["flare", "dagger", "flare", "dagger"].iter().enumerate() {
                        if let Some(u) = Vars::content().get_by_name(crate::ctype::content_type::ContentType::unit, Some(name)).and_then(|u| u.find_class::<crate::type_::unit_type::UnitType>()) {
                            u.spawn(crate::game::team::Team::crux(), core.x() + 100.0 + 20.0 * i as f32, core.y() + 60.0);
                        }
                    }
                }
            }
            // `MINDUSTRY_TEST_LAUNCH=1`: starts the core launch (take-off) animation at game frame 60
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 && std::env::var_os("MINDUSTRY_TEST_LAUNCH").is_some() {
                if let Some(core) = Vars::player().core() {
                    Vars::renderer().show_launch(crate::world::blocks::storage::core_block::CoreLaunch::new(core.clone()));
                }
            }
            // `MINDUSTRY_TEST_MARKERS=1`: adds objective markers around the core at game frame 40
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_MARKERS").is_some() {
                use crate::game::map_objectives::*;
                if let Some(core) = Vars::player().core() {
                    let (cx, cy) = (core.x(), core.y());
                    let mut st = ShapeTextMarker { text: Some("Hello marker".to_string()), ..Default::default() };
                    st.pos.set_xy(cx - 60.0, cy + 40.0);
                    let mut pt = PointMarker::default();
                    pt.pos.set_xy(cx + 60.0, cy + 40.0);
                    let mut ln = LineMarker::default();
                    ln.pos.set_xy(cx - 40.0, cy - 40.0);
                    ln.end_pos.set_xy(cx + 40.0, cy - 60.0);
                    ln.stroke = 3.0;
                    let mut tx = TextureMarker::default();
                    tx.pos.set_xy(cx, cy + 70.0);
                    let mut v = tx.texture.clone();
                    v.value = TextureValueBox(TextureValue::Str("alpha".to_string()));
                    tx.texture = v;
                    let mut sh = ShapeMarker::default();
                    sh.pos.set_xy(cx + 60.0, cy - 40.0);
                    sh.sides = 6;
                    let only = std::env::var("MINDUSTRY_TEST_MARKERS").unwrap_or_default();
                    for (k, m) in [('s', st.into_obj()), ('p', pt.into_obj()), ('l', ln.into_obj()), ('t', tx.into_obj()), ('h', sh.into_obj())] {
                        if only != "1" && !only.contains(k) {
                            continue;
                        }
                        with_marker(&m, |mk| mk.set_world(-1));
                        Vars::state().markers.update_marker(MarkerList::World, &m, true);
                    }
                }
            }
            // `MINDUSTRY_TEST_KILLCORE=1`: kills the player's core at game frame 60
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 && std::env::var_os("MINDUSTRY_TEST_KILLCORE").is_some() {
                if let Some(core) = Vars::player().core() {
                    core.kill();
                }
            }
            // `MINDUSTRY_TEST_KILL=1`: kills the player's unit at game frame 60
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 60 && std::env::var_os("MINDUSTRY_TEST_KILL").is_some() {
                if let Some(u) = Vars::player().unit() {
                    u.kill();
                }
            }
            // `MINDUSTRY_TEST_GIVE=<n>`: adds n of every item to the core at game frame 30
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 30 {
                if let Some(n) = std::env::var("MINDUSTRY_TEST_GIVE").ok().and_then(|f| f.parse::<i32>().ok()) {
                    if let Some(core) = Vars::player().core() {
                        for item in Vars::content().items().iter() {
                            if let Some(m) = core.items().as_ref() { m.add(item, n); }
                        }
                    }
                }
            }
            // `MINDUSTRY_TEST_UNITS=<name,name,...>`: spawns player-team units in a row below the core at game frame 40
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 {
                if let Ok(names) = std::env::var("MINDUSTRY_TEST_UNITS") {
                    if let Some(core) = Vars::player().core() {
                        for (i, name) in names.split(',').enumerate() {
                            if let Some(u) = Vars::content().get_by_name(crate::ctype::content_type::ContentType::unit, Some(name)).and_then(|u| u.find_class::<crate::type_::unit_type::UnitType>()) {
                                u.spawn(Vars::player().team(), core.x() - 150.0 + 40.0 * (i % 8) as f32, core.y() - 80.0 - 40.0 * (i / 8) as f32);
                            }
                        }
                    }
                }
            }
            // `MINDUSTRY_TEST_MINING=1`: a drill on the nearest copper ore with a conveyor line to the core, at game frame 40
            if self.game_frame > 0 && self.shot_frames == self.game_frame + 40 && std::env::var_os("MINDUSTRY_TEST_MINING").is_some() {
                if let Some(core) = Vars::player().core() {
                    let team = Vars::player().team();
                    let (cx, cy) = (core.tile_x(), core.tile_y());
                    let mut best: Option<(i32, i32, i32)> = None;
                    for dx in -25..25i32 {
                        for dy in -25..25i32 {
                            let ok = (0..2).all(|i| (0..2).all(|j| Vars::world().tile(cx + dx + i, cy + dy + j).is_some_and(|t| crate::world::tile::Tile::drop(&t).is_some_and(|d| d.mappable.name == "copper") && t.block().is_air())));
                            let d = dx * dx + dy * dy;
                            if ok && dx.abs() > 3 && best.is_none_or(|b| d < b.0) {
                                best = Some((d, dx, dy));
                            }
                        }
                    }
                    if let (Some((_, dx, dy)), Some(drill), Some(conv)) = (best, Vars::content().block_by_name("mechanical-drill"), Vars::content().block_by_name("conveyor")) {
                        if let Some(t) = Vars::world().tile(cx + dx, cy + dy) {
                            t.set_block_rot(drill, team, 0);
                        }
                        // conveyor along x from the drill to the core column, then along y
                        let (mut x, y) = (cx + dx, cy + dy);
                        let step_x = if dx > 0 { -1 } else { 1 };
                        x += if dx > 0 { -1 } else { 2 };
                        while (x - cx).abs() > 2 {
                            if let Some(t) = Vars::world().tile(x, y) { t.set_block_rot(conv, team, if step_x < 0 { 2 } else { 0 }); }
                            x += step_x;
                        }
                    }
                }
            }
            // `MINDUSTRY_TEST_PROBE=<block name or ->`: selects that block at frame 80 and prints the player's state every 40 frames from frame 100
            if let Some(probe) = std::env::var_os("MINDUSTRY_TEST_PROBE") {
                let probe = probe.to_string_lossy().to_string();
                if self.shot_frames == std::env::var("MINDUSTRY_PROBE_FRAME").ok().and_then(|f| f.parse::<i32>().ok()).unwrap_or(80).saturating_add(self.frame_origin()) && probe != "-" {
                    crate::input::input_handler::InputHandler::set_block(Vars::content().block_by_name(&probe));
                }
                if self.shot_frames == 60 + self.frame_origin().min(1000000) && std::env::var_os("MINDUSTRY_TEST_UNLOCKED").is_some() {
                    let names: Vec<String> = Vars::content().blocks().into_iter().filter(|b| crate::ctype::unlockable_content::UnlockableExt::unlocked(*b)).map(|b| b.mappable.name.clone()).collect();
                    if let Some(root) = crate::content::planets::Planets::serpulo().tech_tree.get() {
                        let kids: Vec<String> = root.children.borrow().iter().map(|c| format!("{}(req={:?})", c.content.mappable.name, c.requirements.borrow().len())).collect();
                        Log::info("[tree] root=@ children=@", &[&root.content.mappable.name, &kids.join(",")]);
                    }
                    Log::info("[unlocked] @ campaign=@: @", &[&names.len(), &Vars::state().is_campaign(), &names.join(",")]);
                }
                if self.shot_frames % 20 == 0 && crate::gen_::Groups::bullet().size() > 0 {
                    for b in crate::gen_::Groups::bullet().iter().take(2) {
                        let ty = b.type_();
                        let basic = (ty as &dyn crate::ctype::content::ContentT).find_class::<crate::entities::bullet::basic_bullet_type::BasicBulletType>();
                        Log::info("@", &[&format!("[bullet] pos=({:.0},{:.0}) rot={:.0} layer={} w={:?} h={:?} front_found={:?} fin={:.2} time={:.1} lifetime={}", b.x(), b.y(), b.rotation(), ty.layer.get(), basic.map(|x| x.width.get()), basic.map(|x| x.height.get()), basic.map(|x| x.front_region.borrow().found()), b.fin(), b.time(), ty.lifetime.get())]);
                    }
                }
                if self.shot_frames >= 32 && (self.shot_frames - self.frame_origin().min(self.shot_frames)) % std::env::var("MINDUSTRY_PROBE_EVERY").ok().and_then(|v| v.parse::<i32>().ok()).unwrap_or(20) == 0 {
                    use crate::gen_::Groups;
                    let mounts: Vec<String> = Vars::player().unit().map(|u| u.mounts().iter().map(|m| { let m = m.borrow(); format!("[reload={:.1} shoot={} aim=({:.0},{:.0}) rot={:.0}]", m.reload, m.shoot, m.aim_x, m.aim_y, m.rotation) }).collect()).unwrap_or_default();
                    match Vars::player().unit() {
                        Some(u) => {
                            arc_core::util::log::Log::info("@", &[&format!(
                                "[probe {}] unit={} pos=({:.0},{:.0}) shooting={} plans={} bullets={} mine={} stack={} block={:?} input={} axis=({},{}) d={} vel=({:.2},{:.2}) mounts={}",
                                self.shot_frames,
                                u.type_().mappable.name.clone(),
                                u.x(),
                                u.y(),
                                u.is_shooting(),
                                u.plans().len(),
                                Groups::bullet().size(),
                                u.mine_tile().is_some(),
                                { let st = u.stack(); format!("{}x{}", st.item.mappable.name, st.amount) },
                                crate::input::input_handler::InputHandler::block().map(|b| b.mappable.name.clone()),
                                Vars::control().input_opt().is_some(),
                                Core::input().axis_bind(&crate::input::binding::Binding::move_x()),
                                Core::input().axis_bind(&crate::input::binding::Binding::move_y()),
                                Core::input().key_down(arc_core::input::key_code::KeyCode::d),
                                { let v = *u.vel(); v.x },
                                { let v = *u.vel(); v.y },
                                mounts.join("")
                            )]);
                        }
                        None => arc_core::util::log::Log::info("@", &[&format!("[probe {}] no unit, land={} camscale={}", self.shot_frames, Vars::renderer().land_time.get(), Vars::renderer().camerascale.get())]),
                    }
                }
            }
            // `MINDUSTRY_TEST_DUMPUI=<x>,<y>` (window coordinates from the top): prints the chain of elements under that point at the screenshot frame
            if let Some(pt) = std::env::var_os("MINDUSTRY_TEST_DUMPUI") {
                if self.shot_frames == std::env::var("MINDUSTRY_SHOT_FRAME").ok().and_then(|f| f.parse::<i32>().ok()).unwrap_or(300).saturating_add(self.frame_origin()) - 1 {
                    let pt = pt.to_string_lossy().to_string();
                    let (x, y) = pt.split_once(',').map(|(a, b)| (a.parse::<f32>().unwrap_or(0.0), b.parse::<f32>().unwrap_or(0.0))).unwrap_or((0.0, 0.0));
                    let mut v = arc_core::math::geom::vec2::Vec2::new(x, y);
                    Core::scene().screen_to_stage_coordinates(&mut v);
                    fn dump(e: &arc_core::scene::element::ElementRef, x: f32, y: f32, depth: usize) {
                        use arc_core::scene::element::ElementExt;
                        for c in e.get_children() {
                            let (cx, cy, w, h) = (c.base().x.get(), c.base().y.get(), c.get_width(), c.get_height());
                            if c.visible() && x >= cx && x <= cx + w && y >= cy && y <= cy + h {
                                eprintln!("[ui] {}{} name={} pos=({:.0},{:.0}) size=({:.0},{:.0})", " ".repeat(depth), c.vt().class_name, c.name().unwrap_or_default(), cx, cy, w, h);
                                dump(&c, x - cx, y - cy, depth + 1);
                            }
                        }
                    }
                    let root: arc_core::scene::element::ElementRef = Core::scene().root();
                    dump(&root, v.x, v.y, 0);
                }
            }
            // `MINDUSTRY_TEST_CANVAS=1` (after `play:`): places a canvas next to the core, draws on it and opens its edit dialog at frame 150
            if self.shot_frames == 150 && std::env::var_os("MINDUSTRY_TEST_CANVAS").is_some() {
                if let Some(core) = Vars::player().core() {
                    let (tx, ty) = (core.tile_x() + 6, core.tile_y());
                    if let Some(t) = Vars::world().tile(tx, ty) {
                        t.set_block_rot(crate::content::blocks::Blocks::canvas(), Vars::player().team(), 0);
                        if let Some(b) = t.build() {
                            let c = crate::world::blocks::logic::canvas_block::CanvasBuild::of(&*b);
                            for i in 0..40 {
                                c.set_pixel(i * 3 % 144, i % 8);
                            }
                            crate::ui::dialogs::canvas_edit_dialog::CanvasEditDialog::new(&b).show();
                        }
                    }
                }
            }
            // `MINDUSTRY_TEST_TILEDISPLAY=1` (after `play:`): places a 3x2 block of tileable logic displays next to the core
            if self.shot_frames == 100 && std::env::var_os("MINDUSTRY_TEST_TILEDISPLAY").is_some() {
                if let Some(core) = Vars::player().core() {
                    let (bx, by) = (core.tile_x() + 6, core.tile_y() + 6);
                    for dx in 0..3 {
                        for dy in 0..2 {
                            if let Some(t) = Vars::world().tile(bx + dx, by + dy) {
                                t.set_block_rot(crate::content::blocks::Blocks::tile_logic_display(), Vars::player().team(), 0);
                            }
                        }
                    }
                }
            }
            // `MINDUSTRY_TEST_HOVER=1` (after `play:`): shows the info panels of the core and of the player's unit at frame 200
            if self.shot_frames == 200 && std::env::var_os("MINDUSTRY_TEST_HOVER").is_some() {
                use arc_core::scene::element::ElementExt;
                let table = arc_core::scene::ui::layout::table::Table::create();
                table.set_background(Some(crate::gen_::Tex::buttonTrans()));
                table.margin(8.0);
                if let Some(core) = Vars::player().core() {
                    core.display(&table);
                }
                table.row();
                if let Some(unit) = Vars::player().unit_ref() {
                    unit.type_().display(&unit, &table);
                }
                table.row();
                if let Some(t) = Vars::world().tile(10, 10) {
                    t.display(&table);
                }
                table.pack();
                table.set_position(300.0, 300.0);
                Core::scene().add(table);
            }
            // `MINDUSTRY_TEST_SCHEM=1` (after `play:`): saves the area around the core as a schematic, shows the dialog, removes it at the end
            if self.shot_frames == 150 && std::env::var_os("MINDUSTRY_TEST_SCHEM").is_some() {
                if let Some(core) = Vars::player().core() {
                    let (cx, cy) = (core.tile().x.get() as i32, core.tile().y.get() as i32);
                    let mut sch = Vars::schematics().create(cx - 3, cy - 3, cx + 3, cy + 3);
                    sch.tags.put("name".to_string(), "rust test".to_string());
                    sch.tags.put("description".to_string(), "made by the test hook".to_string());
                    let added = Vars::schematics().add(sch);
                    Vars::ui().schematics.borrow().as_ref().unwrap().show_info(&added);
                }
            }
            if self.shot_frames == std::env::var("MINDUSTRY_SHOT_FRAME").ok().and_then(|f| f.parse::<i32>().ok()).unwrap_or(300).saturating_add(self.frame_origin()) {
                // `MINDUSTRY_TEST_PLANET=<name>`: draws that planet over the frame (3D scene check)
                if let Some(name) = std::env::var_os("MINDUSTRY_TEST_PLANET") {
                    let mut params = crate::graphics::g3d::planet_params::PlanetParams::new();
                    params.planet = Vars::content().planets().into_iter().find(|p| p.name == name.to_string_lossy()).expect("planet");
                    params.draw_ui = true;
                    arc_core::graphics::g2d::draw::Draw::flush();
                    Vars::renderer().planets().render(&mut params);
                }
                let (w, h) = (Core::graphics().get_width(), Core::graphics().get_height());
                let pixels = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, true);
                let pm = arc_core::graphics::pixmap::Pixmap::new(w, h);
                pm.pixels.as_mut_slice().copy_from_slice(&pixels);
                arc_core::graphics::pixmap_io::PixmapIO::write_png(&Fi::new(&path.to_string_lossy()), &pm);
                Log::info("Frame written: @ (@x@, backbuffer @x@)", &[&path.to_string_lossy(), &w, &h, &Core::graphics().get_back_buffer_width(), &Core::graphics().get_back_buffer_height()]);
                if std::env::var_os("MINDUSTRY_TEST_SCHEM").is_some() {
                    for s in Vars::schematics().all() {
                        if s.name() == "rust test" {
                            Vars::schematics().remove(&s);
                        }
                    }
                }
                Core::app().exit();
            }
        }
    }
}
