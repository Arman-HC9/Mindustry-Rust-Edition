// port of: Mindustry-160.8/core/src/mindustry/entities/Units.java

use std::rc::Rc;

use mindustry_attrs::remote;

use arc_core::math::geom::rect::Rect;
use arc_core::struct_::seq::Seq;

use crate::game::team::Team;
use crate::gen_::{Buildingc, Groups, Playerc, Posc, Teamc, Unitc};
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::tile::Tile;

/// `Units.Sortf`
pub type Sortf = Rc<dyn Fn(&dyn Unitc, f32, f32) -> f32>;

/// `Units.BuildingPriorityf`
pub type BuildingPriorityf = Rc<dyn Fn(&dyn Buildingc) -> f32>;

/// `Units.UnitSyncContainer`
#[derive(Clone)]
pub struct UnitSyncContainer {
    pub unit: Option<Rc<dyn Unitc>>,
}

impl UnitSyncContainer {
    pub fn new(unit: Option<Rc<dyn Unitc>>) -> Self {
        Self { unit }
    }
}

/// Utility class for unit and team interactions.
pub struct Units;

impl Units {
    /// @return whether a new instance of a unit of this team can be created.
    /// `canCreate(Team team, UnitType type)`
    pub fn can_create(team: &'static Team, ty: &'static dyn UnitTypeT) -> bool {
        !ty.use_unit_cap.get() || (team.data().count_type(ty) < Self::get_cap(team) && !ty.is_banned())
    }

    /// `getCap(Team team)`
    pub fn get_cap(team: &'static Team) -> i32 {
        let state = Vars::state();
        // wave team has no cap
        if (std::ptr::eq(team, state.rules.wave_team) && !state.rules.pvp)
            || (state.is_campaign() && std::ptr::eq(team, state.rules.wave_team))
            || state.rules.disable_unit_cap
            || team.ignore_unit_cap.get()
        {
            return i32::MAX;
        }
        let cap = if state.rules.unit_cap_variable {
            state.rules.unit_cap + team.data().unit_cap.get()
        } else {
            state.rules.unit_cap
        };
        cap.max(0)
    }

    /// @return unit cap as a string, substituting the infinity symbol instead of MAX_VALUE
    /// `getStringCap(Team team)`
    pub fn get_string_cap(team: &'static Team) -> String {
        let cap = Self::get_cap(team);
        if cap >= i32::MAX - 1 { "∞".to_string() } else { cap.to_string() }
    }

    /// @return whether this player can interact with a specific tile. if either of these are null, returns true.
    /// `canInteract(Player player, Building tile)`
    pub fn can_interact(player: Option<&dyn Playerc>, tile: Option<&dyn Buildingc>) -> bool {
        player.is_none() || tile.is_none() || tile.unwrap().interactable(player.unwrap().team()) || Vars::state().rules.editor
    }

    /// `isHittable(Posc target, boolean air, boolean ground)`
    pub fn is_hittable(target: Option<&dyn Posc>, air: bool, ground: bool) -> bool {
        let Some(target) = target else { return false };
        if target.as_buildingc().is_some() {
            ground
        } else {
            target.as_unitc().is_some_and(|u| u.check_target(air, ground))
        }
    }

    /// Validates a target.
    /// `invalidateTarget(Posc target, Team team, float x, float y, float range)`
    pub fn invalidate_target(target: Option<&dyn Posc>, team: &'static Team, x: f32, y: f32, range: f32) -> bool {
        let Some(target) = target else { return true };
        let hit_size = target.as_hitboxc().map(|h| h.hit_size()).or_else(|| target.as_buildingc().map(|b| b.hit_size())).unwrap_or(0.0);
        (range != f32::MAX && !target.within_xy(x, y, range + hit_size / 2.0))
            || target.as_teamc().is_some_and(|t| std::ptr::eq(t.team(), team))
            || target.as_healthc().is_some_and(|h| !h.is_valid())
            || target.as_unitc().is_some_and(|u| !u.targetable(team))
    }

    /// See {@link #invalidateTarget(Posc, Team, float, float, float)}
    /// `invalidateTarget(Posc target, Team team, float x, float y)`
    pub fn invalidate_target_no_range(target: Option<&dyn Posc>, team: &'static Team, x: f32, y: f32) -> bool {
        Self::invalidate_target(target, team, x, y, f32::MAX)
    }

