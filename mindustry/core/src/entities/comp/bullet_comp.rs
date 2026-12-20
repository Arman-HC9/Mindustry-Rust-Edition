// port of: Mindustry-160.8/core/src/mindustry/entities/comp/BulletComp.java

//! Port notes: `type` is nullable before the bullet is created by its type: `type_opt()` is the field,
//! `type_()` reads it like Java (NullPointerException when unset).

use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::rt::java::AnyObj;
use arc_core::struct_::int_seq::IntSeq;
use arc_core::util::time::Time;
use mindustry_attrs::*;

use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::entities::mover::Mover;
use crate::core::world::World;
use crate::entities::comp::hitbox_comp::QuadTreeCons;
use crate::gen_::*;
use crate::graphics::trail::Trail;
use crate::vars::Vars;
use crate::world::blocks::environment::static_wall::StaticWall;
use crate::world::tile::Tile;

#[implements(Timedc, Damagec, Hitboxc, Teamc, Posc, Drawc, Shielderc, Ownerc, Bulletc, Timerc)]
#[entity_def(Bulletc; pooled = true, serialize = false)]
#[component(base = true)]
pub struct BulletComp {
    #[init(IntSeq::with_capacity(6))]
    collided: IntSeq,
    #[getter(type_opt)]
    type_: Option<&'static dyn BulletTypeT>,
    vel: Vec2,

    data: Option<AnyObj>,
    fdata: f32,

    #[read_only]
    #[getter(rotation_field)]
    rotation: f32,

    /// setting this variable to true prevents lifetime from decreasing for a frame.
    #[transient]
    keep_alive: bool,
    #[transient]
    #[init(true)]
    just_spawned: bool,
    /// Unlike the owner, the shooter is the original entity that created this bullet. For a second-stage missile,
    /// the shooter would be the turret, but the owner would be the last missile stage.
    #[transient]
    shooter: Option<Rc<dyn Entityc>>,
    #[transient]
    aim_tile: Option<Rc<Tile>>,
    #[transient]
    aim_x: f32,
    #[transient]
    aim_y: f32,
    #[transient]
    origin_x: f32,
    #[transient]
    origin_y: f32,
    #[transient]
    building_damage_multiplier: f32,
    #[transient]
    mover: Option<Mover>,
    #[transient]
    absorbed: bool,
    #[transient]
    hit: bool,
    #[transient]
    trail: Option<Rc<std::cell::RefCell<Trail>>>,
    #[transient]
    frags: i32,

    #[transient]
    sticky_target: Option<Rc<dyn Posc>>,
    #[transient]
    sticky_x: f32,
    #[transient]
    sticky_y: f32,
    #[transient]
    sticky_rotation: f32,
    #[transient]
    sticky_rotation_offset: f32,
}

impl BulletComp {
    /// `getCollisions(Cons<QuadTree> consumer)`
    #[replace]
    pub fn get_collisions<E: Bulletc + ?Sized>(this: &E, consumer: QuadTreeCons) {
        let present = Vars::state().teams.present.borrow().clone();
        for data in present.iter() {
            if !std::ptr::eq(data.team, this.team()) {
                let tree = data.tree();
                consumer(&*tree);
            }
        }
    }

    /// `add()`
    pub fn add<E: Bulletc + ?Sized>(this: &E) {
        if let Some(me) = this.rc_bulletc() {
            Self::type_(this).init_bullet(&me);
        }
    }

    /// `remove()`
    pub fn remove<E: Bulletc + ?Sized>(this: &E) {
        if Groups::is_clearing() {
            return;
        }
        let me = this.rc_bulletc().expect("bullet");

        // 'despawned' only counts when the bullet is killed externally or reaches the end of life
        if !this.hit() {
            Self::type_(this).despawned(&me);
        }
        crate::entities::bullet::bullet_type::BulletType::removed(Self::type_(this), &me);
        this.collided().clear();
    }

    /// `damageMultiplier()`
    pub fn damage_multiplier<E: Bulletc + ?Sized>(this: &E) -> f32 {
        crate::entities::bullet::bullet_type::BulletType::damage_multiplier(this)
    }

