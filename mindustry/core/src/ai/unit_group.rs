// port of: Mindustry-160.8/core/src/mindustry/ai/UnitGroup.java


//! Port notes: the formation is computed on the calling thread (Java submits it to `mainExecutor`; its result is only read
//! once `valid` is set, which is the case right after the call here).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::int_quad_tree::IntQuadTree;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::{self, Mathf};
use arc_core::struct_::int_seq::IntSeq;

use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::java_fmax;

use crate::ai::control_pathfinder::ControlPathfinder;
use crate::content::fx::Fx;
use crate::core::world::World;
use crate::gen_::Unitc;
use crate::vars::Vars;

/// `UnitGroup`
#[derive(Default)]
pub struct UnitGroup {
    pub units: RefCell<Vec<Rc<dyn Unitc>>>,
    pub collision_layer: Cell<i32>,
    pub positions: RefCell<Option<Vec<f32>>>,
    pub original_positions: RefCell<Option<Vec<f32>>>,
    pub valid: Cell<bool>,
}

impl UnitGroup {
    /// `UnitGroup()`
    pub fn new() -> Rc<UnitGroup> {
        Rc::new(UnitGroup::default())
    }

    /// `calculateFormation(Vec2 dest, int collisionLayer)`
    pub fn calculate_formation(&self, dest: &Vec2, collision_layer: i32) {
        self.collision_layer.set(collision_layer);

        let units: Vec<Rc<dyn Unitc>> = self.units.borrow().clone();
        let n = units.len();

        let (mut cx, mut cy) = (0.0f32, 0.0f32);
        for unit in &units {
            cx += unit.x();
            cy += unit.y();
        }
        cx /= n as f32;
        cy /= n as f32;
        let mut positions = vec![0.0f32; n * 2];

        // all positions are relative to the center
        for (i, unit) in units.iter().enumerate() {
            positions[i * 2] = unit.x() - cx;
            positions[i * 2 + 1] = unit.y() - cy;
            if let Some(ai) = unit.controller().controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>() {
                ai.group_index.set(i as i32);
            }
        }

        // unused space between circles that needs to be reached for compression to end
        let max_space_usage = 0.7f32;
        let mut compress = true;

        let mut compression_iterations = 0;
        let mut physics_iterations = 0;
        let mut total_iterations = 0;
        let max_physics_iterations = 6.min(1 + ((n as f64).powf(0.65) / 10.0) as i32);

        let hit_sizes: Rc<Vec<f32>> = Rc::new(units.iter().map(|u| u.hit_size()).collect());
        let shared: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(positions));
        let (s2, h2) = (shared.clone(), hit_sizes.clone());
        let mut tree = IntQuadTree::new(
            Rect::new(0.0, 0.0, Vars::world().unit_width() as f32, Vars::world().unit_height() as f32),
            Rc::new(move |index, hitbox: &mut Rect| {
                let p = s2.borrow();
                hitbox.set_centered(p[index as usize * 2], p[index as usize * 2 + 1], h2[index as usize]);
            }),
        );
        let mut tmpseq = IntSeq::new();
        let mut v1 = Vec2::default();
        let mut v2 = Vec2::default();

