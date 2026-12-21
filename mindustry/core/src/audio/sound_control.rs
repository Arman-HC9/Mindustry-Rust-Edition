// port of: Mindustry-160.8/core/src/mindustry/audio/SoundControl.java

//! Port notes: Java runs the ambient sources on a daemon `AudioThread` at 20 fps and reads its output in `updateLoops`; the sources
//! hold buildings (not `Send`), so the port runs the same `doLoop` on the main thread, at most 20 times a second.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use arc_core::assets::asset_descriptor::AssetType;
use arc_core::audio::audio_bus::AudioBus;
use arc_core::audio::audio_source::AudioSource;
use arc_core::audio::filters::{paramWet, BiquadFilter};
use arc_core::audio::music::Music;
use arc_core::audio::sound::Sound;
use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::math::geom::position::Position;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::seq::Seq;
use arc_core::util::interval::Interval;
use arc_core::util::time::Time;

use crate::audio::ambient_source::AmbientSource;
use crate::audio::music_container::MusicContainer;
use crate::core::file_tree::FileTree;
use crate::game::event_type::{ClientLoadEvent, MusicRegisterEvent, ResetEvent, WaveEvent};
use crate::gen_::{Musics, Sounds};
use crate::type_::planet::Planet;
use crate::vars::Vars;

/// `SoundControl.SoundData`
#[derive(Clone, Default)]
pub struct SoundData {
    volume: f32,
    pitch: f32,
    total: f32,
    sum_x: f32,
    sum_y: f32,
    sound_id: i32,
    cur_volume: f32,
    total_volume: f32,
    sound: Option<Arc<Sound>>,
}

fn same_sound(a: &Arc<Sound>, b: &Arc<Sound>) -> bool {
    Arc::ptr_eq(a, b)
}

fn data_for<'a>(sounds: &'a mut Vec<(Arc<Sound>, SoundData)>, sound: &Arc<Sound>) -> &'a mut SoundData {
    if let Some(i) = sounds.iter().position(|(s, _)| same_sound(s, sound)) {
        return &mut sounds[i].1;
    }
    sounds.push((sound.clone(), SoundData::default()));
    &mut sounds.last_mut().unwrap().1
}

/// `SoundControl.loop(SoundData data, Sound sound, Position pos, float volume, float pitch)`
fn loop_data(data: &mut SoundData, sound: &Arc<Sound>, pos: &dyn Position, volume: f32, pitch: f32) {
    let base_vol = sound.calc_falloff(pos.get_x(), pos.get_y());
    let vol = base_vol * volume;

    data.volume += vol;
    data.pitch += pitch * vol;
    data.volume = Mathf::clamp(data.volume, 0.0, 1.0);
    data.total += base_vol;
    data.total_volume += vol;
    data.sum_x += pos.get_x() * base_vol;
    data.sum_y += pos.get_y() * base_vol;
}

/// `SoundControl`
pub struct SoundControl {
    pub fin_time: Cell<f32>,
    pub fout_time: Cell<f32>,
    pub music_interval: Cell<f32>,
    pub music_chance: Cell<f32>,
    pub music_wave_chance: Cell<f32>,

    /// normal, ambient music, plays at any time
    pub ambient_music: RefCell<Vec<Arc<Music>>>,
    /// darker music, used in times of conflict
    pub dark_music: RefCell<Vec<Arc<Music>>>,
    /// music used explicitly after boss spawns
    pub boss_music: RefCell<Vec<Arc<Music>>>,

    pub ui_bus: Arc<AudioBus>,

    last_random_played: RefCell<Option<Arc<Music>>>,
    timer: RefCell<Interval>,
    last_played: Cell<i64>,
    current: RefCell<Option<Arc<Music>>>,
    fade: Cell<f32>,
    silenced: Cell<bool>,
    keep_silent: Cell<bool>,

    ambient_sources: RefCell<Vec<Rc<dyn AmbientSource>>>,
    ambient_sounds: RefCell<Vec<(Arc<Sound>, SoundData)>>,
    ambient_output: RefCell<Vec<SoundData>>,
    last_ambient_update: Cell<i64>,