    /// See {@link #invalidateTarget(Posc, Team, float, float, float)}
    /// `invalidateTarget(Teamc target, Unit targeter, float range)`
    pub fn invalidate_target_unit(target: Option<&dyn Teamc>, targeter: &dyn Unitc, range: f32) -> bool {
        Self::invalidate_target(target.and_then(|t| t.as_posc()), targeter.team(), targeter.x(), targeter.y(), range)
    }

    /// Returns whether there are any entities on this tile.
    /// `anyEntities(Tile tile, boolean ground)`
    pub fn any_entities_tile_ground(tile: &Tile, ground: bool) -> bool {
        let size = (tile.block().size.get() * Vars::tilesize) as f32;
        Self::any_entities_ground(tile.drawx() - size / 2.0, tile.drawy() - size / 2.0, size, size, ground)
    }

    /// Returns whether there are any entities on this tile.
    /// `anyEntities(Tile tile)`
    pub fn any_entities_tile(tile: &Tile) -> bool {
        Self::any_entities_tile_ground(tile, true)
    }

    /// `anyEntities(float x, float y, float size)`
    pub fn any_entities_square(x: f32, y: f32, size: f32) -> bool {
        Self::any_entities_ground(x - size / 2.0, y - size / 2.0, size, size, true)
    }

    /// `anyEntities(float x, float y, float width, float height)`
    pub fn any_entities_rect(x: f32, y: f32, width: f32, height: f32) -> bool {
        Self::any_entities_ground(x, y, width, height, true)
    }

    /// `anyEntities(float x, float y, float width, float height, boolean ground)`
    pub fn any_entities_ground(x: f32, y: f32, width: f32, height: f32, ground: bool) -> bool {
        let mut hitrect = Rect::default();
        Self::nearby_check(x, y, width, height, &mut |unit| {
            if (unit.is_grounded() && !unit.type_().allow_leg_step.get()) == ground {
                unit.hitbox_tile(&mut hitrect);
                return hitrect.overlaps_xywh(x, y, width, height);
            }
            false
        })
    }

    /// Note that this checks the tile hitbox, not the standard hitbox.
    /// `anyEntities(float x, float y, float width, float height, Boolf<Unit> check)`
    pub fn any_entities_check(x: f32, y: f32, width: f32, height: f32, mut check: impl FnMut(&Rc<dyn Unitc>) -> bool) -> bool {
        let mut hitrect = Rect::default();
        Self::nearby_check(x, y, width, height, &mut |unit| {
            if check(unit) {
                unit.hitbox_tile(&mut hitrect);
                return hitrect.overlaps_xywh(x, y, width, height);
            }
            false
        })
    }

    /// Returns the closest damaged building of a team, or `None`.
    /// `findDamagedTile(Team team, float x, float y)`
    pub fn find_damaged_tile(team: &'static Team, x: f32, y: f32) -> Option<Rc<dyn Buildingc>> {
        // `Seq.min(Floatf)`: `val <= min`, so the last of the minimal ones
        let damaged = Vars::indexer().get_damaged(team);
        damaged.min(|b| b.dst2_xy(x, y)).cloned()
    }

    /// Returns the closest ally building matching `pred`.
    /// `findAllyTile(Team team, float x, float y, float range, Boolf<Building> pred)`
    pub fn find_ally_tile(team: &'static Team, x: f32, y: f32, range: f32, pred: impl FnMut(&Rc<dyn Buildingc>) -> bool) -> Option<Rc<dyn Buildingc>> {
        Vars::indexer().find_tile(team, x, y, range, pred)
    }

    /// Returns the closest enemy building matching `pred`.
    /// `findEnemyTile(Team team, float x, float y, float range, Boolf<Building> pred)`
    pub fn find_enemy_tile(team: &'static Team, x: f32, y: f32, range: f32, pred: impl FnMut(&Rc<dyn Buildingc>) -> bool) -> Option<Rc<dyn Buildingc>> {
        if std::ptr::eq(team, Team::derelict()) {
            return None;
        }
        Vars::indexer().find_enemy_tile(team, x, y, range, pred)
    }

