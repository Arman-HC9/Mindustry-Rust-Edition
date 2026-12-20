// port of: Mindustry-160.8/core/src/mindustry/entities/comp/TeamComp.java

use std::rc::Rc;

use mindustry_attrs::*;

use crate::game::team::Team;
use crate::gen_::*;
use crate::vars::Vars;

#[implements(Posc)]
#[component]
pub struct TeamComp {
    #[init(Team::derelict())]
    team: &'static Team,
}

impl TeamComp {
    /// `cheating()`
    pub fn cheating<E: Teamc + ?Sized>(this: &E) -> bool {
        this.team().rules().cheat
    }

    /// @return whether the center of this entity is visible to the viewing team.
    /// `inFogTo(Team viewer)`
    pub fn in_fog_to<E: Teamc + ?Sized>(this: &E, viewer: &'static Team) -> bool {
        !std::ptr::eq(this.team(), viewer) && !Vars::fog_control().is_visible(Some(viewer), this.x(), this.y())
    }

    /// `core()`
    pub fn core<E: Teamc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        this.team().core()
    }

    /// `closestCore()`
    pub fn closest_core<E: Teamc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        Vars::state().teams.closest_core(this.x(), this.y(), this.team())
    }

    /// `closestEnemyCore()`
    pub fn closest_enemy_core<E: Teamc + ?Sized>(this: &E) -> Option<Rc<dyn Buildingc>> {
        Vars::state().teams.closest_enemy_core(this.x(), this.y(), this.team())
    }
}
