// port of: Mindustry-160.8/core/src/mindustry/world/Build.java

// PORT-INCOMPLETE: `fogControl.isVisibleTile/isDiscovered` (fog of war not ported: every tile counts as visible and
// discovered), `Call.beginBreak/beginPlace` run locally, `unit.getControllerName()` of `lastAccessed`.

use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;

use crate::content::blocks::Blocks;
use crate::content::fx::Fx;
use crate::content::liquids::Liquids;
use crate::entities::units_class::Units;
use crate::game::event_type::{BlockBuildBeginEvent, BlockBuildEndEvent, BuildRotateEvent};
use crate::game::team::Team;
use crate::gen_::{Buildingc, Unitc};
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::construct_block::{ConstructBlock, ConstructBuild};
use crate::world::edges::Edges;

/// `Build`
pub struct Build;

impl Build {
    /// `beginBreak(Unit unit, Team team, int x, int y)`
    #[mindustry_attrs::remote(called = server, packet = "BeginBreakCallPacket")]
    pub fn begin_break(unit: Option<Rc<dyn Unitc>>, team: Option<&'static Team>, x: i32, y: i32) {
        let team = team.expect("NullPointerException: team");
        let unit = unit.as_ref();
        if !Self::valid_break(team, x, y) {
            return;
        }

        let Some(tile) = Vars::world().tile_building(x, y) else { return };

        // this should never happen, but it doesn't hurt to check for links
        let mut prev_percent = 1.0;

        if let Some(b) = tile.build() {
            prev_percent = b.healthf();
        }

        let rotation = tile.build().map_or(0, |b| b.rotation());
        let previous = tile.block();

        // instantly deconstruct if necessary
        if previous.instant_deconstruct.get() {
            ConstructBlock::deconstruct_finish(Some(tile.clone()), Some(previous), unit.cloned());
            return;
        }

        let sub = ConstructBlock::get(previous.size.get()).expect("ConstructBlock");
        let mut prev_build: Vec<Rc<dyn Buildingc>> = Vec::with_capacity(1);

        if let Some(b) = tile.build() {
            prev_build.push(b.clone());
            b.on_deconstructed(unit);
            b.set_dead(true);
        }

        tile.set_block_rot(sub, team, rotation);
        let build = tile.build().expect("ConstructBuild");
        let cb = build.find_class::<ConstructBuild>().expect("ConstructBuild");
        cb.set_deconstruct(&*build, previous);
        *cb.prev_build.borrow_mut() = Some(prev_build);
        build.set_health(build.max_health() * prev_percent);

        if let Some(name) = unit.and_then(|u| u.get_controller_name()) {
            build.set_last_accessed(Some(name));
        }

        Events::fire(&BlockBuildBeginEvent { tile: tile.clone(), team, unit: unit.cloned(), breaking: true });
    }

