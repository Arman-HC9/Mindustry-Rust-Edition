// port of: Mindustry-160.8/core/src/mindustry/maps/SectorDamage.java

use std::rc::Rc;

use arc_core::math::geom::geometry::{d4x, d4y};
use arc_core::math::mathf::Mathf;
use arc_core::struct_::queue::Queue;

use crate::ai::astar::Astar;
use crate::content::blocks::Blocks;
use crate::entities::effect_class::Effect;
use crate::gen_::Buildingc;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::tile::Tile;

const RUBBLE: bool = true;

fn is_core_block(tile: &Tile) -> bool {
    tile.block().as_any().is::<CoreBlock>()
}

fn in_radius(dx: i32, dy: i32, radius: i32) -> bool {
    Mathf::within_origin(dx as f32, dy as f32, radius as f32)
}

/// `SectorDamage`
pub struct SectorDamage;

impl SectorDamage {
    /// `apply(float fraction)`
    pub fn apply(fraction: f32) {
        let world = Vars::world();
        let tiles = world.tiles();
        let state = Vars::state();

        let mut frontier: Queue<Rc<Tile>> = Queue::new();
        let mut values = vec![vec![0.0f32; tiles.height as usize]; tiles.width as usize];

        // phase one: find all spawnpoints
        for tile in tiles.iter() {
            if (is_core_block(&tile) && std::ptr::eq(tile.team(), state.rules.wave_team)) || std::ptr::eq(tile.overlay() as *const _ as *const (), Blocks::spawn() as *const _ as *const ()) {
                values[tile.x.get() as usize][tile.y.get() as usize] = fraction * 24.0;
                frontier.add(tile);
            }
        }

        let core = state.rules.default_team.core();
        if let Some(core) = core {
            if !frontier.is_empty() {
                let spawners: Vec<Rc<Tile>> = frontier.iter().cloned().collect();
                for spawner in spawners {
                    // find path from spawn to core
                    let path = Astar::pathfind_tiles(&spawner, &core.tile(), &Self::cost, &|t: &Tile| !(t.block().is_static() && t.solid()));
                    let mut removal: Vec<Rc<dyn Buildingc>> = Vec::new();

                    let radius = 3;

                    // only penetrate a certain % by health, not by distance
                    let total_health = if fraction >= 1.0 {
                        1.0
                    } else {
                        let mut sum = 0.0f32;
                        for t in &path {
                            let mut s = 0.0f32;
                            for dx in -radius..=radius {
                                for dy in -radius..=radius {
                                    let wx = dx + t.x.get() as i32;
                                    let wy = dy + t.y.get() as i32;
                                    if wx >= 0 && wy >= 0 && wx < world.width() && wy < world.height() && in_radius(dx, dy, radius) {
                                        let other = world.raw_tile(wx, wy);
                                        if !is_core_block(&other) {
                                            s += if std::ptr::eq(other.team(), state.rules.default_team) {
                                                other.build().expect("build").health() / (other.block().size.get() * other.block().size.get()) as f32
                                            } else {
                                                0.0
                                            };
                                        }
                                    }
                                }
                            }
                            sum += s;
                        }
                        sum
                    };
                    let target_health = total_health * fraction;
                    let mut health_count = 0.0f32;

                    'out: for t in path.iter() {
                        if !(health_count < target_health || fraction >= 1.0) {
                            break;
                        }

                        for dx in -radius..=radius {
                            for dy in -radius..=radius {
                                let wx = dx + t.x.get() as i32;
                                let wy = dy + t.y.get() as i32;
                                if wx >= 0 && wy >= 0 && wx < world.width() && wy < world.height() && in_radius(dx, dy, radius) {
                                    let other = world.raw_tile(wx, wy);

                                    // just remove all the buildings in the way - as long as they're not cores
                                    if let Some(ob) = other.build() {
                                        if std::ptr::eq(other.team(), state.rules.default_team) && !is_core_block(&other) {
                                            if RUBBLE && !other.floor().solid.get() && !other.floor().is_liquid.get() && Mathf::chance(0.4) {
                                                Effect::rubble(ob.x(), ob.y(), other.block().size.get());
                                            }

                                            // since the whole block is removed, count the whole health
                                            health_count += ob.health();

                                            removal.push(ob);

                                            if health_count >= target_health && fraction < 0.999 {
                                                break 'out;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    for r in removal {
                        if r.tile().build().is_some_and(|b| Rc::ptr_eq(&b, &r)) {
                            r.add_plan(false);
                            r.tile().remove();
                        }
                    }
                }
            }
        }

        // kill every core if damage is maximum
        if fraction >= 1.0 {
            for c in state.rules.default_team.cores() {
                c.tile().remove();
            }
        }

        let falloff = fraction / (tiles.width.max(tiles.height) as f32 * arc_core::math::mathf::sqrt2);

        if fraction > 0.15 {
            // phase two: propagate the damage
            while !frontier.is_empty() {
                let tile = frontier.remove_first();
                let curr_damage = values[tile.x.get() as usize][tile.y.get() as usize] - falloff;

                for i in 0..4 {
                    let cx = tile.x.get() as i32 + d4x[i];
                    let cy = tile.y.get() as i32 + d4y[i];

                    // propagate to new tiles
                    if tiles.in_(cx, cy) && values[cx as usize][cy as usize] < curr_damage {
                        let other = tiles.getn(cx, cy);
                        let mut result_damage = curr_damage;

                        // damage the tile if it's the player team (derelict blocks get ignored)
                        if let Some(ob) = other.build().filter(|_| std::ptr::eq(other.team(), state.rules.default_team)) {
                            result_damage -= ob.health();

                            ob.set_health(ob.health() - curr_damage);
                            // don't kill the core!
                            if is_core_block(&other) {
                                ob.set_health(ob.health().max(1.0));
                            }

                            // remove the block when destroyed
                            if ob.health() < 0.0 {
                                // rubble
                                if RUBBLE && !other.floor().solid.get() && !other.floor().is_liquid.get() && Mathf::chance(0.4) {
                                    Effect::rubble(ob.x(), ob.y(), other.block().size.get());
                                }

                                ob.add_plan(false);
                                other.remove();
                            } else {
                                Vars::indexer().notify_health_changed(ob);
                            }
                        } else if other.solid() && !other.synthetic() {
                            // skip damage propagation through solid blocks
                            continue;
                        }

                        if result_damage > 0.0 && values[cx as usize][cy as usize] < result_damage {
                            frontier.add_last(other);
                            values[cx as usize][cy as usize] = result_damage;
                        }
                    }
                }
            }
        }
    }

    /// `cost(Tile tile)`
    fn cost(tile: &Tile) -> f32 {
        let build_cost = match tile.build() {
            Some(b) => b.health() / (b.block().size.get() * b.block().size.get()) as f32 / 20.0,
            None => 0.0,
        };
        1.0 + (if tile.block().is_static() && tile.solid() { 200.0 } else { 0.0 }) + build_cost + (if tile.floor().is_liquid.get() { 10.0 } else { 0.0 })
    }
}