        // this algorithm basically squeezes all the circle colliders together, then proceeds to simulate physics to push them apart across several iterations.
        while {
            let cont = total_iterations < 40 && physics_iterations < max_physics_iterations;
            total_iterations += 1;
            cont
        } {
            let mut space_used = 0.0f32;

            if compress {
                compression_iterations += 1;

                let mut max_dst = 1.0f32;
                let mut total_area = 0.0f32;
                for a in 0..n {
                    let mut p = shared.borrow_mut();
                    let target = *v2.set_xy(0.0, 0.0);
                    v1.set_xy(p[a * 2], p[a * 2 + 1]).lerp(&target, 0.3);
                    p[a * 2] = v1.x;
                    p[a * 2 + 1] = v1.y;

                    let rad = hit_sizes[a] * Vars::unitCollisionRadiusScale;

                    max_dst = max_dst.max(v1.dst_xy(0.0, 0.0) + rad);
                    total_area += mathf::PI * rad * rad;
                }

                // total area of bounding circle
                let bounding_area = mathf::PI * max_dst * max_dst;
                space_used = total_area / bounding_area;

                // ex: 60% (0.6) of the total area is used, this will not be enough to satisfy a maxSpaceUsage of 70% (0.7)
                compress = space_used <= max_space_usage && compression_iterations < 20;
            }

            // uncompress units
            if !compress || space_used > 0.5 {
                physics_iterations += 1;

                tree.clear();

                for a in 0..n {
                    tree.insert(a as i32);
                }

                for a in 0..n {
                    let (x, y, radius) = {
                        let p = shared.borrow();
                        (p[a * 2], p[a * 2 + 1], hit_sizes[a] / 2.0)
                    };

                    tmpseq.clear();
                    tree.intersect(x - radius, y - radius, radius * 2.0, radius * 2.0, &mut tmpseq);
                    for res in 0..tmpseq.size {
                        let b = tmpseq.items[res as usize] as usize;

                        // simulate collision physics
                        if a != b {
                            let mut p = shared.borrow_mut();
                            let (ox, oy) = (p[b * 2], p[b * 2 + 1]);

                            let rs = (radius + hit_sizes[b] / 2.0) * 1.2;
                            let dst = Mathf::dst(x, y, ox, oy);

                            if dst < rs {
                                v2.set_xy(x - ox, y - oy).set_length(rs - dst);
                                let mass1 = hit_sizes[a];
                                let mass2 = hit_sizes[b];
                                let ms = mass1 + mass2;
                                let m1 = mass2 / ms;
                                let m2 = mass1 / ms;
                                let scl = 1.0;

                                p[a * 2] += v2.x * m1 * scl;
                                p[a * 2 + 1] += v2.y * m1 * scl;

                                p[b * 2] -= v2.x * m2 * scl;
                                p[b * 2 + 1] -= v2.y * m2 * scl;
                            }
                        }
                    }
                }
            }
        }

        let positions = shared.borrow().clone();
        *self.original_positions.borrow_mut() = Some(positions.clone());
        *self.positions.borrow_mut() = Some(positions);

        // raycast from the destination to the offset to make sure it's reachable
        for a in 0..n {
            self.update_raycast(a, dest);
        }

        self.valid.set(true);

        if ControlPathfinder::show_debug() {
            if let Some(p) = self.positions.borrow().as_ref() {
                for i in 0..n {
                    Fx::place_block().at_rot_color(p[i * 2] + dest.x, p[i * 2 + 1] + dest.y, 1.0, Color::green);
                }
            }
        }
    }

    /// `updateRaycast(int index, Vec2 dest)`
    pub fn update_raycast(&self, index: usize, dest: &Vec2) {
        if self.collision_layer.get() != crate::async_::physics_process::PhysicsProcess::layerFlying {
            let (ox, oy) = match self.original_positions.borrow().as_ref() {
                Some(o) => (o[index * 2], o[index * 2 + 1]),
                None => return,
            };
            if self.positions.borrow().is_none() {
                return;
            }

            // coordinates in world space
            let x = ox + dest.x;
            let y = oy + dest.y;

            let unit = self.units.borrow()[index].clone();

            let cost = unit.type_().path_cost.borrow().clone().expect("pathCost");
            let res = ControlPathfinder::raycast_fast_avoid(unit.team().id, &cost, World::to_tile(dest.x), World::to_tile(dest.y), World::to_tile(x), World::to_tile(y));

            // collision found, make the destination the point right before the collision
            if res != 0 {
                let ts = Vars::tilesize as f32;
                let mut v1 = Vec2::new(Point2::x_of(res) as f32 * ts - dest.x, Point2::y_of(res) as f32 * ts - dest.y);
                let len = v1.len();
                v1.set_length(java_fmax(len - ts - 4.0, 0.0));
                if let Some(p) = self.positions.borrow_mut().as_mut() {
                    p[index * 2] = v1.x;
                    p[index * 2 + 1] = v1.y;
                }
            }

            if ControlPathfinder::show_debug() {
                Fx::debug_line().at_full(unit.x(), unit.y(), 0.0, Color::green, Some(Rc::new(vec![*dest, Vec2::new(x, y)])));
            }
        }
    }
}
