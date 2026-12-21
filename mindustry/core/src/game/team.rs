// port of: Mindustry-160.8/core/src/mindustry/game/Team.java

//! Port notes: teams are leaked (`&'static Team`, compared by identity or id). Like the Java class initializer, the
//! first access to any team creates all 256 in order, consuming `Mathf.rand` exactly as Java does (seed 8, three
//! draws, the placeholder colors, then a random reseed).

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::fmt;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::rt::global::Global;

use crate::graphics::pal::Pal;
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;
use crate::logic::senseable::{Senseable, Sensed};

pub struct Team {
    pub id: i32,
    pub color: Cell<Color>,
    pub palette: [Cell<Color>; 3],
    pub palettei: [Cell<i32>; 3],
    pub ignore_unit_cap: Cell<bool>,
    pub emoji: RefCell<String>,
    pub has_palette: Cell<bool>,
    pub name: RefCell<String>,
}

struct Statics {
    all: [Option<&'static Team>; 256],
    base_teams: [Option<&'static Team>; 6],
    named: [&'static Team; 7],
}

/// `all` and `baseTeams`, filled by the constructors.
type Registry = ([Option<&'static Team>; 256], [Option<&'static Team>; 6]);

/// Being filled by the class initializer (the constructors register themselves).
static REGISTRY: Global<Registry> = Global::lazy(|| ([None; 256], [None; 6]));

static STATICS: Global<Statics> = Global::lazy(|| {
    let v = Color::value_of;
    let named = [
        Team::new(0, "derelict", v("4d4e58")),
        Team::new_palette(1, "sharded", Pal::accent, v("ffd37f"), v("eab678"), v("d4816b")),
        Team::new_palette(2, "crux", v("f25555"), v("fc8e6c"), v("f25555"), v("a04553")),
        Team::new_palette(3, "malis", v("a27ce5"), v("c7a4f5"), v("896fd6"), v("504cba")),
        //TODO temporarily no palettes for these teams.
        Team::new(4, "green", v("54d67d")),
        Team::new(5, "blue", v("6c87fd")),
        //yes, it looks very similar to crux, you're not supposed to use this team for block regions anyway
        Team::new(6, "neoplastic", v("e05438")),
    ];

    //static block
    Mathf::rand().set_seed(8);
    //fix random seed shift caused by new team
    for _ in 0..3 {
        Mathf::random();
    }

    //create the whole 256 placeholder teams
    for i in 7..256 {
        let h = 360.0 * Mathf::random();
        let s = 100.0 * Mathf::random_range(0.4, 1.0);
        let b = 100.0 * Mathf::random_range(0.6, 1.0);
        Team::new(i, &format!("team#{i}"), Color::hsv_to_rgb_alpha(h, s, b, 1.0));
    }
    Mathf::rand().set_seed(Rand::new().next_long());

    named[6].ignore_unit_cap.set(true);

    let (all, base_teams) = *REGISTRY.get();
    Statics { all, base_teams, named }
});

#[allow(non_snake_case)]
impl Team {
    /// `rules()`: this team's rules in the current game state.
    #[allow(clippy::mut_from_ref)]
    pub fn rules(&'static self) -> &'static mut crate::game::rules::TeamRule {
        crate::vars::Vars::state().rules.teams.get(self)
    }

    /// `data()`
    pub fn data(&'static self) -> std::rc::Rc<crate::game::teams::TeamData> {
        crate::vars::Vars::state().teams.get(self)
    }

    /// `core()`
    pub fn core(&'static self) -> Option<std::rc::Rc<dyn crate::gen_::Buildingc>> {
        self.data().core()
    }

    /// @return the core items for this team, or an empty item module.
    /// Never add to the resulting item module, as it is mutable.
    /// `items()`
    pub fn items(&'static self) -> crate::world::modules::item_module::ItemModule {
        match self.core().and_then(|c| c.items().clone()) {
            Some(i) => i,
            None => crate::world::modules::item_module::ItemModule::empty_module().clone(),
        }
    }

    /// @return whether this team has any buildings on this map; in waves mode, this is always true for the enemy team.
    /// `active()`
    pub fn active(&'static self) -> bool {
        crate::vars::Vars::state().teams.is_active(self)
    }

    /// @return whether this team has any active cores. Not the same as active()!
    /// `isAlive()`
    pub fn is_alive(&'static self) -> bool {
        self.data().is_alive()
    }

    /// @return whether this team is supposed to be AI-controlled.
    /// `isAI()`
    pub fn is_ai(&'static self) -> bool {
        let state = crate::vars::Vars::state();
        (state.rules.waves || state.rules.attack_mode || state.is_campaign()) && !std::ptr::eq(self, state.rules.default_team) && !state.rules.pvp
    }

    /// @return whether this team is solely comprised of AI (with no players possible).
    /// `isOnlyAI()`
    pub fn is_only_ai(&'static self) -> bool {
        self.is_ai() && self.data().players.borrow().is_empty()
    }

    /// @return whether this team needs a flow field for "dumb" wave pathfinding.
    /// `needsFlowField()`
    pub fn needs_flow_field(&'static self) -> bool {
        self.is_ai() && !self.rules().rts_ai
    }

    /// @return whether unit factories should be active, according to the game rule.
    /// `activateUnitFactories()`
    pub fn activate_unit_factories(&'static self) -> bool {
        let state = crate::vars::Vars::state();
        state.tick >= state.rules.unit_activation_delay(self) as f64
    }

    /// `cores()`
    pub fn cores(&'static self) -> Vec<std::rc::Rc<dyn crate::gen_::Buildingc>> {
        crate::vars::Vars::state().teams.cores(self)
    }

    /// `sense(LAccess sensor)`
    pub fn sense(&self, sensor: crate::logic::l_access::LAccess) -> f64 {
        use crate::logic::l_access::LAccess;
        match sensor {
            LAccess::id => self.id as f64,
            LAccess::color => self.color.get().to_double_bits(),
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(&self, sensor: crate::logic::l_access::LAccess) -> crate::logic::senseable::Sensed {
        if sensor == crate::logic::l_access::LAccess::name {
            return crate::logic::senseable::Sensed::Value(Some(crate::logic::l_var::LObj::Str(self.name.borrow().as_str().into())));
        }
        crate::logic::senseable::Sensed::NoSensed
    }

    /// All 256 registered teams.
    pub fn all() -> &'static [Option<&'static Team>; 256] {
        &STATICS.get().all
    }

    /// The 6 base teams used in the editor.
    pub fn base_teams() -> &'static [Option<&'static Team>; 6] {
        &STATICS.get().base_teams
    }

    pub fn derelict() -> &'static Team {
        STATICS.get().named[0]
    }

    pub fn sharded() -> &'static Team {
        STATICS.get().named[1]
    }

    pub fn crux() -> &'static Team {
        STATICS.get().named[2]
    }

    pub fn malis() -> &'static Team {
        STATICS.get().named[3]
    }

