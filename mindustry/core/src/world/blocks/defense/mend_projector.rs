// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/MendProjector.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use crate::logic::ranged::Ranged;
use arc_core::math::mathf::Mathf;
use crate::content::fx::Fx;
use crate::vars::Vars;

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `MendProjector`
#[mindustry_attrs::loads]
pub struct MendProjector {
    pub block: Block,
    pub timer_use: Cell<i32>,
    pub base_color: Cell<Color>,
    pub phase_color: Cell<Color>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    pub reload: Cell<f32>,
    pub range: Cell<f32>,
    pub heal_percent: Cell<f32>,
    pub phase_boost: Cell<f32>,
    pub phase_range_boost: Cell<f32>,
    pub use_time: Cell<f32>,
    pub mend_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub mend_sound_volume: Cell<f32>,
    pub any: Cell<bool>,
}

impl std::ops::Deref for MendProjector {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(MendProjector, block, MendProjector::VT, unlockable);
crate::impl_block!(MendProjector, MendProjector::BVT);

impl MendProjector {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.MendProjector", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
 build_type: Some(MendBuild::create), outputs_items: |_| false, ..Block::BVT };

    /// The fields and the constructor body of `MendProjector(String name)`.
    pub fn new_part(name: &str) -> MendProjector {
        let this = MendProjector {
            block: Block::new_part(name),
            timer_use: Cell::new(0),
            base_color: Cell::new(Color::value_of("84f491")),
            phase_color: Cell::new(Color::new()),
            top_region: RefCell::new(Default::default()),
            reload: Cell::new(250.0),
            range: Cell::new(60.0),
            heal_percent: Cell::new(12.0),
            phase_boost: Cell::new(12.0),
            phase_range_boost: Cell::new(50.0),
            use_time: Cell::new(400.0),
            mend_sound: RefCell::new(crate::gen_::Sounds::healWave()),
            mend_sound_volume: Cell::new(0.5),
            any: Cell::new(false),
        };
        this.timer_use.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.phase_color.set(this.base_color.get());
        this.solid.set(true);
        this.update.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::projectors);
        this.has_power.set(true);
        this.has_items.set(true);
        this.emit_light.set(true);
        this.light_radius.set(50.0);
        this.suppressable.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::blockRepair]);
        this.draw_cached.set(true);
        this
    }

    /// `MendProjector(String name)`
    pub fn new(name: &str) -> &'static MendProjector {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `MendProjector.MendBuild`
pub struct MendBuild {
    pub building: Building,
    /// the outer block (`MendProjector.this`)
    pub outer: &'static MendProjector,
    pub heat: Cell<f32>,
    pub charge: Cell<f32>,
    pub phase_heat: Cell<f32>,
    pub smooth_efficiency: Cell<f32>,
}

impl std::ops::Deref for MendBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(MendBuild, building, MendBuild::VT);

