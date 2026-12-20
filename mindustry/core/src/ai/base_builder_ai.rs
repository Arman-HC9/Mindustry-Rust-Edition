// port of: Mindustry-160.8/core/src/mindustry/ai/BaseBuilderAI.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_set::IntSet;
use arc_core::util::interval::Interval;

use crate::ai::base_registry::BasePart;
use crate::ai::pathfinder::{costGround, fieldCore};
use crate::content::fx::Fx;
use crate::core::world::World;
use crate::ctype::content::ContentT;
use crate::game::schematics::Schematics;
use crate::game::team::Team;
use crate::game::teams::BlockPlan;
use crate::vars::Vars;
use crate::world::build_::Build;
use crate::world::edges::Edges;
use crate::world::tile::Tile;

const ATTEMPTS: i32 = 6;
const CORE_UNIT_MULTIPLIER: i32 = 2;
const EMPTY_CHANCE: f64 = 0.01;
const TIMER_STEP: i32 = 0;
const TIMER_SPAWN: i32 = 1;
const TIMER_REFRESH_PATH: i32 = 2;
const PLACE_INTERVAL_MIN: f32 = 12.0;
const PLACE_INTERVAL_MAX: f32 = 2.0;
const PATH_STEP: i32 = 50;

/// `BaseBuilderAI`
pub struct BaseBuilderAI {
    found_path: Cell<bool>,
    team: &'static Team,
    timer: RefCell<Interval>,
    path: RefCell<IntSet>,
    calc_path: RefCell<IntSet>,
    calc_tile: RefCell<Option<Rc<Tile>>>,
    calculating: Cell<bool>,
    started_calculating: Cell<bool>,
    calc_count: Cell<i32>,
    total_calcs: Cell<i32>,
}

impl BaseBuilderAI {
    /// `BaseBuilderAI(TeamData data)`
    pub fn new(team: &'static Team) -> BaseBuilderAI {
        BaseBuilderAI {
            found_path: Cell::new(false),
            team,
            timer: RefCell::new(Interval::with_capacity(4)),
            path: RefCell::new(IntSet::new()),
            calc_path: RefCell::new(IntSet::new()),
            calc_tile: RefCell::new(None),
            calculating: Cell::new(false),
            started_calculating: Cell::new(false),
            calc_count: Cell::new(0),
            total_calcs: Cell::new(0),
        }
    }