    /// `absorb()`
    pub fn absorb<E: Bulletc + ?Sized>(this: &E) {
        this.set_absorbed(true);
        this.remove();
    }

    /// `type` (NullPointerException when unset, as in Java)
    pub fn type_<E: Bulletc + ?Sized>(this: &E) -> &'static dyn BulletTypeT {
        this.type_opt().unwrap_or_else(|| panic!("NullPointerException: Bullet.type is null"))
    }

    /// bullets always considered local
    #[replace]
    pub fn is_local<E: Bulletc + ?Sized>(_this: &E) -> bool {
        true
    }

    /// `hasCollided(int id)`
    pub fn has_collided<E: Bulletc + ?Sized>(this: &E, id: i32) -> bool {
        let c = this.collided();
        c.size != 0 && c.contains(id)
    }

    /// `clipSize()`
    #[replace]
    pub fn clip_size<E: Bulletc + ?Sized>(this: &E) -> f32 {
        this.type_().draw_size.get()
    }

    /// `collides(Hitboxc other)`
    #[replace]
    pub fn collides<E: Bulletc + ?Sized>(this: &E, other: &dyn Hitboxc) -> bool {
        let ty = Self::type_(this);
        ty.collides.get()
            && other.as_teamc().is_some_and(|t| !std::ptr::eq(t.team(), this.team()))
            && !other.as_unitc().is_some_and(|f| !f.check_target(ty.collides_air.get(), ty.collides_ground.get()))
            && !(ty.pierce.get() && Self::has_collided(this, other.id()))
            && this.sticky_target().is_none() // prevent multiple collisions
    }

    /// `collision(Hitboxc other, float x, float y)`
    #[method_priority(100)]
    pub fn collision<E: Bulletc + ?Sized>(this: &E, other: &dyn Hitboxc, x: f32, y: f32) {
        let ty = Self::type_(this);
        let me = this.rc_bulletc().expect("bullet");
        if ty.sticky.get() {
            if this.sticky_target().is_none() {
                // tunnel into the target a bit for better visuals
                let vel = *this.vel();
                this.set_x(x + vel.x);
                this.set_y(y + vel.y);
                if let Some(p) = other.rc_posc() {
                    Self::stick_to(this, p);
                }
            }
        } else {
            ty.hit_xy(&me, x, y);

            // must be last.
            if !ty.pierce.get() {
                this.set_hit(true);
                this.remove();
            } else {
                this.collided().add(other.id());
            }

            let other_rc = other.rc_hitboxc().expect("hitbox entity");
            ty.hit_entity(&me, &other_rc, other.as_healthc().map_or(0.0, |h| h.health()));
        }
    }

    /// `stickTo(Posc other)`
    pub fn stick_to<E: Bulletc + ?Sized>(this: &E, other: Rc<dyn Posc>) {
        this.set_lifetime(this.lifetime() + this.type_().sticky_extra_lifetime.get());
        // sticky bullets don't actually hit anything.
        this.set_sticky_x(this.x() - other.x());
        this.set_sticky_y(this.y() - other.y());
        this.set_sticky_rotation_offset(this.rotation_field());
        this.set_sticky_rotation(other.as_rotc().map_or(0.0, |r| r.rotation()));
        this.set_sticky_target(Some(other));
    }

    /// `moveRelative(float x, float y)`
    pub fn move_relative<E: Bulletc + ?Sized>(this: &E, x: f32, y: f32) {
        let rot = this.rotation();
        let d = Time::get().delta;
        this.set_x(this.x() + Angles::trnsx_xy(rot, x * d, y * d));
        this.set_y(this.y() + Angles::trnsy_xy(rot, x * d, y * d));
    }

    /// `turn(float x, float y)`
    pub fn turn<E: Bulletc + ?Sized>(this: &E, x: f32, y: f32) {
        let speed = this.type_().speed.get();
        let d = Time::get().delta;
        let mut vel = this.vel();
        let ang = vel.angle();
        vel.add_xy(Angles::trnsx_xy(ang, x * d, y * d), Angles::trnsy_xy(ang, x * d, y * d)).limit(speed);
    }

    /// `initVel(float angle, float amount)`
    pub fn init_vel<E: Bulletc + ?Sized>(this: &E, angle: f32, amount: f32) {
        this.vel().trns(angle, amount);
        this.base_set_rotation(angle);
    }

    /// Sets the bullet's rotation in degrees. (`rotation(float angle)`)
    pub fn set_rotation_angle<E: Bulletc + ?Sized>(this: &E, angle: f32) {
        this.base_set_rotation(angle);
        this.vel().set_angle(angle);
    }

    /// the bullet's rotation. (`rotation()`)
    pub fn rotation<E: Bulletc + ?Sized>(this: &E) -> f32 {
        let vel = *this.vel();
        if vel.is_zero_margin(0.001) {
            this.rotation_field()
        } else {
            vel.angle()
        }
    }

    /// `rotation = value` (the private field)
    pub fn base_set_rotation<E: Bulletc + ?Sized>(this: &E, value: f32) {
        this.set_rotation(value);
    }

    /// `sense(LAccess sensor)`
    pub fn sense<E: Bulletc + ?Sized>(this: &E, sensor: crate::logic::l_access::LAccess) -> f64 {
        use crate::core::world::World;
        use crate::logic::l_access::LAccess as L;
        let tilesize = Vars::tilesize as f32;
        match sensor {
            L::rotation => this.rotation_field() as f64,
            L::health => this.damage() as f64,
            L::maxHealth => this.type_().damage.get() as f64,
            L::x => World::conv(this.x()) as f64,
            L::y => World::conv(this.y()) as f64,
            L::velocityX => (this.vel().x * 60.0 / tilesize) as f64,
            L::velocityY => (this.vel().y * 60.0 / tilesize) as f64,
            L::dead => {
                if !this.is_added() {
                    1.0
                } else {
                    0.0
                }
            }
            L::team => this.team().id as f64,
            L::range => this.type_().range.get() as f64,
            L::shootX => World::conv(this.aim_x()) as f64,
            L::shootY => World::conv(this.aim_y()) as f64,
            L::speed => (this.type_().speed.get() * 60.0 / tilesize) as f64,
            L::size => (this.type_().hit_size.get() / tilesize) as f64,
            L::color => {
                let c = this.team().color.get();
                arc_core::graphics::color::Color::to_double_bits_f(c.r, c.g, c.b, 1.0)
            }
            L::bulletLifetime => this.lifetime() as f64,
            L::bulletTime => this.time() as f64,
            _ => f64::NAN,
        }
    }

    /// `setProp(LAccess prop, double value)`
    pub fn set_prop<E: Bulletc + ?Sized>(this: &E, prop: crate::logic::l_access::LAccess, value: f64) {
        use crate::core::world::World;
        use crate::logic::l_access::LAccess as L;
        let tilesize = Vars::tilesize as f64;
        match prop {
            L::health => this.set_damage(value as f32),
            L::x => this.set_x(World::unconv(value as f32)),
            L::y => this.set_y(World::unconv(value as f32)),
            L::velocityX => this.vel().x = (value * tilesize / 60.0) as f32,
            L::velocityY => this.vel().y = (value * tilesize / 60.0) as f32,
            L::rotation => this.set_rotation(value as f32),
            L::team => this.set_team(crate::game::team::Team::get(value as i32)),
            L::speed => {
                this.vel().set_length(value as f32 * 8.0);
            }
            L::bulletLifetime => this.set_lifetime(value as f32),
            L::bulletTime => this.set_time(value as f32),
            _ => {}
        }
    }

    /// `setProp(UnlockableContent content, double value)`
    pub fn set_prop_content<E: Bulletc + ?Sized>(_this: &E, _content: &'static dyn crate::ctype::unlockable_content::UnlockableT, _value: f64) {}

    /// `setProp(LAccess prop, Object value)`
    pub fn set_prop_obj<E: Bulletc + ?Sized>(this: &E, prop: crate::logic::l_access::LAccess, value: Option<crate::logic::l_var::LObj>) {
        if prop == crate::logic::l_access::LAccess::team {
            if let Some(crate::logic::l_var::LObj::Team(t)) = value {
                this.set_team(t);
            }
        }
    }

}

    /// `draw()`
    pub fn draw<E: Bulletc + ?Sized>(this: &E) {
        use arc_core::graphics::g2d::draw::Draw;
        let ty = this.type_();
        let b = this.as_bulletc().expect("ClassCastException: not a Bullet");
        Draw::z(ty.layer.get());

        if ty.underwater.get() {
            let rc = this.rc_bulletc().expect("ClassCastException: not a Bullet");
            crate::graphics::drawf::Drawf::underwater(std::rc::Rc::new(move || rc.type_().draw(&*rc)));
        } else {
            ty.draw(b);
        }
        ty.draw_light(b);

        Draw::reset();
    }

