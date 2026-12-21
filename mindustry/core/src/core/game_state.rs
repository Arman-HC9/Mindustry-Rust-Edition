// port of: Mindustry-160.8/core/src/mindustry/core/GameState.java

use std::cell::Cell;

use arc_core::events::Events;

use crate::game::event_type::StateChangeEvent;
use crate::game::rules::Rules;
use crate::world::blocks::attributes::Attributes;

arc_core::java_enum! {
    /// `GameState.State`
    pub enum State {
        paused,
        playing,
        menu,
    }
}

/// `GameState`
pub struct GameState {
    /// Team data. Gets reset every new game.
    pub teams: crate::game::teams::Teams,
    /// Statistics of the current game (`stats`).
    pub stats: crate::game::game_stats::GameStats,
    /// Current map (`map`).
    pub map: Option<std::rc::Rc<crate::maps::map::Map>>,
    /// Map that is currently being playtested in the editor.
    pub playtesting_map: Option<std::rc::Rc<crate::maps::map::Map>>,
    /// Objective markers of the map (`markers`).
    pub markers: crate::game::map_markers::MapMarkers,
    /// Map-specific locale bundles (`mapLocales`).
    pub map_locales: crate::type_::map_locales::MapLocales,
    /// Data patches and assets (`data`).
    pub data: crate::mod_::data_manager::DataManager,
    /// Current wave number, can be anything in non-wave modes.
    pub wave: i32,
    /// Wave countdown in ticks.
    pub wavetime: f32,
    /// Logic tick.
    pub tick: f64,
    /// Continuously ticks up every non-paused update.
    pub update_id: i64,
    /// Whether the game is in game over state.
    pub game_over: bool,
    /// For the campaign, this is whether the map is in a "after game over" state. In this state, the game is always paused.
    pub after_game_over: bool,
    /// Whether the player's team won the match.
    pub won: bool,
    /// Server ticks/second. Only valid in multiplayer.
    pub server_tps: i32,
    /// The current game rules.
    pub rules: Rules,
    /// Global attributes of the environment, calculated by weather.
    pub env_attrs: Attributes,
    /// Number of enemies in the game; only used clientside in servers.
    pub enemies: i32,
    /// Current game state.
    state: Cell<State>,
}

impl Default for GameState {
    fn default() -> Self {
        GameState {
            map: None,
            playtesting_map: None,
            markers: crate::game::map_markers::MapMarkers::new(),
            map_locales: crate::type_::map_locales::MapLocales::new(),
            data: crate::mod_::data_manager::DataManager::new(),
            wave: 1,
            wavetime: 0.0,
            tick: 0.0,
            update_id: 0,
            game_over: false,
            after_game_over: false,
            won: false,
            server_tps: -1,
            rules: Rules::default(),
            stats: crate::game::game_stats::GameStats::default(),
            teams: crate::game::teams::Teams::new(),
            env_attrs: Attributes::default(),
            enemies: 0,
            state: Cell::new(State::menu),
        }
    }
}

impl GameState {
    /// `GameState()`
    pub fn new() -> GameState {
        GameState::default()
    }

    /// `set(State astate)`
    pub fn set(&self, astate: State) {
        // nothing to change.
        if self.state.get() == astate {
            return;
        }

        Events::fire(&StateChangeEvent { from: self.state.get(), to: astate });
        self.state.set(astate);
    }

    /// Note that being in a campaign does not necessarily mean having a sector.
    /// `isCampaign()`
    pub fn is_campaign(&self) -> bool {
        self.rules.sector.is_some()
    }

    /// `hasSector()`
    pub fn has_sector(&self) -> bool {
        self.rules.sector.is_some()
    }

    /// `getSector()`
    pub fn get_sector(&self) -> Option<std::rc::Rc<crate::type_::sector::Sector>> {
        self.rules.sector.0.clone()
    }

    /// `boss()`
    pub fn boss(&self) -> Option<std::rc::Rc<dyn crate::gen_::Unitc>> {
        self.teams.bosses.borrow().first().cloned()
    }

    /// `getPlanet()`
    pub fn get_planet(&self) -> Option<&'static crate::type_::planet::Planet> {
        match &self.rules.sector.0 {
            Some(s) => Some(s.planet),
            None => self.rules.planet,
        }
    }

    /// `isEditor()`
    pub fn is_editor(&self) -> bool {
        self.rules.editor
    }

    /// `isPaused()`
    pub fn is_paused(&self) -> bool {
        self.state.get() == State::paused
    }

    /// @return whether there is an unpaused game in progress.
    /// `isPlaying()`
    pub fn is_playing(&self) -> bool {
        self.state.get() == State::playing
    }

    /// @return whether the current state is *not* the menu.
    /// `isGame()`
    pub fn is_game(&self) -> bool {
        self.state.get() != State::menu
    }

    /// `isMenu()`
    pub fn is_menu(&self) -> bool {
        self.state.get() == State::menu
    }

    /// `is(State astate)`
    pub fn is(&self, astate: State) -> bool {
        self.state.get() == astate
    }

    /// `hasSpawns()`
    pub fn has_spawns(&self) -> bool {
        self.rules.waves && ((!self.rules.wave_team.cores().is_empty() && self.rules.attack_mode) || self.rules.spawns.size() > 0)
    }

    /// `getState()`
    pub fn get_state(&self) -> State {
        self.state.get()
    }
}
