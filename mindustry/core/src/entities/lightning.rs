// port of: Mindustry-160.8/core/src/mindustry/entities/Lightning.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::rt::java::AnyObj;
use arc_core::struct_::int_set::IntSet;

use crate::content::bullets::Bullets;
use crate::content::fx::Fx;
use crate::core::world::World;
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::entities::units_class::Units;
use crate::game::team::Team;
use crate::gen_::*;
use crate::vars::Vars;

const MAX_CHAIN: i32 = 8;
const HIT_RANGE: f32 = 30.0;

struct Statics {
    random: Rand,
    rect: Rect,
    hit: IntSet,
    last_seed: i32,
}

thread_local! {
    static STATICS: RefCell<Statics> = RefCell::new(Statics { random: Rand::new(), rect: Rect::default(), hit: IntSet::new(), last_seed: 0 });
}

/// `Lightning`
pub struct Lightning;

impl Lightning {
    fn next_seed() -> i32 {
        STATICS.with(|s| {
            let mut s = s.borrow_mut();
            let v = s.last_seed;
            s.last_seed = s.last_seed.wrapping_add(1);
            v
        })
    }

    /// Create a lighting branch at a location. Use Team.derelict to damage everyone.
    /// `create(BulletType bulletCreated, Team team, Color color, float damage, float x, float y, float targetAngle, int length)`
    pub fn create_type(bullet_created: &'static dyn BulletTypeT, team: &'static Team, color: Color, damage: f32, x: f32, y: f32, target_angle: f32, length: i32) {
        Self::create_lightning_internal(None, bullet_created, Self::next_seed(), team, color, damage, x, y, target_angle, length);
    }

    /// Create a lighting branch at a location. Use Team.derelict to damage everyone.
    /// `create(Team team, Color color, float damage, float x, float y, float targetAngle, int length)`
    pub fn create(team: &'static Team, color: Color, damage: f32, x: f32, y: f32, target_angle: f32, length: i32) {
        Self::create_lightning_internal(None, Bullets::damage_lightning(), Self::next_seed(), team, color, damage, x, y, target_angle, length);
    }

    /// Create a lighting branch at a location. Uses bullet parameters.
    /// `create(Bullet bullet, Color color, float damage, float x, float y, float targetAngle, int length)`
    pub fn create_bullet(bullet: &Rc<dyn Bulletc>, color: Color, damage: f32, x: f32, y: f32, target_angle: f32, length: i32) {
        let ty = bullet.type_().lightning_type.get().unwrap_or_else(Bullets::damage_lightning);
        Self::create_lightning_internal(Some(bullet), ty, Self::next_seed(), bullet.team(), color, damage, x, y, target_angle, length);
    }

    /// `createLightningInternal(Bullet hitter, BulletType hitCreate, int seed, Team team, Color color, float damage, float x, float y, float rotation, int length)`
    #[allow(clippy::too_many_arguments)]
    fn create_lightning_internal(
        hitter: Option<&Rc<dyn Bulletc>>,
        hit_create: &'static dyn BulletTypeT,
        seed: i32,
        team: &'static Team,
        color: Color,
        damage: f32,
        mut x: f32,
        mut y: f32,
        mut rotation: f32,
        length: i32,
    ) {
        STATICS.with(|s| {
            let mut s = s.borrow_mut();
            s.random.set_seed(seed as i64);
            s.hit.clear();
        });

        let mut lines: Vec<Vec2> = Vec::new();
        let mut bhit;

        for _ in 0..length / 2 {
            hit_create.create_data(
                hitter.and_then(|h| h.owner()),
                team,
                x,
                y,
                rotation,
                damage * hitter.map_or(1.0, |h| h.damage_multiplier()),
                1.0,
                1.0,
                None,
            );
            lines.push(Vec2::new(x + Mathf::range(3.0), y + Mathf::range(3.0)));

            if lines.len() > 1 {
                bhit = false;
                let from = lines[lines.len() - 2];
                let to = lines[lines.len() - 1];
                let last = lines.len() - 1;
                World::raycast_each(World::to_tile(from.x), World::to_tile(from.y), World::to_tile(to.x), World::to_tile(to.y), |wx, wy| {
                    let tile = Vars::world().tile(wx, wy);
                    if let Some(tile) = tile {
                        if tile.build().is_some_and(|b| b.is_insulated()) && !std::ptr::eq(tile.team(), team) {
                            bhit = true;
                            // snap it instead of removing
                            lines[last].set_xy(wx as f32 * Vars::tilesize as f32, wy as f32 * Vars::tilesize as f32);
                            return true;
                        }
                    }
                    false
                });
                if bhit {
                    break;
                }
            }

            let mut entities: Vec<Rc<dyn Unitc>> = Vec::new();
            let hit_size = STATICS.with(|s| s.borrow().hit.size());
            STATICS.with(|s| {
                s.borrow_mut().rect.set_size_xy(HIT_RANGE).set_center(x, y);
            });
            if hit_size < MAX_CHAIN {
                let rect = STATICS.with(|s| s.borrow().rect);
                Units::nearby_enemies_rect_obj(team, &rect, &mut |u| {
                    let contains = STATICS.with(|s| s.borrow().hit.contains(u.id()));
                    if !contains && hitter.is_none_or(|h| u.check_target(h.type_().collides_air.get(), h.type_().collides_ground.get())) {
                        entities.push(u.clone());
                    }
                });
            }

            if let Some(h) = hitter {
                let cap = h.type_().pierce_cap.get();
                if cap > 0 && STATICS.with(|s| s.borrow().hit.size()) >= cap {
                    break;
                }
            }

            let furthest = Geometry::find_furthest(x, y, entities.iter().map(|u| &**u as &dyn Unitc));

            match furthest {
                Some(f) if f.within_xy(x, y, HIT_RANGE * 2.0) => {
                    STATICS.with(|s| s.borrow_mut().hit.add(f.id()));
                    x = f.x();
                    y = f.y();
                }
                _ => {
                    rotation += STATICS.with(|s| s.borrow_mut().random.range(20.0));
                    x += Angles::trnsx(rotation, HIT_RANGE / 2.0);
                    y += Angles::trnsy(rotation, HIT_RANGE / 2.0);
                }
            }
        }

        let data: AnyObj = Rc::new(arc_core::struct_::seq::Seq::from(lines));
        Fx::lightning().at_full(x, y, rotation, color, Some(data));
    }
}
