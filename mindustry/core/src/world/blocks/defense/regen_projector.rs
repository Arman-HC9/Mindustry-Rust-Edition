// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/RegenProjector.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use std::cell::RefCell;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::int_float_map::IntFloatMap;
use arc_core::util::time::Time;
use crate::vars::Vars;
use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `RegenProjector`
pub struct RegenProjector {
    pub block: Block,
    pub range: Cell<i32>,
    pub heal_percent: Cell<f32>,
    pub optional_multiplier: Cell<f32>,
    pub optional_use_time: Cell<f32>,
    pub effect_chance: Cell<f32>,
    pub base_color: Cell<Color>,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
}

impl std::ops::Deref for RegenProjector {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(RegenProjector, block, RegenProjector::VT, unlockable);
crate::impl_block!(RegenProjector, RegenProjector::BVT);

impl RegenProjector {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.RegenProjector", load: Self::load_drawer, ..Block::VT };
    /// `load()`: the parent's, then `drawer.load(this)`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        let b = this.find_class::<RegenProjector>().expect("ClassCastException: not a RegenProjector");
        b.drawer.get().load(b.this());
    }

    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
        draw_plan_region: Self::draw_plan_region_vt,
 build_type: Some(RegenProjectorBuild::create), outputs_items: |_| false, icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<RegenProjector>().expect("ClassCastException: not a RegenProjector");
        b.drawer.get().final_icons(this)
    }

    /// The fields and the constructor body of `RegenProjector(String name)`.
    pub fn new_part(name: &str) -> RegenProjector {
        let this = RegenProjector {
            block: Block::new_part(name),
            range: Cell::new(14),
            heal_percent: Cell::new(12.0 / 60.0),
            optional_multiplier: Cell::new(2.0),
            optional_use_time: Cell::new(60.0 * 8.0),
            effect_chance: Cell::new(0.003),
            base_color: Cell::new(crate::graphics::pal::Pal::accent),
            effect: Cell::new(crate::content::fx::Fx::regen_particle().this()),
            drawer: Cell::new(crate::world::draw::draw_default::DrawDefault::new()),
        };
        this.solid.set(true);
        this.update.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::projectors);
        this.has_power.set(true);
        this.has_items.set(true);
        this.emit_light.set(true);
        this.suppressable.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.rotate_draw.set(false);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::blockRepair]);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopRegen();
        this.ambient_sound_volume.set(0.45);
        this
    }

    /// `RegenProjector(String name)`
    pub fn new(name: &str) -> &'static RegenProjector {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

thread_local! {
    /// `private static final IntFloatMap mendMap`
    static MEND_MAP: RefCell<IntFloatMap> = RefCell::new(IntFloatMap::new());
    /// `private static long lastUpdateFrame`
    static LAST_UPDATE_FRAME: Cell<i64> = const { Cell::new(-1) };
}

/// `RegenProjector.RegenProjectorBuild`
pub struct RegenProjectorBuild {
    pub building: Building,
    /// the outer block (`RegenProjector.this`)
    pub outer: &'static RegenProjector,
    pub targets: RefCell<Vec<Rc<dyn Buildingc>>>,
    pub last_change: Cell<i32>,
    pub warmup: Cell<f32>,
    pub total_time: Cell<f32>,
    pub optional_timer: Cell<f32>,
    pub any_targets: Cell<bool>,
    pub did_regen: Cell<bool>,
}

impl std::ops::Deref for RegenProjectorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(RegenProjectorBuild, building, RegenProjectorBuild::VT);

