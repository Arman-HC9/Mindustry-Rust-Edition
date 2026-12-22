// port of: Mindustry-160.8/core/src/mindustry/maps/generators/BaseGenerator.java

//! Port notes: the `static` axis/rotator vectors are locals; `insanity` is the constant `false` of the Java field.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::struct_::seq::Seq;

use crate::ai::astar::Astar;
use crate::ai::base_registry::BasePart;
use crate::content::blocks::Blocks;
use crate::ctype::content::{same, ContentExt, ContentT};
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::schematic::Stile;
use crate::game::schematics::Schematics;
use crate::game::team::Team;
use crate::type_::item::Item;
use crate::type_::sector::Sector;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::defense::door::Door;
use crate::world::blocks::defense::shock_mine::ShockMine;
use crate::world::blocks::defense::wall::Wall;
use crate::world::blocks::payloads::payload_block::PayloadBlock;
use crate::world::blocks::payloads::payload_conveyor::PayloadConveyor;
use crate::world::blocks::power::battery::Battery;
use crate::world::blocks::power::power_node::PowerNode;
use crate::world::blocks::production::drill::Drill;
use crate::world::meta::attribute::Attribute;
use crate::world::meta::build_visibility::BuildVisibility;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;

/// A shared `Rand` the `tryPlace` callbacks may also use (they borrow it between the calls of `tryPlace`).
pub trait RandCell {
    /// `range(int amount)`
    fn range_int(&self, amount: i32) -> i32;
}

impl RandCell for RefCell<Rand> {
    fn range_int(&self, amount: i32) -> i32 {
        self.borrow_mut().range_int(amount)
    }
}

/// `Mathf.rand`
pub struct MathfRand;

impl RandCell for MathfRand {
    fn range_int(&self, amount: i32) -> i32 {
        Mathf::rand().range_int(amount)
    }
}

const RANGE: i32 = 180;
const INSANITY: bool = false;

fn is<T: 'static>(b: &'static dyn BlockT) -> bool {
    (b as &dyn ContentT).find_class::<T>().is_some()
}

pub struct BaseGenerator {
    tiles: RefCell<Option<Rc<Tiles>>>,
    cores: RefCell<Vec<Rc<Tile>>>,
    _unused: Cell<()>,
}

impl Default for BaseGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseGenerator {
    pub fn new() -> Self {
        Self { tiles: RefCell::new(None), cores: RefCell::new(Vec::new()), _unused: Cell::new(()) }
    }

