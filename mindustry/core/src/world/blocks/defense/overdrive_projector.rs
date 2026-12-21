// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/OverdriveProjector.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::geom::geometry::Geometry;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::ranged::Ranged;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `OverdriveProjector`
#[mindustry_attrs::loads]
pub struct OverdriveProjector {
    pub block: Block,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    pub reload: Cell<f32>,
    pub range: Cell<f32>,
    pub speed_boost: Cell<f32>,
    pub speed_boost_phase: Cell<f32>,
    pub use_time: Cell<f32>,
    pub phase_range_boost: Cell<f32>,
    pub has_boost: Cell<bool>,
    pub base_color: Cell<Color>,
    pub phase_color: Cell<Color>,
}

impl std::ops::Deref for OverdriveProjector {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(OverdriveProjector, block, OverdriveProjector::VT, unlockable);
crate::impl_block!(OverdriveProjector, OverdriveProjector::BVT);

impl OverdriveProjector {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.OverdriveProjector", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
 build_type: Some(OverdriveBuild::create), outputs_items: |_| false, ..Block::BVT };

    /// The fields and the constructor body of `OverdriveProjector(String name)`.
    pub fn new_part(name: &str) -> OverdriveProjector {
        let this = OverdriveProjector {
            block: Block::new_part(name),
            top_region: RefCell::new(Default::default()),
            reload: Cell::new(60.0),
            range: Cell::new(80.0),
            speed_boost: Cell::new(1.5),
            speed_boost_phase: Cell::new(0.75),
            use_time: Cell::new(400.0),
            phase_range_boost: Cell::new(20.0),
            has_boost: Cell::new(true),
            base_color: Cell::new(Color::value_of("feb380")),
            phase_color: Cell::new(Color::value_of("ffd59e")),
        };
        this.solid.set(true);
        this.update.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::projectors);
        this.has_power.set(true);
        this.has_items.set(true);
        this.can_overdrive.set(false);
        this.emit_light.set(true);
        this.light_radius.set(50.0);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopCircuit();
        this.ambient_sound_volume.set(0.13);
        this
    }

    /// `OverdriveProjector(String name)`
    pub fn new(name: &str) -> &'static OverdriveProjector {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `OverdriveProjector.OverdriveBuild`
pub struct OverdriveBuild {
    pub building: Building,
    /// the outer block (`OverdriveProjector.this`)
    pub outer: &'static OverdriveProjector,
    pub heat: Cell<f32>,
    pub charge: Cell<f32>,
    pub phase_heat: Cell<f32>,
    pub smooth_efficiency: Cell<f32>,
    pub use_progress: Cell<f32>,
}

impl std::ops::Deref for OverdriveBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(OverdriveBuild, building, OverdriveBuild::VT);

impl OverdriveBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        draw_light: Self::draw_light,
        as_ranged: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "OverdriveBuild".to_string(),
        ..Building::VT
    };

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Drawf::light(this.x(), this.y(), this.block().light_radius.get() * me.smooth_efficiency.get(), &o.base_color.get(), 0.7 * me.smooth_efficiency.get());
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);

        let me = Self::of(this);
        let o = me.outer;
        let lod = crate::graphics::lod::STATE.get();
        if !lod.l2 {
            return;
        }

        let f = 1.0 - (Time::get().time / 100.0) % 1.0;
        let size = this.block().size.get() as f32;
        let tilesize = Vars::tilesize as f32;

        Draw::color_lerp(&o.base_color.get(), &o.phase_color.get(), me.phase_heat.get());
        Draw::alpha(me.heat.get() * Mathf::absin(Time::get().time, 50.0 / (std::f32::consts::PI * 2.0), 1.0) * 0.5 * lod.alpha2);
        Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());
        Draw::alpha(lod.alpha2);
        Lines::stroke((2.0 * f + 0.1) * me.heat.get());

        let r = (Mathf::clamp01(2.0 - f * 2.0) * size * tilesize / 2.0 - f - 0.2).max(0.0);
        let w = Mathf::clamp01(0.5 - f) * size * tilesize;
        Lines::begin_line();
        for i in 0..4 {
            let p = Geometry::d4(i);
            Lines::line_point(this.x() + p.x as f32 * r + p.y as f32 * w, this.y() + p.y as f32 * r - p.x as f32 * w);
            if f < 0.5 {
                Lines::line_point(this.x() + p.x as f32 * r - p.y as f32 * w, this.y() + p.y as f32 * r + p.x as f32 * w);
            }
        }
        Lines::end_line_wrap(true);

        Draw::reset();
    }

    /// The fields of a new `OverdriveBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> OverdriveBuild {
        let c: &'static dyn ContentT = outer;
        OverdriveBuild {
            building: Building::new_part(),
            outer: c.find_class::<OverdriveProjector>().expect("ClassCastException: not a OverdriveProjector"),
            heat: Cell::new(0.0),
            charge: Cell::new(Mathf::random_f(c.find_class::<OverdriveProjector>().expect("block").reload.get())),
            phase_heat: Cell::new(0.0),
            smooth_efficiency: Cell::new(0.0),
            use_progress: Cell::new(0.0),
        }
    }

    /// `new OverdriveBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(OverdriveBuild)build`
    pub fn of(this: &dyn Buildingc) -> &OverdriveBuild {
        this.find_class::<OverdriveBuild>().expect("ClassCastException: not a OverdriveBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        me.smooth_efficiency.set(Mathf::lerp_delta(me.smooth_efficiency.get(), this.efficiency(), 0.08));
        me.heat.set(Mathf::lerp_delta(me.heat.get(), if this.efficiency() > 0.0 { 1.0 } else { 0.0 }, 0.08));
        me.charge.set(me.charge.get() + me.heat.get() * Time::get().delta);

        if o.has_boost.get() {
            me.phase_heat.set(Mathf::lerp_delta(me.phase_heat.get(), this.optional_efficiency(), 0.1));
        }

        if me.charge.get() >= o.reload.get() {
            let real_range = o.range.get() + me.phase_heat.get() * o.phase_range_boost.get();
            me.charge.set(0.0);
            let boost = me.real_boost(this);
            let reload = o.reload.get();
            Vars::indexer().each_block_teamc(this, real_range, |other| other.block().can_overdrive.get(), |other| other.apply_boost(boost, reload + 1.0));
        }

        if this.efficiency() > 0.0 {
            me.use_progress.set(me.use_progress.get() + this.delta());
        }

        if me.use_progress.get() >= o.use_time.get() {
            this.consume();
            me.use_progress.set(me.use_progress.get() % o.use_time.get());
        }
    }

    /// `realBoost()`
    pub fn real_boost(&self, this: &dyn Buildingc) -> f32 {
        (self.outer.speed_boost.get() + self.phase_heat.get() * self.outer.speed_boost_phase.get()) * this.efficiency()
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

impl Ranged for OverdriveBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.outer.range.get()
    }
}

