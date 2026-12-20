// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/RepairTurret.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::entities::units_class::Units;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Unitc};
use crate::logic::ranged::Ranged;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::rot_block::RotBlock;
use crate::world::meta::block_status::BlockStatus;

/// `RepairTurret`
#[mindustry_attrs::loads]
pub struct RepairTurret {
    pub block: Block,
    pub timer_target: Cell<i32>,
    pub timer_effect: Cell<i32>,
    pub repair_radius: Cell<f32>,
    pub repair_speed: Cell<f32>,
    pub power_use: Cell<f32>,
    pub length: Cell<f32>,
    pub beam_width: Cell<f32>,
    pub pulse_radius: Cell<f32>,
    pub pulse_stroke: Cell<f32>,
    pub accept_coolant: Cell<bool>,
    pub coolant_use: Cell<f32>,
    /// Effect displayed when coolant is used.
    pub cool_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// How much healing is increased by with heat capacity.
    pub coolant_multiplier: Cell<f32>,
    #[load("@-base", fallback = "block-@size")]
    pub base_region: RefCell<TextureRegion>,
    #[load("laser-white")]
    pub laser: RefCell<TextureRegion>,
    #[load("laser-white-end")]
    pub laser_end: RefCell<TextureRegion>,
    #[load("laser-top")]
    pub laser_top: RefCell<TextureRegion>,
    #[load("laser-top-end")]
    pub laser_top_end: RefCell<TextureRegion>,
    pub laser_color: Cell<Color>,
    pub laser_top_color: Cell<Color>,
}

impl std::ops::Deref for RepairTurret {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(RepairTurret, block, RepairTurret::VT, unlockable);
crate::impl_block!(RepairTurret, RepairTurret::BVT);

/// A `Sized` beam target (the position, `hitSize()`, rotation and entity id read by `RepairTurret.drawBeam`).
pub struct BeamTarget {
    pub x: f32,
    pub y: f32,
    pub hit_size: f32,
    pub rotation: f32,
    /// `target instanceof Entityc e ? e.id() : 0`
    pub id: Option<i32>,
}

impl RepairTurret {
    /// `drawBeam(...)`: `laser_regions` = laser, laserEnd, laserTop, laserTopEnd
    #[allow(clippy::too_many_arguments)]
    pub fn draw_beam(
        x: f32,
        y: f32,
        rotation: f32,
        length: f32,
        id: i32,
        target: Option<BeamTarget>,
        strength: f32,
        pulse_stroke: f32,
        pulse_radius: f32,
        beam_width: f32,
        last_end: &mut Vec2,
        offset: &mut Vec2,
        laser_color: &Color,
        laser_top_color: &Color,
        laser_regions: [&TextureRegion; 4],
    ) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::interp::Interp as _;
        use arc_core::math::geom::vector::Vector as _;
        use arc_core::math::rand::Rand;
        use arc_core::util::time::Time;
        let [laser, laser_end, laser_top, laser_top_end] = laser_regions;