    /// Iterates all buildings in range.
    /// `nearbyBuildings(float x, float y, float range, Cons<Building> cons)`
    pub fn nearby_buildings(x: f32, y: f32, range: f32, cons: impl FnMut(&Rc<dyn Buildingc>)) {
        Vars::indexer().all_buildings(x, y, range, cons);
    }

    /// @return the closest building of the provided team that matches the predicate.
    /// `closestBuilding(Team team, float wx, float wy, float range, Boolf<Building> pred)`
    pub fn closest_building(team: &'static Team, wx: f32, wy: f32, range: f32, mut pred: impl FnMut(&Rc<dyn Buildingc>) -> bool) -> Option<Rc<dyn Buildingc>> {
        let data = team.data();
        let mut found = Seq::new();
        {
            let buildings = data.building_tree.borrow();
            let buildings = buildings.as_ref()?;
            buildings.intersect(wx - range, wy - range, range * 2.0, range * 2.0, &mut found);
        }
        let mut build_result: Option<Rc<dyn Buildingc>> = None;
        let mut cdist = 0.0f32;
        for b in found.iter() {
            if pred(b) {
                let dst = b.dst_xy(wx, wy) - b.hit_size() / 2.0;
                if dst <= range && (build_result.is_none() || dst <= cdist) {
                    cdist = dst;
                    build_result = Some(b.clone());
                }
            }
        }
        build_result
    }

    /// Returns the closest target enemy. First, units are checked, then tile entities.
    /// `unitCapDeath(Unit unit)`
    #[remote(called = server, packet = "UnitCapDeathCallPacket")]
    pub fn unit_cap_death(unit: Option<Rc<dyn Unitc>>) {
        let Some(unit) = unit else { return };
        let unit = &unit;
        unit.set_dead(true);
        crate::content::fx::Fx::unit_cap_kill().at_pos(&**unit);
        let id = unit.id();
        arc_core::rt::main_post::post(move || crate::gen_::call::Call::unit_destroy(id));
    }

    /// `unitEnvDeath(Unit unit)`
    #[remote(called = server, packet = "UnitEnvDeathCallPacket")]
    pub fn unit_env_death(unit: Option<Rc<dyn Unitc>>) {
        let Some(unit) = unit else { return };
        let unit = &unit;
        unit.set_dead(true);
        crate::content::fx::Fx::unit_env_kill().at_pos(&**unit);
        let id = unit.id();
        arc_core::rt::main_post::post(move || crate::gen_::call::Call::unit_destroy(id));
    }

    /// `unitDeath(int uid)`
    #[remote(called = server, packet = "UnitDeathCallPacket")]
    pub fn unit_death(uid: i32) {
        let unit = crate::gen_::Groups::unit().get_by_id(uid);

        if let Some(c) = Vars::net_client_opt() {
            c.add_removed_entity(uid);
        }

        if let Some(unit) = unit {
            unit.killed();
        }
    }

    /// destroys immediately
    /// `unitDestroy(int uid)`
    #[remote(called = server, packet = "UnitDestroyCallPacket")]
    pub fn unit_destroy(uid: i32) {
        let unit = crate::gen_::Groups::unit().get_by_id(uid);

        if let Some(c) = Vars::net_client_opt() {
            c.add_removed_entity(uid);
        }

        if let Some(unit) = unit {
            unit.destroy();
        }
    }

    /// `unitDespawn(Unit unit)`
    #[remote(called = server, packet = "UnitDespawnCallPacket")]
    pub fn unit_despawn(unit: Option<Rc<dyn Unitc>>) {
        let Some(unit) = unit else { return };
        let unit = &unit;
        crate::content::fx::Fx::unit_despawn().at_full(unit.x(), unit.y(), 0.0, arc_core::graphics::color::Color::white, Some(crate::entities::effect_class::entity_data(unit.clone())));
        unit.remove();
    }

    /// `unitSafeDeath(Unit unit)` (the body of the remote call)
    #[remote(called = server, packet = "UnitSafeDeathCallPacket")]
    pub fn unit_safe_death(unit: Option<Rc<dyn Unitc>>) {
        let Some(unit) = unit else { return };
        let unit = &unit;
        let ty = unit.type_();
        ty.death_explosion_effect.get().at_rot(unit.x(), unit.y(), unit.hit_size() / 8.0);
        let shake = if ty.death_shake.get() < 0.0 { unit.hit_size() / 3.0 } else { ty.death_shake.get() };
        crate::entities::effect_class::Effect::shake(shake, shake, &**unit);
        ty.death_sound.borrow().at_pos_volume(&**unit, 1.0, ty.death_sound_volume.get());
        unit.remove();
    }

