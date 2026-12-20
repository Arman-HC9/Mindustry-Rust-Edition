// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/MultiBulletType.java

use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use std::rc::Rc;
use arc_core::math::mathf::java_fmax;
use crate::gen_::*;
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeT, BulletTypeVt, CreateArgs};

/// `MultiBulletType`
#[derive(Clone)]
pub struct MultiBulletType {
    pub bullet_type: BulletType,
    pub bullets: RefCell<Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    /// Amount of times the bullet array is repeated.
    pub repeat: Cell<i32>,
}

impl std::ops::Deref for MultiBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(MultiBulletType, bullet_type, MultiBulletType::VT);
crate::impl_bullet_type!(MultiBulletType);

impl MultiBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.MultiBulletType", ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { estimate_dps: Self::estimate_dps, calculate_range: Self::calculate_range, create: Self::create, ..BulletType::BVT };

    /// The fields and the constructor body of `MultiBulletType(BulletType... bullets)`.
    pub fn new_part_bullets(bullets: Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>) -> MultiBulletType {
        let this = MultiBulletType {
            bullet_type: BulletType::new_part(),
            bullets: RefCell::new(Vec::new()),
            repeat: Cell::new(1),
        };
        *this.bullets.borrow_mut() = bullets;
        this
    }

    /// `MultiBulletType(BulletType... bullets)`
    pub fn new_bullets(bullets: Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>) -> &'static MultiBulletType {
        let b = leak(Self::new_part_bullets(bullets));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `MultiBulletType(int repeat, BulletType... bullets)`.
    pub fn new_part_repeat_bullets(repeat: i32, bullets: Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>) -> MultiBulletType {
        let this = MultiBulletType {
            bullet_type: BulletType::new_part(),
            bullets: RefCell::new(Vec::new()),
            repeat: Cell::new(1),
        };
        this.repeat.set(repeat);
        *this.bullets.borrow_mut() = bullets;
        this
    }

    /// `MultiBulletType(int repeat, BulletType... bullets)`
    pub fn new_repeat_bullets(repeat: i32, bullets: Vec<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>) -> &'static MultiBulletType {
        let b = leak(Self::new_part_repeat_bullets(repeat, bullets));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `MultiBulletType()`.
    pub fn new_part() -> MultiBulletType {
        MultiBulletType {
            bullet_type: BulletType::new_part(),
            bullets: RefCell::new(Vec::new()),
            repeat: Cell::new(1),
        }
    }

    /// `MultiBulletType()`
    pub fn new() -> &'static MultiBulletType {
        let b = leak(Self::new_part());
        BulletType::init(b);
        b
    }
}

impl MultiBulletType {
    /// `estimateDPS()`
    pub fn estimate_dps(this: &dyn BulletTypeT) -> f32 {
        let mut sum = 0.0;
        for b in this.part::<MultiBulletType>().bullets.borrow().iter() {
            sum += b.estimate_dps();
        }
        sum
    }

    /// `calculateRange()`
    pub fn calculate_range(this: &dyn BulletTypeT) -> f32 {
        let mut max = 0.0;
        for b in this.part::<MultiBulletType>().bullets.borrow().iter() {
            max = java_fmax(max, b.calculate_range());
        }
        max
    }

    /// `create(...)` (the full overload)
    pub fn create(this: &dyn BulletTypeT, mut args: CreateArgs) -> Option<Rc<dyn Bulletc>> {
        let me = this.part::<MultiBulletType>();
        args.angle += this.angle_offset.get();
        let mut last = None;
        let bullets: Vec<&'static dyn BulletTypeT> = me.bullets.borrow().clone();
        for _ in 0..me.repeat.get() {
            for bullet in bullets.iter() {
                last = bullet.create_full(CreateArgs {
                    owner: args.owner.clone(),
                    shooter: args.shooter.clone(),
                    team: args.team,
                    x: args.x,
                    y: args.y,
                    angle: args.angle,
                    damage: args.damage,
                    velocity_scl: args.velocity_scl,
                    lifetime_scl: args.lifetime_scl,
                    data: args.data.clone(),
                    mover: args.mover.clone(),
                    aim_x: args.aim_x,
                    aim_y: args.aim_y,
                    target: args.target.clone(),
                });
            }
        }
        last
    }
}
