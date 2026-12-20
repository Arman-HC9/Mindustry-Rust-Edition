// port of: Mindustry-160.8/core/src/mindustry/service/GameService.java

// PORT-INCOMPLETE: `Achievement.openConsole` / `Trigger.openConsole` need the console fragment (not ported), the `installMod` checks need `Mods`.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::rt::reflect::{self, DynList, Value};
use arc_core::util::timer::{Task, Timer};

use crate::content::blocks::Blocks;
use crate::content::items::Items;
use crate::content::liquids::Liquids;
use crate::content::planets::Planets;
use crate::content::sector_presets::SectorPresets;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content::ContentExt;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::event_type::*;
use crate::gen_::*;
use crate::service::achievement::Achievement::{self, *};
use crate::service::s_stat::SStat;
use crate::type_::category::Category;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::meta::build_visibility::BuildVisibility;

/// Interface for handling game service across multiple platforms.
///
/// This includes:
/// - Desktop (Steam)
///
/// The default implementation does nothing.
/// `GameService`
#[derive(Default)]
pub struct GameService {
    tmp_tiles: RefCell<Vec<Rc<crate::world::tile::Tile>>>,
    blocks_built: RefCell<HashSet<String>>,
    units_built: RefCell<HashSet<String>>,
    t5s: RefCell<Vec<&'static dyn UnitTypeT>>,
    checked: RefCell<HashSet<i32>>,

    all_transport_serpulo: RefCell<Vec<&'static dyn BlockT>>,
    all_transport_erekir: RefCell<Vec<&'static dyn BlockT>>,
    all_erekir_blocks: RefCell<Vec<&'static dyn BlockT>>,
    all_serpulo_blocks: RefCell<Vec<&'static dyn BlockT>>,
}

fn strings(set: &HashSet<String>) -> Value {
    DynList::with_items(&reflect::OBJECT_SET, set.iter().map(|s| Value::Str(Rc::from(s.as_str()))).collect())
}

fn read_set(key: &str) -> HashSet<String> {
    let v = Core::settings().get_json_typed(key, Some(&reflect::OBJECT_SET), Some(&reflect::STRING), || DynList::new_value(&reflect::OBJECT_SET));
    match &v {
        Value::Obj(o) => o.borrow().downcast_ref::<DynList>().map_or(HashSet::new(), |l| l.items.iter().filter_map(|x| if let Value::Str(s) = x { Some(s.to_string()) } else { None }).collect()),
        _ => HashSet::new(),
    }
}

impl GameService {
    /// `GameService()`
    pub fn new() -> Rc<GameService> {
        Rc::new(GameService::default())
    }

    /// Begin listening for new achievement events, once the game service is activated. This can be called at any time, but only once.
    /// `init()`
    pub fn init(self: &Rc<Self>) {
        if Vars::client_loaded() {
            self.register_events();
        } else {
            let me = self.clone();
            std::mem::forget(Events::on(move |_: &ClientLoadEvent| me.register_events()));
        }
    }

    /// `enabled()`
    pub fn enabled(&self) -> bool {
        false
    }

    /// `completeAchievement(String name)`
    pub fn complete_achievement(&self, _name: &str) {}

    /// `clearAchievement(String name)`
    pub fn clear_achievement(&self, _name: &str) {}

    /// `isAchieved(String name)`
    pub fn is_achieved(&self, _name: &str) -> bool {
        false
    }

    /// `getStat(String name, int def)`
    pub fn get_stat(&self, _name: &str, def: i32) -> i32 {
        def
    }

    /// `setStat(String name, int amount)`
    pub fn set_stat(&self, _name: &str, _amount: i32) {}

    /// `storeStats()`
    pub fn store_stats(&self) {}

