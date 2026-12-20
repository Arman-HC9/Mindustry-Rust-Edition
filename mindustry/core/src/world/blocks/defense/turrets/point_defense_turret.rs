// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/turrets/PointDefenseTurret.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use crate::gen_::{Bulletc, Groups};
use crate::vars::Vars;
use crate::world::blocks::defense::turrets::reload_turret::ReloadTurretBuild;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::turrets::reload_turret::ReloadTurret;

/// `PointDefenseTurret`
#[mindustry_attrs::loads]
pub struct PointDefenseTurret {
    pub reload_turret: ReloadTurret,
    pub timer_target: Cell<i32>,
    pub retarget_time: Cell<f32>,
    #[load("@-base", fallback = "block-@size")]
    pub base_region: RefCell<TextureRegion>,
    pub color: Cell<Color>,
    pub beam_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub hit_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub shoot_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub shoot_cone: Cell<f32>,
    pub bullet_damage: Cell<f32>,
    pub shoot_length: Cell<f32>,
}

impl std::ops::Deref for PointDefenseTurret {
    type Target = ReloadTurret;

    fn deref(&self) -> &ReloadTurret {
        &self.reload_turret
    }
}

crate::impl_content!(PointDefenseTurret, reload_turret, PointDefenseTurret::VT, unlockable);
crate::impl_block!(PointDefenseTurret, PointDefenseTurret::BVT);

impl PointDefenseTurret {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.turrets.PointDefenseTurret", ..ReloadTurret::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(PointDefenseBuild::create),  icons: Self::icons_vt, ..ReloadTurret::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<PointDefenseTurret>().expect("ClassCastException: not a PointDefenseTurret");
        vec![b.base_region.borrow().clone(), this.block().region.borrow().clone()]
    }

    /// The fields and the constructor body of `PointDefenseTurret(String name)`.
    pub fn new_part(name: &str) -> PointDefenseTurret {
        let this = PointDefenseTurret {
            reload_turret: ReloadTurret::new_part(name),
            timer_target: Cell::new(0),
            retarget_time: Cell::new(5.0),
            base_region: RefCell::new(Default::default()),
            color: Cell::new(Color::white),
            beam_effect: Cell::new(crate::content::fx::Fx::point_beam().this()),
            hit_effect: Cell::new(crate::content::fx::Fx::point_hit().this()),
            shoot_effect: Cell::new(crate::content::fx::Fx::spark_shoot().this()),
            shoot_sound: RefCell::new(crate::gen_::Sounds::shootSegment()),
            shoot_cone: Cell::new(5.0),
            bullet_damage: Cell::new(10.0),
            shoot_length: Cell::new(3.0),
        };
        this.timer_target.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.rotate_speed.set(20.0);
        this.reload.set(30.0);
        this.coolant_multiplier.set(2.0);
        this
    }

    /// `PointDefenseTurret(String name)`
    pub fn new(name: &str) -> &'static PointDefenseTurret {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PointDefenseTurret.PointDefenseBuild`
pub struct PointDefenseBuild {
    pub reload_turret_build: ReloadTurretBuild,
    /// the outer block (`PointDefenseTurret.this`)
    pub outer: &'static PointDefenseTurret,
    pub target: RefCell<Option<Rc<dyn Bulletc>>>,
}

impl std::ops::Deref for PointDefenseBuild {
    type Target = ReloadTurretBuild;

    fn deref(&self) -> &ReloadTurretBuild {
        &self.reload_turret_build
    }
}

crate::gen_::building::impl_building!(PointDefenseBuild, reload_turret_build, PointDefenseBuild::VT);