    /// Places a ConstructBlock at this location. To preserve bandwidth, a config is only passed in the case of instant-place blocks.
    /// `beginPlace(Unit unit, Block result, Team team, int x, int y, int rotation, Object placeConfig)`
    #[mindustry_attrs::remote(called = server, packet = "BeginPlaceCallPacket")]
    pub fn begin_place(unit: Option<Rc<dyn Unitc>>, result: Option<&'static dyn BlockT>, team: Option<&'static Team>, x: i32, y: i32, rotation: i32, place_config: Option<JObj>) {
        let (Some(result), Some(team)) = (result, team) else { return };
        let unit = unit.as_ref();
        if !Self::valid_place(result, team, x, y, rotation) {
            return;
        }

        let Some(tile) = Vars::world().tile(x, y) else { return };

        // auto-rotate the block to the correct orientation and bail out
        if std::ptr::eq(tile.team(), team) && std::ptr::addr_eq(tile.block() as *const dyn BlockT, result as *const dyn BlockT) && tile.build().is_some() && tile.block().quick_rotate.get() {
            let build = tile.build().unwrap();
            if let Some(name) = unit.and_then(|u| u.get_controller_name()) {
                build.set_last_accessed(Some(name));
            }

            let previous = build.rotation();
            build.set_rotation(Mathf::mod_int(rotation, 4));
            build.update_proximity();
            build.no_sleep();

            Fx::rotate_block().at_rot(build.x(), build.y(), build.block().size.get() as f32);
            Events::fire(&BuildRotateEvent { build: build.clone(), unit: unit.cloned(), previous });

            if !Vars::headless() {
                crate::gen_::Sounds::blockRotate().at_pos_volume(&*build, 1.0 + Mathf::range(0.1), 1.0);
            }

            return;
        }

        // repair derelict tile
        if std::ptr::eq(tile.team(), Team::derelict())
            && !std::ptr::eq(team, Team::derelict())
            && std::ptr::addr_eq(tile.block() as *const dyn BlockT, result as *const dyn BlockT)
            && tile.build().is_some()
            && tile.block().allow_derelict_repair.get()
            && Vars::state().rules.derelict_repair
        {
            let build = tile.build().unwrap();
            build.set_rotation(rotation);
            build.change_team(team);
            build.set_enabled(true);

            if build.power().is_some() {
                build.power().as_mut().unwrap().links.clear();
                build.power_graph_removed();
            }

            build.check_allow_update();
            build.update_proximity();
            build.on_repaired();
            Vars::world().tile_changes.set(Vars::world().tile_changes.get().wrapping_add(1)); // repair should count as a tile change

            if let Some(name) = unit.and_then(|u| u.get_controller_name()) {
                build.set_last_accessed(Some(name));
            }

            if Vars::fog_control().is_visible_tile(Some(team), tile.x.get() as i32, tile.y.get() as i32) {
                result.place_effect.get().at_rot(tile.drawx(), tile.drawy(), result.size.get() as f32);
                Fx::rotate_block().at_rot(build.x(), build.y(), build.block().size.get() as f32);
                ConstructBlock::play_repair_sound(team, &tile);
            }

            Events::fire(&BlockBuildEndEvent { tile: tile.clone(), unit: unit.cloned(), team, breaking: false, config: build.config() });

            return;
        }

        // break all props in the way
        tile.get_linked_tiles_as(result, |out| {
            if !std::ptr::addr_eq(out.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) && out.block().always_replace.get() {
                out.block().break_effect.get().at_color(out.drawx(), out.drawy(), out.block().map_color.get());
                out.remove();
            }
        });

        // complete it immediately
        if result.instant_build.get() {
            Events::fire(&BlockBuildBeginEvent { tile: tile.clone(), team, unit: unit.cloned(), breaking: false });
            result.place_began(&tile, Some(tile.block()), unit);
            ConstructBlock::construct_finish(Some(tile.clone()), Some(result), unit.cloned(), rotation as i8, Some(team), place_config);
            return;
        }

        let previous = tile.block();
        let sub = ConstructBlock::get(result.size.get()).expect("ConstructBlock");
        let mut prev_build: Vec<Rc<dyn Buildingc>> = Vec::with_capacity(9);

        result.before_place_began(&tile, Some(previous));

        let mut tmp: Vec<i32> = Vec::new();
        tile.get_linked_tiles_as(result, |t| {
            if let Some(b) = t.build() {
                if std::ptr::eq(b.team(), team) && !tmp.contains(&b.id()) {
                    tmp.push(b.id());
                    prev_build.push(b);
                }
            }
        });

        tile.set_block_rot(sub, team, rotation);
        let build = tile.build().expect("ConstructBuild");
        let cb = build.find_class::<ConstructBuild>().expect("ConstructBuild");
        cb.set_construct(&*build, if previous.size.get() == sub.size.get() { previous } else { Blocks::air() }, result);
        *cb.prev_build.borrow_mut() = Some(prev_build);

        if let Some(name) = unit.and_then(|u| u.get_controller_name()) {
            build.set_last_accessed(Some(name));
        }

        Events::fire(&BlockBuildBeginEvent { tile: tile.clone(), team, unit: unit.cloned(), breaking: false });

        result.place_began(&tile, Some(previous), unit);
    }

    /// @return whether a tile can be placed at this location by this team.
    /// `validPlace(Block type, Team team, int x, int y, int rotation)`
    pub fn valid_place(type_: &'static dyn BlockT, team: &'static Team, x: i32, y: i32, rotation: i32) -> bool {
        Self::valid_place_visible(type_, team, x, y, rotation, true)
    }

    /// `validPlace(Block type, Team team, int x, int y, int rotation, boolean checkVisible)`
    pub fn valid_place_visible(type_: &'static dyn BlockT, team: &'static Team, x: i32, y: i32, rotation: i32, check_visible: bool) -> bool {
        Self::valid_place_full(type_, team, x, y, rotation, check_visible, true)
    }

    /// `validPlace(Block type, Team team, int x, int y, int rotation, boolean checkVisible, boolean checkCoreRadius)`
    pub fn valid_place_full(type_: &'static dyn BlockT, team: &'static Team, x: i32, y: i32, rotation: i32, check_visible: bool, check_core_radius: bool) -> bool {
        Self::valid_place_ignore_units(type_, team, x, y, rotation, check_visible, check_core_radius) && Self::check_no_unit_overlap(type_, x, y)
    }