    /// `getDifficultyWall(int size, float difficulty)`
    pub fn get_difficulty_wall(size: i32, difficulty: f32) -> &'static dyn BlockT {
        let planet = Vars::state().get_planet();
        let mut walls_small: Seq<&'static dyn BlockT> = Seq::new();
        for b in Vars::content().blocks().iter().copied() {
            if is::<Wall>(b)
                && (b as &dyn ContentT).is_vanilla()
                && b.block().size.get() == size
                && !b.block().insulated.get()
                && std::ptr::eq(b.block().build_visibility.get(), BuildVisibility::shown())
                && !is::<Door>(b)
                && b.is_on_planet(planet)
            {
                walls_small.add(b);
            }
        }
        // `sort(b -> b.buildTime)`: stable sort by Float.compare
        walls_small.sort_by(|a, b| arc_core::rt::java::float_compare(a.block().build_time.get(), b.block().build_time.get()));
        *walls_small.get_frac(difficulty * 0.91).expect("empty walls")
    }

    pub fn generate(&self, tiles: &Rc<Tiles>, cores: Vec<Rc<Tile>>, spawn: &Rc<Tile>, team: &'static Team, sector: &Sector, difficulty: f32) {
        *self.tiles.borrow_mut() = Some(tiles.clone());
        *self.cores.borrow_mut() = cores.clone();

        let bases = Vars::bases();
        // don't generate bases when there are no loaded schematics
        if bases.cores.is_empty() {
            return;
        }

        Mathf::rand().set_seed(sector.id as i64);
        Mathf::rand().next_double();

        let bracket_range = 0.17f32;
        let base_chance = Mathf::lerp(0.7, 2.1, difficulty);
        let wall_angle = 70; // 180 for full coverage
        let resource_chance = 0.5 * base_chance as f64;
        let non_resource_chance = 0.002 * base_chance as f64;
        let passes = if (difficulty as f64) < 0.4 { 1 } else if (difficulty as f64) < 0.8 { 3 } else { 5 };

        let wall = Self::get_difficulty_wall(1, difficulty);
        let _wall_large = Self::get_difficulty_wall(2, difficulty);
        let wall_large = _wall_large;

        for tile in cores.iter() {
            tile.clear_overlay();
            let idx = (difficulty + Mathf::rand().range(0.4)) / 1.4;
            let part = bases.cores[Mathf::clamp_int((idx * bases.cores.len() as f32) as i32, 0, bases.cores.len() as i32 - 1) as usize].clone();
            Schematics::place_loadout_check(&part.schematic, tile.x.get() as i32, tile.y.get() as i32, team, false);

            // fill core with every type of item (even non-material)
            let entity = tile.build().unwrap();
            for item in Vars::content().items().iter().copied() {
                entity.items().as_ref().unwrap().add(item, entity.block().block().item_capacity.get());
            }
        }

        for _ in 0..passes {
            // random schematics
            self.pass(&mut |tile| {
                if !tile.block().block().always_replace.get() {
                    return;
                }

                let drop = Tile::drop(tile);
                let liquid = tile.floor().liquid_drop.get();
                let has_drop = tile.overlay().item_drop.get().is_some()
                    || (drop.is_some() && Mathf::rand().chance(non_resource_chance))
                    || (liquid.is_some() && Mathf::rand().chance(non_resource_chance * 2.0));
                if has_drop && Mathf::rand().chance(resource_chance) {
                    let res: &'static dyn ContentT = match Tile::drop(tile) {
                        Some(d) => d,
                        None => tile.floor().liquid_drop.get().unwrap(),
                    };
                    let parts = bases.for_resource(res);
                    if !parts.is_empty() {
                        let idx = difficulty + Mathf::rand().range(bracket_range);
                        let part = &parts[Mathf::clamp_int((idx * parts.len() as f32) as i32, 0, parts.len() as i32 - 1) as usize];
                        Self::try_place(part, tile.x.get() as i32, tile.y.get() as i32, team, &MathfRand);
                    }
                } else if Mathf::rand().chance(non_resource_chance) {
                    let idx = Mathf::rand().random(1.0);
                    let part = &bases.parts[Mathf::clamp_int((idx * bases.parts.len() as f32) as i32, 0, bases.parts.len() as i32 - 1) as usize];
                    Self::try_place(part, tile.x.get() as i32, tile.y.get() as i32, team, &MathfRand);
                }
            });
        }

        // replace walls with the correct type (disabled)

        if wall_angle > 0 {
            // small walls
            self.pass(&mut |tile| {
                if tile.block().block().always_replace.get() {
                    let mut any = false;

                    for p in Geometry::get_d4_points() {
                        if let Some(o) = tiles.get(tile.x.get() as i32 + p.x, tile.y.get() as i32 + p.y) {
                            // do not block payloads
                            if is::<PayloadConveyor>(o.block()) || is::<PayloadBlock>(o.block()) {
                                return;
                            }
                        }
                    }

                    for p in Geometry::get_d8_points() {
                        if Angles::angle_dist(Angles::angle(p.x as f32, p.y as f32, 0.0, 0.0), spawn.angle_to(&**tile)) > wall_angle as f32 {
                            continue;
                        }

                        if let Some(o) = tiles.get(tile.x.get() as i32 + p.x, tile.y.get() as i32 + p.y) {
                            if std::ptr::eq(o.team(), team) && !is::<Wall>(o.block()) && !is::<ShockMine>(o.block()) {
                                any = true;
                                break;
                            }
                        }
                    }

                    if any {
                        tile.set_block_team(wall, team);
                    }
                }
            });

            // large walls
            self.pass(&mut |curr| {
                let mut walls = 0;
                for cx in 0..2 {
                    for cy in 0..2 {
                        let tile = match tiles.get(curr.x.get() as i32 + cx, curr.y.get() as i32 + cy) {
                            Some(t) => t,
                            None => return,
                        };
                        if tile.block().block().size.get() != 1 || (!same(tile.block(), wall) && !tile.block().block().always_replace.get()) {
                            return;
                        }

                        if same(tile.block(), wall) {
                            walls += 1;
                        }
                    }
                }

                if walls >= 3 {
                    curr.set_block_team(wall_large, team);
                }
            });
        }

        let core_dst = 10.0f32 * 8.0;
        let wave_team = Vars::state().rules.wave_team;

        // clear path for ground units
        for tile in cores.iter() {
            let path = Astar::pathfind_tiles(
                tile,
                spawn,
                &|t: &Tile| {
                    if std::ptr::eq(t.team(), wave_team) && !Mathf::within(t.get_x(), t.get_y(), tile.get_x(), tile.get_y(), core_dst) {
                        100000.0
                    } else if t.floor().has_surface() {
                        1.0
                    } else {
                        10.0
                    }
                },
                &|t: &Tile| !t.block().block().is_static(),
            );
            for t in path.iter() {
                if !Mathf::within(t.get_x(), t.get_y(), tile.get_x(), tile.get_y(), core_dst) {
                    if std::ptr::eq(t.team(), wave_team) {
                        t.set_block(Blocks::air());
                    }

                    for p in Geometry::get_d8_points() {
                        if let Some(other) = t.nearby_point(*p) {
                            if std::ptr::eq(other.team(), wave_team) {
                                other.set_block(Blocks::air());
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn post_generate(&self) {
        let tiles = match self.tiles.borrow().clone() {
            Some(t) => t,
            None => return,
        };

        let wave_team = Vars::state().rules.wave_team;
        for tile in tiles.iter() {
            if tile.is_center() && std::ptr::eq(tile.team(), wave_team) {
                if is::<PowerNode>(tile.block()) {
                    let b = tile.build().unwrap();
                    crate::entities::comp::building_comp::BuildingComp::configure_any(&*b, Some(crate::io::type_io::JObj::Point2Array(Vec::new())));
                    b.placed();
                } else if is::<Battery>(tile.block()) {
                    tile.build().unwrap().power().as_mut().unwrap().status.set(1.0);
                }
            }
        }
    }

    fn pass(&self, cons: &mut dyn FnMut(&Rc<Tile>)) {
        let tiles = self.tiles.borrow().clone().unwrap();
        let core = self.cores.borrow()[0].clone();
        core.circle(RANGE, |x, y| cons(&tiles.getn(x, y)));
    }

    /// Tries to place a base part at a certain location with a certain team.
    /// @return success state
    pub fn try_place(part: &BasePart, x: i32, y: i32, team: &'static Team, rand: &dyn RandCell) -> bool {
        Self::try_place_pos(part, x, y, team, rand, None)
    }

    /// Tries to place a base part at a certain location with a certain team.
    /// @return success state
    pub fn try_place_pos(part: &BasePart, x: i32, y: i32, team: &'static Team, random: &dyn RandCell, posc: Option<&mut dyn FnMut(i32, i32)>) -> bool {
        let rotation = random.range_int(2);
        let mut axis = Vec2::default();
        axis.set_xy((part.schematic.width as f32 / 2.0) as i32 as f32, (part.schematic.height as f32 / 2.0) as i32 as f32);
        let result = Schematics::rotate(&part.schematic, rotation);

        let mut rotator = Vec2::default();
        rotator.set_xy(part.center_x as f32, part.center_y as f32).rotate_around(&axis, (rotation * 90) as f32);
        // bottom left schematic corner
        let cx = x - rotator.x as i32;
        let cy = y - rotator.y as i32;

        if !INSANITY {
            for tile in result.tiles.iter() {
                let real_x = tile.x as i32 + cx;
                let real_y = tile.y as i32 + cy;
                if Self::is_taken(tile.block, real_x, real_y)
                    || (same(tile.block, Blocks::oil_extractor())
                        && tile.block.block().sum_attribute(Some(Attribute::oil()), real_x, real_y) <= 0.001)
                {
                    return false;
                }
            }
        }

        // only do callback after validation
        if let Some(posc) = posc {
            for tile in result.tiles.iter() {
                posc(tile.x as i32 + cx, tile.y as i32 + cy);
            }
        }

        let required_item: Option<&'static Item> = part.required.and_then(|r| r.find_class::<Item>());
        if let Some(item) = required_item {
            for tile in result.tiles.iter() {
                if is::<Drill>(tile.block) && (!INSANITY || !Self::is_taken(tile.block, tile.x as i32 + cx, tile.y as i32 + cy)) {
                    tile.block.block().iterate_taken(tile.x as i32 + cx, tile.y as i32 + cy, |ex, ey| {
                        let placed = match Vars::world().tiles().get(ex, ey) {
                            Some(p) => p,
                            None => return,
                        };

                        if placed.floor().has_surface() {
                            Self::set(&placed, item);
                        }

                        let rand = Vars::world().tiles().getc(ex + random.range_int(1), ey + random.range_int(1));
                        if rand.floor().has_surface() {
                            // random ores nearby to make it look more natural
                            Self::set(&rand, item);
                        }
                    });
                }
            }
        }

        Schematics::place_overwrite(&result, cx + result.width / 2, cy + result.height / 2, team, false);

        // fill drills with items after placing
        if let Some(item) = required_item {
            for tile in result.tiles.iter() {
                if is::<Drill>(tile.block) {
                    if let Some(build) = Vars::world().build(tile.x as i32 + cx, tile.y as i32 + cy) {
                        if same(build.block(), tile.block) {
                            build.items().as_ref().unwrap().add(item, build.block().block().item_capacity.get());
                        }
                    }
                }
            }
        }

        true
    }

    fn set(tile: &Rc<Tile>, item: &'static Item) {
        let bases = Vars::bases();
        let k = item as *const Item as usize;
        if let Some(o) = bases.ores.get(&k) {
            tile.set_overlay(*o);
        } else if let Some(f) = bases.ore_floors.get(&k) {
            tile.set_floor(*f);
        }
    }

    fn is_taken(block: &'static dyn BlockT, x: i32, y: i32) -> bool {
        let state = Vars::state();
        let b = block.block();
        if state.teams.any_enemy_cores_within(
            state.rules.wave_team,
            x as f32 * Vars::tilesize as f32 + b.offset.get(),
            y as f32 * Vars::tilesize as f32 + b.offset.get(),
            state.rules.enemy_core_build_radius + Vars::tilesize as f32,
        ) {
            return true;
        }

        let offsetx = -(b.size.get() - 1) / 2;
        let offsety = -(b.size.get() - 1) / 2;
        let pad = 1;

        for dx in -pad..(b.size.get() + pad) {
            for dy in -pad..(b.size.get() + pad) {
                if Self::overlaps(dx + offsetx + x, dy + offsety + y) {
                    return true;
                }
            }
        }

        false
    }

    fn overlaps(x: i32, y: i32) -> bool {
        match Vars::world().tiles().get(x, y) {
            None => true,
            Some(tile) => !tile.block().block().always_replace.get() || Vars::world().get_darkness(x, y) > 0.0,
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &Stile, _: Point2) {}