impl PointDefenseBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        should_consume: |this| (ReloadTurretBuild::VT.should_consume)(this) && Self::of(this).target.borrow().is_some(),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PointDefenseBuild".to_string(),
        ..ReloadTurretBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let size = this.block().size.get() as f32;
        let rotation = me.reload_turret_build.base_turret_build.turret_rotation.get();
        Draw::rect_region(&me.outer.base_region.borrow(), this.x(), this.y());
        Drawf::shadow_region_rotation(&this.block().region.borrow(), this.x() - (size / 2.0), this.y() - (size / 2.0), rotation - 90.0);
        Draw::rect_rot(&this.block().region.borrow(), this.x(), this.y(), rotation - 90.0);
    }

    /// The fields of a new `PointDefenseBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PointDefenseBuild {
        let c: &'static dyn ContentT = outer;
        PointDefenseBuild {
            reload_turret_build: ReloadTurretBuild::new_part(outer),
            outer: c.find_class::<PointDefenseTurret>().expect("ClassCastException: not a PointDefenseTurret"),
            target: RefCell::new(None),
        }
    }

    /// `new PointDefenseBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PointDefenseBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PointDefenseBuild {
        this.find_class::<PointDefenseBuild>().expect("ClassCastException: not a PointDefenseBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let r = ReloadTurretBuild::of(this);
        let rot = &r.base_turret_build.turret_rotation;
        let range = o.range.get();

        // retarget
        if this.timer_index(o.timer_target.get(), o.retarget_time.get()) {
            let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(this.x() - range, this.y() - range, range * 2.0, range * 2.0).iter().cloned().collect();
            let mut best: Option<Rc<dyn Bulletc>> = None;
            let mut min = f32::MAX;
            for b in found {
                if !(!std::ptr::eq(b.team(), this.team()) && b.type_().hittable.get()) {
                    continue;
                }
                let v = this.dst2_pos(&*b);
                if v <= min {
                    best = Some(b);
                    min = v;
                }
            }
            *me.target.borrow_mut() = best;
        }

        // pooled bullets
        if me.target.borrow().as_ref().is_some_and(|t| !t.is_added()) {
            *me.target.borrow_mut() = None;
        }

        // look at target
        if o.coolant.get().is_some() && r.reload_counter.get() < o.reload.get() {
            ReloadTurretBuild::update_cooling(this);
        }

        let target = me.target.borrow().clone();
        if let Some(target) = target {
            if target.within_pos(this, range) && !std::ptr::eq(target.team(), this.team()) && target.type_opt().is_some_and(|t| t.hittable.get()) {
                let dest = this.angle_to(&*target);
                rot.set(Angles::move_toward(rot.get(), dest, o.rotate_speed.get() * this.edelta()));
                r.reload_counter.set(r.reload_counter.get() + this.edelta());

                if Angles::within(rot.get(), dest, o.shoot_cone.get()) && r.reload_counter.get() >= o.reload.get() {
                    let real_damage = o.bullet_damage.get() * Vars::state().rules.block_damage(this.team());

                    if target.damage() > real_damage {
                        target.set_damage(target.damage() - real_damage);
                    } else {
                        target.remove();
                    }

                    let mut v = Vec2::new(0.0, 0.0);
                    v.trns(rot.get(), o.shoot_length.get());
                    let mut tv = Vec2::new(0.0, 0.0);
                    tv.set_pos(&*target);
                    o.beam_effect.get().at_full(this.x() + v.x, this.y() + v.y, rot.get(), o.color.get(), Some(Rc::new(tv) as arc_core::rt::java::AnyObj));
                    o.shoot_effect.get().at_rot_color(this.x() + v.x, this.y() + v.y, rot.get(), o.color.get());
                    o.hit_effect.get().at_color(target.x(), target.y(), o.color.get());
                    o.shoot_sound.borrow().at_pitch(this.x() + v.x, this.y() + v.y, Mathf::random_range(0.9, 1.1));
                    r.reload_counter.set(0.0);
                }
            }
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (ReloadTurretBuild::VT.write)(this, write);
        write.f(ReloadTurretBuild::of(this).base_turret_build.turret_rotation.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (ReloadTurretBuild::VT.read_revision)(this, read, revision);
        ReloadTurretBuild::of(this).base_turret_build.turret_rotation.set(read.f());
    }
}

#[allow(unused_variables)]
impl PointDefenseTurret {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PointDefenseTurret>().expect("ClassCastException: not a PointDefenseTurret");
        (ReloadTurret::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::reload(), 60.0 / a.reload.get(), StatUnit::perSecond());
        stats.add_num(Stat::damage(), a.bullet_damage.get(), StatUnit::none());
    }

}