impl BulletComp {
    /// `update()`
    pub fn update<E: Bulletc + ?Sized>(this: &E) {
        let delta = Time::get().delta;
        // for one frame, bullets do not move - this is because bullet.update() is called immediately after the weapon updates
        // if the bullet moved immediately, it would spawn visually offset from the weapon at low FPS values
        let ty = Self::type_(this);
        if !this.just_spawned() {
            let vel = *this.vel();
            this.set_x(this.x() + vel.x * delta);
            this.set_y(this.y() + vel.y * delta);
            this.vel().scl(arc_core::math::mathf::java_fmax(1.0 - ty.drag.get() * delta, 0.0));
        }
        this.set_just_spawned(false);

        let me = this.rc_bulletc().expect("bullet");
        let mover = this.mover().clone();
        if let Some(mover) = mover {
            mover(&*me);
        }

        if ty.accel.get() != 0.0 {
            let len = this.vel().len();
            this.vel().set_length(len + ty.accel.get() * delta);
        }

        ty.update(&me);

        if let Some(target) = this.sticky_target() {
            // only stick to things that still exist in the world
            if target.as_healthc().is_some_and(|h| h.is_valid()) {
                let rotate = target.as_rotc().map_or(0.0, |r| r.rotation() - this.sticky_rotation());
                let mut v1 = Vec2::new(this.sticky_x(), this.sticky_y());
                v1.rotate(rotate);
                this.set_x(v1.x + target.x());
                this.set_y(v1.y + target.y());
                this.set_rotation(rotate + this.sticky_rotation_offset());
                let r = this.rotation_field();
                this.vel().set_angle(r);
            }
        } else if ty.collides_tiles.get() && ty.collides.get() && ty.collides_ground.get() {
            Self::tile_raycast(this, World::to_tile(this.last_x()), World::to_tile(this.last_y()), this.tile_x(), this.tile_y());
        }

        if ty.remove_after_pierce.get() && ty.pierce_cap.get() != -1 && this.collided().size >= ty.pierce_cap.get() {
            this.set_hit(true);
            this.remove();
        }

        if this.keep_alive() {
            this.set_time(this.time() - delta);
            this.set_keep_alive(false);
        }
    }