    /// `notifyUnitSpawn(Unit unit)`
    pub fn notify_unit_spawn(unit: &Rc<dyn Unitc>) {
        if Vars::net().server() {
            crate::gen_::call::Call::unit_spawn(Some(UnitSyncContainer::new(Some(unit.clone()))));
        }
    }

    /// syncs a unit spawn so that it appears immediately without waiting for a snapshot
    #[remote(unreliable, priority = low, packet = "UnitSpawnCallPacket")]
    pub fn unit_spawn(_container: Option<UnitSyncContainer>) {
        // doesn't actually do anything, reading calls add()
    }

    /// `closestTarget(Team team, float x, float y, float range)`
    pub fn closest_target_any(team: &'static Team, x: f32, y: f32, range: f32) -> Option<Rc<dyn Teamc>> {
        Self::closest_target(team, x, y, range, |u| u.is_valid(), |_| true)
    }

    /// Returns the closest target enemy. First, units are checked, then tile entities.
    /// `closestTarget(Team team, float x, float y, float range, Boolf<Unit> unitPred)`
    pub fn closest_target_unit(team: &'static Team, x: f32, y: f32, range: f32, unit_pred: impl FnMut(&Rc<dyn Unitc>) -> bool) -> Option<Rc<dyn Teamc>> {
        Self::closest_target(team, x, y, range, unit_pred, |_| true)
    }

    /// Returns the closest target enemy. First, units are checked, then tile entities.
    /// `closestTarget(Team team, float x, float y, float range, Boolf<Unit> unitPred, Boolf<Building> tilePred)`
    pub fn closest_target(
        team: &'static Team,
        x: f32,
        y: f32,
        range: f32,
        unit_pred: impl FnMut(&Rc<dyn Unitc>) -> bool,
        tile_pred: impl FnMut(&Rc<dyn Buildingc>) -> bool,
    ) -> Option<Rc<dyn Teamc>> {
        Self::closest_target_source(team, x, y, range, None, unit_pred, tile_pred)
    }

    /// `closestTarget(null, x, y, range, sourceTeam, unitPred, tilePred)`: with a `null` team every team is an enemy.
    pub fn closest_target_no_team(
        x: f32,
        y: f32,
        range: f32,
        source_team: Option<&'static Team>,
        mut unit_pred: impl FnMut(&Rc<dyn Unitc>) -> bool,
        tile_pred: impl FnMut(&Rc<dyn Buildingc>) -> bool,
    ) -> Option<Rc<dyn Teamc>> {
        // closestEnemy(null, ...)
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;
        let mut cpriority = -99999.0f32;

        let present = Vars::state().teams.present.borrow().clone();
        for other in present {
            Self::nearby_team_rect(Some(other.team), x - range, y - range, range * 2.0, range * 2.0, &mut |e| {
                // `inFogTo(null)`: any team differs from `null`, so only the fog setting matters
                let in_fog = Vars::state().rules.fog && {
                    let fc = Vars::fog_control();
                    if e.hit_size() <= 16.0 {
                        !fc.is_visible(None, e.x(), e.y())
                    } else {
                        let trns = e.hit_size() / 2.0;
                        !arc_core::math::geom::geometry::d8.iter().any(|p| fc.is_visible(None, e.x() + p.x as f32 * trns, e.y() + p.y as f32 * trns))
                    }
                };
                if e.dead() || !unit_pred(e) || std::ptr::eq(e.team(), Team::derelict()) || !e.type_().targetable.get() || in_fog {
                    return;
                }
                let dst2 = e.dst2_xy(x, y) - (e.hit_size() * e.hit_size());
                let prio = e.type_().target_priority.get();
                if dst2 < range * range && (result.is_none() || dst2 < cdist || prio > cpriority) && prio >= cpriority {
                    result = Some(e.clone());
                    cdist = dst2;
                    cpriority = prio;
                }
            });
        }

        if let Some(unit) = result {
            Some(unit as Rc<dyn Teamc>)
        } else {
            Vars::indexer()
                .find_enemy_tile_source_opt(None, x, y, range, &crate::entities::unit_sorts::UnitSorts::building_default(), tile_pred, source_team)
                .map(|b| b as Rc<dyn Teamc>)
        }
    }

