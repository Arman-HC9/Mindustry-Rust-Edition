// port of: Mindustry-160.8/core/src/mindustry/entities/bullet/BasicBulletType.java

#[allow(unused_imports)]
use arc_core::math::interp::Interp;
use crate::entities::bullet::bullet_type::BulletTypeT;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use crate::gen_::Bulletc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::entities::bullet::bullet_type::{BulletType, BulletTypeVt};

/// `BasicBulletType`
#[derive(Clone)]
pub struct BasicBulletType {
    pub bullet_type: BulletType,
    pub back_color: Cell<Color>,
    pub front_color: Cell<Color>,
    pub mix_color_from: Cell<Color>,
    pub mix_color_to: Cell<Color>,
    pub width: Cell<f32>,
    pub height: Cell<f32>,
    pub shrink_x: Cell<f32>,
    pub shrink_y: Cell<f32>,
    pub shrink_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub spin: Cell<f32>,
    pub rotation_offset: Cell<f32>,
    pub sprite: RefCell<String>,
    pub back_sprite: RefCell<Option<String>>,
    pub back_region: RefCell<TextureRegion>,
    pub front_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for BasicBulletType {
    type Target = BulletType;

    fn deref(&self) -> &BulletType {
        &self.bullet_type
    }
}

crate::impl_content!(BasicBulletType, bullet_type, BasicBulletType::VT);
crate::impl_bullet_type!(BasicBulletType);

impl BasicBulletType {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.entities.bullet.BasicBulletType", load: Self::load_impl, ..BulletType::VT };

    /// The class table of the bullet type behavior.
    pub const BVT: BulletTypeVt = BulletTypeVt { draw: Self::draw_impl, ..BulletType::BVT };

    /// The fields and the constructor body of `BasicBulletType(float speed, float damage, String bulletSprite)`.
    pub fn new_part_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> BasicBulletType {
        let this = BasicBulletType {
            bullet_type: BulletType::new_part_speed_damage(speed, damage),
            back_color: Cell::new(crate::graphics::pal::Pal::bulletYellowBack),
            front_color: Cell::new(crate::graphics::pal::Pal::bulletYellow),
            mix_color_from: Cell::new(Color::rgbaf(1.0, 1.0, 1.0, 0.0)),
            mix_color_to: Cell::new(Color::rgbaf(1.0, 1.0, 1.0, 0.0)),
            width: Cell::new(5.0),
            height: Cell::new(7.0),
            shrink_x: Cell::new(0.0),
            shrink_y: Cell::new(0.5),
            shrink_interp: Cell::new(&arc_core::math::interp::linear),
            spin: Cell::new(0.0),
            rotation_offset: Cell::new(0.0),
            sprite: RefCell::new(String::new()),
            back_sprite: RefCell::new(None),
            back_region: RefCell::new(Default::default()),
            front_region: RefCell::new(Default::default()),
        };
        *this.sprite.borrow_mut() = bullet_sprite.to_string();
        this
    }

    /// `BasicBulletType(float speed, float damage, String bulletSprite)`
    pub fn new_speed_damage_bullet_sprite(speed: f32, damage: f32, bullet_sprite: &str) -> &'static BasicBulletType {
        let b = leak(Self::new_part_speed_damage_bullet_sprite(speed, damage, bullet_sprite));
        BulletType::init(b);
        b
    }

    /// The fields and the constructor body of `BasicBulletType(float speed, float damage)`.
    pub fn new_part_speed_damage(speed: f32, damage: f32) -> BasicBulletType {
        Self::new_part_speed_damage_bullet_sprite(speed, damage, "bullet")
    }

    /// `BasicBulletType(float speed, float damage)`
    pub fn new_speed_damage(speed: f32, damage: f32) -> &'static BasicBulletType {
        Self::new_speed_damage_bullet_sprite(speed, damage, "bullet")
    }

    /// The fields and the constructor body of `BasicBulletType()`.
    pub fn new_part() -> BasicBulletType {
        Self::new_part_speed_damage_bullet_sprite(1.0, 1.0, "bullet")
    }

    /// `BasicBulletType()`
    pub fn new() -> &'static BasicBulletType {
        Self::new_speed_damage_bullet_sprite(1.0, 1.0, "bullet")
    }
}

impl BasicBulletType {
    /// `draw(Bullet b)`
    pub fn draw_impl(this: &dyn BulletTypeT, b: &dyn Bulletc) {
        BulletType::draw_base(this, b);
        let me = (this as &dyn crate::ctype::content::ContentT).find_class::<BasicBulletType>().expect("ClassCastException: BasicBulletType");
        Self::draw_basic(me, b);
    }

    /// The body of `draw` after `super.draw(b)`.
    pub fn draw_basic(me: &BasicBulletType, b: &dyn Bulletc) {
        let shrink = me.shrink_interp.get().apply(b.fout());
        let height = me.height.get() * ((1.0 - me.shrink_y.get()) + me.shrink_y.get() * shrink);
        let width = me.width.get() * ((1.0 - me.shrink_x.get()) + me.shrink_x.get() * shrink);
        let offset = -90.0 + (if me.spin.get() != 0.0 { Mathf::random_seed_range(b.id() as i64, 0.0, 360.0) + b.time() * me.spin.get() } else { 0.0 }) + me.rotation_offset.get();

        let mut mix = me.mix_color_from.get();
        mix.lerp(&me.mix_color_to.get(), b.fin());

        Draw::mixcol_a(&mix, mix.a);

        if me.back_region.borrow().found() {
            Draw::color_c(&me.back_color.get());
            Draw::rect_rot_wh(&me.back_region.borrow(), b.x(), b.y(), width, height, b.rotation() + offset);
        }

        Draw::color_c(&me.front_color.get());
        Draw::rect_rot_wh(&me.front_region.borrow(), b.x(), b.y(), width, height, b.rotation() + offset);

        Draw::reset();
    }

    /// `load()`
    pub fn load_impl(c: &dyn crate::ctype::content::ContentT) {
        (BulletType::VT.load)(c);
        let me = c.find_class::<BasicBulletType>().expect("ClassCastException: BasicBulletType");
        let atlas = Core::atlas();
        let name = match me.back_sprite.borrow().as_ref() { None => format!("{}-back", me.sprite.borrow()), Some(n) => n.clone() };
        *me.back_region.borrow_mut() = atlas.find(&name);
        *me.front_region.borrow_mut() = atlas.find(&me.sprite.borrow());
    }
}