        thread_local! {
            static RAND: std::cell::RefCell<Rand> = std::cell::RefCell::new(Rand::new());
        }
        let time = Time::get().time;
        RAND.with(|r| {
            let mut rand = r.borrow_mut();
            rand.set_seed((id + target.as_ref().and_then(|t| t.id).unwrap_or(0)) as i64);

            if let Some(t) = &target {
                let origin_x = x + Angles::trnsx(rotation, length);
                let origin_y = y + Angles::trnsy(rotation, length);

                last_end.set_xy(t.x - origin_x, t.y - origin_y);
                last_end.set_length(last_end.len().max(2.0));

                let a = rand.random(360.0) + time / 2.0;
                let m = arc_core::math::mathf::Mathf::sin_scl(time + rand.random(200.0), 55.0, rand.random_range(t.hit_size * 0.2, t.hit_size * 0.45));
                offset.trns(a, m);
                offset.rotate(t.rotation);
                last_end.add_xy(offset.x, offset.y);

                last_end.add_xy(origin_x, origin_y);
            }

            if strength > 0.01 {
                let origin_x = x + Angles::trnsx(rotation, length);
                let origin_y = y + Angles::trnsy(rotation, length);

                Draw::z(crate::graphics::layer::Layer::flyingUnit + 1.0); // above all units

                Draw::color_c(laser_color);

                let f = (time / 85.0 + rand.random(1.0)) % 1.0;

                Draw::alpha(1.0 - arc_core::math::interp::pow5In.apply(f));
                Lines::stroke(strength * pulse_stroke);
                Lines::circle(last_end.x, last_end.y, 1.0 + f * pulse_radius);

                Draw::color_c(laser_color);
                crate::graphics::drawf::Drawf::laser_scale(laser, laser_end, laser_end, origin_x, origin_y, last_end.x, last_end.y, strength * beam_width);
                Draw::z(crate::graphics::layer::Layer::flyingUnit + 1.1);
                Draw::color_c(laser_top_color);
                crate::graphics::drawf::Drawf::laser_scale(laser_top, laser_top_end, laser_top_end, origin_x, origin_y, last_end.x, last_end.y, strength * beam_width);
                Draw::color();
            }
        });
    }
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.units.RepairTurret", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        draw_place: Self::draw_place_vt,
 build_type: Some(RepairPointBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `RepairTurret(String name)`.
    pub fn new_part(name: &str) -> RepairTurret {
        let this = RepairTurret {
            block: Block::new_part(name),
            timer_target: Cell::new(0),
            timer_effect: Cell::new(0),
            repair_radius: Cell::new(50.0),
            repair_speed: Cell::new(0.3),
            power_use: Cell::new(0.0),
            length: Cell::new(5.0),
            beam_width: Cell::new(1.0),
            pulse_radius: Cell::new(6.0),
            pulse_stroke: Cell::new(2.0),
            accept_coolant: Cell::new(false),
            coolant_use: Cell::new(0.5),
            cool_effect: Cell::new(crate::content::fx::Fx::fuelburn().this()),
            coolant_multiplier: Cell::new(1.0),
            base_region: RefCell::new(Default::default()),
            laser: RefCell::new(Default::default()),
            laser_end: RefCell::new(Default::default()),
            laser_top: RefCell::new(Default::default()),
            laser_top_end: RefCell::new(Default::default()),
            laser_color: Cell::new(Color::value_of("98ffa9")),
            laser_top_color: Cell::new(Color::white),
        };
        this.timer_target.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.timer_effect.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.update.set(true);
        this.solid.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::repair]);
        this.has_power.set(true);
        this.outline_icon.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::projectors);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::beamHeal();
        this.ambient_sound_volume.set(1.0);
        this
    }

    /// `RepairTurret(String name)`
    pub fn new(name: &str) -> &'static RepairTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<RepairTurret>().expect("RepairTurret");
        if this.accept_coolant.get() {
            this.has_liquids.set(true);
            (this.consume(crate::world::consumers::consume_coolant::ConsumeCoolant::new(this.coolant_use.get())) as &'static dyn crate::world::consumers::consume::ConsumeT)
                .optional(true, true);
        }

        this.consume_power_cond(this.power_use.get(), Rc::new(|e: &dyn Buildingc| RepairPointBuild::of(e).target.borrow().is_some()));
        this.update_clip_radius(this.repair_radius.get() + Vars::tilesize as f32);
        Block::init_block(c);
    }
}

/// `RepairTurret.RepairPointBuild`
pub struct RepairPointBuild {
    pub building: Building,
    /// the outer block (`RepairTurret.this`)
    pub outer: &'static RepairTurret,
    pub target: RefCell<Option<Rc<dyn Unitc>>>,
    pub offset: Cell<Vec2>,
    pub last_end: Cell<Vec2>,
    pub strength: Cell<f32>,
    pub rotation: Cell<f32>,
}

impl std::ops::Deref for RepairPointBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(RepairPointBuild, building, RepairPointBuild::VT);