    /// Returns the closest target enemy. First, units are checked, then tile entities.
    /// `closestTarget(Team team, float x, float y, float range, @Nullable Team sourceTeam, Boolf<Unit> unitPred, Boolf<Building> tilePred)`
    pub fn closest_target_source(
        team: &'static Team,
        x: f32,
        y: f32,
        range: f32,
        source_team: Option<&'static Team>,
        unit_pred: impl FnMut(&Rc<dyn Unitc>) -> bool,
        tile_pred: impl FnMut(&Rc<dyn Buildingc>) -> bool,
    ) -> Option<Rc<dyn Teamc>> {
        if std::ptr::eq(team, Team::derelict()) {
            return None;
        }
        if let Some(unit) = Self::closest_enemy(team, x, y, range, unit_pred) {
            Some(unit as Rc<dyn Teamc>)
        } else {
            Vars::indexer()
                .find_enemy_tile_source(team, x, y, range, &crate::entities::unit_sorts::UnitSorts::building_default(), tile_pred, source_team)
                .map(|b| b as Rc<dyn Teamc>)
        }
    }

    /// Returns the closest target enemy. First, units are checked, then buildings.
    /// `bestTarget(Team team, float x, float y, float range, Boolf<Unit> unitPred, Boolf<Building> tilePred, Sortf sort)`
    pub fn best_target(
        team: &'static Team,
        x: f32,
        y: f32,
        range: f32,
        unit_pred: impl FnMut(&Rc<dyn Unitc>) -> bool,
        tile_pred: impl FnMut(&Rc<dyn Buildingc>) -> bool,
        sort: &dyn Fn(&dyn Unitc, f32, f32) -> f32,
    ) -> Option<Rc<dyn Teamc>> {
        if std::ptr::eq(team, Team::derelict()) {
            return None;
        }
        if let Some(unit) = Self::best_enemy(team, x, y, range, unit_pred, sort) {
            Some(unit as Rc<dyn Teamc>)
        } else {
            Self::find_enemy_tile(team, x, y, range, tile_pred).map(|b| b as Rc<dyn Teamc>)
        }
    }

    /// Returns the closest enemy of this team. Filter by predicate.
    /// `closestEnemy(Team team, float x, float y, float range, Boolf<Unit> predicate)`
    pub fn closest_enemy(team: &'static Team, x: f32, y: f32, range: f32, mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool) -> Option<Rc<dyn Unitc>> {
        if std::ptr::eq(team, Team::derelict()) {
            return None;
        }
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;
        let mut cpriority = -99999.0f32;

        Self::nearby_enemies_rect(team, x - range, y - range, range * 2.0, range * 2.0, &mut |e| {
            if e.dead() || !predicate(e) || std::ptr::eq(e.team(), Team::derelict()) || !e.targetable(team) || e.in_fog_to(team) {
                return;
            }
            let dst2 = e.dst2_xy(x, y) - (e.hit_size() * e.hit_size());
            let prio = e.type_().target_priority.get();
            if dst2 < range * range && (result.is_none() || dst2 < cdist || prio > cpriority) && prio >= cpriority {
                result = Some(e.clone());
                cdist = dst2;
                cpriority = prio;
            }
        });

        result
    }

    /// Returns the closest enemy of this team using a custom comparison function. Filter by predicate.
    /// `bestEnemy(Team team, float x, float y, float range, Boolf<Unit> predicate, Sortf sort)`
    pub fn best_enemy(team: &'static Team, x: f32, y: f32, range: f32, mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool, sort: &dyn Fn(&dyn Unitc, f32, f32) -> f32) -> Option<Rc<dyn Unitc>> {
        if std::ptr::eq(team, Team::derelict()) {
            return None;
        }
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;
        let mut cpriority = -99999.0f32;

        Self::nearby_enemies_rect(team, x - range, y - range, range * 2.0, range * 2.0, &mut |e| {
            if e.dead() || !predicate(e) || std::ptr::eq(e.team(), Team::derelict()) || !e.within_xy(x, y, range + e.hit_size() / 2.0) || !e.targetable(team) || e.in_fog_to(team) {
                return;
            }
            let cost = sort(&**e, x, y);
            let prio = e.type_().target_priority.get();
            if (result.is_none() || cost < cdist || prio > cpriority) && prio >= cpriority {
                result = Some(e.clone());
                cdist = cost;
                cpriority = prio;
            }
        });

        result
    }

