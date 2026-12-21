// port of: Mindustry-160.8/core/src/mindustry/game/Objectives.java

//! Holds objective classes.

use arc_core::core::Core;
use arc_core::rt::message_format::FmtArg;

use crate::ctype::content::ContentExt;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::ctype::unlockable_content::UnlockableT;
use crate::type_::planet::Planet;
use crate::type_::sector_preset::SectorPreset;

/// Defines a specific objective for a game.
pub trait Objective {
    /// @return whether this objective is met.
    fn complete(&self) -> bool;

    /// @return the string displayed when this objective is completed, in imperative form.
    /// e.g. when the objective is 'complete 10 waves', this would display "complete 10 waves".
    fn display(&self) -> String;

    /// Build a display for this zone requirement.
    fn build(&self, _table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {}

    /// `toString()`
    fn java_to_string(&self) -> String;

    /// `instanceof SectorComplete`
    fn as_sector_complete(&self) -> Option<&SectorComplete> {
        None
    }

    /// `instanceof Research`
    fn as_research(&self) -> Option<&Research> {
        None
    }

    /// `instanceof Produce`
    fn as_produce(&self) -> Option<&Produce> {
        None
    }
}

/// `content.emoji() + " " + content.localizedName`
fn with_emoji(content: &dyn UnlockableT) -> String {
    format!("{} {}", content.emoji(), content.localized_name.borrow())
}

pub struct Research {
    pub content: &'static dyn UnlockableT,
}

impl Research {
    pub fn new(content: &'static dyn UnlockableT) -> Self {
        Self { content }
    }
}

impl Objective for Research {
    fn complete(&self) -> bool {
        self.content.unlocked_host()
    }

    fn display(&self) -> String {
        let node = self.content.unlockable_part().tech_node.get();
        // TODO broken for multi tech nodes.
        let known = match node {
            None => true,
            Some(n) => match n.parent.get() {
                None => true,
                Some(p) => p.content.unlocked_host(),
            },
        };
        let text = if known { with_emoji(self.content) } else { "???".to_string() };
        Core::bundle().format("requirement.research", &[FmtArg::Str(text)])
    }

    fn java_to_string(&self) -> String {
        format!("research: {}", self.content.to_string_())
    }

    fn as_research(&self) -> Option<&Research> {
        Some(self)
    }
}

pub struct Produce {
    pub content: &'static dyn UnlockableT,
}

impl Produce {
    pub fn new(content: &'static dyn UnlockableT) -> Self {
        Self { content }
    }
}

impl Objective for Produce {
    fn as_produce(&self) -> Option<&Produce> {
        Some(self)
    }

    fn complete(&self) -> bool {
        self.content.unlocked_host()
    }

    fn display(&self) -> String {
        let text = if self.content.unlocked_host() { with_emoji(self.content) } else { "???".to_string() };
        Core::bundle().format("requirement.produce", &[FmtArg::Str(text)])
    }

    fn java_to_string(&self) -> String {
        format!("produce: {}", self.content.to_string_())
    }
}

pub struct SectorComplete {
    pub preset: &'static SectorPreset,
}

impl SectorComplete {
    pub fn new(zone: &'static SectorPreset) -> Self {
        Self { preset: zone }
    }
}

impl Objective for SectorComplete {
    fn complete(&self) -> bool {
        let sector = self.preset.sector();
        sector.save.borrow().is_some() && sector.is_captured() && sector.has_base()
    }

    fn display(&self) -> String {
        Core::bundle().format("requirement.capture", &[FmtArg::Str(self.preset.unlockable_part().localized_name.borrow().clone())])
    }

    fn java_to_string(&self) -> String {
        format!("sectorComplete: {}", self.preset.to_string_())
    }

    fn as_sector_complete(&self) -> Option<&SectorComplete> {
        Some(self)
    }
}

pub struct OnSector {
    pub preset: &'static SectorPreset,
}

impl OnSector {
    pub fn new(zone: &'static SectorPreset) -> Self {
        Self { preset: zone }
    }
}

impl Objective for OnSector {
    fn complete(&self) -> bool {
        self.preset.sector().has_base()
    }

    fn display(&self) -> String {
        Core::bundle().format("requirement.onsector", &[FmtArg::Str(self.preset.unlockable_part().localized_name.borrow().clone())])
    }

    fn java_to_string(&self) -> String {
        format!("onSector: {}", self.preset.to_string_())
    }
}

pub struct OnPlanet {
    pub planet: &'static Planet,
}

impl OnPlanet {
    pub fn new(planet: &'static Planet) -> Self {
        Self { planet }
    }
}

impl Objective for OnPlanet {
    fn complete(&self) -> bool {
        self.planet.sectors.borrow().iter().any(|s| s.has_base())
    }

    fn display(&self) -> String {
        Core::bundle().format("requirement.onplanet", &[FmtArg::Str(self.planet.unlockable_part().localized_name.borrow().clone())])
    }

    fn java_to_string(&self) -> String {
        format!("onPlanet: {}", self.planet.to_string_())
    }
}
