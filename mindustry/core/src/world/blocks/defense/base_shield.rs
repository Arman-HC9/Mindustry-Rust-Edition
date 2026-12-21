// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/BaseShield.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::fx::Fx;
use crate::entities::units_class::Units;
use crate::gen_::{Bulletc, Groups};
use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `BaseShield`
pub struct BaseShield {
    pub block: Block,
    pub radius: Cell<f32>,
    pub sides: Cell<i32>,
    pub shield_color: Cell<Option<Color>>,
}

impl std::ops::Deref for BaseShield {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(BaseShield, block, BaseShield::VT, unlockable);
crate::impl_block!(BaseShield, BaseShield::BVT);

impl BaseShield {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.defense.BaseShield", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
 build_type: Some(BaseShieldBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `BaseShield(String name)`.
    pub fn new_part(name: &str) -> BaseShield {
        let this = BaseShield {
            block: Block::new_part(name),
            radius: Cell::new(200.0),
            sides: Cell::new(24),
            shield_color: Cell::new(None),
        };
        this.has_power.set(true);
        this.update.set(true);
        this.solid.set(true);
        this.rebuildable.set(false);
        this.allowed_in_payloads.set(false);
        this
    }

    /// `BaseShield(String name)`
    pub fn new(name: &str) -> &'static BaseShield {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl BaseShield {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<BaseShield>().expect("BaseShield");
        this.update_clip_radius(this.radius.get());
    }
}

/// `BaseShield.BaseShieldBuild`
pub struct BaseShieldBuild {
    pub building: Building,
    /// the outer block (`BaseShield.this`)
    pub outer: &'static BaseShield,
    pub broken: Cell<bool>,
    pub hit: Cell<f32>,
    pub smooth_radius: Cell<f32>,
}

impl std::ops::Deref for BaseShieldBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(BaseShieldBuild, building, BaseShieldBuild::VT);

impl BaseShieldBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        update_tile: Self::update_tile,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        in_fog_to: |_, _| false,
        simple_class_name: |_| "BaseShieldBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);

        Self::draw_shield(this);
    }

    /// `drawShield()`
    pub fn draw_shield(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if !me.broken.get() {
            let radius = me.radius();

            Draw::z(Layer::shields);

            Draw::color_lerp(&o.shield_color.get().unwrap_or_else(|| this.team().color.get()), &Color::white, Mathf::clamp01(me.hit.get()));

            if Vars::renderer().animate_shields.get() {
                Fill::poly(this.x(), this.y(), o.sides.get(), radius);
            } else {
                Lines::stroke(1.5);
                Draw::alpha(0.09 + Mathf::clamp01(0.08 * me.hit.get()));
                Fill::poly(this.x(), this.y(), o.sides.get(), radius);
                Draw::alpha(1.0);
                Lines::poly(this.x(), this.y(), o.sides.get(), radius);
                Draw::reset();
            }
        }

        Draw::reset();
    }

    /// The fields of a new `BaseShieldBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BaseShieldBuild {
        let c: &'static dyn ContentT = outer;
        BaseShieldBuild {
            building: Building::new_part(),
            outer: c.find_class::<BaseShield>().expect("ClassCastException: not a BaseShield"),
            broken: Cell::new(false),
            hit: Cell::new(0.0),
            smooth_radius: Cell::new(0.0),
        }
    }

    /// `new BaseShieldBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BaseShieldBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BaseShieldBuild {
        this.find_class::<BaseShieldBuild>().expect("ClassCastException: not a BaseShieldBuild")
    }

    /// `radius()`
    pub fn radius(&self) -> f32 {
        self.smooth_radius.get()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        me.smooth_radius.set(Mathf::lerp_delta(me.smooth_radius.get(), me.outer.radius.get() * this.efficiency(), 0.05));
        let rad = me.radius();

        if rad > 1.0 {
            let (x, y) = (this.x(), this.y());
            let team = this.team();
            let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(x - rad, y - rad, rad * 2.0, rad * 2.0).iter().cloned().collect();
            for bullet in found {
                if !std::ptr::eq(bullet.team(), team) && bullet.type_().absorbable.get() && bullet.within_pos(this, rad) {
                    bullet.absorb();
                }
            }

            Units::nearby_enemies(team, x, y, rad + 10.0, &mut |unit| {
                let overlap_dst = (unit.hit_size() / 2.0 + rad) - unit.dst_pos(this);
                if overlap_dst > 0.0 {
                    if overlap_dst > unit.hit_size() * 1.5 {
                        // if it's far inside the shield, kill it immediately
                        unit.kill();
                    } else {
                        // push it outwards
                        unit.vel().set_zero();
                        let mut v = Vec2::new(unit.x(), unit.y());
                        v.sub_xy(x, y).set_length(overlap_dst + 0.01);
                        unit.move_vec(v);

                        if Mathf::chance_delta((0.12 * Time::get().delta) as f64) {
                            Fx::circle_color_spark().at_color(unit.x(), unit.y(), team.color.get());
                        }
                    }
                }
            });
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.smooth_radius.get());
        write.bool(me.broken.get());
    }

    /// `read(Reads read, byte revision)`: Java calls `super.read(read)` (the one-argument overload) here
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read)(this, read);
        if revision >= 1 {
            let me = Self::of(this);
            me.smooth_radius.set(read.f());
            me.broken.set(read.bool());
        }
    }
}

impl BaseShield {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<BaseShield>().expect("ClassCastException: not a BaseShield");
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.radius.get(), crate::vars::Vars::player().team().color.get());
    }

}

#[allow(unused_variables, unused_imports)]
impl BaseShieldBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::dash_circle(x, y, me.outer.radius.get(), Teamc::team(this).color.get());
    }
}
