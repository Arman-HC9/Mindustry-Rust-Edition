// port of: Mindustry-160.8/core/src/mindustry/logic/RadarTarget.java

use crate::game::team::Team;
use crate::gen_::Unitc;

arc_core::java_enum! {
    pub enum RadarTarget {
        any,
        enemy,
        ally,
        player,
        attacker,
        flying,
        boss,
        ground,
    }
}

impl RadarTarget {
    /// `all`
    pub const all: &'static [RadarTarget] = <RadarTarget as arc_core::rt::java::JavaEnum>::ALL;

    /// `func.get(Team team, Unit other)`
    pub fn func(self, team: &'static Team, other: &dyn Unitc) -> bool {
        match self {
            RadarTarget::any => true,
            RadarTarget::enemy => !std::ptr::eq(team, other.team()) && !std::ptr::eq(other.team(), Team::derelict()),
            RadarTarget::ally => std::ptr::eq(team, other.team()),
            RadarTarget::player => other.is_player(),
            RadarTarget::attacker => other.can_shoot(),
            RadarTarget::flying => other.is_flying(),
            RadarTarget::boss => other.is_boss(),
            RadarTarget::ground => other.is_grounded(),
        }
    }
}