    /// Returns the closest ally of this team. Filter by predicate. No range.
    /// `closest(Team team, float x, float y, Boolf<Unit> predicate)`
    pub fn closest_no_range(team: &'static Team, x: f32, y: f32, mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool) -> Option<Rc<dyn Unitc>> {
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;

        for e in Groups::unit().iter() {
            if !predicate(&e) || !std::ptr::eq(e.team(), team) {
                continue;
            }
            let dist = e.dst2_xy(x, y);
            if result.is_none() || dist < cdist {
                result = Some(e);
                cdist = dist;
            }
        }

        result
    }

    /// Returns the closest ally of this team in a range. Filter by predicate.
    /// `closest(Team team, float x, float y, float range, Boolf<Unit> predicate)`
    pub fn closest(team: &'static Team, x: f32, y: f32, range: f32, mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool) -> Option<Rc<dyn Unitc>> {
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;

        Self::nearby_team(Some(team), x, y, range, &mut |e| {
            if !e.is_valid() || !predicate(e) {
                return;
            }
            let dist = e.dst2_xy(x, y);
            if result.is_none() || dist < cdist {
                result = Some(e.clone());
                cdist = dist;
            }
        });

        result
    }

    /// Returns the closest ally of this team in a range. Filter by predicate.
    /// `closest(Team team, float x, float y, float range, Boolf<Unit> predicate, Sortf sort)`
    pub fn closest_sort(team: &'static Team, x: f32, y: f32, range: f32, mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool, sort: &dyn Fn(&dyn Unitc, f32, f32) -> f32) -> Option<Rc<dyn Unitc>> {
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;

        Self::nearby_team(Some(team), x, y, range, &mut |e| {
            if !e.is_valid() || !predicate(e) {
                return;
            }
            let dist = sort(&**e, x, y);
            if result.is_none() || dist < cdist {
                result = Some(e.clone());
                cdist = dist;
            }
        });

        result
    }

    /// Returns the closest ally of this team. Filter by predicate.
    /// Unlike the closest() function, this only guarantees that unit hitboxes overlap the range.
    /// `closestOverlap(Team team, float x, float y, float range, Boolf<Unit> predicate)`
    pub fn closest_overlap(team: &'static Team, x: f32, y: f32, range: f32, mut predicate: impl FnMut(&Rc<dyn Unitc>) -> bool) -> Option<Rc<dyn Unitc>> {
        let mut result: Option<Rc<dyn Unitc>> = None;
        let mut cdist = 0.0f32;

        Self::nearby_team_rect(Some(team), x - range, y - range, range * 2.0, range * 2.0, &mut |e| {
            if !e.is_valid() || !predicate(e) {
                return;
            }
            let dist = e.dst2_xy(x, y);
            if result.is_none() || dist < cdist {
                result = Some(e.clone());
                cdist = dist;
            }
        });

        result
    }

    /// @return whether any units exist in this square (centered)
    /// `count(float x, float y, float size, Boolf<Unit> filter)`
    pub fn count_square(x: f32, y: f32, size: f32, filter: impl FnMut(&Rc<dyn Unitc>) -> bool) -> i32 {
        Self::count(x - size / 2.0, y - size / 2.0, size, size, filter)
    }

    /// @return whether any units exist in this rectangle
    /// `count(float x, float y, float width, float height, Boolf<Unit> filter)`
    pub fn count(x: f32, y: f32, width: f32, height: f32, mut filter: impl FnMut(&Rc<dyn Unitc>) -> bool) -> i32 {
        let mut int_result = 0;
        Groups::unit().intersect_each(x, y, width, height, &mut |v| {
            if filter(v) {
                int_result += 1;
            }
        });
        int_result
    }

    /// @return whether any units exist in this rectangle
    /// `any(float x, float y, float width, float height, Boolf<Unit> filter)`
    pub fn any(x: f32, y: f32, width: f32, height: f32, mut filter: impl FnMut(&Rc<dyn Unitc>) -> bool) -> bool {
        Groups::unit().intersect_until(x, y, width, height, &mut filter)
    }