    pub fn green() -> &'static Team {
        STATICS.get().named[4]
    }

    pub fn blue() -> &'static Team {
        STATICS.get().named[5]
    }

    pub fn neoplastic() -> &'static Team {
        STATICS.get().named[6]
    }

    pub fn get(id: i32) -> &'static Team {
        Self::all()[(id as i8 as i32 & 0xff) as usize].unwrap()
    }

    /// `Team(int id, String name, Color color)`
    fn new(id: i32, name: &str, color: Color) -> &'static Team {
        let team: &'static Team = Box::leak(Box::new(Team {
            id,
            color: Cell::new(color),
            palette: [Cell::new(Color::new()), Cell::new(Color::new()), Cell::new(Color::new())],
            palettei: [Cell::new(0), Cell::new(0), Cell::new(0)],
            ignore_unit_cap: Cell::new(false),
            emoji: RefCell::new(String::new()),
            has_palette: Cell::new(false),
            name: RefCell::new(name.to_string()),
        }));
        let registry = REGISTRY.get();
        if id < 6 {
            registry.1[id as usize] = Some(team);
        }
        registry.0[id as usize] = Some(team);
        team.set_palette(color);
        team
    }

    /// Specifies a 3-color team palette. (`Team(int id, String name, Color color, Color pal1, Color pal2, Color pal3)`)
    fn new_palette(id: i32, name: &str, color: Color, pal1: Color, pal2: Color, pal3: Color) -> &'static Team {
        let team = Self::new(id, name, color);
        team.set_palette3(pal1, pal2, pal3);
        team.color.set(color);
        team
    }

    pub fn localized(&self) -> String {
        let name = self.name.borrow();
        Core::bundle().get_or(&format!("team.{name}.name"), &name)
    }

    pub fn colored_name(&self) -> String {
        format!("{}[#{}]{}[]", self.emoji.borrow(), self.color.get(), self.localized())
    }

    /// `setPalette(Color color)`
    pub fn set_palette(&self, color: Color) {
        let mut pal2 = color;
        pal2.mul_f(0.75);
        let mut pal3 = color;
        pal3.mul_f(0.5);
        self.set_palette3(color, pal2, pal3);
        self.has_palette.set(false);
    }

    /// `setPalette(Color pal1, Color pal2, Color pal3)`
    pub fn set_palette3(&self, pal1: Color, pal2: Color, pal3: Color) {
        self.color.set(pal1);
        self.palette[0].set(pal1);
        self.palette[1].set(pal2);
        self.palette[2].set(pal3);
        for i in 0..3 {
            self.palettei[i].set(self.palette[i].get().rgba());
        }
        self.has_palette.set(true);
    }

    /// `compareTo(Team team)`
    pub fn compare_to(&self, team: &Team) -> i32 {
        match self.id.cmp(&team.id) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        }
    }
}

impl Senseable for Team {
    /// `sense(LAccess sensor)`
    fn sense(&self, sensor: LAccess) -> f64 {
        match sensor {
            LAccess::id => self.id as f64,
            LAccess::color => self.color.get().to_double_bits(),
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    fn sense_object(&self, sensor: LAccess) -> Sensed {
        if sensor == LAccess::name { Sensed::Value(Some(LObj::Str(self.name.borrow().as_str().into()))) } else { Sensed::NoSensed }
    }
}

impl PartialEq for Team {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

impl Eq for Team {}

impl fmt::Display for Team {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name.borrow())
    }
}

impl fmt::Debug for Team {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name.borrow())
    }
}

/// `mindustry.game.Team` for reflection (Json writes teams through JsonIO's serializer).
pub static TEAM_CLASS: arc_core::rt::reflect::Class = arc_core::rt::reflect::Class::plain("mindustry.game.Team", Some(&arc_core::rt::reflect::OBJECT));
arc_core::static_ref_value!(Team, &TEAM_CLASS);