    was_playing: Cell<bool>,
    /// `null` without an audio backend (the natives of `BiquadFilter` are not available)
    filter: Option<BiquadFilter>,

    sounds: RefCell<Vec<(Arc<Sound>, SoundData)>>,
}

impl SoundControl {
    /// `new SoundControl()`
    pub fn new() -> Rc<SoundControl> {
        let filter = if Core::audio().initialized() {
            let f = BiquadFilter::new();
            f.set(0, 500.0, 1.0);
            Some(f)
        } else {
            None
        };
        let this = Rc::new(SoundControl {
            fin_time: Cell::new(120.0),
            fout_time: Cell::new(120.0),
            music_interval: Cell::new(3.0 * arc_core::util::time::toMinutes),
            music_chance: Cell::new(0.8),
            music_wave_chance: Cell::new(0.46),
            ambient_music: RefCell::new(Vec::new()),
            dark_music: RefCell::new(Vec::new()),
            boss_music: RefCell::new(Vec::new()),
            ui_bus: Arc::new(AudioBus::new()),
            last_random_played: RefCell::new(None),
            timer: RefCell::new(Interval::with_capacity(4)),
            last_played: Cell::new(0),
            current: RefCell::new(None),
            fade: Cell::new(0.0),
            silenced: Cell::new(false),
            keep_silent: Cell::new(false),
            ambient_sources: RefCell::new(Vec::new()),
            ambient_sounds: RefCell::new(Vec::new()),
            ambient_output: RefCell::new(Vec::new()),
            last_ambient_update: Cell::new(0),
            was_playing: Cell::new(false),
            filter,
            sounds: RefCell::new(Vec::new()),
        });

        let w = Rc::downgrade(&this);
        Events::on(move |_: &ClientLoadEvent| {
            if let Some(s) = w.upgrade() {
                s.reload();
            }
        });

        // only run music 10 seconds after a wave spawns
        let w = Rc::downgrade(&this);
        Events::on(move |_: &WaveEvent| {
            let w = w.clone();
            Time::run(Mathf::random_range(8.0, 15.0) * 60.0, move || {
                let Some(s) = w.upgrade() else { return };
                let state = Vars::state();
                if state.rules.disable_music {
                    return;
                }

                let wave = state.wave;
                let boss = state.rules.spawns.iter().any(|group| {
                    let mut g = group.clone();
                    g.get_spawned(wave - 2) > 0 && g.effect.is_some_and(|e| std::ptr::eq(e, crate::content::status_effects::StatusEffects::boss()))
                });

                if boss {
                    let list = s.get_boss_music();
                    let last = s.last_random_played.borrow().clone();
                    s.play_once(Self::random_exclude(&list, last.as_ref()));
                } else if Mathf::chance(s.music_wave_chance.get() as f64) {
                    s.play_random();
                }
            });
        });

        this.setup_filters();

        let w = Rc::downgrade(&this);
        Events::on(move |_: &ResetEvent| {
            let Some(s) = w.upgrade() else { return };
            s.last_played.set(Time::millis());

            // stop all in-game voices
            Core::audio().sound_bus().stop();
            Core::audio().sound_bus().play();

            s.ambient_sources.borrow_mut().clear();
            s.ambient_sounds.borrow_mut().clear();
            s.ambient_output.borrow_mut().clear();
        });

        this
    }

    /// `Seq.random(T exclude)` over a list of music tracks (identity comparison)
    fn random_exclude(list: &[Arc<Music>], exclude: Option<&Arc<Music>>) -> Option<Arc<Music>> {
        let Some(exclude) = exclude else {
            return if list.is_empty() { None } else { Some(list[Mathf::random_int(list.len() as i32 - 1) as usize].clone()) };
        };
        if list.is_empty() {
            return None;
        }
        if list.len() == 1 {
            return Some(list[0].clone());
        }
        let Some(eidx) = list.iter().position(|m| Arc::ptr_eq(m, exclude)) else {
            return Some(list[Mathf::random_int(list.len() as i32 - 1) as usize].clone());
        };
        let mut index = Mathf::random_int_range(0, list.len() as i32 - 2);
        if index >= eidx as i32 {
            index += 1;
        }
        Some(list[index as usize].clone())
    }