    /// `checkNoUnitOverlap(Block type, int x, int y)`
    pub fn check_no_unit_overlap(type_: &'static dyn BlockT, x: i32, y: i32) -> bool {
        let ts = Vars::tilesize as f32;
        let size = type_.size.get() as f32;
        (!type_.solid.get() && !type_.solidifes.get()) || !Units::any_entities_rect(x as f32 * ts + type_.offset.get() - size * ts / 2.0, y as f32 * ts + type_.offset.get() - size * ts / 2.0, size * ts, size * ts)
    }

    /// @return whether a tile can be placed at this location by this team. Ignores units at this location.
    /// `validPlaceIgnoreUnits(Block type, Team team, int x, int y, int rotation, boolean checkVisible, boolean checkCoreRadius)`
    pub fn valid_place_ignore_units(type_: &'static dyn BlockT, team: &'static Team, x: i32, y: i32, rotation: i32, check_visible: bool, check_core_radius: bool) -> bool {
        let rules = &Vars::state().rules;
        let ts = Vars::tilesize as f32;

        // the wave team can build whatever they want as long as it's visible - banned blocks are not applicable
        if !rules.editor
            && (check_visible
                && (!type_.environment_buildable() || (!type_.is_placeable() && !(rules.waves && std::ptr::eq(team, rules.wave_team) && type_.is_visible()))))
        {
            return false;
        }

        if !rules.editor && check_core_radius && !(!check_visible && std::ptr::eq(team, Team::derelict())) {
            // find closest core, if it doesn't match the team, placing is not legal
            if rules.polygon_core_protection {
                let mut mindst = f32::MAX;
                let mut closest: Option<Rc<dyn Buildingc>> = None;
                let active: Vec<_> = Vars::state().teams.active.borrow().clone();
                for data in active {
                    if !data.team.rules().protect_cores {
                        continue;
                    }

                    for tile in data.cores.borrow().iter() {
                        let dst = tile.dst2_xy(x as f32 * ts + type_.offset.get(), y as f32 * ts + type_.offset.get());
                        if dst < mindst {
                            closest = Some(tile.clone());
                            mindst = dst;
                        }
                    }
                }

                if closest.is_some_and(|c| !std::ptr::eq(c.team(), team)) {
                    return false;
                }
            } else if Vars::state().teams.any_enemy_cores_within_build_radius(team, x as f32 * ts + type_.offset.get(), y as f32 * ts + type_.offset.get()) {
                return false;
            }
        }

        let Some(tile) = Vars::world().tile(x, y) else { return false };

        // campaign darkness check
        // PORT-INCOMPLETE: none (kept below)
        if !type_.can_place_on(&tile, team, rotation) {
            return false;
        }

        // floors have different checks
        if type_.is_floor() {
            return if type_.is_overlay() { !std::ptr::addr_eq(tile.overlay() as *const _ as *const dyn BlockT, type_ as *const dyn BlockT) } else { !std::ptr::addr_eq(tile.floor() as *const _ as *const dyn BlockT, type_ as *const dyn BlockT) };
        }

        // campaign darkness check
        if !type_.ignore_build_darkness.get() && Vars::world().get_darkness(x, y) >= 3.0 {
            return false;
        }

        if !type_.requires_water.get() && !Self::contacts_shallows(tile.x.get() as i32, tile.y.get() as i32, type_) && !type_.placeable_liquid.get() {
            return false;
        }

        // check limits for non-AI teams
        if type_.is_over_placement_limit(team) {
            return false;
        }

        let size = type_.size.get();
        let offsetx = -(size - 1) / 2;
        let offsety = -(size - 1) / 2;

        for dx in 0..size {
            for dy in 0..size {
                let wx = dx + offsetx + tile.x.get() as i32;
                let wy = dy + offsety + tile.y.get() as i32;

                let Some(check) = Vars::world().tile(wx, wy) else { return false }; // nothing there
                let cblock = check.block();
                let same_block = std::ptr::addr_eq(type_ as *const dyn BlockT, cblock as *const dyn BlockT);
                let check_team = check.team();
                let derelict = Team::derelict();
                let build = check.build();

                let construct_same = build.as_ref().and_then(|b| b.find_class::<ConstructBuild>()).is_some_and(|cb| {
                    std::ptr::addr_eq(cb.current.get() as *const dyn BlockT, type_ as *const dyn BlockT) && check.center_x() == tile.x.get() as i32 && check.center_y() == tile.y.get() as i32
                });
                let replaceable = type_.can_replace(cblock) || build.as_ref().is_some_and(|b| b.can_be_replaced(type_)) || (same_block && !std::ptr::eq(team, derelict) && std::ptr::eq(check_team, derelict));
                let mut r1 = Rect::default();
                let mut r2 = Rect::default();
                let bounds_ok = type_.bounds(tile.x.get() as i32, tile.y.get() as i32, &mut r1).grow(0.01).contains_rect(cblock.bounds(check.center_x(), check.center_y(), &mut r2));

                if (size == 2 && Vars::world().get_darkness(wx, wy) >= 3.0)
                    || (rules.static_fog && rules.fog && !Vars::fog_control().is_discovered(Some(team), wx, wy))
                    || (check.floor().is_deep() && !type_.floating.get() && !type_.requires_water.get() && !type_.placeable_liquid.get()) // deep water
                    || (!rules.derelict_repair && std::ptr::eq(check_team, derelict) && build.is_some())
                    || (same_block && build.as_ref().is_some_and(|b| rotation == b.rotation()) && type_.rotate.get() && !(same_block && !std::ptr::eq(team, derelict) && std::ptr::eq(check_team, derelict))) // same block, same rotation
                    || !check.interactable(team) // cannot interact
                    || (!check.floor().placeable_on.get() && !type_.ignore_build_darkness.get()) // solid floor
                    // when you have a payload, you cannot place blocks on things, even if normal placement rules allow it.
                    || (!check_visible && check_core_radius && !cblock.always_replace.get())
                    || !((replaceable || construct_same) && bounds_ok) // no replacement
                    || (type_.requires_water.get() && !check.floor().liquid_drop.get().is_some_and(|d| std::ptr::addr_eq(d as *const dyn crate::type_::liquid::LiquidT, Liquids::water() as *const dyn crate::type_::liquid::LiquidT))) // requires water but none found
                {
                    return false;
                }
            }
        }

        !(rules.place_range_check && check_core_radius && !Vars::state().is_editor() && Self::get_enemy_overlap(type_, team, x, y).is_some())
    }

