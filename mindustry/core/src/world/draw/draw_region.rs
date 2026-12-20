// port of: Mindustry-160.8/core/src/mindustry/world/draw/DrawRegion.java

#[allow(unused_imports)]
use crate::gen_::Buildingc;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use crate::world::block::BlockT;
#[allow(unused_imports)]
use crate::world::draw::draw_block::DrawBlockT;
#[allow(unused_imports)]
use arc_core::core::Core;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use arc_core::math::interp::Interp;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::util::time::Time;

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::world::draw::draw_block::{DrawBlock, DrawBlockVt, leak};

/// `DrawRegion`
#[derive(Clone)]
pub struct DrawRegion {
    pub draw_block: DrawBlock,
    pub region: RefCell<TextureRegion>,
    pub suffix: RefCell<String>,
    /// If set, overrides the region name.
    pub name: RefCell<Option<String>>,
    pub color: Cell<Option<Color>>,
    pub spin_sprite: Cell<bool>,
    pub draw_plan: Cell<bool>,
    pub building_rotate: Cell<bool>,
    pub rotate_speed: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
    pub rotation: Cell<f32>,
    /// Any number <=0 disables layer changes.
    pub layer: Cell<f32>,
}

impl std::ops::Deref for DrawRegion {
    type Target = DrawBlock;

    fn deref(&self) -> &DrawBlock {
        &self.draw_block
    }
}

crate::impl_draw_block!(DrawRegion, draw_block, DrawRegion::DVT);

impl DrawRegion {
    pub const DVT: DrawBlockVt = DrawBlockVt {
        class_name: "mindustry.world.draw.DrawRegion",
        draw_plan: Self::draw_plan_impl,
        draw: Self::draw_impl,
        icons: Self::icons_impl,
        load: Self::load_impl,
        ..DrawBlock::DVT
    };

    /// The fields and the constructor body of `DrawRegion(String suffix)`.
    pub fn new_part_suffix(suffix: &str) -> DrawRegion {
        let this = DrawRegion {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            color: Cell::new(None),
            spin_sprite: Cell::new(false),
            draw_plan: Cell::new(true),
            building_rotate: Cell::new(false),
            rotate_speed: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            layer: Cell::new(-1.0),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this
    }

    /// `DrawRegion(String suffix)`
    pub fn new_suffix(suffix: &str) -> &'static DrawRegion {
        leak(Self::new_part_suffix(suffix))
    }

    /// The fields and the constructor body of `DrawRegion(String suffix, float rotateSpeed)`.
    pub fn new_part_suffix_rotate_speed(suffix: &str, rotate_speed: f32) -> DrawRegion {
        let this = DrawRegion {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            color: Cell::new(None),
            spin_sprite: Cell::new(false),
            draw_plan: Cell::new(true),
            building_rotate: Cell::new(false),
            rotate_speed: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            layer: Cell::new(-1.0),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this.rotate_speed.set(rotate_speed);
        this
    }

    /// `DrawRegion(String suffix, float rotateSpeed)`
    pub fn new_suffix_rotate_speed(suffix: &str, rotate_speed: f32) -> &'static DrawRegion {
        leak(Self::new_part_suffix_rotate_speed(suffix, rotate_speed))
    }

    /// The fields and the constructor body of `DrawRegion(String suffix, float rotateSpeed, boolean spinSprite)`.
    pub fn new_part_suffix_rotate_speed_spin_sprite(
        suffix: &str,
        rotate_speed: f32,
        spin_sprite: bool,
    ) -> DrawRegion {
        let this = DrawRegion {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            color: Cell::new(None),
            spin_sprite: Cell::new(false),
            draw_plan: Cell::new(true),
            building_rotate: Cell::new(false),
            rotate_speed: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            layer: Cell::new(-1.0),
        };
        *this.suffix.borrow_mut() = suffix.to_string();
        this.spin_sprite.set(spin_sprite);
        this.rotate_speed.set(rotate_speed);
        this
    }

    /// `DrawRegion(String suffix, float rotateSpeed, boolean spinSprite)`
    pub fn new_suffix_rotate_speed_spin_sprite(
        suffix: &str,
        rotate_speed: f32,
        spin_sprite: bool,
    ) -> &'static DrawRegion {
        leak(Self::new_part_suffix_rotate_speed_spin_sprite(
            suffix,
            rotate_speed,
            spin_sprite,
        ))
    }

    /// The fields and the constructor body of `DrawRegion()`.
    pub fn new_part() -> DrawRegion {
        DrawRegion {
            draw_block: DrawBlock::new_part(),
            region: RefCell::new(Default::default()),
            suffix: RefCell::new(String::from("")),
            name: RefCell::new(None),
            color: Cell::new(None),
            spin_sprite: Cell::new(false),
            draw_plan: Cell::new(true),
            building_rotate: Cell::new(false),
            rotate_speed: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            rotation: Cell::new(0.0),
            layer: Cell::new(-1.0),
        }
    }

    /// `DrawRegion()`
    pub fn new() -> &'static DrawRegion {
        leak(Self::new_part())
    }
}

impl DrawRegion {
    #[allow(unused_variables)]
    fn draw_impl(this: &dyn DrawBlockT, build: &dyn Buildingc) {
        let d = this
            .find_class::<DrawRegion>()
            .expect("ClassCastException: DrawRegion");
        let z = Draw::get_z();
        if d.layer.get() > 0.0 {
            Draw::z(d.layer.get());
        }
        if let Some(c) = d.color.get() {
            Draw::color_c(&c);
        }
        let rot = build.total_progress() * d.rotate_speed.get()
            + d.rotation.get()
            + if d.building_rotate.get() {
                build.rotdeg()
            } else {
                0.0
            };
        if d.spin_sprite.get() {
            Drawf::spin_sprite(
                &d.region.borrow(),
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                rot,
            );
        } else {
            Draw::rect_rot(
                &d.region.borrow(),
                build.x() + d.x.get(),
                build.y() + d.y.get(),
                rot,
            );
        }
        if d.color.get().is_some() {
            Draw::color();
        }
        Draw::z(z);
    }

    #[allow(unused_variables)]
    fn icons_impl(this: &dyn DrawBlockT, block: &dyn BlockT) -> Vec<TextureRegion> {
        let d = this
            .find_class::<DrawRegion>()
            .expect("ClassCastException: DrawRegion");
        vec![d.region.borrow().clone()]
    }

    #[allow(unused_variables)]
    fn load_impl(this: &dyn DrawBlockT, block: &dyn BlockT) {
        let d = this
            .find_class::<DrawRegion>()
            .expect("ClassCastException: DrawRegion");
        *d.region.borrow_mut() = Core::atlas().find(&match d.name.borrow().as_ref() {
            Some(n) => n.clone(),
            None => format!("{}{}", block.block().name, d.suffix.borrow()),
        });
    }
}

impl DrawRegion {
    #[allow(unused_variables)]
    fn draw_plan_impl(this: &dyn DrawBlockT, block: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let d = this.find_class::<DrawRegion>().expect("ClassCastException: DrawRegion");
        if !d.draw_plan.get() {
            return;
        }
        let rot = if d.building_rotate.get() { plan.rotation.get() as f32 * 90.0 } else { 0.0 + d.rotation.get() };
        if d.spin_sprite.get() {
            Drawf::spin_sprite(&d.region.borrow(), plan.drawx() + d.x.get(), plan.drawy() + d.y.get(), rot);
        } else {
            Draw::rect_rot(&d.region.borrow(), plan.drawx() + d.x.get(), plan.drawy() + d.y.get(), rot);
        }
    }
}
