// port of: Mindustry-160.8/core/src/mindustry/service/Achievement.java

use std::cell::Cell;

use arc_core::util::os::OS;

use crate::service::s_stat::SStat;
use crate::vars::Vars;

macro_rules! achievements {
    ($($name:ident $(($stat:ident, $goal:expr))?),* $(,)?) => {
        arc_core::java_enum! {
            pub enum Achievement { $($name),* }
        }

        impl Achievement {
            /// the stat an achievement is tied to, and the goal (`Achievement(SStat stat, int goal)`)
            fn stat_goal(self) -> (Option<SStat>, i32) {
                match self {
                    $(Achievement::$name => achievements!(@sg $($stat, $goal)?)),*
                }
            }
        }
    };
    (@sg) => { (None, 0) };
    (@sg $stat:ident, $goal:expr) => { (Some(SStat::$stat), $goal) };
}

achievements! {
    kill1kEnemies(unitsDestroyed, 1000),
    kill100kEnemies(unitsDestroyed, 100_000),
    launch100kItems(itemsLaunched, 100_000),

    produce5kMin(maxProduction, 5000),
    produce50kMin(maxProduction, 50_000),
    win10Attack(attacksWon, 10),
    win10PvP(pvpsWon, 10),
    defeatAttack5Waves,
    launch30Times(timesLaunched, 30),
    captureBackground,
    survive100Waves(maxWavesSurvived, 100),
    researchAll,
    shockWetEnemy,
    killEnemyPhaseWall,
    researchRouter,
    place10kBlocks(blocksBuilt, 10_000),
    destroy1kBlocks(blocksDestroyed, 1000),
    overheatReactor(reactorsOverheated, 1),
    make10maps(mapsMade, 10),
    downloadMapWorkshop,
    publishMap(mapsPublished, 1),
    defeatBoss(bossesDefeated, 1),
    captureAllSectors,
    control10Sectors(sectorsControlled, 10),
    drop10kitems,
    powerupImpactReactor,
    obtainThorium,
    obtainTitanium,
    suicideBomb,
    buildGroundFactory,
    issueAttackCommand,
    active100Units(maxUnitActive, 100),
    build1000Units(unitsBuilt, 1000),
    buildAllUnits(unitTypesBuilt, 50),
    buildT5,
    pickupT5,
    active10Polys,
    dieExclusion,
    drown,
    fillCoreAllCampaign,
    hostServer10(maxPlayersServer, 10),
    buildMeltdownSpectre, // technically inaccurate
    launchItemPad,
    chainRouters,
    circleConveyor,
    becomeRouter,
    create20Schematics(schematicsCreated, 20),
    create500Schematics(schematicsCreated, 500),
    survive10WavesNoBlocks,
    captureNoBlocksBroken,
    useFlameAmmo,
    coolTurret,
    enablePixelation,
    openWiki,
    allTransportOneMap,
    buildOverdriveProjector,
    buildMendProjector,
    buildWexWater,

    have10mItems(totalCampaignItems, 10_000_000),
    killEclipseDuo,
    killMassDriver,

    completeErekir,
    completeSerpulo,

    launchCoreSchematic,
    nucleusGroundZero,

    neoplasmWater,
    blastFrozenUnit,

    allBlocksSerpulo,
    allBlocksErekir,

    breakForceProjector,
    researchLogic,

    negative10kPower,
    positive100kPower,
    store1milPower,

    blastGenerator,
    neoplasiaExplosion,

    installMod,
    routerLanguage,
    joinCommunityServer,
    openConsole,

    controlTurret,
    dropUnitsCoreZone,
    destroyScatterFlare,
    boostUnit,
    boostBuildingFloor,

    hoverUnitLiquid,

    break100Boulders(bouldersDeconstructed, 100),
    break10000Boulders(bouldersDeconstructed, 10_000),

    shockwaveTowerUse,

    useAnimdustryEmoji,
}

thread_local! {
    /// `completed`
    static COMPLETED: [Cell<bool>; 90] = const { [const { Cell::new(false) }; 90] };
}

impl Achievement {
    pub const all: &'static [Achievement] = <Achievement as arc_core::rt::java::JavaEnum>::ALL;

    fn completed(self) -> bool {
        COMPLETED.with(|c| c[self as usize].get())
    }

    fn set_completed(self, v: bool) {
        COMPLETED.with(|c| c[self as usize].set(v));
    }

    /// `complete()`
    pub fn complete(self) {
        if !self.is_achieved() {
            // can't complete achievements with the dev console shown.
            // PORT-INCOMPLETE: `ui.consolefrag.shown()` (ConsoleFragment is not ported yet)
            let console_shown = false;
            if console_shown && OS::get().username.as_deref() != Some("anuke") && self != Achievement::openConsole {
                return;
            }

            Vars::service().complete_achievement(self.name());
            Vars::service().store_stats();
            self.set_completed(true);
        }
    }

    /// `uncomplete()`
    pub fn uncomplete(self) {
        if self.is_achieved() {
            Vars::service().clear_achievement(self.name());
            self.set_completed(false);
        }
    }

    /// `checkCompletion()`
    pub fn check_completion(self) {
        let (stat, goal) = self.stat_goal();
        if !self.is_achieved() && stat.is_some_and(|s| s.get() >= goal) {
            self.complete();
        }
    }

    /// `stat()`
    pub fn stat(self) -> Option<SStat> {
        self.stat_goal().0
    }

    /// `isAchieved()`
    pub fn is_achieved(self) -> bool {
        if self.completed() {
            return true;
        }
        let a = Vars::service().is_achieved(self.name());
        self.set_completed(a);
        a
    }
}