    /// Iterates over all units in a rectangle.
    /// `nearby(@Nullable Team team, float x, float y, float width, float height, Cons<Unit> cons)`
    pub fn nearby_team_rect(team: Option<&'static Team>, x: f32, y: f32, width: f32, height: f32, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        if let Some(team) = team {
            let mut found = Seq::new();
            team.data().tree().intersect(x, y, width, height, &mut found);
            for e in found.iter() {
                cons(e);
            }
        } else {
            let present = Vars::state().teams.present.borrow().clone();
            for other in present {
                let mut found = Seq::new();
                other.tree().intersect(x, y, width, height, &mut found);
                for e in found.iter() {
                    cons(e);
                }
            }
        }
    }

    /// Iterates over all units in a circle around this position.
    /// `nearby(@Nullable Team team, float x, float y, float radius, Cons<Unit> cons)`
    pub fn nearby_team(team: Option<&'static Team>, x: f32, y: f32, radius: f32, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        Self::nearby_team_rect(team, x - radius, y - radius, radius * 2.0, radius * 2.0, &mut |unit| {
            if unit.within_xy(x, y, radius + unit.hit_size() / 2.0) {
                cons(unit);
            }
        });
    }

    /// Iterates over all units in a rectangle.
    /// `nearby(float x, float y, float width, float height, Cons<Unit> cons)`
    pub fn nearby_rect(x: f32, y: f32, width: f32, height: f32, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        Groups::unit().intersect_each(x, y, width, height, cons);
    }

    /// Iterates over all units in a rectangle.
    /// @return whether a unit was found.
    /// `nearbyCheck(float x, float y, float width, float height, Boolf<Unit> cons)`
    pub fn nearby_check(x: f32, y: f32, width: f32, height: f32, cons: &mut dyn FnMut(&Rc<dyn Unitc>) -> bool) -> bool {
        Groups::unit().intersect_until(x, y, width, height, cons)
    }

    /// Iterates over all units in a rectangle.
    /// `nearby(Rect rect, Cons<Unit> cons)`
    pub fn nearby_rect_obj(rect: &Rect, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        Self::nearby_rect(rect.x, rect.y, rect.width, rect.height, cons);
    }

    /// Iterates over all units that are enemies of this team.
    /// `nearbyEnemies(Team team, float x, float y, float width, float height, Cons<Unit> cons)`
    pub fn nearby_enemies_rect(team: &'static Team, x: f32, y: f32, width: f32, height: f32, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        let present = Vars::state().teams.present.borrow().clone();
        for other in present {
            if !std::ptr::eq(other.team, team) {
                Self::nearby_team_rect(Some(other.team), x, y, width, height, cons);
            }
        }
    }

    /// Iterates over all units that are enemies of this team.
    /// `nearbyEnemies(Team team, float x, float y, float radius, Cons<Unit> cons)`
    pub fn nearby_enemies(team: &'static Team, x: f32, y: f32, radius: f32, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        Self::nearby_enemies_rect(team, x - radius, y - radius, radius * 2.0, radius * 2.0, &mut |u| {
            if u.within_xy(x, y, radius + u.hit_size() / 2.0) {
                cons(u);
            }
        });
    }

    /// Iterates over all units that are enemies of this team.
    /// `nearbyEnemies(Team team, Rect rect, Cons<Unit> cons)`
    pub fn nearby_enemies_rect_obj(team: &'static Team, rect: &Rect, cons: &mut dyn FnMut(&Rc<dyn Unitc>)) {
        Self::nearby_enemies_rect(team, rect.x, rect.y, rect.width, rect.height, cons);
    }

    /// @return whether there is an enemy in this rectangle.
    /// `nearEnemy(Team team, float x, float y, float width, float height)`
    pub fn near_enemy(team: &'static Team, x: f32, y: f32, width: f32, height: f32) -> bool {
        let present = Vars::state().teams.present.borrow();
        for other in present.iter() {
            if !std::ptr::eq(other.team, team) && !std::ptr::eq(other.team, Team::derelict()) {
                if other.tree().any(x, y, width, height) {
                    return true;
                }
                if other.turret_tree.borrow().as_ref().is_some_and(|t| t.any(x, y, width, height)) {
                    return true;
                }
            }
        }
        false
    }
}
