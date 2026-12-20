// port of: Mindustry-160.8/core/src/mindustry/graphics/DebugCollisionRenderer.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;

use crate::core::world::World;
use crate::gen_::Groups;
use crate::graphics::layer::Layer;
use crate::vars::Vars;

const EDGES: [f32; 8] = [1.0, -1.0, 1.0, 1.0, -1.0, 1.0, -1.0, -1.0];

/// `DebugCollisionRenderer`
pub struct DebugCollisionRenderer;

impl DebugCollisionRenderer {
    /// `draw()`
    pub fn draw() {
        let mut rect = Rect::default();
        Core::camera().bounds(&mut rect);

        Draw::draw(
            Layer::overlayUI,
            Rc::new(move || {
                let tilesize = Vars::tilesize as f32;
                let mut r1 = Rect::default();

                // hitboxes
                Draw::color_ca(&Color::green, 0.3);
                Groups::draw().each(|d| {
                    if let Some(h) = d.as_hitboxc() {
                        if rect.overlaps(r1.set_centered(d.x(), d.y(), d.clip_size())) {
                            Fill::square(d.x(), d.y(), h.hit_size() / 2.0);
                        }
                    }
                });

                // tile hitboxes for units
                Lines::stroke_color(0.4, &Color::magenta);
                let camera = Core::camera();
                let world = Vars::world();
                let rx = Mathf::clamp_int((camera.width / tilesize / 2.0) as i32 + 1, 0, world.width() / 2);
                let ry = Mathf::clamp_int((camera.height / tilesize / 2.0) as i32 + 1, 0, world.height() / 2);
                for x in -rx..=rx {
                    for y in -ry..=ry {
                        let wx = World::to_tile(camera.position.x) + x;
                        let wy = World::to_tile(camera.position.y) + y;
                        let tile = world.tile(wx, wy);
                        if let Some(tile) = &tile {
                            if tile.solid() {
                                for i in 0..4usize {
                                    let other = tile.nearby_rot(i as i32);
                                    if other.is_none_or(|o| !o.solid()) {
                                        Lines::line(
                                            wx as f32 * tilesize + EDGES[i * 2] * tilesize / 2.0,
                                            wy as f32 * tilesize + EDGES[i * 2 + 1] * tilesize / 2.0,
                                            wx as f32 * tilesize + EDGES[((i + 1) % 4) * 2] * tilesize / 2.0,
                                            wy as f32 * tilesize + EDGES[((i + 1) % 4) * 2 + 1] * tilesize / 2.0,
                                        );
                                    }
                                }
                            }
                        }
                        if Vars::debug_draw_avoidance() {
                            if let Some(tile) = &tile {
                                if let Some(avoid) = Vars::avoidance().get_avoidance() {
                                    if avoid.borrow()[tile.array() as usize] != 0 {
                                        Draw::color_rgba(0.0, 1.0, 1.0, 0.25);
                                        Fill::square(tile.worldx(), tile.worldy(), 4.0);
                                    }
                                }
                            }
                        }
                    }
                }

                Groups::draw().each(|d| {
                    if let Some(u) = d.as_unitc() {
                        if rect.overlaps(r1.set_centered(u.x(), u.y(), d.clip_size())) && !u.is_flying() {
                            u.hitbox_tile(&mut r1);
                            Lines::rect_r(&r1);
                        }
                    }
                });

                // physics hitboxes
                Lines::stroke(0.5);
                Draw::color_ca(&Color::red, 0.5);
                Groups::draw().each(|d| {
                    if let Some(u) = d.as_unitc() {
                        if rect.overlaps(r1.set_centered(u.x(), u.y(), u.clip_size())) {
                            Lines::circle(u.x(), u.y(), u.hit_size() * Vars::unitCollisionRadiusScale);
                        }
                    }
                });

                Draw::reset();
            }),
        );

        Draw::reset();
    }
}