impl MendBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        draw_light: Self::draw_light,
        as_ranged: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        sense: Self::sense,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "MendBuild".to_string(),
        ..Building::VT
    };

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        (Building::VT.draw)(this);
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let f = 1.0 - (Time::get().time / 100.0) % 1.0;

        let lod = crate::graphics::lod::STATE.get();
        if !lod.l2 {
            return;
        }

        Draw::color_lerp(&o.base_color.get(), &o.phase_color.get(), me.phase_heat.get());
        Draw::alpha(me.heat.get() * Mathf::absin(Time::get().time, 50.0 / (std::f32::consts::PI * 2.0), 1.0) * 0.5 * lod.alpha2);
        Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());
        Draw::alpha(lod.alpha2);
        let size = this.block().size.get() as f32;
        let tilesize = Vars::tilesize as f32;
        Lines::stroke((2.0 * f + 0.2) * me.heat.get());
        Lines::square(this.x(), this.y(), (1.0 + (1.0 - f) * size * tilesize / 2.0).min(size * tilesize / 2.0));

        Draw::reset();
    }

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Drawf::light(this.x(), this.y(), this.block().light_radius.get() * me.smooth_efficiency.get(), &o.base_color.get(), 0.7 * me.smooth_efficiency.get());
    }

    /// The fields of a new `MendBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> MendBuild {
        let c: &'static dyn ContentT = outer;
        MendBuild {
            building: Building::new_part(),
            outer: c.find_class::<MendProjector>().expect("ClassCastException: not a MendProjector"),
            heat: Cell::new(0.0),
            charge: Cell::new(Mathf::random_f(c.find_class::<MendProjector>().expect("block").reload.get())),
            phase_heat: Cell::new(0.0),
            smooth_efficiency: Cell::new(0.0),
        }
    }

    /// `new MendBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(MendBuild)build`
    pub fn of(this: &dyn Buildingc) -> &MendBuild {
        this.find_class::<MendBuild>().expect("ClassCastException: not a MendBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let can_heal = !this.check_suppression();

        me.smooth_efficiency.set(Mathf::lerp_delta(me.smooth_efficiency.get(), this.efficiency(), 0.08));
        me.heat.set(Mathf::lerp_delta(me.heat.get(), if this.efficiency() > 0.0 && can_heal { 1.0 } else { 0.0 }, 0.08));
        me.charge.set(me.charge.get() + me.heat.get() * this.delta());

        me.phase_heat.set(Mathf::lerp_delta(me.phase_heat.get(), this.optional_efficiency(), 0.1));

        if this.optional_efficiency() > 0.0 && this.timer_index(o.timer_use.get(), o.use_time.get() / this.time_scale()) && can_heal {
            this.consume();
        }

        if me.charge.get() >= o.reload.get() && can_heal {
            let real_range = o.range.get() + me.phase_heat.get() * o.phase_range_boost.get();
            me.charge.set(0.0);
            o.any.set(false);

            let (heal_percent, phase_boost, phase_heat, efficiency, base_color) = (o.heal_percent.get(), o.phase_boost.get(), me.phase_heat.get(), this.efficiency(), o.base_color.get());
            let any = &o.any;
            Vars::indexer().each_block_teamc(this, real_range, |b| b.damaged() && !b.is_heal_suppressed(), |other| {
                other.heal_amount(other.max_health() * (heal_percent + phase_heat * phase_boost) / 100.0 * efficiency);
                other.recently_healed();
                Fx::heal_block_full().at_full(other.x(), other.y(), other.block().size.get() as f32, base_color, Some(Rc::new(other.block()) as arc_core::rt::java::AnyObj));
                any.set(true);
            });

            if o.any.get() {
                o.mend_sound.borrow().at_pos_volume(this, 1.0 + Mathf::range(0.1), o.mend_sound_volume.get());
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::progress {
            return Mathf::clamp01(me.charge.get() / me.outer.reload.get()) as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.heat.get());
        write.f(me.phase_heat.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.heat.set(read.f());
        me.phase_heat.set(read.f());
    }
}

impl Ranged for MendBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.outer.range.get()
    }
}

#[allow(unused_variables)]
impl MendProjector {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<MendProjector>().expect("ClassCastException: not a MendProjector");
        let ts = crate::vars::Vars::tilesize as f32;
        let (cx, cy) = (x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get());
        crate::graphics::drawf::Drawf::dash_circle(cx, cy, this_.range.get(), this_.base_color.get());

        let base = this_.base_color.get();
        crate::vars::Vars::indexer().each_block(Some(crate::vars::Vars::player().team()), cx, cy, this_.range.get(), |_| true, |other| {
            let mut c = base;
            c.set_a(arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().time, 4.0, 1.0));
            crate::graphics::drawf::Drawf::selected_tile(&other.tile(), c)
        });
    }

}

#[allow(unused_variables)]
impl MendProjector {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<MendProjector>().expect("ClassCastException: not a MendProjector");
        a.stats.borrow_mut().time_period = a.use_time.get();
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_float_unit(Stat::repairTime(), (100.0 / a.heal_percent.get() * a.reload.get() / 60.0) as i32 as f32, StatUnit::seconds());
        stats.add_float_unit(Stat::range(), a.range.get() / ts, StatUnit::blocks());

        if let Some(cons) = a.find_consumer(|c| c.as_any().is::<crate::world::consumers::consume_items::ConsumeItems>()).and_then(|c| c.as_any().downcast_ref::<crate::world::consumers::consume_items::ConsumeItems>()) {
            stats.remove(Stat::booster());
            let period = stats.time_period;
            stats.add(Stat::booster(), StatValues::item_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), period, (a.phase_boost.get() + a.heal_percent.get()) / a.heal_percent.get(), a.phase_range_boost.get(), cons.items.borrow().clone()));
        }
    }

}

#[allow(unused_variables, unused_imports)]
impl MendBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        let real_range = me.outer.range.get() + me.phase_heat.get() * me.outer.phase_range_boost.get();
        let base = me.outer.base_color.get();

        crate::vars::Vars::indexer().each_block_teamc(this, real_range, |_| true, |other| {
            let mut c = base;
            c.a = arc_core::math::mathf::Mathf::absin_time(4.0, 1.0);
            Drawf::selected_tile(&other.tile(), c);
        });

        Drawf::dash_circle(x, y, real_range, base);
    }
}