    fn setup_filters(&self) {
        let Some(filter) = &self.filter else { return };
        Core::audio().sound_bus().set_filter_index(0, Some(filter));
        Core::audio().sound_bus().set_filter_param(0, paramWet, 0.0);
    }

    fn reload(&self) {
        *self.current.borrow_mut() = None;
        self.fade.set(0.0);
        *self.ambient_music.borrow_mut() = vec![Musics::game1(), Musics::game3(), Musics::game6(), Musics::game8(), Musics::game9(), Musics::fine()];
        *self.dark_music.borrow_mut() = vec![Musics::game2(), Musics::game5(), Musics::game7(), Musics::game4()];
        *self.boss_music.borrow_mut() = vec![Musics::boss1(), Musics::boss2(), Musics::game2(), Musics::game5()];

        // setup UI bus for all sounds that are in the UI folder
        let mut all = arc_core::struct_::seq::Seq::new();
        Core::assets().get_all(AssetType::of::<Arc<Sound>>(), &mut all);
        for asset in all.iter() {
            let Some(file) = Core::assets().get_asset_file_name(asset) else { continue };
            let file = arc_core::files::fi::Fi::get(&file);
            if file.parent().name() == "ui" {
                if let Ok(sound) = asset.clone().downcast::<Arc<Sound>>() {
                    sound.set_bus(Some(self.ui_bus.clone()));
                }
            }
        }

        Events::fire(&MusicRegisterEvent);
    }

    /// `stop()`
    pub fn stop(&self) {
        self.silenced.set(true);
        if let Some(c) = self.current.borrow_mut().take() {
            c.stop();
            self.fade.set(0.0);
        }
    }

    /// Update and play the right music track.
    /// `update()`
    pub fn update(&self) {
        let state = Vars::state();
        let paused = state.is_game() && Core::scene().has_dialog();
        let playing = state.is_game();

        // check if current track is finished
        let finished = self.current.borrow().as_ref().is_some_and(|c| !c.is_playing());
        if finished {
            *self.current.borrow_mut() = None;
            self.fade.set(0.0);
        }

        // fade the lowpass filter in/out, poll every 30 ticks just in case performance is an issue
        if self.timer.borrow_mut().get_id(1, 30.0) {
            Core::audio().sound_bus().fade_filter_param(0, paramWet, if paused { 1.0 } else { 0.0 }, 0.4);
        }

        // play/stop ordinary effects
        if playing != self.was_playing.get() {
            self.was_playing.set(playing);

            if playing {
                Core::audio().sound_bus().play();
                self.setup_filters();
            } else {
                // stopping a single audio bus stops everything else, yay!
                Core::audio().sound_bus().stop();
                // play music bus again, as it was stopped above
                Core::audio().music_bus().play();

                Core::audio().sound_bus().play();
            }
        }

        Core::audio().set_paused(Core::audio().sound_bus().id(), state.is_paused());

        if self.keep_silent.get() {
            self.keep_silent.set(false);
            self.stop();
        } else if state.is_menu() {
            self.silenced.set(false);
            let ui = Vars::ui();
            let planet = ui.planet.borrow().clone().filter(|p| p.base.dialog.is_shown());
            let editor = ui.editor.borrow().clone().is_some_and(|e| e.is_shown());
            if let Some(planet) = planet {
                let music = planet.state.borrow().planet.launch_music.borrow().clone();
                self.play(Some(music));
            } else if editor {
                self.play(Some(Musics::editor()));
            } else {
                self.play(Some(Musics::menu()));
            }
        } else if state.rules.editor {
            self.silenced.set(false);
            self.play(Some(Musics::editor()));
        } else {
            // this just fades out the last track to make way for ingame music
            self.silence();

            if !state.rules.disable_music {
                if self.always_play_music() {
                    if self.current.borrow().is_none() {
                        self.play_random();
                    }
                } else if Time::time_since_millis(self.last_played.get()) as f32 > 1000.0 * self.music_interval.get() / 60.0 {
                    // chance to play it per interval
                    if Mathf::chance(self.music_chance.get() as f64) {
                        self.last_played.set(Time::millis());
                        self.play_random();
                    }
                }
            }
        }

        self.update_loops();
    }