impl RepairPointBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        as_ranged: |this| Some(Self::of(this)),
        as_rot_block: |this| Some(Self::of(this)),
        should_ambient_sound: |this| Self::of(this).target.borrow().is_some() && this.efficiency() > 0.0,
        update_tile: Self::update_tile,
        draw: Self::draw,
        should_consume: |this| Self::of(this).target.borrow().is_some() && this.enabled(),
        status: Self::status,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "RepairPointBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `RepairPointBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> RepairPointBuild {
        let c: &'static dyn ContentT = outer;
        RepairPointBuild {
            building: Building::new_part(),
            outer: c.find_class::<RepairTurret>().expect("ClassCastException: not a RepairTurret"),
            target: RefCell::new(None),
            offset: Cell::new(Vec2::default()),
            last_end: Cell::new(Vec2::default()),
            strength: Cell::new(0.0),
            rotation: Cell::new(90.0),
        }
    }

    /// `new RepairPointBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(RepairPointBuild)build`
    pub fn of(this: &dyn Buildingc) -> &RepairPointBuild {
        this.find_class::<RepairPointBuild>().expect("ClassCastException: not a RepairPointBuild")
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use arc_core::graphics::g2d::draw::Draw;
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&o.base_region.borrow(), this.x(), this.y());

        Draw::z(crate::graphics::layer::Layer::turret);
        crate::graphics::drawf::Drawf::shadow_region_rotation(&o.region.borrow(), this.x() - (o.size.get() as f32 / 2.0), this.y() - (o.size.get() as f32 / 2.0), me.rotation.get() - 90.0);
        Draw::rect_rot(&o.region.borrow(), this.x(), this.y(), me.rotation.get() - 90.0);

        let target = me.target.borrow().clone();
        let mut last_end = me.last_end.get();
        let mut offset = me.offset.get();
        RepairTurret::draw_beam(
            this.x(),
            this.y(),
            me.rotation.get(),
            o.length.get(),
            this.id(),
            target.as_ref().map(|t| BeamTarget { x: t.x(), y: t.y(), hit_size: t.hit_size(), rotation: t.rotation(), id: Some(t.id()) }),
            me.strength.get(),
            o.pulse_stroke.get(),
            o.pulse_radius.get(),
            o.beam_width.get(),
            &mut last_end,
            &mut offset,
            &o.laser_color.get(),
            &o.laser_top_color.get(),
            [&o.laser.borrow(), &o.laser_end.borrow(), &o.laser_top.borrow(), &o.laser_top_end.borrow()],
        );
        me.last_end.set(last_end);
        me.offset.set(offset);
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let mut multiplier = 1.0f32;
        if o.accept_coolant.get() {
            multiplier = 1.0 + this.liquids().as_ref().unwrap().current().heat_capacity.get() * o.coolant_multiplier.get() * this.optional_efficiency();
        }

        let drop = match me.target.borrow().as_ref() {
            Some(t) => t.dead() || t.dst_pos(this) - t.hit_size() / 2.0 > o.repair_radius.get() || t.health() >= t.max_health(),
            None => false,
        };
        if drop {
            *me.target.borrow_mut() = None;
        }

        if me.target.borrow().is_none() {
            me.offset.set(Vec2::default());
        }

        let mut healed = false;

        let __tmp = me.target.borrow().clone();
        if let Some(target) = __tmp {
            if this.efficiency() > 0.0 {
                let off = me.offset.get();
                let angle = Angles::angle(this.x(), this.y(), target.x() + off.x, target.y() + off.y);
                if Angles::angle_dist(angle, me.rotation.get()) < 30.0 {
                    healed = true;
                    target.heal_amount(o.repair_speed.get() * me.strength.get() * this.edelta() * multiplier);
                }
                me.rotation.set(Mathf::slerp_delta(me.rotation.get(), angle, 0.5 * this.efficiency() * this.time_scale()));
            }
        }

        me.strength.set(Mathf::lerp_delta(me.strength.get(), if healed { 1.0 } else { 0.0 }, 0.08 * arc_core::util::time::Time::get().delta));

        if this.timer_index(o.timer_target.get(), 20.0) {
            let mut rect = Rect::default();
            rect.set_size(o.repair_radius.get() * 2.0, o.repair_radius.get() * 2.0).set_center(this.x(), this.y());
            *me.target.borrow_mut() = Units::closest(this.team(), this.x(), this.y(), o.repair_radius.get(), |u| u.damaged());
        }
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        if Mathf::equal_tol(this.potential_efficiency(), 0.0, 0.01) {
            BlockStatus::noInput
        } else {
            (Building::VT.status)(this)
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.f(Self::of(this).rotation.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            Self::of(this).rotation.set(read.f());
        }
    }
}

impl Ranged for RepairPointBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.outer.repair_radius.get()
    }
}

impl RotBlock for RepairPointBuild {
    /// `buildRotation()`
    fn build_rotation(&self) -> f32 {
        self.rotation.get()
    }
}

#[allow(unused_variables)]
impl RepairTurret {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<RepairTurret>().expect("ClassCastException: not a RepairTurret");
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.repair_radius.get(), crate::graphics::pal::Pal::accent);
    }

}

#[allow(unused_variables)]
impl RepairTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<RepairTurret>().expect("ClassCastException: not a RepairTurret");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_num(Stat::range(), a.repair_radius.get() / ts, StatUnit::blocks());
        stats.add_num(Stat::repairSpeed(), a.repair_speed.get() * 60.0, StatUnit::perSecond());
        if a.accept_coolant.get() {
            stats.remove(Stat::booster());
            let me: &'static RepairTurret = crate::world::consumers::consume::static_ref(a);
            stats.add(Stat::booster(), StatValues::speed_boosters(&arc_core::core::Core::bundle().get("bar.strength"), a.coolant_use.get(), a.coolant_multiplier.get(), true, std::rc::Rc::new(move |l| me.consumes_liquid(l))));
        }
    }

}

#[allow(unused_variables, unused_imports)]
impl RepairPointBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::dash_circle(x, y, me.outer.repair_radius.get(), Pal::accent);
    }
}

impl RepairTurret {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<RepairTurret>().expect("RepairTurret");
        vec![a.base_region.borrow().clone(), a.region.borrow().clone()]
    }
}