    fn check_all_blocks(&self, ach: Achievement, blocks: &[&'static dyn BlockT]) {
        let built = self.blocks_built.borrow();
        if !blocks.iter().any(|t| !built.contains(&t.name)) {
            ach.complete();
        }
    }

    fn trigger(trigger: Trigger, ach: Achievement) {
        std::mem::forget(Events::run(trigger, move || {
            if Self::campaign() {
                ach.complete();
            }
        }));
    }

    fn campaign() -> bool {
        Vars::state().is_campaign()
    }

    fn select_blocks(planet: &'static crate::type_::planet::Planet, pred: impl Fn(&'static dyn BlockT) -> bool) -> Vec<&'static dyn BlockT> {
        Vars::content().blocks().into_iter().filter(|b| b.is_on_planet(Some(planet)) && ContentExt::is_vanilla(*b) && pred(*b) && std::ptr::eq(b.build_visibility.get(), BuildVisibility::shown())).collect()
    }

    /// `registerEvents()`
    fn register_events(self: &Rc<Self>) {
        *self.all_transport_serpulo.borrow_mut() = Self::select_blocks(Planets::serpulo(), |b| b.category.get() == Category::distribution);
        *self.all_transport_erekir.borrow_mut() = Self::select_blocks(Planets::erekir(), |b| b.category.get() == Category::distribution);

        // cores are ignored since they're upgrades and can be skipped
        let not_core = |b: &'static dyn BlockT| b.synthetic() && (b as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::storage::core_block::CoreBlock>().is_none();
        *self.all_serpulo_blocks.borrow_mut() = Self::select_blocks(Planets::serpulo(), not_core);
        *self.all_erekir_blocks.borrow_mut() = Self::select_blocks(Planets::erekir(), not_core);

        *self.units_built.borrow_mut() = read_set("units-built");
        *self.blocks_built.borrow_mut() = read_set("blocks-built");
        *self.t5s.borrow_mut() = vec![UnitTypes::omura(), UnitTypes::reign(), UnitTypes::toxopid(), UnitTypes::eclipse(), UnitTypes::oct(), UnitTypes::corvus()];

        self.check_all_blocks(allBlocksErekir, &self.all_erekir_blocks.borrow());
        self.check_all_blocks(allBlocksSerpulo, &self.all_serpulo_blocks.borrow());

        // periodically check for various conditions
        let update_interval = 2.0;
        {
            let me = self.clone();
            Timer::schedule_interval(&Task::new(move || me.check_update()), update_interval, update_interval);
        }

        if Items::thorium().unlocked() {
            obtainThorium.complete();
        }
        if Items::titanium().unlocked() {
            obtainTitanium.complete();
        }

        if SectorPresets::origin().sector().is_captured() {
            completeErekir.complete();
        }

        if SectorPresets::planetary_terminal().sector().is_captured() {
            completeSerpulo.complete();
        }

        // PORT-INCOMPLETE: `if(mods != null && mods.list().size > 0) installMod.complete()` (Mods)

        if Core::bundle().get("ok") == format!("{}{}", Blocks::router().emoji(), Blocks::router().emoji()) {
            routerLanguage.complete();
        }

        if !Planets::serpulo().sectors.borrow().iter().any(|s| !s.is_captured()) {
            captureAllSectors.complete();
        }

        std::mem::forget(Events::run(Trigger::openConsole, || openConsole.complete()));

        std::mem::forget(Events::run(Trigger::unitCommandAttack, || {
            if Self::campaign() {
                issueAttackCommand.complete();
            }
        }));

        std::mem::forget(Events::on(|e: &UnitDestroyEvent| {
            if Self::campaign() && !std::ptr::eq(e.unit.team(), Vars::player().team()) {
                SStat::unitsDestroyed.add();

                if e.unit.is_boss() {
                    SStat::bossesDefeated.add();
                }
            }
        }));

        std::mem::forget(Events::on(|_: &TurnEvent| {
            let mut total = 0.0f32;
            for planet in Vars::content().planets() {
                for sec in planet.sectors.borrow().iter() {
                    if sec.has_base() {
                        for v in sec.info.borrow().production.values() {
                            if v.mean > 0.0 {
                                total += v.mean * 60.0;
                            }
                        }
                    }
                }
            }

            SStat::maxProduction.max(total.round() as i32);
        }));

        std::mem::forget(Events::run(Trigger::update, || {
            // extremely lazy timer, I just don't care
            if Self::campaign() && !hoverUnitLiquid.is_achieved() && Core::graphics().get_frame_id() % 20 == 0 {
                let units = Vars::state().rules.default_team.data().get_units(UnitTypes::elude());
                if let Some(units) = units {
                    for unit in units {
                        if unit.floor_on().is_liquid.get() {
                            hoverUnitLiquid.complete();
                            break;
                        }
                    }
                }
            }

            let player = Vars::player();
            if Self::campaign() && !player.dead() && player.unit().is_some_and(|u| u.type_().can_boost.get() && u.elevation() >= 0.25) {
                boostUnit.complete();
            }
        }));

        std::mem::forget(Events::run(Trigger::unitCommandBoost, || {
            if Self::campaign() {
                boostUnit.complete();
            }
        }));

        std::mem::forget(Events::run(Trigger::newGame, || {
            arc_core::rt::main_post::post(|| {
                if Self::campaign() && Vars::player().core().is_some_and(|c| c.items().as_ref().is_some_and(|i| i.total() >= 10 * 1000)) {
                    drop10kitems.complete();
                }
            });
        }));

        std::mem::forget(Events::on(|e: &BuildingBulletDestroyEvent| {
            if Self::campaign() && std::ptr::addr_eq(e.build.block() as *const dyn BlockT, Blocks::scatter() as *const dyn BlockT) && std::ptr::eq(e.build.team(), Vars::state().rules.wave_team) {
                if let Some(u) = e.bullet.owner().and_then(|o| o.rc_unitc()) {
                    if std::ptr::addr_eq(u.type_() as *const dyn UnitTypeT, UnitTypes::flare() as *const dyn UnitTypeT) && std::ptr::eq(u.team(), Vars::player().team()) {
                        destroyScatterFlare.complete();
                    }
                }
            }
        }));

        std::mem::forget(Events::on(|e: &BlockBuildEndEvent| {
            let state = Vars::state();
            if Self::campaign() && state.rules.sector.as_ref().is_some_and(|s| Rc::ptr_eq(s, &SectorPresets::ground_zero().sector())) && std::ptr::addr_eq(e.tile.block() as *const dyn BlockT, Blocks::core_nucleus() as *const dyn BlockT) {
                nucleusGroundZero.complete();
            }
        }));

        {
            let me = self.clone();
            std::mem::forget(Events::on(move |e: &BlockBuildEndEvent| me.on_build_end(e)));
        }

        std::mem::forget(Events::on(|_: &TurnEvent| {
            let mut total = 0;
            for planet in Vars::content().planets() {
                for sector in planet.sectors.borrow().iter() {
                    if sector.has_base() {
                        total += sector.items().total;
                    }
                }
            }

            SStat::totalCampaignItems.max(total);
        }));

        std::mem::forget(Events::on(|e: &SectorLaunchLoadoutEvent| {
            if std::ptr::eq(e.sector.planet, Planets::serpulo()) && !Vars::schematics().is_default_loadout(&e.loadout) {
                launchCoreSchematic.complete();
            }
        }));

        {
            let me = self.clone();
            std::mem::forget(Events::on(move |e: &UnitCreateEvent| {
                if Self::campaign() && std::ptr::eq(e.unit.team(), Vars::state().rules.default_team) {
                    if me.units_built.borrow_mut().insert(e.unit.type_().name.clone()) {
                        me.update_unit_types_built();
                        me.save();
                    }

                    if me.t5s.borrow().iter().any(|t| std::ptr::addr_eq(*t as *const dyn UnitTypeT, e.unit.type_() as *const dyn UnitTypeT)) {
                        buildT5.complete();
                    }
                }
            }));
        }

        {
            let me = self.clone();
            std::mem::forget(Events::on(move |_: &SaveLoadEvent| {
                let me = me.clone();
                arc_core::rt::main_post::post(move || {
                    let me = me.clone();
                    arc_core::rt::main_post::post(move || {
                        if Self::campaign() {
                            let mut added = false;
                            for ty in Vars::content().units() {
                                let all = Vars::state().rules.default_team.data().get_units(ty);
                                if all.is_some_and(|a| !a.is_empty()) {
                                    if me.t5s.borrow().iter().any(|t| std::ptr::addr_eq(*t as *const dyn UnitTypeT, ty as *const dyn UnitTypeT)) {
                                        buildT5.complete();
                                    }

                                    if me.units_built.borrow_mut().insert(ty.name.clone()) {
                                        added = true;
                                    }
                                }
                            }

                            if added {
                                me.update_unit_types_built();
                                me.save();
                            }
                        }
                    });
                });
            }));
        }

        std::mem::forget(Events::on(|e: &UnitControlEvent| {
            if let Some(u) = e.unit.as_ref().and_then(|u| u.as_block_unitc()) {
                if let Some(b) = u.tile() {
                    if std::ptr::addr_eq(b.block() as *const dyn BlockT, Blocks::router() as *const dyn BlockT) {
                        becomeRouter.complete();
                    }
                    if b.find_class::<crate::world::blocks::defense::turrets::turret::TurretBuild>().is_some() {
                        controlTurret.complete();
                    }
                }
            }
        }));

        std::mem::forget(Events::on(|_: &SchematicCreateEvent| SStat::schematicsCreated.add()));

        std::mem::forget(Events::on(|e: &BlockDestroyEvent| {
            if Self::campaign() && !std::ptr::eq(e.tile.team(), Vars::player().team()) {
                SStat::blocksDestroyed.add();
            }
        }));

        std::mem::forget(Events::on(|_: &MapMakeEvent| SStat::mapsMade.add()));

        std::mem::forget(Events::on(|_: &MapPublishEvent| SStat::mapsPublished.add()));

        std::mem::forget(Events::on(|e: &UnlockEvent| {
            if std::ptr::addr_eq(e.content as *const dyn crate::ctype::content::ContentT, Items::thorium() as *const _ as *const dyn crate::ctype::content::ContentT) {
                obtainThorium.complete();
            }
            if std::ptr::addr_eq(e.content as *const dyn crate::ctype::content::ContentT, Items::titanium() as *const _ as *const dyn crate::ctype::content::ContentT) {
                obtainTitanium.complete();
            }
        }));

        std::mem::forget(Events::run(Trigger::openWiki, || openWiki.complete()));

        std::mem::forget(Events::run(Trigger::importMod, || installMod.complete()));

        std::mem::forget(Events::run(Trigger::exclusionDeath, || dieExclusion.complete()));

        std::mem::forget(Events::on(|e: &UnitDrownEvent| {
            if Self::campaign() && e.unit.is_player() {
                drown.complete();
            }
        }));

        Self::trigger(Trigger::impactPower, powerupImpactReactor);

        Self::trigger(Trigger::flameAmmo, useFlameAmmo);

        Self::trigger(Trigger::turretCool, coolTurret);

        Self::trigger(Trigger::suicideBomb, suicideBomb);

        Self::trigger(Trigger::blastGenerator, blastGenerator);

        Self::trigger(Trigger::forceProjectorBreak, breakForceProjector);

        Self::trigger(Trigger::neoplasmReact, neoplasmWater);

        Self::trigger(Trigger::shockwaveTowerUse, shockwaveTowerUse);

        std::mem::forget(Events::run(Trigger::enablePixelation, || enablePixelation.complete()));

        std::mem::forget(Events::run(Trigger::thoriumReactorOverheat, || {
            if Self::campaign() {
                SStat::reactorsOverheated.add();
            }
        }));

        std::mem::forget(Events::on(|e: &GeneratorPressureExplodeEvent| {
            if Self::campaign() && std::ptr::addr_eq(e.build.block() as *const dyn BlockT, Blocks::neoplasia_reactor() as *const dyn BlockT) {
                neoplasiaExplosion.complete();
            }
        }));

        Self::trigger(Trigger::shock, shockWetEnemy);

        Self::trigger(Trigger::blastFreeze, blastFrozenUnit);

        std::mem::forget(Events::on(|e: &UnitBulletDestroyEvent| {
            let state = Vars::state();
            if state.is_campaign() && std::ptr::eq(Vars::player().team(), e.bullet.team()) {
                if let Some(owner) = e.bullet.owner().and_then(|o| o.rc_buildingc()) {
                    if owner.find_class::<crate::world::blocks::defense::wall::WallBuild>().is_some() {
                        killEnemyPhaseWall.complete();
                    }

                    if std::ptr::addr_eq(e.unit.type_() as *const dyn UnitTypeT, UnitTypes::eclipse() as *const dyn UnitTypeT)
                        && owner.find_class::<crate::world::blocks::defense::turrets::turret::TurretBuild>().is_some()
                        && std::ptr::addr_eq(owner.block() as *const dyn BlockT, Blocks::duo() as *const dyn BlockT)
                    {
                        killEclipseDuo.complete();
                    }
                }

                if (e.bullet.type_() as &dyn crate::ctype::content::ContentT).find_class::<crate::entities::bullet::mass_driver_bolt::MassDriverBolt>().is_some() {
                    killMassDriver.complete();
                }
            }
        }));

        std::mem::forget(Events::on(|_: &LaunchItemEvent| {
            if Self::campaign() {
                launchItemPad.complete();
            }
        }));

        {
            let me = self.clone();
            std::mem::forget(Events::on(move |e: &PickupEvent| {
                if e.carrier.is_player() && Self::campaign() && e.unit.as_ref().is_some_and(|u| me.t5s.borrow().iter().any(|t| std::ptr::addr_eq(*t as *const dyn UnitTypeT, u.type_() as *const dyn UnitTypeT))) {
                    pickupT5.complete();
                }
            }));
        }

        std::mem::forget(Events::on(|e: &UnitCreateEvent| {
            if Self::campaign() && std::ptr::eq(e.unit.team(), Vars::player().team()) {
                SStat::unitsBuilt.add();
            }
        }));

        std::mem::forget(Events::on(|_: &SectorLaunchEvent| SStat::timesLaunched.add()));

        std::mem::forget(Events::on(|e: &LaunchItemEvent| SStat::itemsLaunched.add_amount(e.stack.amount)));

        std::mem::forget(Events::on(|_: &WaveEvent| {
            if Self::campaign() {
                let state = Vars::state();
                SStat::maxWavesSurvived.max(state.wave);

                // TODO: remove (263 is uniquely broken)
                if state.stats.buildings_built == 0 && state.wave >= 10 && !(state.get_sector().is_some_and(|s| std::ptr::eq(state.get_planet().unwrap_or(Planets::sun()), Planets::serpulo()) && s.id == 263)) {
                    survive10WavesNoBlocks.complete();
                }
            }
        }));

        std::mem::forget(Events::on(|_: &PlayerJoin| {
            if Vars::net().server() {
                SStat::maxPlayersServer.max(Groups::player().size());
            }
        }));

        let check_unlocks: Rc<dyn Fn()> = Rc::new(|| {
            if Blocks::router().unlocked() {
                researchRouter.complete();
            }

            if !crate::content::tech_tree::TechTree::all().iter().any(|n| n.content.locked()) {
                researchAll.complete();
            }

            if Blocks::micro_processor().unlocked() {
                researchLogic.complete();
            }
        });

        // check unlocked stuff on load as well
        {
            let c = check_unlocks.clone();
            std::mem::forget(Events::on(move |_: &ResearchEvent| c()));
            let c = check_unlocks.clone();
            std::mem::forget(Events::on(move |_: &UnlockEvent| c()));
        }

        check_unlocks();

        std::mem::forget(Events::on(|_: &WinEvent| {
            if Vars::state().rules.pvp {
                SStat::pvpsWon.add();
            }
        }));

        std::mem::forget(Events::on(|e: &ClientPreConnectEvent| {
            if !e.host.address.starts_with("steam:") && !e.host.address.starts_with("192.") {
                joinCommunityServer.complete();
            }
        }));

        std::mem::forget(Events::on(|e: &SectorCaptureEvent| {
            let state = Vars::state();
            if e.sector.is_being_played() || Vars::net().client() {
                if state.wave <= 5 && state.rules.attack_mode {
                    defeatAttack5Waves.complete();
                }

                if state.stats.buildings_destroyed == 0 {
                    captureNoBlocksBroken.complete();
                }
            }

            if state.rules.attack_mode {
                SStat::attacksWon.add();
            }

            if !e.sector.is_being_played() && !Vars::net().client() {
                captureBackground.complete();
            }

            if std::ptr::eq(e.sector.planet, Planets::serpulo()) && !e.sector.planet.sectors.borrow().iter().any(|s| !s.has_base()) {
                captureAllSectors.complete();
            }

            let last = e.sector.preset.get().is_some_and(|p| p.is_last_sector.get());
            if std::ptr::eq(e.sector.planet, Planets::erekir()) && last {
                completeErekir.complete();
            }

            if std::ptr::eq(e.sector.planet, Planets::serpulo()) && last {
                completeSerpulo.complete();
            }

            // TODO wrong
            if std::ptr::eq(e.sector.planet, Planets::serpulo()) {
                SStat::sectorsControlled.set(e.sector.planet.sectors.borrow().iter().filter(|s| s.has_base()).count() as i32);
            }
        }));

        std::mem::forget(Events::on(|e: &PayloadDropEvent| {
            let state = Vars::state();
            if Self::campaign() && e.unit.is_some() && std::ptr::eq(e.carrier.team(), state.rules.default_team) && state.rules.wave_team.cores().iter().any(|c| c.within_pos(&*e.unit.clone().unwrap(), state.rules.enemy_core_build_radius)) {
                dropUnitsCoreZone.complete();
            }
        }));

        std::mem::forget(Events::on(|e: &ClientChatEvent| {
            if e.message.contains(char::from_u32(crate::gen_::Iconc::alphaaaa as u32).unwrap_or('\0')) {
                useAnimdustryEmoji.complete();
            }
        }));
    }

    fn update_unit_types_built(&self) {
        let built = self.units_built.borrow();
        let n = Vars::content().units().into_iter().filter(|u| built.contains(&u.name) && !u.is_hidden()).count();
        SStat::unitTypesBuilt.max(n as i32);
    }

    /// the second `BlockBuildEndEvent` listener
    fn on_build_end(self: &Rc<Self>, e: &BlockBuildEndEvent) {
        let state = Vars::state();
        let block = e.tile.block();
        let is = |b: &'static dyn BlockT| std::ptr::addr_eq(block as *const dyn BlockT, b as *const dyn BlockT);
        if Self::campaign() && e.unit.as_ref().is_some_and(|u| std::ptr::eq(u.team(), state.rules.default_team)) && !e.breaking {
            SStat::blocksBuilt.add();

            if is(Blocks::router()) && e.tile.build().is_some_and(|b| b.proximity().iter().any(|t| std::ptr::addr_eq(t.block() as *const dyn BlockT, Blocks::router() as *const dyn BlockT))) {
                chainRouters.complete();
            }

            if is(Blocks::ground_factory()) {
                buildGroundFactory.complete();
            }

            if let Some(b) = e.tile.build() {
                let boosted = b.find_class::<crate::world::blocks::production::attribute_crafter::AttributeCrafterBuild>().is_some_and(|a| a.attrsum.get() > 0.0)
                    || b.find_class::<crate::world::blocks::production::solid_pump::SolidPumpBuild>().is_some_and(|sp| sp.boost.get() > 0.0);
                if boosted {
                    boostBuildingFloor.complete();
                }
            }

            if !allTransportOneMap.is_achieved() {
                let on_erekir = state.rules.sector.as_ref().is_some_and(|s| std::ptr::eq(s.planet, Planets::erekir()));
                let all_transports = if on_erekir { self.all_transport_erekir.borrow() } else { self.all_transport_serpulo.borrow() };
                let all = all_transports.iter().all(|b| state.rules.default_team.data().get_count(*b) != 0);
                if all {
                    allTransportOneMap.complete();
                }
            }

            if is(Blocks::mend_projector()) {
                buildMendProjector.complete();
            }
            if is(Blocks::overdrive_projector()) {
                buildOverdriveProjector.complete();
            }

            if is(Blocks::water_extractor()) {
                let mut tiles = self.tmp_tiles.borrow_mut();
                tiles.clear();
                e.tile.get_linked_tiles(|t| tiles.push(t.clone()));
                if tiles.iter().any(|t| t.floor().liquid_drop.get().is_some_and(|l| std::ptr::addr_eq(l as *const dyn crate::type_::liquid::LiquidT, Liquids::water() as *const dyn crate::type_::liquid::LiquidT))) {
                    buildWexWater.complete();
                }
            }

            if self.blocks_built.borrow_mut().insert(block.name.clone()) {
                let on_erekir = state.rules.sector.as_ref().is_some_and(|s| std::ptr::eq(s.planet, Planets::erekir()));
                if on_erekir {
                    self.check_all_blocks(allBlocksErekir, &self.all_erekir_blocks.borrow());
                } else {
                    self.check_all_blocks(allBlocksSerpulo, &self.all_serpulo_blocks.borrow());
                }

                {
                    let built = self.blocks_built.borrow();
                    if built.contains("meltdown") && built.contains("spectre") && built.contains("foreshadow") {
                        buildMeltdownSpectre.complete();
                    }
                }

                self.save();
            }

            if !circleConveyor.is_achieved() && (block as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::distribution::conveyor::Conveyor>().is_some() {
                self.checked.borrow_mut().clear();
                'check: {
                    let mut current = e.tile.clone();
                    for _ in 0..4 {
                        self.checked.borrow_mut().insert(current.pos());
                        let Some(cb) = current.build() else { break 'check };
                        let Some(next) = current.nearby_point(arc_core::math::geom::geometry::d4[(cb.rotation() & 3) as usize]) else { break 'check };
                        if (next.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::distribution::conveyor::Conveyor>().is_some() {
                            current = next;
                        } else {
                            break 'check;
                        }
                    }

                    if Rc::ptr_eq(&current, &e.tile) && self.checked.borrow().len() == 4 {
                        circleConveyor.complete();
                    }
                }
            }
        }

        if Self::campaign() && e.unit.as_ref().is_some_and(|u| u.is_local()) && e.breaking {
            // hacky way of testing for boulders without string contains/endsWith
            if std::sync::Arc::ptr_eq(&*block.break_sound.borrow(), &Sounds::rockBreak()) {
                SStat::bouldersDeconstructed.add();
            }
        }
    }

    /// `checkUpdate()`
    fn check_update(&self) {
        // stat increments are batched, since they can happen many times per frame (e.g. building/destroying blocks)
        SStat::flush_all();

        if Self::campaign() {
            let player = Vars::player();
            let team = player.team();
            SStat::maxUnitActive.max(Groups::unit().iter().filter(|t| std::ptr::eq(t.team(), team)).count() as i32);

            if Groups::unit().iter().filter(|u| std::ptr::addr_eq(u.type_() as *const dyn UnitTypeT, UnitTypes::poly() as *const dyn UnitTypeT) && std::ptr::eq(u.team(), team)).count() >= 10 {
                active10Polys.complete();
            }

            for entity in team.cores() {
                let state = Vars::state();
                if !Vars::content().items().iter().any(|i| i.is_on_planet(state.get_planet()) && entity.items().as_ref().is_some_and(|it| it.get(i) < entity.block().item_capacity.get())) {
                    fillCoreAllCampaign.complete();
                    break;
                }
            }

            for up in Groups::power_graph().iter() {
                let Some(graph) = up.graph().upgrade() else { continue };
                if graph.all.borrow().size() > 1 && graph.all.borrow().first_opt().is_some_and(|b| std::ptr::eq(b.team(), team)) && graph.has_power_balance_samples() {
                    let balance = graph.get_power_balance() * 60.0;

                    if balance < -10_000.0 {
                        negative10kPower.complete();
                    }
                    if balance > 100_000.0 {
                        positive100kPower.complete();
                    }
                    if graph.get_battery_stored() > 1_000_000.0 {
                        store1milPower.complete();
                    }
                }
            }
        }
    }

    /// `save()`
    fn save(&self) {
        Core::settings().put_json_typed("units-built", Some(&reflect::STRING), &strings(&self.units_built.borrow()));
        Core::settings().put_json_typed("blocks-built", Some(&reflect::STRING), &strings(&self.blocks_built.borrow()));
    }
}