    /// `getEnemyOverlap(Block block, Team team, int x, int y)`
    pub fn get_enemy_overlap(block: &'static dyn BlockT, team: &'static Team, x: i32, y: i32) -> Option<Rc<dyn Buildingc>> {
        let ts = Vars::tilesize as f32;
        Vars::indexer().find_enemy_tile(team, x as f32 * ts + block.size.get() as f32, y as f32 * ts + block.size.get() as f32, block.place_overlap_range.get() + 4.0, |b| b.team().rules().check_placement)
    }

    /// `contactsGround(int x, int y, Block block)`
    pub fn contacts_ground(x: i32, y: i32, block: &'static dyn BlockT) -> bool {
        if block.is_multiblock() {
            for point in Edges::get_edges(block.size.get()) {
                if let Some(tile) = Vars::world().tile(x + point.x, y + point.y) {
                    if !tile.floor().is_liquid.get() {
                        return true;
                    }
                }
            }
        } else {
            for i in 0..4 {
                let point = Geometry::d4(i);
                if let Some(tile) = Vars::world().tile(x + point.x, y + point.y) {
                    if !tile.floor().is_liquid.get() {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// `contactsShallows(int x, int y, Block block)`
    pub fn contacts_shallows(x: i32, y: i32, block: &'static dyn BlockT) -> bool {
        if block.is_multiblock() {
            for point in block.get_inside_edges() {
                if let Some(tile) = Vars::world().tile(x + point.x, y + point.y) {
                    if !tile.floor().is_deep() {
                        return true;
                    }
                }
            }

            for point in block.get_edges() {
                if let Some(tile) = Vars::world().tile(x + point.x, y + point.y) {
                    if !tile.floor().is_deep() {
                        return true;
                    }
                }
            }
        } else {
            for i in 0..4 {
                let point = Geometry::d4(i);
                if let Some(tile) = Vars::world().tile(x + point.x, y + point.y) {
                    if !tile.floor().is_deep() {
                        return true;
                    }
                }
            }

            return Vars::world().tile(x, y).is_some_and(|t| !t.floor().is_deep());
        }

        false
    }

    /// @return whether the tile at this position is breakable by this team
    /// `validBreak(Team team, int x, int y)`
    pub fn valid_break(team: &'static Team, x: i32, y: i32) -> bool {
        let Some(tile) = Vars::world().tile(x, y) else { return false };
        !std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT)
            && (tile.block().can_break(&tile) && (tile.breakable() || Vars::state().rules.allow_environment_deconstruct))
            && tile.interactable(team)
    }
}