    /// `keepSilent()`
    pub fn keep_silent(&self) {
        self.keep_silent.set(true);
    }

    /// `playMusic(Music music, boolean interrupt)`
    pub fn play_music(&self, music: Option<Arc<Music>>, interrupt: bool) {
        if interrupt {
            if let Some(c) = self.current.borrow_mut().take() {
                c.stop();
            }
        }
        self.play_once(music.clone());
        let same = match (&*self.current.borrow(), &music) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same {
            self.silenced.set(true); // music played successfully, don't fade it out
        }
    }

    /// `isPlaying()`
    pub fn is_playing(&self) -> bool {
        self.current.borrow().as_ref().is_some_and(|c| c.is_playing())
    }

    /// `getCurrent()`
    pub fn get_current(&self) -> Option<Arc<Music>> {
        self.current.borrow().clone()
    }

    /// Plays a random track.
    /// `playRandom()`
    pub fn play_random(&self) {
        let last = self.last_random_played.borrow().clone();
        if Vars::state().boss().is_some() {
            self.play_once(Self::random_exclude(&self.get_boss_music(), last.as_ref()));
        } else if self.is_dark() {
            self.play_once(Self::random_exclude(&self.get_dark_music(), last.as_ref()));
        } else {
            self.play_once(Self::random_exclude(&self.get_ambient_music(), last.as_ref()));
        }
    }

    fn always_play_music(&self) -> bool {
        let state = Vars::state();
        state.rules.always_play_music || Core::settings().get_bool("alwaysmusic") || state.get_planet().is_some_and(|p| p.always_play_music.get())
    }

    /// The music of the rules if they override it, else that of the planet if it does, else `default`.
    fn overridden(rules: &Option<Seq<MusicContainer>>, planet: fn(&Planet) -> &RefCell<Option<Vec<Arc<Music>>>>, default: &RefCell<Vec<Arc<Music>>>) -> Vec<Arc<Music>> {
        if let Some(music) = rules {
            return music.iter().filter_map(|m| m.get()).collect();
        }
        Vars::state().get_planet().and_then(|p| planet(p).borrow().clone()).unwrap_or_else(|| default.borrow().clone())
    }

    fn get_boss_music(&self) -> Vec<Arc<Music>> {
        Self::overridden(&Vars::state().rules.dark_music, |p| &p.dark_music, &self.boss_music)
    }

    fn get_ambient_music(&self) -> Vec<Arc<Music>> {
        Self::overridden(&Vars::state().rules.ambient_music, |p| &p.ambient_music, &self.ambient_music)
    }

    fn get_dark_music(&self) -> Vec<Arc<Music>> {
        Self::overridden(&Vars::state().rules.dark_music, |p| &p.dark_music, &self.dark_music)
    }

    /// Whether to play dark music.
    /// `isDark()`
    fn is_dark(&self) -> bool {
        let player = Vars::player();
        let state = Vars::state();
        let data = player.team().data();
        if data.has_core() && data.core().is_some_and(|c| c.healthf() < 0.85) {
            // core damaged -> dark
            return true;
        }

        // it may be dark based on wave
        if Mathf::chance((((((state.wave as f32 - 17.0) / 19.0) as f64).log10() + 1.0) as f32 / 4.0) as f64) {
            return true;
        }

        // dark based on enemies
        Mathf::chance((state.enemies as f32 / 70.0 + 0.1) as f64)
    }

    fn volume_multiplier(&self) -> f32 {
        Core::settings().get_int("musicvol") as f32 / 100.0 * Mathf::clamp01(Vars::state().rules.music_volume)
    }