    /// `checkUnderBuild(Building build, float x, float y)`
    pub fn check_under_build<E: Bulletc + ?Sized>(this: &E, build: &Rc<dyn Buildingc>, x: f32, y: f32) -> bool {
        let ty = Self::type_(this);
        let aim_tile = this.aim_tile();
        !build.block().under_bullets.get()
            // direct hit on correct tile
            || aim_tile.as_ref().is_some_and(|t| t.build().is_some_and(|b| Rc::ptr_eq(&b, build)))
            // bullet type allows hitting under bullets
            || ty.hit_under.get()
            // same team has no 'under build' mechanics
            || std::ptr::eq(build.team(), this.team())
            // a piercing bullet overshot the aim tile, it's fine to hit things now
            || (ty.pierce.get() && aim_tile.as_ref().is_some_and(|t| Mathf::dst(x, y, this.origin_x(), this.origin_y()) > t.dst_xy(this.origin_x(), this.origin_y()) + 2.0))
            // there was nothing to aim at
            || (this.aim_x() == -1.0 && this.aim_y() == -1.0)
    }

    /// copy-paste of World#raycastEach, inlined for lambda capture performance.
    /// `tileRaycast(int x1, int y1, int x2, int y2)`
    pub fn tile_raycast<E: Bulletc + ?Sized>(this: &E, x1: i32, y1: i32, x2: i32, y2: i32) {
        let ty = Self::type_(this);
        let me = this.rc_bulletc().expect("bullet");
        let tilesize = Vars::tilesize as f32;
        let mut x = x1;
        let dx = (x2 - x).abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = (y2 - y).abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx - dy;
        let world = Vars::world();
        let ww = world.width();
        let wh = world.height();

        while x >= 0 && y >= 0 && x < ww && y < wh {
            let build = world.build(x, y);

            if ty.collide_floor.get() || ty.collide_terrain.get() {
                let tile = world.tile(x, y);
                if (ty.collide_floor.get() && (tile.is_none() || tile.as_ref().is_some_and(|t| t.floor().has_surface() || !std::ptr::addr_eq(t.block() as *const dyn crate::world::block::BlockT, crate::content::blocks::Blocks::air() as *const dyn crate::world::block::BlockT)))) || (ty.collide_terrain.get() && tile.as_ref().is_some_and(|t| (t.block() as &dyn crate::ctype::content::ContentT).find_class::<StaticWall>().is_some())) {
                    this.remove();
                    this.set_hit(true);
                    return;
                }
            }

            if let Some(build) = build {
                if this.is_added()
                    && Self::check_under_build(this, &build, x as f32 * tilesize, y as f32 * tilesize)
                    && build.collide(&me)
                    && ty.test_collision(&me, &build)
                    && !build.dead()
                    && (ty.collides_team.get() || !std::ptr::eq(build.team(), this.team()))
                    && !(ty.pierce_building.get() && Self::has_collided(this, build.id()))
                {
                    if ty.sticky.get() {
                        if !std::ptr::eq(build.team(), this.team()) {
                            // stick to edge of block
                            let mut r = Rect::default();
                            r.set_centered_wh(x as f32 * tilesize, y as f32 * tilesize, tilesize, tilesize);
                            if let Some(hit) = Geometry::raycast_rect(this.last_x(), this.last_y(), x as f32, y as f32, &r) {
                                this.set_x(hit.x);
                                this.set_y(hit.y);
                            }

                            Self::stick_to(this, build.clone() as Rc<dyn Posc>);

                            return;
                        }
                    } else {
                        let mut remove = false;
                        let mut do_remove = false;
                        let health = build.health();

                        if !std::ptr::eq(build.team(), this.team()) {
                            remove = build.collision(&me);
                        }

                        if remove || ty.collides_team.get() {
                            if Mathf::dst2(this.last_x(), this.last_y(), x as f32 * tilesize, y as f32 * tilesize) < Mathf::dst2(this.last_x(), this.last_y(), this.x(), this.y()) {
                                this.set_x(x as f32 * tilesize);
                                this.set_y(y as f32 * tilesize);
                            }

                            if !ty.pierce_building.get() {
                                this.set_hit(true);
                                do_remove = true;
                            } else {
                                this.collided().add(build.id());
                            }
                        }

                        ty.hit_tile(&me, &build, x as f32 * tilesize, y as f32 * tilesize, health, true);
                        if do_remove {
                            this.remove();
                        }

                        if ty.laser_bullet.get() && build.absorb_lasers() {
                            this.set_hit(true);
                            this.remove();
                            return;
                        }

                        // stop raycasting when building is hit
                        if ty.pierce_building.get() {
                            return;
                        }
                    }
                }
            }

            if x == x2 && y == y2 {
                break;
            }

            let e2 = 2 * err;
            if e2 > -dy {
                err -= dy;
                x += sx;
            }

            if e2 < dx {
                err += dx;
                y += sy;
            }
        }
    }
}