    /// `update()`
    pub fn update(&self) {
        let data = self.team.data();

        // fill cores.
        if !self.team.cores().is_empty() {
            let core = self.team.cores()[0].clone();
            for item in Vars::content().items() {
                core.items().as_ref().unwrap().set(item, core.get_maximum_accepted(item));
            }
        }

        if self.team.rules().ai_core_spawn && self.timer.borrow_mut().get_id(TIMER_SPAWN, 60.0 * 6.0) && data.has_core() {
            let core = data.core().unwrap();
            let block = (core.block() as &dyn ContentT).find_class::<crate::world::blocks::storage::core_block::CoreBlock>().expect("CoreBlock");
            let unit_type = block.unit_type.get().expect("unitType");
            let core_units = data.count_type(unit_type);

            // create AI core unit(s)
            if !Vars::state().is_editor() && core_units < data.cores.borrow().len() as i32 * CORE_UNIT_MULTIPLIER {
                let unit = unit_type.create(self.team);
                let cores = data.cores.borrow();
                let c = &cores[Mathf::random_int(cores.len() as i32 - 1) as usize];
                unit.set(c.x(), c.y());
                unit.add();
                Fx::spawn().at(unit.x(), unit.y());
            }
        }

        // refresh path
        if !self.calculating.get() && (self.timer.borrow_mut().get_id(TIMER_REFRESH_PATH, 3.0 * arc_core::util::time::toMinutes) || !self.started_calculating.get()) && data.has_core() {
            self.calculating.set(true);
            self.started_calculating.set(true);
            self.calc_path.borrow_mut().clear();
        }

        // didn't find tile in time
        let world = Vars::world();
        if self.calculating.get() && self.calc_count.get() >= world.width() * world.height() {
            self.calculating.set(false);
            self.calc_count.set(0);
            self.calc_path.borrow_mut().clear();
            self.total_calcs.set(self.total_calcs.get() + 1);
        }

        // calculate path for units so schematics are not placed on it
        if self.calculating.get() {
            if self.calc_tile.borrow().is_none() {
                Vars::spawner().each_ground_spawn(|x, y| *self.calc_tile.borrow_mut() = world.tile(x, y));
                if self.calc_tile.borrow().is_none() {
                    self.calculating.set(false);
                }
            } else {
                let field = Vars::pathfinder().get_field(self.team, costGround, fieldCore);

                if field.has_complete_weights() {
                    let weights = field.complete_weights.borrow();
                    for _ in 0..PATH_STEP {
                        let mut min_cost = i32::MAX;
                        let calc = self.calc_tile.borrow().clone().unwrap();
                        let (cx, cy) = (calc.x.get() as i32, calc.y.get() as i32);
                        let mut found_any = false;
                        for p in geometry::d4.iter() {
                            let (nx, ny) = (cx + p.x, cy + p.y);
                            let packed = world.pack_array(nx, ny);

                            let other = world.tile(nx, ny);
                            if let Some(other) = other {
                                if weights[packed as usize] < min_cost && weights[packed as usize] != -1 {
                                    min_cost = weights[packed as usize];
                                    *self.calc_tile.borrow_mut() = Some(other);
                                    found_any = true;
                                }
                            }
                        }

                        // didn't find anything, break out of loop, this will trigger a clear later
                        if !found_any {
                            self.calc_count.set(i32::MAX);
                            break;
                        }

                        let calc = self.calc_tile.borrow().clone().unwrap();
                        self.calc_path.borrow_mut().add(calc.pos());
                        for p in geometry::d8.iter() {
                            self.calc_path.borrow_mut().add(Point2::pack(p.x + calc.x.get() as i32, p.y + calc.y.get() as i32));
                        }

                        // found the end.
                        if let Some(b) = calc.build() {
                            if b.find_class::<crate::world::blocks::storage::core_block::CoreBuild>().is_some() && !std::ptr::eq(b.team(), self.team) {
                                // clean up calculations and flush results
                                self.calculating.set(false);
                                self.calc_count.set(0);
                                {
                                    let mut path = self.path.borrow_mut();
                                    path.clear();
                                    path.add_all_set(&self.calc_path.borrow());
                                }
                                self.calc_path.borrow_mut().clear();
                                *self.calc_tile.borrow_mut() = None;
                                self.total_calcs.set(self.total_calcs.get() + 1);
                                self.found_path.set(true);

                                break;
                            }
                        }

                        self.calc_count.set(self.calc_count.get() + 1);
                    }
                }
            }
        }

        // only schedule when there's something to build.
        if (self.found_path.get() || !self.calculating.get())
            && data.plans.borrow().is_empty()
            && self.timer.borrow_mut().get_id(TIMER_STEP, Mathf::lerp(PLACE_INTERVAL_MIN, PLACE_INTERVAL_MAX, self.team.rules().build_ai_tier))
        {
            for _ in 0..ATTEMPTS {
                let range = 150;

                let Some((px, py)) = self.random_position() else { return }; // when there are no random positions, do nothing.

                let mut v = Vec2::default();
                v.rnd(Mathf::random_int(range) as f32);
                let wx = (World::to_tile(px) as f32 + v.x) as i32;
                let wy = (World::to_tile(py) as f32 + v.y) as i32;
                let tile = Vars::world().tiles().getc(wx, wy);

                // try not to block the spawn point
                if Vars::spawner().get_spawns().iter().any(|t| t.within_pos(&*tile, Vars::tilesize as f32 * 40.0)) {
                    continue;
                }

                let mut parts: Option<Vec<Rc<BasePart>>> = None;

                // pick a completely random base part, and place it a random location
                // ((yes, very intelligent))
                if let Some(drop) = Tile::drop(&tile) {
                    let for_res = Vars::bases().for_resource(drop);
                    if !for_res.is_empty() {
                        parts = Some(for_res);
                    }
                }
                if parts.is_none() && Mathf::chance(EMPTY_CHANCE) {
                    parts = Some(Vars::bases().parts.clone());
                }

                if let Some(parts) = parts {
                    if parts.is_empty() {
                        continue;
                    }
                    let part = &parts[Mathf::random_int(parts.len() as i32 - 1) as usize];
                    if self.try_place(part, tile.x.get() as i32, tile.y.get() as i32) {
                        break;
                    }
                }
            }
        }
    }