    /// Plays and fades in a music track. This must be called every frame.
    /// If something is already playing, fades out that track and fades in this new music.
    /// `play(Music music)`
    fn play(&self, music: Option<Arc<Music>>) {
        if !self.should_play() {
            if let Some(c) = self.current.borrow().as_ref() {
                c.set_volume(0.0);
            }

            self.fade.set(0.0);
            return;
        }

        // update volume of current track
        if let Some(c) = self.current.borrow().as_ref() {
            c.set_volume(self.fade.get() * self.volume_multiplier());
        }

        // do not update once the track has faded out completely, just stop
        if self.silenced.get() {
            return;
        }

        let cur = self.current.borrow().clone();
        let same = match (&cur, &music) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        if let (None, Some(m)) = (&cur, music.clone()) {
            // begin playing in a new track
            m.set_looping(true);
            self.fade.set(0.0);
            m.set_volume(0.0);
            m.play();
            *self.current.borrow_mut() = Some(m);
            self.silenced.set(false);
        } else if same {
            // fade in the playing track
            self.fade.set(Mathf::clamp01(self.fade.get() + Time::get().delta / self.fin_time.get()));
        } else if let Some(c) = cur {
            // fade out the current track
            self.fade.set(Mathf::clamp01(self.fade.get() - Time::get().delta / self.fout_time.get()));

            if self.fade.get() <= 0.01 {
                // stop current track when it hits 0 volume
                c.stop();
                *self.current.borrow_mut() = None;
                self.silenced.set(true);
                if let Some(m) = music {
                    // play newly scheduled track
                    self.fade.set(0.0);
                    m.set_volume(0.0);
                    m.set_looping(true);
                    m.play();
                    *self.current.borrow_mut() = Some(m);
                    self.silenced.set(false);
                }
            }
        }
    }

    /// Plays a music track once and only once. If something is already playing, does nothing.
    /// `playOnce(Music music)`
    fn play_once(&self, music: Option<Arc<Music>>) {
        let Some(music) = music else { return };
        if self.current.borrow().is_some() || !self.should_play() {
            return; // do not interrupt already-playing tracks
        }

        // save last random track played to prevent duplicates
        *self.last_random_played.borrow_mut() = Some(music.clone());

        // set fade to 1 and play it, stopping the current when it's done
        self.fade.set(1.0);
        music.set_volume(self.volume_multiplier());
        music.set_looping(false);
        music.play();
        *self.current.borrow_mut() = Some(music);
    }

    fn should_play(&self) -> bool {
        Core::settings().get_int("musicvol") > 0
    }

    /// Fades out the current track, unless it has already been silenced.
    /// `silence()`
    fn silence(&self) {
        self.play(None);
    }

    /// `findMusic(String name)`
    pub fn find_music(name: Option<&str>) -> Option<Arc<Music>> {
        let name = name?;
        let t = AssetType::of::<Arc<Music>>();
        for candidate in [name.to_string(), format!("{name}.ogg"), format!("{name}.mp3"), format!("music/{name}.ogg"), format!("music/{name}.mp3")] {
            if let Some(a) = Core::assets().get_or_null(&candidate, t) {
                if let Ok(m) = a.downcast::<Arc<Music>>() {
                    return Some((*m).clone());
                }
            }
        }
        if !Vars::mods().ordered_mods().is_empty() {
            // try loading a modded file
            FileTree::get_audio_path(&format!("music/{name}"))?;
            return Some(Vars::tree().load_music(name));
        }
        None
    }

    // loop system

    /// `loop(Sound sound, float volume)`
    pub fn loop_(&self, sound: &Arc<Sound>, volume: f32) {
        if Vars::headless() {
            return;
        }

        let cam = Core::camera().position;
        self.loop_pos(sound, &cam, volume);
    }

    /// `loop(Sound sound, Position pos, float volume)`
    pub fn loop_pos(&self, sound: &Arc<Sound>, pos: &dyn Position, volume: f32) {
        self.loop_pos_pitch(sound, pos, volume, 1.0);
    }

    /// `loop(Sound sound, Position pos, float volume, float pitch)`
    pub fn loop_pos_pitch(&self, sound: &Arc<Sound>, pos: &dyn Position, volume: f32, pitch: f32) {
        if Vars::headless() || Arc::ptr_eq(sound, &Sounds::none()) || volume <= 0.00001 {
            return;
        }

        loop_data(data_for(&mut self.sounds.borrow_mut(), sound), sound, pos, volume, pitch);
    }