impl OverdriveProjector {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<OverdriveProjector>().expect("ClassCastException: not a OverdriveProjector");
        let ts = crate::vars::Vars::tilesize as f32;
        let (cx, cy) = (x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get());
        crate::graphics::drawf::Drawf::dash_circle(cx, cy, this_.range.get(), this_.base_color.get());

        let base = this_.base_color.get();
        crate::vars::Vars::indexer().each_block(Some(crate::vars::Vars::player().team()), cx, cy, this_.range.get(), |other| other.block().can_overdrive.get(), |other| {
            let mut c = base;
            c.set_a(arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().time, 4.0, 1.0));
            crate::graphics::drawf::Drawf::selected_tile(&other.tile(), c)
        });
    }

}

impl OverdriveProjector {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        use std::rc::Rc;
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<OverdriveProjector>().expect("ClassCastException: not an OverdriveProjector");
        let (sb, sbp, hb) = (a.speed_boost.get(), a.speed_boost_phase.get(), a.has_boost.get());
        a.add_bar("boost", Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                Rc::new(move || arc_core::core::Core::bundle().format("bar.boost", &[arc_core::rt::message_format::FmtArg::Long(arc_core::math::mathf::Mathf::round((OverdriveBuild::of(&*e1).real_boost(&*e1) * 100.0 - 100.0).max(0.0)) as i64)])),
                Rc::new(|| crate::graphics::pal::Pal::accent),
                Rc::new(move || OverdriveBuild::of(&*e2).real_boost(&*e2) / if hb { sb + sbp } else { sb }),
            ))
        }));
    }
}

#[allow(unused_variables)]
impl OverdriveProjector {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<OverdriveProjector>().expect("ClassCastException: not a OverdriveProjector");
        a.stats.borrow_mut().time_period = a.use_time.get();
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_string(Stat::speedIncrease(), &format!("+{}%", (a.speed_boost.get() * 100.0 - 100.0) as i32), &[]);
        stats.add_float_unit(Stat::range(), a.range.get() / ts, StatUnit::blocks());
        stats.add_float_unit(Stat::productionTime(), a.use_time.get() / 60.0, StatUnit::seconds());

        if a.has_boost.get() {
            if let Some(items) = a.find_consumer(|c| c.as_any().is::<crate::world::consumers::consume_items::ConsumeItems>()).and_then(|c| c.as_any().downcast_ref::<crate::world::consumers::consume_items::ConsumeItems>()) {
                stats.remove(Stat::booster());
                let period = stats.time_period;
                stats.add(Stat::booster(), StatValues::item_boosters("+{0}%", period, a.speed_boost_phase.get() * 100.0, a.phase_range_boost.get(), items.items.borrow().clone()));
            }
        }
    }

}

#[allow(unused_variables, unused_imports)]
impl OverdriveBuild {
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

        crate::vars::Vars::indexer().each_block_teamc(this, real_range, |other| other.block().can_overdrive.get(), |other| {
            let mut c = base;
            c.a = arc_core::math::mathf::Mathf::absin_time(4.0, 1.0);
            Drawf::selected_tile(&other.tile(), c);
        });

        Drawf::dash_circle(x, y, real_range, base);
    }
}
