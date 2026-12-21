// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/ForceProjector.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::events::Events;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::fx::Fx;
use crate::game::event_type::Trigger;
use crate::gen_::{Bulletc, Groups};
use crate::vars::Vars;
use crate::world::blocks::explosion_shield::ExplosionShield;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ForceProjector`
#[mindustry_attrs::loads]
pub struct ForceProjector {
    pub block: Block,
    pub timer_use: Cell<i32>,
    pub phase_use_time: Cell<f32>,
    pub phase_radius_boost: Cell<f32>,
    pub phase_shield_boost: Cell<f32>,
    pub radius: Cell<f32>,
    pub sides: Cell<i32>,
    pub shield_rotation: Cell<f32>,
    pub shield_health: Cell<f32>,
    pub cooldown_normal: Cell<f32>,
    pub cooldown_liquid: Cell<f32>,
    pub cooldown_broken_base: Cell<f32>,
    pub coolant_consumption: Cell<f32>,
    pub consume_coolant: Cell<bool>,
    pub crash_damage_multiplier: Cell<f32>,
    pub break_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub hit_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub hit_sound_volume: Cell<f32>,
    pub absorb_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub shield_break_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub force_shrink_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    pub item_consumer: Cell<Option<&'static dyn crate::world::consumers::consume::ConsumeT>>,
    pub coolant_consumer: Cell<Option<&'static dyn crate::world::consumers::consume::ConsumeT>>,
}

impl std::ops::Deref for ForceProjector {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ForceProjector, block, ForceProjector::VT, unlockable);
crate::impl_block!(ForceProjector, ForceProjector::BVT);

impl ForceProjector {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.ForceProjector", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
 build_type: Some(ForceBuild::create), outputs_items: |_| false, ..Block::BVT };

    /// The fields and the constructor body of `ForceProjector(String name)`.
    pub fn new_part(name: &str) -> ForceProjector {
        let this = ForceProjector {
            block: Block::new_part(name),
            timer_use: Cell::new(0),
            phase_use_time: Cell::new(350.0),
            phase_radius_boost: Cell::new(80.0),
            phase_shield_boost: Cell::new(400.0),
            radius: Cell::new(101.7),
            sides: Cell::new(6),
            shield_rotation: Cell::new(0.0),
            shield_health: Cell::new(700.0),
            cooldown_normal: Cell::new(1.75),
            cooldown_liquid: Cell::new(1.5),
            cooldown_broken_base: Cell::new(0.35),
            coolant_consumption: Cell::new(0.1),
            consume_coolant: Cell::new(true),
            crash_damage_multiplier: Cell::new(2.0),
            break_sound: RefCell::new(crate::gen_::Sounds::shieldBreak()),
            hit_sound: RefCell::new(crate::gen_::Sounds::shieldHit()),
            hit_sound_volume: Cell::new(0.12),
            absorb_effect: Cell::new(crate::content::fx::Fx::absorb().this()),
            shield_break_effect: Cell::new(crate::content::fx::Fx::shield_break().this()),
            force_shrink_effect: Cell::new(crate::content::fx::Fx::force_shrink().this()),
            top_region: RefCell::new(Default::default()),
            item_consumer: Cell::new(None),
            coolant_consumer: Cell::new(None),
        };
        this.timer_use.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.update.set(true);
        this.solid.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::projectors);
        this.has_power.set(true);
        this.has_liquids.set(true);
        this.has_items.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopShield();
        this.ambient_sound_volume.set(0.1);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::shield]);
        if this.consume_coolant.get() {
            let coolant = crate::world::consumers::consume_coolant::ConsumeCoolant::new(this.coolant_consumption.get());
            this.coolant_consumer.set(Some(coolant));
            (this.consume(coolant) as &'static dyn crate::world::consumers::consume::ConsumeT).boost().set_update(false);
        }
        this
    }

    /// `ForceProjector(String name)`
    pub fn new(name: &str) -> &'static ForceProjector {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ForceProjector {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<ForceProjector>().expect("ForceProjector");
        this.update_clip_radius(this.radius.get() + this.phase_radius_boost.get() + 3.0);
        crate::world::block::Block::init_block(c);
    }
}

/// `ForceProjector.ForceBuild`
pub struct ForceBuild {
    pub building: Building,
    /// the outer block (`ForceProjector.this`)
    pub outer: &'static ForceProjector,
    pub broken: Cell<bool>,
    pub buildup: Cell<f32>,
    pub radscl: Cell<f32>,
    pub hit: Cell<f32>,
    pub warmup: Cell<f32>,
    pub phase_heat: Cell<f32>,
}

impl std::ops::Deref for ForceBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ForceBuild, building, ForceBuild::VT);

impl ForceBuild {
    /// `setProp(LAccess prop, double value)`
    pub fn set_prop_vt(this: &dyn Buildingc, prop: crate::logic::l_access::LAccess, value: f64) {
        if prop == crate::logic::l_access::LAccess::shield {
            let me = Self::of(this);
            let o = me.outer;
            me.buildup.set((o.shield_health.get() + o.phase_shield_boost.get() * me.phase_heat.get() - value as f32).max(0.0));
        } else {
            (Building::VT.set_prop)(this, prop, value);
        }
    }

    pub const VT: BuildingVt = BuildingVt {
        set_prop: Self::set_prop_vt,
        draw: Self::draw,
        as_ranged: |this| Some(Self::of(this)),
        as_explosion_shield: |this| Some(Self::of(this)),
        should_ambient_sound: |this| !Self::of(this).broken.get() && Self::of(this).real_radius() > 1.0,
        on_removed: Self::on_removed,
        picked_up: Self::picked_up,
        update_tile: Self::update_tile,
        sense: Self::sense,
        overwrote: Self::overwrote,
        write: Self::write,
        read_revision: Self::read_revision,
        in_fog_to: |_, _| false,
        simple_class_name: |_| "ForceBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        (Building::VT.draw)(this);

        if me.buildup.get() > 0.0 {
            Draw::alpha(me.buildup.get() / o.shield_health.get() * 0.75);
            Draw::z(Layer::blockAdditive);
            Draw::blend(Blending::additive);
            Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());
            Draw::blend_reset();
            Draw::z(Layer::block);
            Draw::reset();
        }

        Self::draw_shield(this);
    }

    /// `drawShield()`
    pub fn draw_shield(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if !me.broken.get() {
            let radius = me.real_radius();

            if radius > 0.001 {
                Draw::color_lerp(&this.team().color.get(), &Color::white, Mathf::clamp01(me.hit.get()));

                if Vars::renderer().animate_shields.get() {
                    Draw::z(Layer::shields + 0.001 * me.hit.get());
                    Fill::poly_rot(this.x(), this.y(), o.sides.get(), radius, o.shield_rotation.get());
                } else {
                    Draw::z(Layer::shields);
                    Lines::stroke(1.5);
                    Draw::alpha(0.09 + Mathf::clamp01(0.08 * me.hit.get()));
                    Fill::poly_rot(this.x(), this.y(), o.sides.get(), radius, o.shield_rotation.get());
                    Draw::alpha(1.0);
                    Lines::poly_rot(this.x(), this.y(), o.sides.get(), radius, o.shield_rotation.get());
                    Draw::reset();
                }
            }
        }

        Draw::reset();
    }

    /// The fields of a new `ForceBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ForceBuild {
        let c: &'static dyn ContentT = outer;
        ForceBuild {
            building: Building::new_part(),
            outer: c.find_class::<ForceProjector>().expect("ClassCastException: not a ForceProjector"),
            broken: Cell::new(true),
            buildup: Cell::new(0.0),
            radscl: Cell::new(0.0),
            hit: Cell::new(0.0),
            warmup: Cell::new(0.0),
            phase_heat: Cell::new(0.0),
        }
    }

    /// `new ForceBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ForceBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ForceBuild {
        this.find_class::<ForceBuild>().expect("ClassCastException: not a ForceBuild")
    }

    /// `realRadius()`
    pub fn real_radius(&self) -> f32 {
        (self.outer.radius.get() + self.phase_heat.get() * self.outer.phase_radius_boost.get()) * self.radscl.get()
    }

    /// `onRemoved()`
    pub fn on_removed(this: &dyn Buildingc) {
        let me = Self::of(this);
        let radius = me.real_radius();
        if !me.broken.get() && radius > 1.0 {
            me.outer.force_shrink_effect.get().at_rot_color(this.x(), this.y(), radius, this.team().color.get());
        }
        (Building::VT.on_removed)(this);
    }

    /// `pickedUp()`
    pub fn picked_up(this: &dyn Buildingc) {
        (Building::VT.picked_up)(this);
        let me = Self::of(this);
        me.radscl.set(0.0);
        me.warmup.set(0.0);
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let phase_valid = o.item_consumer.get().is_some_and(|c| c.efficiency(this) > 0.0);

        me.phase_heat.set(Mathf::lerp_delta(me.phase_heat.get(), Mathf::num(phase_valid) as f32, 0.1));

        if phase_valid && !me.broken.get() && this.timer_index(o.timer_use.get(), o.phase_use_time.get() / this.time_scale()) && this.efficiency() > 0.0 {
            this.consume();
        }

        me.radscl.set(Mathf::lerp_delta(me.radscl.get(), if me.broken.get() { 0.0 } else { me.warmup.get() }, 0.05));

        if Mathf::chance_delta((me.buildup.get() / o.shield_health.get() * 0.1) as f64) {
            let half = Vars::tilesize as f32 / 2.0;
            Fx::reactorsmoke().at(this.x() + Mathf::range(half), this.y() + Mathf::range(half));
        }

        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), this.efficiency(), 0.1));

        if me.buildup.get() > 0.0 {
            let mut scale = if !me.broken.get() { o.cooldown_normal.get() } else { o.cooldown_broken_base.get() };

            // TODO I hate this system
            if let Some(cc) = o.coolant_consumer.get() {
                if cc.efficiency(this) > 0.0 {
                    cc.update(this);
                    let hc = this.liquids().as_ref().unwrap().current().heat_capacity.get();
                    scale *= o.cooldown_liquid.get() * (1.0 + (hc - 0.4) * 0.9);
                }
            }

            me.buildup.set(me.buildup.get() - this.delta() * scale);
        }

        if me.broken.get() && me.buildup.get() <= 0.0 {
            me.broken.set(false);
        }

        if me.buildup.get() >= o.shield_health.get() + o.phase_shield_boost.get() * me.phase_heat.get() && !me.broken.get() {
            me.broken.set(true);
            me.buildup.set(o.shield_health.get());
            o.shield_break_effect.get().at_full(this.x(), this.y(), me.real_radius(), this.team().color.get(), Some(Rc::new(crate::content::fx::ShieldBreakData { sides: o.sides.get(), rotation: o.shield_rotation.get() }) as arc_core::rt::java::AnyObj));
            o.break_sound.borrow().at(this.x(), this.y());
            if !std::ptr::eq(this.team(), Vars::state().rules.default_team) {
                Events::fire_enum(Trigger::forceProjectorBreak);
            }
        }

        if me.hit.get() > 0.0 {
            me.hit.set(me.hit.get() - 1.0 / 5.0 * Time::get().delta);
        }

        me.deflect_bullets(this);
    }

    /// `deflectBullets()`
    pub fn deflect_bullets(&self, this: &dyn Buildingc) {
        let o = self.outer;
        let real_radius = self.real_radius();

        if real_radius > 0.0 && !self.broken.get() {
            let (x, y) = (this.x(), this.y());
            let found: Vec<Rc<dyn Bulletc>> = Groups::bullet().intersect(x - real_radius, y - real_radius, real_radius * 2.0, real_radius * 2.0).iter().cloned().collect();
            for bullet in found {
                if !std::ptr::eq(bullet.team(), this.team())
                    && bullet.type_().absorbable.get()
                    && !bullet.absorbed()
                    && Intersector::is_in_regular_polygon(o.sides.get(), x, y, real_radius, o.shield_rotation.get(), bullet.x(), bullet.y())
                {
                    bullet.absorb();
                    o.hit_sound.borrow().at_volume(bullet.x(), bullet.y(), 1.0 + Mathf::range(0.1), o.hit_sound_volume.get());
                    o.absorb_effect.get().at_pos(&*bullet);
                    self.hit.set(1.0);
                    self.buildup.set(self.buildup.get() + crate::entities::bullet::bullet_type::BulletType::shield_damage(bullet.type_(), &*bullet));
                }
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        let o = me.outer;
        if sensor == LAccess::heat {
            return me.buildup.get() as f64;
        }
        if sensor == LAccess::shield {
            return if me.broken.get() { 0.0 } else { (o.shield_health.get() + o.phase_shield_boost.get() * me.phase_heat.get() - me.buildup.get()).max(0.0) as f64 };
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `overwrote(Seq<Building> previous)`
    pub fn overwrote(this: &dyn Buildingc, previous: &arc_core::struct_::seq::Seq<Rc<dyn Buildingc>>) {
        if previous.size() > 0 {
            let first = previous.first();
            if std::ptr::addr_eq(first.block() as *const dyn BlockT, this.block() as *const dyn BlockT) {
                if let Some(b) = first.find_class::<ForceBuild>() {
                    let me = Self::of(this);
                    me.broken.set(b.broken.get());
                    me.buildup.set(b.buildup.get());
                }
            }
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.bool(me.broken.get());
        write.f(me.buildup.get());
        write.f(me.radscl.get());
        write.f(me.warmup.get());
        write.f(me.phase_heat.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.broken.set(read.bool());
        me.buildup.set(read.f());
        me.radscl.set(read.f());
        me.warmup.set(read.f());
        me.phase_heat.set(read.f());
    }
}

impl crate::logic::ranged::Ranged for ForceBuild {
    /// `range()`
    fn range(&self) -> f32 {
        self.real_radius()
    }
}

impl ExplosionShield for ForceBuild {
    /// `absorbExplosion(float ex, float ey, float damage)`
    fn absorb_explosion(&self, ex: f32, ey: f32, damage: f32) -> bool {
        let o = self.outer;
        let absorb = !self.broken.get() && Intersector::is_in_regular_polygon(o.sides.get(), crate::gen_::Posc::x(self), crate::gen_::Posc::y(self), self.real_radius(), o.shield_rotation.get(), ex, ey);

        if absorb {
            o.absorb_effect.get().at(ex, ey);
            self.hit.set(1.0);
            self.buildup.set(self.buildup.get() + damage * o.crash_damage_multiplier.get());
        }

        absorb
    }
}

impl ForceProjector {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<ForceProjector>().expect("ClassCastException: not a ForceProjector");
        use arc_core::graphics::g2d::{draw::Draw, lines::Lines};
        let ts = crate::vars::Vars::tilesize as f32;
        let (cx, cy) = (x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get());
        Draw::color_c(&crate::graphics::pal::Pal::gray);
        Lines::stroke(3.0);
        Lines::poly_rot(cx, cy, this_.sides.get(), this_.radius.get(), this_.shield_rotation.get());
        Draw::color_c(&crate::vars::Vars::player().team().color.get());
        Lines::stroke(1.0);
        Lines::poly_rot(cx, cy, this_.sides.get(), this_.radius.get(), this_.shield_rotation.get());
        Draw::color();
    }

}

#[allow(unused_variables)]
impl ForceProjector {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        use arc_core::util::strings::Strings;
        use arc_core::scene::element::ElementRef;
        let a = this.find_class::<ForceProjector>().expect("ClassCastException: not a ForceProjector");
        let cons_items = a.item_consumer.get().is_some();

        if cons_items {
            a.stats.borrow_mut().time_period = a.phase_use_time.get();
        }
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let ts = crate::vars::Vars::tilesize as f32;
        stats.add_float_unit(Stat::shieldHealth(), a.shield_health.get(), StatUnit::none());
        stats.add_float_unit(Stat::range(), a.radius.get() / ts, StatUnit::blocks());
        stats.add_float_unit(Stat::regenerationRate(), a.cooldown_normal.get() * 60.0, StatUnit::perSecond());
        stats.add_float_unit(Stat::cooldownTime(), (a.shield_health.get() / a.cooldown_broken_base.get() / 60.0) as i32 as f32, StatUnit::seconds());

        if let Some(coni) = a.item_consumer.get().and_then(|c| c.as_any().downcast_ref::<crate::world::consumers::consume_items::ConsumeItems>()) {
            stats.remove(Stat::booster());
            let period = stats.time_period;
            stats.add(Stat::booster(), StatValues::item_boosters(&format!("+{{0}} {}", StatUnit::shieldHealth().localized()), period, a.phase_shield_boost.get(), a.phase_radius_boost.get(), coni.items.borrow().clone()));

            let (cool, cn, cb, cl, sh) = (a.coolant_consumption.get(), a.cooldown_normal.get(), a.cooldown_broken_base.get(), a.cooldown_liquid.get(), a.shield_health.get());
            let me: &'static ForceProjector = crate::world::consumers::consume::static_ref(a);
            stats.add(Stat::booster(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
                table.row();
                let cols = table.get_columns();
                table.table_cons(|c| {
                    for liquid in crate::vars::Vars::content().liquids() {
                        if !me.consumes_liquid(liquid) {
                            continue;
                        }

                        c.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), |b| {
                            b.image_region(&crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liquid).ui_icon.borrow().clone().unwrap_or_default()).size(40.0).pad(10.0).left().scaling(arc_core::util::scaling::Scaling::fit).with(|i| StatValues::with_tooltip(&(i.clone() as ElementRef), Some(liquid), false));
                            b.table_cons(|info| {
                                info.add_str(&crate::ctype::unlockable_content::UnlockableExt::unlockable_part(liquid).localized_name.borrow()).left().row();
                                info.add_str(&format!("{}{}", Strings::auto_fixed(cool * 60.0, 2), StatUnit::perSecond().localized())).left().color(&arc_core::graphics::color::Color::lightGray);
                            });

                            let liquid_heat = 1.0 + (liquid.liquid().heat_capacity.get() - 0.4) * 0.9;
                            let regen_boost = ((cn * (cl * liquid_heat)) - cn) * 60.0;
                            let cooldown_boost = (sh / (cb * (cl * liquid_heat)) - sh / cb) / 60.0;

                            b.table_cons(|bt| {
                                bt.right().defaults().pad_right(3.0).left();
                                bt.add_str(&format!("[lightgray]+{}", arc_core::core::Core::bundle().format("bar.regenerationrate", &[arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(regen_boost, 2))]))).pad(5.0).row();
                                bt.add_str(&arc_core::core::Core::bundle().format("ability.stat.cooldown", &[arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(cooldown_boost, 2))])).pad(5.0);
                            })
                            .right()
                            .grow()
                            .pad(10.0)
                            .pad_right(15.0);
                        })
                        .grow_x()
                        .pad(5.0)
                        .row();
                    }
                })
                .grow_x()
                .colspan(cols);
                table.row();
            }));
        }
    }

    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        use std::rc::Rc;
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<ForceProjector>().expect("ClassCastException: not a ForceProjector");
        let (sh, pb) = (a.shield_health.get(), a.phase_shield_boost.get());
        a.add_bar("shield", Rc::new(move |entity| {
            let e = entity.clone();
            let bar = crate::ui::bar::Bar::new("stat.shieldhealth", &crate::graphics::pal::Pal::accent, Rc::new(move || {
                let f = ForceBuild::of(&*e);
                if f.broken.get() { 0.0 } else { 1.0 - f.buildup.get() / (sh + pb * f.phase_heat.get()) }
            }));
            bar.blink(&arc_core::graphics::color::Color::white);
            Some(bar)
        }));
    }

}
