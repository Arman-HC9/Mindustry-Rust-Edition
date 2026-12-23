// port of: Mindustry-160.8/core/src/mindustry/world/blocks/campaign/LandingPad.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use std::any::Any;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::interp::{self, Interp};
use arc_core::math::mathf::Mathf;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;

use crate::content::fx::Fx;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::unlockable_content::UnlockableExt;
use crate::entities::effect_class::Effect;
use crate::game::event_type::ResetEvent;
use crate::game::team::Team;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::*;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::io::type_io::{JObj, TypeIO};
use crate::type_::item::Item;
use crate::type_::sector::Sector;
use crate::ui::bar::Bar;
use crate::ui::req_image::ReqImage;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt, ConfigKind};
use crate::world::blocks::liquid::liquid_block::LiquidBlock;
use crate::world::consumers::consume::{Consume, ConsumeT};
use crate::world::consumers::consume_liquid::ConsumeLiquid;
use crate::world::consumers::consume_liquid_base::{ConsumeLiquidBase, ConsumeLiquidBaseT};
use crate::world::tile::Tile;

thread_local! {
    /// `waiting`
    static WAITING: std::cell::RefCell<Vec<(&'static Item, Vec<Rc<dyn Buildingc>>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// `lastUpdateId`
    static LAST_UPDATE_ID: Cell<i64> = const { Cell::new(-1) };
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

/// the anonymous `ConsumeLiquid` of `LandingPad.init()`
struct LandingPadConsume {
    inner: ConsumeLiquid,
    pad: &'static LandingPad,
}

impl ConsumeT for LandingPadConsume {
    fn consume(&self) -> &Consume {
        &self.inner.consume_liquid_base.consume
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_liquid_base(&self) -> Option<&dyn ConsumeLiquidBaseT> {
        Some(self)
    }

    fn as_liquid(&self) -> Option<&ConsumeLiquid> {
        Some(&self.inner)
    }

    fn apply(&'static self, block: &'static dyn BlockT) {
        // `ConsumeLiquid.apply`
        self.inner.consume_liquid_base.apply_base(block);
        let mut filter = block.liquid_filter.borrow_mut();
        if (self.inner.liquid().id.get() as usize) < filter.len() {
            filter[self.inner.liquid().id.get() as usize] = true;
        }
    }

    fn build(&self, build: &Rc<dyn Buildingc>, table: &Rc<Table>) {
        let (b2, liquid, amount) = (build.clone(), self.inner.liquid(), self.inner.consume_liquid_base.amount.get());
        table
            .add(ReqImage::new_region(&UnlockableExt::unlockable_part(liquid).ui_icon.borrow().clone().unwrap_or_default(), Rc::new(move || b2.liquids().as_ref().is_some_and(|l| l.get(liquid) >= amount))))
            .size(Vars::iconMed)
            .top()
            .left();
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let l = self.pad.consume_liquid.get().expect("consumeLiquid");
        if build.liquids().as_ref().is_some_and(|lq| lq.get(l) >= self.inner.consume_liquid_base.amount.get()) { 1.0 } else { 0.0 }
    }

    fn display(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let _ = StatValues::liquid;
        stats.add(Stat::input(), StatValues::liquid(self.inner.liquid(), self.inner.consume_liquid_base.amount.get(), false));
    }
}

impl ConsumeLiquidBaseT for LandingPadConsume {
    fn liquid_base(&self) -> &ConsumeLiquidBase {
        &self.inner.consume_liquid_base
    }

    fn consumes(&self, liquid: &'static dyn crate::type_::liquid::LiquidT) -> bool {
        crate::ctype::content::same(liquid, self.inner.liquid())
    }
}

/// `LandingPad`
#[mindustry_attrs::loads]
pub struct LandingPad {
    pub block: Block,
    #[load("@-pod", fallback = "advanced-launch-pad-pod")]
    pub pod_region: RefCell<TextureRegion>,
    pub arrival_duration: Cell<f32>,
    pub cooldown_time: Cell<f32>,
    pub consume_liquid_amount: Cell<f32>,
    pub consume_liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub land_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub cooling_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub cooling_effect_chance: Cell<f32>,
    pub liquid_pad: Cell<f32>,
    pub bottom_color: Cell<Color>,
    pub land_sound_volume: Cell<f32>,
    pub land_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
}

impl std::ops::Deref for LandingPad {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LandingPad, block, LandingPad::VT, unlockable);
crate::impl_block!(LandingPad, LandingPad::BVT);

impl LandingPad {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.campaign.LandingPad", set_stats: Self::set_stats_vt, init: Self::init_vt, ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(LandingPadBuild::create), set_bars: Self::set_bars_vt, outputs_items: |_| true, ..Block::BVT };

    /// The fields and the constructor body of `LandingPad(String name)`.
    pub fn new_part(name: &str) -> LandingPad {
        let this = LandingPad {
            block: Block::new_part(name),
            pod_region: RefCell::new(Default::default()),
            arrival_duration: Cell::new(150.0),
            cooldown_time: Cell::new(150.0),
            consume_liquid_amount: Cell::new(100.0),
            consume_liquid: Cell::new(crate::content::liquids::Liquids::water_opt()),
            land_effect: Cell::new(crate::content::fx::Fx::pod_land_shockwave().this()),
            cooling_effect: Cell::new(crate::content::fx::Fx::none().this()),
            cooling_effect_chance: Cell::new(0.2),
            liquid_pad: Cell::new(2.0),
            bottom_color: Cell::new(crate::graphics::pal::Pal::darkerMetal),
            land_sound_volume: Cell::new(0.75),
            land_sound: RefCell::new(crate::gen_::Sounds::padLand()),
        };
        this.has_items.set(true);
        this.has_liquids.set(true);
        this.solid.set(true);
        this.update.set(true);
        this.configurable.set(true);
        this.accepts_items.set(false);
        this.can_overdrive.set(false);
        this.emit_light.set(true);
        this.light_radius.set(90.0);
        this.config(ConfigKind::Item, |tile, value| {
            let me = LandingPadBuild::of(&**tile);
            if let JObj::Content(c) = value {
                if let Some(item) = c.find_class::<Item>() {
                    if !me.accessible() || !item.is_on_planet(Vars::state().get_planet()) || !item.unlocked_now() {
                        return;
                    }

                    me.config.set(Some(item));
                }
            }
        });
        this.config_clear(|tile| {
            let me = LandingPadBuild::of(&**tile);
            if !me.accessible() {
                return;
            }

            me.config.set(None);
        });
        this
    }

    /// `LandingPad(String name)`
    pub fn new(name: &str) -> &'static LandingPad {
        if !REGISTERED.with(|r| r.replace(true)) {
            std::mem::forget(Events::on(|_: &ResetEvent| {
                WAITING.with(|w| w.borrow_mut().clear());
                LAST_UPDATE_ID.with(|c| c.set(-1));
            }));
        }
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `landingPadLanded(Tile tile)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "LandingPadLandedCallPacket")]
    pub fn landing_pad_landed(tile: Option<Rc<Tile>>) {
        let Some(build) = tile.and_then(|t| t.build()) else { return };
        let Some(me) = build.find_class::<LandingPadBuild>() else { return };
        me.handle_landing(&*build);
    }

    fn init_vt(this: &dyn ContentT) {
        let a: &'static LandingPad = unsafe { &*(this.find_class::<LandingPad>().expect("LandingPad") as *const LandingPad) };
        let liquid = a.consume_liquid.get().expect("consumeLiquid");
        let c: &'static LandingPadConsume = Box::leak(Box::new(LandingPadConsume { inner: ConsumeLiquid::new(liquid, a.consume_liquid_amount.get()), pad: a }));
        a.consume_dyn(c).set_update(false);

        (Block::VT.init)(this);
    }

    fn set_bars_vt(this: &dyn BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn ContentT).find_class::<LandingPad>().expect("LandingPad");

        a.add_liquid_bar(a.consume_liquid.get().expect("consumeLiquid"));
        // TODO: does cooldown even need to exist?
        a.add_bar(
            "cooldown",
            Rc::new(|entity| {
                let e = entity.clone();
                Some(Bar::new("bar.cooldown", &Pal::lightOrange, Rc::new(move || LandingPadBuild::of(&*e).cooldown.get())))
            }),
        );
    }

    fn set_stats_vt(this: &dyn ContentT) {
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit};
        let a = this.find_class::<LandingPad>().expect("LandingPad");
        (Block::VT.set_stats)(this);
        a.stats.borrow_mut().add_num(Stat::cooldownTime(), (a.cooldown_time.get() + a.arrival_duration.get()) / 60.0, StatUnit::seconds());
    }
}

/// `LandingPad.LandingPadBuild`
pub struct LandingPadBuild {
    pub building: Building,
    /// the outer block (`LandingPad.this`)
    pub outer: &'static LandingPad,
    pub config: Cell<Option<&'static Item>>,
    /// priority collisions are possible, but should be extremely rare
    pub priority: Cell<i32>,
    pub cooldown: Cell<f32>,
    pub land_particle_timer: Cell<f32>,
    pub arriving_timer: Cell<f32>,
    pub arriving: Cell<Option<&'static Item>>,
    pub liquid_removed: Cell<f32>,
}

impl std::ops::Deref for LandingPadBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LandingPadBuild, building, LandingPadBuild::VT);

impl LandingPadBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if !Self::of(this).accessible() { arc_core::graphics_class::SystemCursor::arrow } else { (Building::VT.get_cursor)(this) },
        draw: Self::draw,
        draw_light: Self::draw_light,
        update_tile: Self::update_tile,
        draw_select: Self::draw_select_vt,
        should_show_configure: |this, _| Self::of(this).accessible(),
        on_configure_build_tapped: Self::on_configure_build_tapped,
        build_configuration: Self::build_configuration,
        display: Self::display,
        accept_item: |_, _, _| false,
        config: |this| Self::of(this).config.get().map(|i| JObj::Content(i as &'static dyn ContentT)),
        version: |_| 1,
        read_revision: Self::read_revision,
        write: Self::write,
        simple_class_name: |_| "LandingPadBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `LandingPadBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LandingPadBuild {
        let c: &'static dyn ContentT = outer;
        LandingPadBuild {
            building: Building::new_part(),
            outer: c.find_class::<LandingPad>().expect("ClassCastException: not a LandingPad"),
            config: Cell::new(None),
            priority: Cell::new(Mathf::rand().next_int()),
            cooldown: Cell::new(0.0),
            land_particle_timer: Cell::new(0.0),
            arriving_timer: Cell::new(0.0),
            arriving: Cell::new(None),
            liquid_removed: Cell::new(0.0),
        }
    }

    /// `new LandingPadBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LandingPadBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LandingPadBuild {
        this.find_class::<LandingPadBuild>().expect("ClassCastException: not a LandingPadBuild")
    }

    /// `handleLanding()`
    pub fn handle_landing(&self, this: &dyn Buildingc) {
        let Some(config) = self.config.get() else { return };

        self.cooldown.set(1.0);
        self.arriving.set(Some(config));
        self.arriving_timer.set(0.0);
        self.liquid_removed.set(0.0);
        self.outer.land_sound.borrow().at_volume(this.x(), this.y(), 1.0, self.outer.land_sound_volume.get());

        let state = Vars::state();
        if state.is_campaign() && !self.is_fake(this) {
            if let Some(s) = state.rules.sector.as_ref() {
                s.info.borrow_mut().import_cooldown_timers.put(crate::game::sector_info::ItemKey(config), 0.0);
            }
        }
    }

    /// `accessible()`
    pub fn accessible(&self) -> bool {
        // In custom games, this block can be configured by anyone except the player team; this allows for enemy builder AI to use it
        let state = Vars::state();
        let team = self.building_team();
        state.rules.editor || state.rules.allow_edit_world_processors || state.is_campaign() || state.rules.infinite_resources || (!std::ptr::eq(team, state.rules.default_team) && !state.rules.pvp && !std::ptr::eq(team, Team::derelict()))
    }

    fn building_team(&self) -> &'static Team {
        Teamc::team(&self.building)
    }

    /// `updateTimers()`
    pub fn update_timers(&self) {
        let state = Vars::state();
        if state.is_campaign() && LAST_UPDATE_ID.with(|c| c.get()) != state.update_id {
            LAST_UPDATE_ID.with(|c| c.set(state.update_id));

            let Some(sector) = state.rules.sector.0.clone() else { return };
            let Some(planet) = state.get_planet() else { return };
            let imports = Sector::get_import_rates(&sector, planet);

            for item in Vars::content().items() {
                let imported_per_frame = imports[item.id.get() as usize] / 60.0;
                let key = crate::game::sector_info::ItemKey(item);
                if imported_per_frame > 0.0 {
                    let frames_between_arrival = item_capacity_of(self) / imported_per_frame;

                    sector.info.borrow_mut().import_cooldown_timers.increment(key, 0.0, 1.0 / frames_between_arrival * Time::get().delta);
                } else {
                    // nothing is being imported, so reset the timer
                    sector.info.borrow_mut().import_cooldown_timers.put(key, 0.0);
                }
            }

            let mut to_land: Vec<Rc<dyn Buildingc>> = Vec::new();
            WAITING.with(|w| {
                let mut w = w.borrow_mut();
                for (item, pads) in w.iter_mut() {
                    arc_core::rt::java::remove_all_unordered(pads, |l| !Self::of(&**l).config.get().is_some_and(|c| std::ptr::eq(c, *item)));
                    if !pads.is_empty() {
                        // (the numbers are compared as floats)
                        pads.sort_by(|a, b| (Self::of(&**a).priority.get() as f32).total_cmp(&(Self::of(&**b).priority.get() as f32)));

                        let first = pads.first().unwrap().clone();
                        let head = pads.last().unwrap().clone();

                        to_land.push(first.clone());

                        // swap priorities, moving this block to the end of the list (if there is only one block waiting, this does nothing)
                        let tmp = Self::of(&*first).priority.get();
                        Self::of(&*first).priority.set(Self::of(&*head).priority.get());
                        Self::of(&*head).priority.set(tmp);

                        pads.clear();
                    }
                }
            });
            for first in to_land {
                crate::gen_::Call::landing_pad_landed(Some(first.tile()));
            }
        }
    }

    /// `isFake()`: whether this pad should receive items forever, essentially acting as an item source for maps.
    pub fn is_fake(&self, _this: &dyn Buildingc) -> bool {
        !std::ptr::eq(self.building_team(), Vars::state().rules.default_team) || !Vars::state().is_campaign()
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let (x, y) = (this.x(), this.y());
        let size = this.block().size.get();
        let tilesize = Vars::tilesize as f32;
        if let Some(liq) = o.consume_liquid.get() {
            Draw::color_c(&o.bottom_color.get());
            Fill::square(x, y, size as f32 * tilesize / 2.0 - o.liquid_pad.get());
            Draw::color();
            let amount = this.liquids().as_ref().map_or(0.0, |l| l.get(liq)) / this.block().liquid_capacity.get();
            LiquidBlock::draw_tiled_frames_pad(size, x, y, o.liquid_pad.get(), o.liquid_pad.get(), o.liquid_pad.get(), o.liquid_pad.get(), liq, amount);
        }

        (Building::VT.draw)(this);

        let pod = o.pod_region.borrow().clone();
        if me.arriving.get().is_some() {
            let fin = Mathf::clamp(me.arriving_timer.get(), 0.0, 1.0);
            let fout = 1.0 - fin;
            let alpha = interp::pow5Out.apply(fin);
            let mut scale = (1.0 - alpha) * 1.3 + 1.0;
            let cx = x;
            let cy = y + interp::pow4In.apply(fout) * (100.0 + Mathf::random_seed_range_sym(this.id() as i64 + 2, 30.0));

            let rotation = fout * (90.0 + Mathf::random_seed_range_sym(this.id() as i64, 50.0));

            Draw::z(Layer::effect + 0.001);

            Draw::color_c(&Pal::engine);

            let rad = 0.15 + interp::pow5Out.apply(Mathf::slope(fin));

            let mut c2 = Pal::engine;
            c2.a = alpha;
            let mut c1 = Pal::engine;
            c1.a = 0.0;
            Fill::light(cx, cy, 10, 25.0 * (rad + scale - 1.0), &c2, &c1);

            Draw::alpha(alpha);
            for i in 0..4 {
                Drawf::tri(cx, cy, 6.0, 40.0 * (rad + scale - 1.0), i as f32 * 90.0 + rotation);
            }

            Draw::color();

            Draw::z(Layer::weather - 1.0);

            scale *= pod.scl();
            let (rw, rh) = (pod.width as f32 * scale, pod.height as f32 * scale);

            Draw::alpha(alpha);
            Drawf::shadow_alpha(cx, cy, size as f32 * tilesize, fin);
            Draw::rect_origin(&pod, cx, cy, rw, rh, rw / 2.0, rh / 2.0, rotation);

            let mut v = arc_core::math::geom::vec2::Vec2::default();
            v.trns(225.0, interp::pow3In.apply(fout) * 250.0);

            Draw::z(Layer::flyingUnit + 1.0);
            Draw::color_rgba(0.0, 0.0, 0.0, 0.22 * alpha);

            Draw::rect_origin(&pod, cx + v.x, cy + v.y, rw, rh, rw / 2.0, rh / 2.0, rotation);
        } else if me.cooldown.get() > 0.0 {
            Drawf::shadow_alpha(x, y, size as f32 * tilesize, me.cooldown.get());
            Draw::alpha(me.cooldown.get());
            Draw::mixcol_a(&Pal::accent, 1.0 - me.cooldown.get());
            Draw::rect_region(&pod, x, y);
        }

        Draw::reset();
    }

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        let me = Self::of(this);
        Drawf::light(this.x(), this.y(), this.block().light_radius.get(), &Pal::accent, Mathf::clamp(me.cooldown.get().max(me.arriving_timer.get() * 1.5), 0.0, 1.0));
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        me.update_timers();

        let delta = Time::get().delta;
        if let Some(arriving) = me.arriving.get() {
            let liq = o.consume_liquid.get().expect("consumeLiquid");
            if !Vars::headless() {
                // pod particles
                let fin = me.arriving_timer.get();
                let tsize = interp::pow5Out.apply(fin);

                me.land_particle_timer.set(me.land_particle_timer.get() + tsize * delta / 2.0);
                if me.land_particle_timer.get() >= 1.0 {
                    this.tile().get_linked_tiles(|t| {
                        if Mathf::chance(0.1) {
                            // (the angle is drawn before the color)
                            let angle = arc_core::math::angles::Angles::angle(this.x(), this.y(), t.worldx(), t.worldy()) + Mathf::range(30.0);
                            let mut c = t.floor().map_color.get();
                            c.mul_f(1.5 + Mathf::range(0.15));
                            Fx::pod_land_dust().at_rot_color(t.worldx(), t.worldy(), angle, c);
                        }
                    });

                    me.land_particle_timer.set(0.0);
                }
            }

            me.arriving_timer.set(me.arriving_timer.get() + delta / o.arrival_duration.get());

            let to_remove = (o.consume_liquid_amount.get() / o.arrival_duration.get() * delta).min(o.consume_liquid_amount.get() - me.liquid_removed.get());
            me.liquid_removed.set(me.liquid_removed.get() + to_remove);

            this.liquids().as_mut().expect("liquids").remove(liq, to_remove);

            if Mathf::chance_delta((o.cooling_effect_chance.get() * interp::pow5Out.apply(me.arriving_timer.get())) as f64) {
                o.cooling_effect.get().at_pos(this);
            }

            if me.arriving_timer.get() >= 1.0 {
                // remove any leftovers to make sure it's precise
                this.liquids().as_mut().expect("liquids").remove(liq, o.consume_liquid_amount.get() - me.liquid_removed.get());

                o.land_effect.get().at_pos(this);
                Effect::shake(3.0, 3.0, this);

                let cap = this.block().item_capacity.get();
                this.items().as_mut().expect("items").set(arriving, cap);
                if !me.is_fake(this) {
                    // receiving items counts as "production" for now
                    this.produced(arriving, cap);
                    if let Some(s) = Vars::state().get_sector() {
                        s.info.borrow_mut().handle_item_import(arriving, cap);
                    }
                }

                me.arriving.set(None);
                me.arriving_timer.set(0.0);
            }
        }

        if this.items().as_ref().unwrap().total() > 0 {
            let total = this.items().as_ref().unwrap().total();
            let item = match me.config.get() {
                Some(c) if this.items().as_ref().unwrap().get(c) == total => Some(c),
                _ => None,
            };
            this.dump_accumulate_item(item);
        }

        if me.arriving.get().is_none() {
            me.cooldown.set(Mathf::clamp(me.cooldown.get() - this.delta() / o.cooldown_time.get(), 0.0, 1.0));
        }

        let state = Vars::state();
        if let Some(config) = me.config.get() {
            if me.is_fake(this) || (state.is_campaign() && !state.get_planet().is_some_and(|p| p.campaign_rules.borrow().legacy_launch_pads)) {
                let key = crate::game::sector_info::ItemKey(config);
                let ready = me.is_fake(this)
                    || state.rules.sector.as_ref().is_some_and(|s| {
                        let planet = state.get_planet().expect("planet");
                        Sector::get_import_rate(s, planet, config) > 0.0 && s.info.borrow().import_cooldown_timers.get_or(&key, 0.0) >= 1.0
                    });
                if me.cooldown.get() <= 0.0 && this.efficiency() > 0.0 && this.items().as_ref().unwrap().total() == 0 && ready {
                    if me.is_fake(this) {
                        // there is no queue for enemy team blocks, it's all fake
                        crate::gen_::Call::landing_pad_landed(Some(this.tile()));
                    } else if let Some(b) = this.rc_buildingc() {
                        // queue landing for next frame
                        WAITING.with(|w| {
                            let mut w = w.borrow_mut();
                            match w.iter_mut().find(|(i, _)| std::ptr::eq(*i, config)) {
                                Some((_, v)) => v.push(b),
                                None => w.push((config, vec![b])),
                            }
                        });
                    }
                }
            }
        }
    }

    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        let me = Self::of(this);
        this.draw_item_selection(me.config.get().map(|i| i.unlockable_part()));
    }

    /// `onConfigureBuildTapped(Building other)`
    pub fn on_configure_build_tapped(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) -> bool {
        let same = this.rc_buildingc().is_some_and(|b| Rc::ptr_eq(&b, other));
        if same || !Self::of(this).accessible() {
            this.deselect();
            return false;
        }

        (Building::VT.on_configure_build_tapped)(this, other)
    }

    fn can_redirect_exports(&self, sector: &Rc<Sector>) -> bool {
        let state = Vars::state();
        let Some(cur) = state.get_sector() else { return false };
        let Some(config) = self.config.get() else { return false };
        sector.has_base() && !Rc::ptr_eq(sector, &cur) && sector.info.borrow().has_export(config) && !sector.info.borrow().destination.as_ref().is_some_and(|d| Rc::ptr_eq(d, &cur))
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<Table>) {
        let me = Self::of(this);
        let weak = this.rc_buildingc().map(|b| Rc::downgrade(&b));
        let w2 = weak.clone();
        crate::world::blocks::item_selection::ItemSelection::build_items(
            this.block().this(),
            table,
            this,
            Rc::new(move || w2.as_ref().and_then(|w| w.upgrade()).and_then(|b| Self::of(&*b).config.get())),
            this.block().selection_rows.get(),
            this.block().selection_columns.get(),
        );
        let _ = me;

        if !Vars::net().client() && !me.is_fake(this) {
            table.row();

            let (w3, w4) = (weak.clone(), weak.clone());
            table
                .table_cons(move |t| {
                    t.background(Some(Styles::black6()));

                    t.button_icon_style_size(Some(crate::gen_::Icon::downOpen()), Styles::clear_nonei(), 40.0, Rc::new(move || {
                        let Some(b) = w3.as_ref().and_then(|w| w.upgrade()) else { return };
                        let me = Self::of(&*b);
                        let state = Vars::state();
                        if me.config.get().is_none() || !state.is_campaign() {
                            return;
                        }
                        let (Some(planet), Some(cur)) = (state.get_planet(), state.get_sector()) else { return };

                        for sector in planet.sectors.borrow().iter() {
                            if !me.can_redirect_exports(sector) {
                                continue;
                            }
                            sector.info.borrow_mut().destination = Some(cur.clone());
                            sector.save_info();
                        }
                        Sector::refresh_import_rates(&cur, planet);
                    }))
                    .disabled_by(move |_| {
                        let Some(b) = w4.as_ref().and_then(|w| w.upgrade()) else { return true };
                        let me = Self::of(&*b);
                        let state = Vars::state();
                        me.config.get().is_none() || !state.is_campaign() || !state.get_planet().is_some_and(|p| p.sectors.borrow().iter().any(|s| me.can_redirect_exports(s)))
                    })
                    .tooltip("@sectors.redirect");
                })
                .fill_x()
                .left();
        }
    }

    /// `display(Table table)`
    pub fn display(this: &dyn Buildingc, table: &Rc<Table>) {
        (Building::VT.display)(this, table);

        let me = Self::of(this);
        let state = Vars::state();
        if !state.is_campaign() || Vars::net().client() || !std::ptr::eq(this.team(), Vars::player().team()) || me.is_fake(this) {
            return;
        }

        let weak = this.rc_buildingc().map(|b| Rc::downgrade(&b));
        table.row();
        table
            .label(Rc::new(move || {
                let Some(b) = weak.as_ref().and_then(|w| w.upgrade()) else { return String::new() };
                let me = Self::of(&*b);
                let state = Vars::state();
                if !state.is_campaign() || me.is_fake(&*b) {
                    return String::new();
                }

                let Some(planet) = state.get_planet() else { return String::new() };
                if planet.campaign_rules.borrow().legacy_launch_pads {
                    return Core::bundle().get("landingpad.legacy.disabled");
                }

                let Some(config) = me.config.get() else { return String::new() };
                let cur = state.get_sector().expect("sector");

                let mut sources = 0;
                let mut per_second = 0.0f32;
                for other in planet.sectors.borrow().iter() {
                    if Rc::ptr_eq(other, &cur) || !other.has_base() || !other.info.borrow().destination.as_ref().is_some_and(|d| Rc::ptr_eq(d, &cur)) {
                        continue;
                    }

                    let amount = other.info.borrow_mut().get_export(config);
                    if amount <= 0.0 {
                        continue;
                    }
                    sources += 1;
                    per_second += amount;
                }

                let mut s = Core::bundle().format("landing.sources", &[if sources == 0 { Core::bundle().get("none").into() } else { sources.into() }]);
                if per_second > 0.0 {
                    s += &format!("\n{}", Core::bundle().format("landing.import", &[UnlockableExt::emoji(config).into(), ((per_second * 60.0) as i32).into()]));
                }
                s
            }))
            .pad(4.0)
            .wrap()
            .width(200.0)
            .left();
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        TypeIO::write_item(write, me.config.get());
        write.i(me.priority.get());
        write.f(me.cooldown.get());

        TypeIO::write_item(write, me.arriving.get());
        write.f(me.arriving_timer.get());
        write.f(me.liquid_removed.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.config.set(TypeIO::read_item(read));
        me.priority.set(read.i());
        me.cooldown.set(read.f());

        if revision >= 1 {
            me.arriving.set(TypeIO::read_item(read));
            me.arriving_timer.set(read.f());
            me.liquid_removed.set(read.f());
        }
    }
}

fn item_capacity_of(me: &LandingPadBuild) -> f32 {
    me.building.block().item_capacity.get() as f32
}