impl RegenProjectorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        draw_light: |this| { (Building::VT.draw_light)(this); Self::of(this).outer.drawer.get().draw_light(this); },
        update_tile: Self::update_tile,
        should_consume: |this| Self::of(this).any_targets.get(),
        warmup: |this| Self::of(this).warmup.get(),
        total_progress: |this| Self::of(this).total_time.get(),
        simple_class_name: |_| "RegenProjectorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `RegenProjectorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> RegenProjectorBuild {
        let c: &'static dyn ContentT = outer;
        RegenProjectorBuild {
            building: Building::new_part(),
            outer: c.find_class::<RegenProjector>().expect("ClassCastException: not a RegenProjector"),
            targets: RefCell::new(Vec::new()),
            last_change: Cell::new(-2),
            warmup: Cell::new(0.0),
            total_time: Cell::new(0.0),
            optional_timer: Cell::new(0.0),
            any_targets: Cell::new(false),
            did_regen: Cell::new(false),
        }
    }

    /// `new RegenProjectorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(RegenProjectorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &RegenProjectorBuild {
        this.find_class::<RegenProjectorBuild>().expect("ClassCastException: not a RegenProjectorBuild")
    }

    /// `updateTargets()`
    pub fn update_targets(&self, this: &dyn Buildingc) {
        let mut targets = Vec::new();
        let ts = Vars::tilesize as f32;
        let mut r = Rect::default();
        r.set_centered_wh(this.x(), this.y(), self.outer.range.get() as f32 * ts, self.outer.range.get() as f32 * ts);
        Vars::indexer().each_block_rect(Some(this.team()), &r, |_| true, |b| targets.push(b.clone()));
        *self.targets.borrow_mut() = targets;
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let changes = Vars::world().tile_changes.get();
        if me.last_change.get() != changes {
            me.last_change.set(changes);
            me.update_targets(this);
        }

        me.warmup.set(Mathf::approach_delta(me.warmup.get(), if me.did_regen.get() { 1.0 } else { 0.0 }, 1.0 / 70.0));
        me.total_time.set(me.total_time.get() + me.warmup.get() * Time::get().delta);
        me.did_regen.set(false);
        me.any_targets.set(false);

        if this.check_suppression() {
            return;
        }

        let targets = me.targets.borrow().clone();
        me.any_targets.set(targets.iter().any(|b| b.damaged()));

        if this.efficiency() > 0.0 {
            me.optional_timer.set(me.optional_timer.get() + this.edelta() * this.optional_efficiency());
            if me.optional_timer.get() >= o.optional_use_time.get() {
                this.consume();
                me.optional_timer.set(0.0);
            }

            let ts = Vars::tilesize as f32;
            let heal_amount = Mathf::lerp(1.0, o.optional_multiplier.get(), this.optional_efficiency()) * o.heal_percent.get();

            for build in targets.iter() {
                if !build.damaged() || build.is_heal_suppressed() {
                    continue;
                }

                me.did_regen.set(true);

                let pos = build.pos();
                let value = MEND_MAP.with(|m| m.borrow().get(pos));
                let bh = build.block().health.get() as f32;
                MEND_MAP.with(|m| m.borrow_mut().put(pos, (value.max(heal_amount * this.edelta() * bh / 100.0)).min(bh - build.health())));

                if value <= 0.0 && Mathf::chance_delta((o.effect_chance.get() * (build.block().size.get() * build.block().size.get()) as f32) as f64) {
                    let half = build.block().size.get() as f32 * ts / 2.0 - 1.0;
                    o.effect.get().at(build.x() + Mathf::range(half), build.y() + Mathf::range(half));
                }
            }
        }

        if LAST_UPDATE_FRAME.with(|l| l.get()) != Vars::state().update_id {
            LAST_UPDATE_FRAME.with(|l| l.set(Vars::state().update_id));

            let entries: Vec<(i32, f32)> = MEND_MAP.with(|m| m.borrow().entries().map(|(k, v)| (k, *v)).collect());
            for (key, value) in entries {
                if let Some(build) = Vars::world().build_pos(key) {
                    build.heal_amount(value);
                    build.recently_healed();
                }
            }

            MEND_MAP.with(|m| m.borrow_mut().clear());
        }
    }
}

impl RegenProjector {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<RegenProjector>().expect("ClassCastException: not a RegenProjector");
        let ts = crate::vars::Vars::tilesize as f32;
        let (cx, cy) = (x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get());

        crate::graphics::drawf::Drawf::dash_square(this_.base_color.get(), cx, cy, this_.range.get() as f32 * ts);
        let mut rect = arc_core::math::geom::rect::Rect::default();
        rect.set_centered(cx, cy, this_.range.get() as f32 * ts);
        let base = this_.base_color.get();
        crate::vars::Vars::indexer().each_block_rect(Some(crate::vars::Vars::player().team()), &rect, |_| true, |t| {
            let mut c = base;
            c.set_a(arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().time, 4.0, 1.0));
            crate::graphics::drawf::Drawf::selected_tile(&t.tile(), c);
        });
    }

    fn draw_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<RegenProjector>().expect("ClassCastException: not a RegenProjector");
        this_.drawer.get().draw_plan(this, plan, list);
    }

}

#[allow(unused_variables)]
impl RegenProjector {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<RegenProjector>().expect("ClassCastException: not a RegenProjector");
        a.stats.borrow_mut().time_period = a.optional_use_time.get();
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_float_unit(Stat::repairTime(), (1.0 / (a.heal_percent.get() / 100.0) / 60.0) as i32 as f32, StatUnit::seconds());
        stats.add_float_unit(Stat::range(), a.range.get() as f32, StatUnit::blocks());

        if let Some(cons) = a.find_consumer(|c| c.as_any().is::<crate::world::consumers::consume_items::ConsumeItems>()).and_then(|c| c.as_any().downcast_ref::<crate::world::consumers::consume_items::ConsumeItems>()) {
            stats.remove(Stat::booster());
            let period = stats.time_period;
            stats.add(Stat::booster(), StatValues::item_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), period, a.optional_multiplier.get(), 0.0, cons.items.borrow().clone()));
        }
    }

}

#[allow(unused_variables, unused_imports)]
impl RegenProjectorBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (crate::gen_::building::Building::VT.draw_select)(this);

        let base = me.outer.base_color.get();
        Drawf::dash_square(base, x, y, me.outer.range.get() as f32 * crate::vars::Vars::tilesize as f32);
        for target in me.targets.borrow().iter() {
            let mut c = base;
            c.a = arc_core::math::mathf::Mathf::absin_time(4.0, 1.0);
            Drawf::selected_tile(&target.tile(), c);
        }
    }
}