    /// `addAmbientSource(AmbientSource source)`
    pub fn add_ambient_source(&self, source: Rc<dyn AmbientSource>) {
        if Vars::headless() {
            return;
        }
        self.ambient_sources.borrow_mut().push(source);
    }

    /// `AudioThread.doLoop()`, run on the main thread at most 20 times a second.
    fn do_ambient_loop(&self) {
        let mut sounds = self.ambient_sounds.borrow_mut();
        let mut local_data: Vec<SoundData> = Vec::new();

        let mut sources = self.ambient_sources.borrow_mut();
        let mut i = 0;
        while i < sources.len() {
            let item = sources[i].clone();
            if item.is_valid() {
                if item.should_ambient_sound() {
                    let volume = item.get_ambient_volume();
                    if volume > 0.00001 {
                        let sound = item.get_ambient_sound();
                        let data = data_for(&mut sounds, &sound);
                        data.sound = Some(sound.clone());

                        let silent = data.volume == 0.0;

                        loop_data(data, &sound, &*item, volume, 1.0);

                        if silent && data.volume > 0.0 {
                            local_data.push(data.clone());
                        }
                    }
                }
                i += 1;
            } else {
                sources.swap_remove(i); // unordered swap
            }
        }

        // copy built-up data to output buffer
        *self.ambient_output.borrow_mut() = local_data;

        // reset data for next iteration
        for (_, data) in sounds.iter_mut() {
            data.pitch = 0.0;
            data.volume = 0.0;
            data.total = 0.0;
            data.total_volume = 0.0;
            data.sum_x = 0.0;
            data.sum_y = 0.0;
        }
    }

    fn update_loops(&self) {
        let state = Vars::state();
        // clear loops when in menu
        if !state.is_game() {
            self.sounds.borrow_mut().clear();
            return;
        }

        if state.is_paused() {
            return;
        }

        if state.is_playing() && Time::time_since_millis(self.last_ambient_update.get()) >= 50 {
            self.last_ambient_update.set(Time::millis());
            self.do_ambient_loop();
        }

        let avol = Core::settings().get_int_or("ambientvol", 100) as f32 / 100.0;

        for (sound, data) in self.sounds.borrow_mut().iter_mut() {
            data.cur_volume = Mathf::lerp_delta(data.cur_volume, data.volume * avol, 0.11);

            let play = data.cur_volume > 0.01;
            let pan = if Mathf::zero_tol(data.total, 0.0001) { 0.0 } else { sound.calc_pan(data.sum_x / data.total, data.sum_y / data.total) };
            let pitch = if Mathf::zero_tol(data.total_volume, 0.0001) { 1.0 } else { data.pitch / data.total_volume };
            if data.sound_id <= 0 || !Core::audio().is_playing(data.sound_id) {
                if play {
                    data.sound_id = sound.loop_pan(data.cur_volume, pitch, pan);
                    Core::audio().protect(data.sound_id, true);
                }
            } else {
                if data.cur_volume <= 0.001 {
                    Core::audio().stop(&**sound);
                    data.sound_id = -1;
                    continue;
                }
                Core::audio().set(data.sound_id, pan, data.cur_volume);
                if !Mathf::equal_tol(pitch, 1.0, 0.001) {
                    Core::audio().set_pitch(data.sound_id, pitch);
                }
            }

            data.pitch = 0.0;
            data.volume = 0.0;
            data.total = 0.0;
            data.total_volume = 0.0;
            data.sum_x = 0.0;
            data.sum_y = 0.0;
        }

        // grab data from the ambient loop
        let local: Vec<SoundData> = self.ambient_output.borrow().clone();
        for data in local {
            let Some(sound) = data.sound.clone() else { continue };
            let mut sounds = self.sounds.borrow_mut();
            let target = data_for(&mut sounds, &sound);

            target.pitch = data.pitch;
            target.volume = data.volume;
            target.total = data.total;
            target.total_volume = data.total_volume;
            target.sum_x = data.sum_x;
            target.sum_y = data.sum_y;
        }
    }
}