    /// @return a random position from which to seed building.
    fn random_position(&self) -> Option<(f32, f32)> {
        let data = self.team.data();
        if data.has_core() {
            let cores = data.cores.borrow();
            let c = &cores[Mathf::random_int(cores.len() as i32 - 1) as usize];
            Some((c.x(), c.y()))
        } else if std::ptr::eq(self.team, Vars::state().rules.wave_team) {
            let spawns = Vars::spawner().get_spawns();
            spawns.random().map(|t| (t.get_x(), t.get_y()))
        } else {
            None
        }
    }

    fn try_place(&self, part: &BasePart, x: i32, y: i32) -> bool {
        let data = self.team.data();
        let rotation = Mathf::range_int(2);
        let axis = Vec2::new((part.schematic.width / 2) as f32, (part.schematic.height / 2) as f32);
        let axis = Vec2::new(axis.x.trunc(), axis.y.trunc());
        let result = Schematics::rotate(&part.schematic, rotation);
        let rotdeg = rotation * 90;
        let mut rotator = Vec2::new(part.center_x as f32, part.center_y as f32);
        rotator.rotate_around(&axis, rotdeg as f32);
        // bottom left schematic corner
        let cx = x - rotator.x as i32;
        let cy = y - rotator.y as i32;

        // check valid placeability
        for tile in result.tiles.iter() {
            let real_x = tile.x as i32 + cx;
            let real_y = tile.y as i32 + cy;
            if !Build::valid_place(tile.block, self.team, real_x, real_y, tile.rotation as i32) {
                return false;
            }
            let wtile = Vars::world().tile(real_x, real_y);

            let cb = tile.block as &dyn ContentT;
            if cb.find_class::<crate::world::blocks::payloads::payload_conveyor::PayloadConveyor>().is_some() || cb.find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().is_some() {
                // near a building
                for point in Edges::get_edges(tile.block.size.get()) {
                    if Vars::world().build(tile.x as i32 + point.x, tile.y as i32 + point.y).is_some() {
                        return false;
                    }
                }
            }

            // may intersect AI path
            if tile.block.solid.get() {
                if let Some(wtile) = wtile {
                    let mut hit = false;
                    wtile.get_linked_tiles_as(tile.block, |t| {
                        if self.path.borrow().contains(t.pos()) {
                            hit = true;
                        }
                    });
                    if hit {
                        return false;
                    }
                }
            }
        }

        // make sure at least X% of resource requirements are met
        let mut correct = 0;
        let mut incorrect = 0;
        let mut any_drills = false;

        if let Some(required) = part.required {
            if required.find_class::<crate::type_::item::Item>().is_some() {
                for tile in result.tiles.iter() {
                    if (tile.block as &dyn ContentT).find_class::<crate::world::blocks::production::drill::Drill>().is_some() {
                        any_drills = true;

                        tile.block.iterate_taken(tile.x as i32 + cx, tile.y as i32 + cy, |ex, ey| {
                            let res = Vars::world().raw_tile(ex, ey);
                            match Tile::drop(&res) {
                                Some(d) if std::ptr::addr_eq(d as *const _ as *const (), required as *const dyn ContentT as *const ()) => correct += 1,
                                Some(_) => incorrect += 1,
                                None => {}
                            }
                        });
                    }
                }
            }
        }

        // fail if not enough fit requirements
        if any_drills && (incorrect != 0 || correct == 0) {
            return false;
        }

        // queue it
        for tile in result.tiles.iter() {
            data.plans.borrow_mut().push_back(BlockPlan::new(cx + tile.x as i32, cy + tile.y as i32, tile.rotation as i16, tile.block, tile.config.clone()));
        }

        true
    }
}
