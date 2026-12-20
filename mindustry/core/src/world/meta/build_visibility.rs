// port of: Mindustry-160.8/core/src/mindustry/world/meta/BuildVisibility.java

use arc_core::func::boolp::Boolp;

use crate::vars::Vars;

/// `BuildVisibility`
pub struct BuildVisibility {
    visible: Boolp,
}

impl BuildVisibility {
    /// `BuildVisibility(Boolp visible)`: shared for the life of the game, like the Java constants.
    pub fn new(visible: impl Fn() -> bool + 'static) -> &'static BuildVisibility {
        Box::leak(Box::new(BuildVisibility { visible: std::rc::Rc::new(visible) }))
    }

    /// `visible()`
    pub fn visible(&self) -> bool {
        (self.visible)()
    }
}

arc_core::java_statics! {
    BuildVisibility {
        hidden = BuildVisibility::new(|| false),
        shown = BuildVisibility::new(|| true),
        debugOnly = BuildVisibility::new(|| false),
        editorOnly = BuildVisibility::new(|| Vars::state().rules.editor),
        coreZoneOnly = BuildVisibility::new(|| Vars::indexer().is_block_present(crate::content::blocks::Blocks::core_zone()) || !Vars::state().is_game()),
        worldProcessorOnly = BuildVisibility::new(|| Vars::state().rules.editor || Vars::state().rules.allow_edit_world_processors),
        sandboxOnly = BuildVisibility::new(|| Vars::state_opt().is_none_or(|s| s.rules.infinite_resources)),
        campaignOnly = BuildVisibility::new(|| Vars::state_opt().is_none_or(|s| s.is_campaign() || !s.is_game())),
        legacyLaunchPadOnly = BuildVisibility::new(|| {
            (Vars::state_opt().is_none_or(|s| s.is_campaign() && s.get_planet().is_some_and(|p| p.campaign_rules.borrow().legacy_launch_pads)))
                && crate::content::blocks::Blocks::advanced_launch_pad_opt().is_some_and(|b| crate::ctype::unlockable_content::UnlockableExt::unlocked(b))
        }),
        notLegacyLaunchPadOnly = BuildVisibility::new(|| {
            Vars::state_opt().is_none_or(|s| !s.is_game() || s.rules.infinite_resources || (s.is_campaign() && s.get_planet().is_some_and(|p| !p.campaign_rules.borrow().legacy_launch_pads)))
        }),
        lightingOnly = BuildVisibility::new(|| Vars::state_opt()
            .is_none_or(|s| s.rules.lighting || s.is_campaign() || !s.is_game() || s.rules.infinite_resources)),
        fogOnly = BuildVisibility::new(|| Vars::state_opt().is_none_or(|s| s.rules.fog || s.rules.editor || !s.is_game())),
    }
}
