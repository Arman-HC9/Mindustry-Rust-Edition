// port of: Mindustry-160.8/core/src/mindustry/world/blocks/campaign/Accelerator.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::blending::Blending;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::math::angles::Angles;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::interp::{self, Interp};
use arc_core::math::mathf::Mathf;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::time::Time;

use crate::content::fx::Fx;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::ctype::unlockable_content::UnlockableExt;
use crate::entities::effect_class::Effect;
use crate::entities::lightning::Lightning;
use crate::game::event_type::Trigger;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::*;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::graphics::shaders::Shaders;
use crate::type_::item_seq::ItemSeq;
use crate::type_::planet::Planet;
use crate::ui::bar::Bar;
use crate::core::ui::UI;
use arc_core::math::geom::vector::Vector;
use arc_core::scene::element::ElementExt;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::launch_animator::LaunchAnimator;
use crate::world::blocks::storage::core_block::{CoreBlock, CFIN_OFFSET, CFIN_SCL, CLOUD_ALPHA, CLOUD_ALPHAS, CLOUD_SCALING, CALPHA_FIN_OFFSET, THRUSTER_SIZES};

/// `Accelerator`
#[mindustry_attrs::loads]
pub struct Accelerator {
    pub block: Block,
    #[load("@-launch-arrow", fallback = "launch-arrow")]
    pub arrow_region: RefCell<TextureRegion>,
    #[load("select-arrow-small")]
    pub select_arrow_region: RefCell<TextureRegion>,
    pub power_buffer_requirement: Cell<f32>,
    pub lightning_sound_volume: Cell<f32>,
    pub charge_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub launch_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub construct_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub launch_duration: Cell<f32>,
    pub charge_duration: Cell<f32>,
    pub build_duration: Cell<f32>,
    pub land_zoom_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub charge_zoom_interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub land_zoom_from: Cell<f32>,
    pub land_zoom_to: Cell<f32>,
    pub charge_zoom_to: Cell<f32>,
    pub charge_rings: Cell<i32>,
    pub ring_rad_base: Cell<f32>,
    pub ring_rad_spacing: Cell<f32>,
    pub ring_rad_pow: Cell<f32>,
    pub ring_stroke: Cell<f32>,
    pub ring_speedup: Cell<f32>,
    pub charge_ring_merge: Cell<f32>,
    pub ring_arrow_rad: Cell<f32>,
    pub ring_handle_tilt: Cell<f32>,
    pub ring_handle_len: Cell<f32>,
    pub ring_color: Cell<Color>,
    pub launch_lightning: Cell<i32>,
    pub lightning_color: Cell<Color>,
    pub lightning_damage: Cell<f32>,
    pub lightning_offset: Cell<f32>,
    pub lightning_length_min: Cell<i32>,
    pub lightning_length_max: Cell<i32>,
    pub lightning_launch_chance: Cell<f64>,
    /// Core block that is launched. Should match the starting core of the planet being launched to.
    pub launch_block: Cell<&'static dyn BlockT>,
    /// Override for planets that this block can launch to. If null, the planet's launch candidates are used.
    pub launch_candidates: RefCell<Option<Vec<&'static Planet>>>,
    pub lightning_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub capacities: RefCell<Vec<i32>>,
}

impl std::ops::Deref for Accelerator {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Accelerator, block, Accelerator::VT, unlockable);
crate::impl_block!(Accelerator, Accelerator::BVT);

impl Accelerator {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.campaign.Accelerator", init: Self::init_vt, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        check_content_array_capacity: |this, items, liquids| {
            (Block::BVT.check_content_array_capacity)(this, items, liquids);
            let a = (this as &dyn ContentT).find_class::<Accelerator>().expect("ClassCastException: not an Accelerator");
            a.capacities.borrow_mut().resize(items as usize, 0);
        },
        build_type: Some(AcceleratorBuild::create), set_bars: Self::set_bars_vt, outputs_items: |_| false, ..Block::BVT };

    /// The fields and the constructor body of `Accelerator(String name)`.
    pub fn new_part(name: &str) -> Accelerator {
        let this = Accelerator {
            block: Block::new_part(name),
            arrow_region: RefCell::new(Default::default()),
            select_arrow_region: RefCell::new(Default::default()),
            power_buffer_requirement: Cell::new(0.0),
            lightning_sound_volume: Cell::new(0.85),
            charge_sound: RefCell::new(crate::gen_::Sounds::acceleratorCharge()),
            launch_sound: RefCell::new(crate::gen_::Sounds::acceleratorLaunch()),
            construct_sound: RefCell::new(crate::gen_::Sounds::acceleratorConstruct()),
            launch_duration: Cell::new(120.0),
            charge_duration: Cell::new(220.0),
            build_duration: Cell::new(120.0),
            land_zoom_interp: Cell::new(&arc_core::math::interp::pow4In),
            charge_zoom_interp: Cell::new(&arc_core::math::interp::pow4In),
            land_zoom_from: Cell::new(0.02),
            land_zoom_to: Cell::new(4.0),
            charge_zoom_to: Cell::new(5.0),
            charge_rings: Cell::new(4),
            ring_rad_base: Cell::new(60.0),
            ring_rad_spacing: Cell::new(25.0),
            ring_rad_pow: Cell::new(1.6),
            ring_stroke: Cell::new(3.0),
            ring_speedup: Cell::new(1.4),
            charge_ring_merge: Cell::new(2.0),
            ring_arrow_rad: Cell::new(3.0),
            ring_handle_tilt: Cell::new(0.8),
            ring_handle_len: Cell::new(30.0),
            ring_color: Cell::new(crate::graphics::pal::Pal::accent),
            launch_lightning: Cell::new(20),
            lightning_color: Cell::new(crate::graphics::pal::Pal::accent),
            lightning_damage: Cell::new(40.0),
            lightning_offset: Cell::new(24.0),
            lightning_length_min: Cell::new(5),
            lightning_length_max: Cell::new(25),
            lightning_launch_chance: Cell::new(0.8),
            launch_block: Cell::new(crate::content::blocks::Blocks::core_nucleus()),
            launch_candidates: RefCell::new(None),
            lightning_sound: RefCell::new(std::sync::Arc::new(arc_core::audio::random_sound::RandomSound::new(vec![crate::gen_::Sounds::acceleratorLightning1(), crate::gen_::Sounds::acceleratorLightning2(), crate::gen_::Sounds::shootArc()]))),
            capacities: RefCell::new(Vec::new()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_items.set(true);
        this.has_power.set(true);
        this.item_capacity.set(8000);
        this.configurable.set(true);
        this.emit_light.set(true);
        this.light_radius.set(70.0);
        this.light_color.set(crate::graphics::pal::Pal::accent);
        this
    }

    /// `Accelerator(String name)`
    pub fn new(name: &str) -> &'static Accelerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Accelerator {
    fn init_vt(this: &dyn ContentT) {
        let a = this.find_class::<Accelerator>().expect("Accelerator");
        a.item_capacity.set(0);
        let mut caps = vec![0; Vars::content().items().len()];
        for stack in a.launch_block.get().requirements.borrow().iter() {
            caps[stack.item.id.get() as usize] = stack.amount;
            a.item_capacity.set(a.item_capacity.get() + stack.amount);
        }
        *a.capacities.borrow_mut() = caps;
        let reqs = a.launch_block.get().requirements.borrow().clone();
        a.consume_items(reqs);
        (Block::VT.init)(this);
    }

    fn set_bars_vt(this: &dyn BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn ContentT).find_class::<Accelerator>().expect("Accelerator");

        if a.power_buffer_requirement.get() > 0.0 {
            let req = a.power_buffer_requirement.get();
            a.add_bar(
                "powerBufferRequirement",
                Rc::new(move |entity| {
                    let (e1, e2) = (entity.clone(), entity.clone());
                    Some(Bar::new_prov(
                        Rc::new(move || {
                            let stored = e1.power().as_ref().unwrap().graph().get_battery_stored();
                            Core::bundle().format("bar.powerbuffer", &[UI::format_amount(stored as i64).into(), UI::format_amount(req as i64).into()])
                        }),
                        Rc::new(|| Pal::powerBar),
                        Rc::new(move || e2.power().as_ref().unwrap().graph().get_battery_stored() / req),
                    ))
                }),
            );
        }
    }
}

/// `Accelerator.AcceleratorBuild`
pub struct AcceleratorBuild {
    pub building: Building,
    /// the outer block (`Accelerator.this`)
    pub outer: &'static Accelerator,
    pub heat: Cell<f32>,
    pub status_lerp: Cell<f32>,
    pub progress: Cell<f32>,
    pub time: Cell<f32>,
    pub launch_heat: Cell<f32>,
    pub launching: Cell<bool>,
    pub launch_time: Cell<f32>,
    pub cloud_seed: Cell<f32>,
}

impl std::ops::Deref for AcceleratorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(AcceleratorBuild, building, AcceleratorBuild::VT);

impl AcceleratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if Self::of(this).can_launch(this) { arc_core::graphics_class::SystemCursor::hand } else { (Building::VT.get_cursor)(this) },
        update_tile: Self::update_tile,
        progress: |this| Self::of(this).progress.get(),
        draw: Self::draw,
        draw_light: |this| Drawf::light(this.x(), this.y(), this.block().light_radius.get(), &this.block().light_color.get(), Self::of(this).launch_heat.get()),
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        get_maximum_accepted: |this, item| Self::of(this).outer.capacities.borrow().get(item.id.get() as usize).copied().unwrap_or(0) + if Self::of(this).is_core_built() { Self::of(this).outer.launch_block.get().item_capacity.get() } else { 0 },
        accept_item: |this, _source, item| this.items().as_ref().unwrap().get(item) < this.get_maximum_accepted(item),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "AcceleratorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `AcceleratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> AcceleratorBuild {
        let c: &'static dyn ContentT = outer;
        AcceleratorBuild {
            building: Building::new_part(),
            outer: c.find_class::<Accelerator>().expect("ClassCastException: not an Accelerator"),
            heat: Cell::new(0.0),
            status_lerp: Cell::new(0.0),
            progress: Cell::new(0.0),
            time: Cell::new(0.0),
            launch_heat: Cell::new(0.0),
            launching: Cell::new(false),
            launch_time: Cell::new(0.0),
            cloud_seed: Cell::new(0.0),
        }
    }

    /// `new AcceleratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(AcceleratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &AcceleratorBuild {
        this.find_class::<AcceleratorBuild>().expect("ClassCastException: not an AcceleratorBuild")
    }

    /// `isCoreBuilt()`
    pub fn is_core_built(&self) -> bool {
        self.progress.get() >= 1.0
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (Building::VT.update_tile)(this);
        let me = Self::of(this);
        let eff = this.efficiency();
        me.heat.set(Mathf::lerp_delta(me.heat.get(), if me.launching.get() { 1.0 } else { eff }, 0.05));
        me.status_lerp.set(Mathf::lerp_delta(me.status_lerp.get(), this.power().as_ref().expect("power").status.get(), 0.05));

        if !me.launching.get() {
            me.time.set(me.time.get() + Time::get().delta * eff);
        } else {
            me.time.set(Mathf::slerp_delta(me.time.get(), 0.0, 0.4));
        }

        me.launch_heat.set(Mathf::lerp_delta(me.launch_heat.get(), if me.launching.get() { 1.0 } else { 0.0 }, 0.1));

        if eff >= 0.0 {
            me.progress.set(me.progress.get() + Time::get().delta * eff / me.outer.build_duration.get());
            me.progress.set(me.progress.get().min(1.0));
        }
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);
        let me = Self::of(this);
        let o = me.outer;
        let (x, y) = (this.x(), this.y());
        let launch_block = o.launch_block.get();
        let tilesize = Vars::tilesize as f32;
        let arrow = o.arrow_region.borrow().clone();

        for l in 0..4 {
            let length = 7.0 + l as f32 * 5.0;
            let mut c = Pal::darkMetal;
            c.lerp(&this.team().color.get(), me.status_lerp.get());
            Draw::color_lerp(&c, &Pal::darkMetal, Mathf::absin(Time::get().time + l as f32 * 50.0, 10.0, 1.0));

            for i in 0..4 {
                let rot = i as f32 * 90.0 + 45.0;
                Draw::rect_rot(&arrow, x + Angles::trnsx(rot, length), y + Angles::trnsy(rot, length), rot + 180.0);
            }
        }

        {
            if me.launching.get() {
                Draw::reset();

                Draw::blend(Blending::additive);
                let mut c2 = Pal::accent;
                c2.a = me.launch_time.get() / o.charge_duration.get();
                let mut c1 = Pal::accent;
                c1.a = 0.0;
                Fill::light(x, y, 15, launch_block.size.get() as f32 * tilesize, &c2, &c1);
                Draw::blend_reset();

                if let Some(fi) = launch_block.full_icon.borrow().as_ref() {
                    Draw::rect_region(fi, x, y);
                }

                Draw::z(Layer::bullet);
                Draw::mixcol_a(&Pal::accent, Mathf::clamp(me.launch_time.get() / o.charge_duration.get(), 0.0, 1.0));
                Draw::color_rgba(1.0, 1.0, 1.0, interp::pow2In.apply(Mathf::clamp(me.launch_time.get() / o.charge_duration.get() * 0.7, 0.0, 1.0)));
                if let Some(fi) = launch_block.full_icon.borrow().as_ref() {
                    Draw::rect_region(fi, x, y);
                }
                Draw::reset();
            } else {
                Drawf::shadow_alpha(x, y, launch_block.size.get() as f32 * tilesize * 2.0, me.progress.get());
                let (heat, time, progress) = (me.heat.get(), me.time.get(), me.progress.get());
                Draw::draw(
                    Layer::blockBuilding,
                    Rc::new(move || {
                        Draw::color_ca(&Pal::accent, heat);

                        for region in launch_block.get_generated_icons() {
                            let bb = Shaders::blockbuild();
                            *bb.region.borrow_mut() = region.clone();
                            bb.time.set(time);
                            bb.progress.set(progress);

                            Draw::rect_region(&region, x, y);
                            Draw::flush();
                        }

                        Draw::color();
                    }),
                );
            }

            Draw::reset();
        }

        if me.heat.get() < 0.0001 {
            return;
        }

        let heat = me.heat.get();
        let rad = this.block().size.get() as f32 * tilesize / 2.0 * 0.74 * Mathf::lerp(1.0, 1.3, me.launch_heat.get());
        let scl = 2.0;

        Draw::z(Layer::bullet - 0.0001);
        Lines::stroke_color(1.75 * heat, &Pal::accent);
        Lines::square_rot(x, y, rad * 1.22, Mathf::lerp(45.0, 0.0, me.launch_heat.get()));

        // TODO: lock time when launching

        Lines::stroke_color(3.0 * heat, &Pal::accent);
        Lines::square_rot(x, y, rad * Mathf::lerp(1.0, 1.3, me.launch_heat.get()), 45.0 + me.time.get() / scl);
        Lines::square_rot(x, y, rad * Mathf::lerp(1.0, 1.8, me.launch_heat.get()), Mathf::lerp(45.0, 0.0, me.launch_heat.get()) - me.time.get() / scl);

        Draw::color_c(&this.team().color.get());
        Draw::alpha(Mathf::clamp(heat * 3.0, 0.0, 1.0));

        for i in 0..4 {
            let rot = i as f32 * 90.0 + 45.0 + (-me.time.get() / 3.0) % 360.0;
            let length = 26.0 * heat * Mathf::lerp(1.0, 1.5, me.launch_heat.get());
            Draw::rect_rot(&arrow, x + Angles::trnsx(rot, length), y + Angles::trnsy(rot, length), rot + 180.0);
        }

        Draw::reset();
    }

    /// `canLaunch()`
    pub fn can_launch(&self, this: &dyn Buildingc) -> bool {
        this.is_valid()
            && !Vars::net().client()
            && Vars::state().is_campaign()
            && this.efficiency() > 0.0
            && this.power().as_ref().expect("power").graph().get_battery_stored() >= self.outer.power_buffer_requirement.get() - 0.00001
            && self.progress.get() >= 1.0
            && !self.launching.get()
    }

    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        (Building::VT.draw_select)(this);
        let me = Self::of(this);

        if this.power().as_ref().expect("power").graph().get_battery_stored() < me.outer.power_buffer_requirement.get() && !me.launching.get() {
            this.block().draw_place_text(&Core::bundle().get("bar.nobatterypower"), this.tile().x.get() as i32, this.tile().y.get() as i32, false);
        }
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, _table: &Rc<Table>) {
        this.deselect();

        let me = Self::of(this);
        if !me.can_launch(this) {
            return;
        }
        let Some(build) = this.rc_buildingc() else { return };
        let state = Vars::state();
        let sector = state.rules.sector.0.clone().expect("sector");
        let candidates = me.outer.launch_candidates.borrow().clone().unwrap_or_else(|| sector.planet.launch_candidates.borrow().clone());

        let planet_dialog = Vars::ui().planet.borrow().clone();
        if let Some(p) = planet_dialog {
            p.show_planet_launch(
                sector,
                Some(candidates),
                Rc::new(move |sector| {
                    let this = &*build;
                    let me = Self::of(this);
                    if me.can_launch(this) {
                        this.consume();
                        let mut resources = ItemSeq::new();
                        this.items().as_ref().unwrap().add_to_seq(&mut resources);
                        this.items().as_mut().unwrap().clear();

                        this.power().as_ref().unwrap().graph().use_batteries(me.outer.power_buffer_requirement.get());
                        me.progress.set(0.0);

                        Vars::renderer().show_launch(Rc::new(AcceleratorLaunch { build: build.clone() }));

                        let build2 = build.clone();
                        Time::run_task(me.launch_duration() - 6.0, move || {
                            // unlock right before launch
                            Self::of(&*build2).launching.set(false);
                            for u in sector.planet.unlocked_on_land.borrow().iter() {
                                u.unlock();
                            }

                            let universe = Vars::universe();
                            universe.clear_loadout_info();
                            universe.update_launch_resources(resources.clone());
                            let core: &'static CoreBlock = (Self::of(&*build2).outer.launch_block.get() as &dyn ContentT).find_class::<CoreBlock>().expect("CoreBlock");
                            universe.update_loadout(core);

                            Vars::control().play_sector_only(sector.clone());
                        });
                    }
                }),
            );
        }

        Events::fire_enum(Trigger::acceleratorUse);
    }

    /// `launchDuration()`
    pub fn launch_duration(&self) -> f32 {
        self.outer.launch_duration.get() + self.outer.charge_duration.get()
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.f(Self::of(this).progress.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);

        if revision >= 1 {
            Self::of(this).progress.set(read.f());
        }
    }

    fn draw_ring(&self, this: &dyn Buildingc, radius: f32, fin: f32) {
        let o = self.outer;
        let (x, y) = (this.x(), this.y());
        Draw::z(Layer::effect);

        let fout = 1.0 - fin;
        let rotate = interp::pow4In.apply(fout) * 90.0;
        let rad = radius + 20.0 * interp::pow4In.apply(fout);

        Lines::stroke_color(o.ring_stroke.get() * fin, &o.ring_color.get());

        Draw::color_lerp(&Pal::command, &o.ring_color.get(), fin);

        // handles
        for i in 0..4 {
            let angle = i as f32 * 90.0 + 45.0 + rotate;
            let (mut v1, mut v2, mut v3) = (Vec2::default(), Vec2::default(), Vec2::default());
            Lines::begin_line();
            v1.trns(angle - o.ring_handle_len.get(), rad * o.ring_handle_tilt.get()).add_xy(x, y);
            Lines::line_point(v1.x, v1.y);
            v2.trns(angle, rad).add_xy(x, y);
            Lines::line_point(v2.x, v2.y);
            v3.trns(angle + o.ring_handle_len.get(), rad * o.ring_handle_tilt.get()).add_xy(x, y);
            Lines::line_point(v3.x, v3.y);
            Lines::end_line_wrap(false);
        }

        Draw::scl_xy(fin, fin);

        // selection triangles
        let sel = o.select_arrow_region.borrow().clone();
        for i in 0..4 {
            let angle = i as f32 * 90.0 + rotate;

            Draw::rect_rot(&sel, x + Angles::trnsx(angle, rad), y + Angles::trnsy(angle, rad), angle + 180.0 + 45.0);
        }

        Draw::scl_xy(1.0, 1.0);
    }

    fn draw_landing(&self, this: &dyn Buildingc, fin: f32, mut x: f32, mut y: f32) {
        let o = self.outer;
        let renderer = Vars::renderer();
        let launch_block = o.launch_block.get();
        let raw_time = self.launch_duration() - renderer.get_land_time();
        let fout = 1.0 - fin;

        let scl = if raw_time < o.charge_duration.get() { 1.0 } else { Scl::scl(4.0) / renderer.get_display_scale() };
        let shake = 0.0;
        let region = launch_block.region.borrow().clone();
        let s = region.width as f32 * region.scl() * scl * 3.6 * interp::pow2Out.apply(fout);
        let rotation = interp::pow2In.apply(fout) * 135.0;
        x += Mathf::range(shake);
        y += Mathf::range(shake);
        let thrust_open = 0.25;
        let mut thruster_frame = if fin >= thrust_open { 1.0 } else { fin / thrust_open };
        let mut thruster_size = Mathf::sample(&THRUSTER_SIZES, fin);

        // when launching, thrusters stay out the entire time.
        if renderer.is_launching() {
            let i = &interp::pow2Out;
            thruster_frame = i.apply(Mathf::clamp(fout * 13.0, 0.0, 1.0));
            thruster_size = i.apply(Mathf::clamp(fout * 9.0, 0.0, 1.0));
        }

        Draw::color_c(&Pal::lightTrail);
        // TODO spikier heat
        Draw::rect_name_wh("circle-shadow", x, y, s, s);

        Draw::scl_xy(scl, scl);

        // draw thruster flame
        let size = launch_block.size.get() as f32;
        let tilesize = Vars::tilesize as f32;
        let strength = (1.0 + (size - 3.0) / 2.5) * scl * thruster_size * (0.95 + Mathf::absin_time(2.0, 0.1));
        let offset = (size - 3.0) * 3.0 * scl;

        for i in 0..4 {
            let mut v = Vec2::default();
            v.trns(i as f32 * 90.0 + rotation, 1.0);

            v.set_length((size * tilesize / 2.0 + 1.0) * scl + strength * 2.0 + offset);
            Draw::color_c(&this.team().color.get());
            Fill::circle(v.x + x, v.y + y, 6.0 * strength);

            v.set_length((size * tilesize / 2.0 + 1.0) * scl + strength * 0.5 + offset);
            Draw::color_c(&arc_core::graphics::color::Color::white);
            Fill::circle(v.x + x, v.y + y, 3.5 * strength);
        }

        self.draw_landing_thrusters(x, y, rotation, thruster_frame);

        Drawf::spin_sprite(&region, x, y, rotation);

        Draw::alpha(interp::pow4In.apply(thruster_frame));
        self.draw_landing_thrusters(x, y, rotation, thruster_frame);
        Draw::alpha(1.0);

        let team_regions = launch_block.team_regions.borrow();
        let team_region = team_regions.get(this.team().id as usize).cloned();
        let default_region = launch_block.team_region.borrow().clone();
        if let Some(tr) = &team_region {
            if tr.texture.as_ref().zip(default_region.texture.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) && tr.u == default_region.u && tr.v == default_region.v {
                Draw::color_c(&this.team().color.get());
            }
            Drawf::spin_sprite(tr, x, y, rotation);
        }

        Draw::color();
        Draw::scl_xy(1.0, 1.0);
        Draw::reset();
    }

    fn draw_landing_thrusters(&self, x: f32, y: f32, rotation: f32, frame: f32) {
        let core = (self.outer.launch_block.get() as &dyn ContentT).find_class::<CoreBlock>().expect("CoreBlock");
        let length = core.thruster_length.get() * (frame - 1.0) - 1.0 / 4.0;
        let alpha = Draw::get_color_alpha();

        // two passes for consistent lighting
        for j in 0..2 {
            for i in 0..4 {
                let reg = if i >= 2 { core.thruster2.borrow() } else { core.thruster1.borrow() };
                let mut rot = (i * 90) as f32 + rotation % 90.0;
                let mut v = Vec2::default();
                v.trns(rot, length * Draw::xscl());

                // second pass applies extra layer of shading
                if j == 1 {
                    v.rotate(-90.0);
                    Draw::alpha((rotation % 90.0) / 90.0 * alpha);
                    rot -= 90.0;
                    Draw::rect_rot(&reg, x + v.x, y + v.y, rot);
                } else {
                    Draw::alpha(alpha);
                    Draw::rect_rot(&reg, x + v.x, y + v.y, rot);
                }
            }
        }
        Draw::alpha(1.0);
    }
}

/// The `LaunchAnimator` side of `AcceleratorBuild` (the renderer holds it while the animation runs).
pub struct AcceleratorLaunch {
    pub build: Rc<dyn Buildingc>,
}

impl AcceleratorLaunch {
    fn me(&self) -> &AcceleratorBuild {
        AcceleratorBuild::of(&*self.build)
    }
}

impl LaunchAnimator for AcceleratorLaunch {
    fn begin_launch(&self, launching: bool) {
        if !launching {
            return;
        }
        let this = &*self.build;
        let me = self.me();
        let o = me.outer;
        let (x, y) = (this.x(), this.y());
        me.launching.set(true);
        let launch_block = o.launch_block.get();
        Fx::core_launch_construct().at_rot(x, y, launch_block.size.get() as f32);

        me.cloud_seed.set(Mathf::random());
        let margin = 30.0;

        let image = arc_core::scene::ui::image::Image::new();
        let mut c = image.color();
        c.a = 0.0;
        image.set_color(&c);
        image.set_touchable(arc_core::scene::event::touchable::Touchable::disabled);
        image.set_fill_parent(true);
        image.actions(vec![
            Actions::delay((me.launch_duration() - margin) / 60.0),
            Actions::fade_in_interp(margin / 60.0, Some(&interp::pow2In)),
            Actions::delay(6.0 / 60.0),
            Actions::remove(),
        ]);
        let iw = Rc::downgrade(&image);
        image.update(Rc::new(move || {
            if let Some(i) = iw.upgrade() {
                i.to_front();
                if let Some(lf) = Vars::ui().loadfrag.borrow().as_ref() {
                    lf.to_front();
                }
                if Vars::state().is_menu() {
                    i.remove();
                }
            }
        }));
        Core::scene().add(image);
        o.charge_sound.borrow().at_pos(this);
        o.construct_sound.borrow().at_pos(this);

        let build = self.build.clone();
        Time::run(o.charge_duration.get(), move || {
            let this = &*build;
            let me = AcceleratorBuild::of(this);
            let o = me.outer;
            let (x, y) = (this.x(), this.y());
            let launch_block = o.launch_block.get();
            Fx::core_launch_construct().at_rot(x, y, launch_block.size.get() as f32);
            Fx::launch_accelerator().at(x, y);
            Effect::shake(10.0, 14.0, this);
            o.launch_sound.borrow().at_pos(this);

            for _ in 0..o.launch_lightning.get() {
                let a = Mathf::random_range(0.0, 360.0);
                Lightning::create(this.team(), o.lightning_color.get(), o.lightning_damage.get(), x + Angles::trnsx(a, o.lightning_offset.get()), y + Angles::trnsy(a, o.lightning_offset.get()), a, Mathf::random_int_range(o.lightning_length_min.get(), o.lightning_length_max.get()));
            }

            let spacing = 12.0;
            for i in 0..13 {
                let fi = i;
                let build2 = build.clone();
                Time::run(i as f32 * 2.0, move || {
                    let this = &*build2;
                    let (x, y) = (this.x(), this.y());
                    let radius = this.block().size.get() as f32 / 2.0 + 1.0 + spacing * fi as f32;
                    let rays = Mathf::ceil(radius * std::f32::consts::PI * 2.0 / 6.0);
                    for r in 0..rays {
                        if Mathf::chance((0.7 - fi as f32 * 0.02) as f64) {
                            let angle = r as f32 * 360.0 / rays as f32;
                            let (ox, oy) = (Angles::trnsx(angle, radius), Angles::trnsy(angle, radius));
                            if let Some(t) = Vars::world().tile_world(x + ox, y + oy) {
                                // (the angle is drawn before the color)
                                let angle = angle + Mathf::range(30.0);
                                let mut c = t.floor().map_color.get();
                                c.mul_f(1.7 + Mathf::range(0.15));
                                Fx::core_land_dust().at_rot_color(t.worldx(), t.worldy(), angle, c);
                            }
                        }
                    }
                });
            }
        });
    }

    fn end_launch(&self) {
        let me = self.me();
        me.launching.set(false);
        me.launch_time.set(0.0);
    }

    fn zoom_launch(&self) -> f32 {
        let this = &*self.build;
        let me = self.me();
        let o = me.outer;
        let renderer = Vars::renderer();
        let raw_time = me.launch_duration() - renderer.get_land_time();
        let shake = if raw_time < o.charge_duration.get() { interp::pow10In.apply(Mathf::clamp(raw_time / o.charge_duration.get(), 0.0, 1.0)) } else { 0.0 };

        let mut v = Vec2::default();
        v.set_to_random_direction().scl(shake * 2.0);
        Core::camera().position.set_xy(this.x(), this.y());
        Core::camera().position.add(&v);

        if raw_time < o.charge_duration.get() {
            let fin = raw_time / o.charge_duration.get();

            o.charge_zoom_interp.get().apply_range(Scl::scl(o.land_zoom_to.get()), Scl::scl(o.charge_zoom_to.get()), fin)
        } else {
            let raw_fin = renderer.get_land_time_in();
            let ratio = o.charge_duration.get() / (o.launch_duration.get() + o.charge_duration.get());
            let fin = 1.0 - Mathf::clamp((1.0 - raw_fin) - ratio, 0.0, 1.0) / (1.0 - ratio);

            o.land_zoom_interp.get().apply_range(Scl::scl(o.land_zoom_from.get()), Scl::scl(o.land_zoom_to.get()), fin)
        }
    }

    fn update_launch(&self) {
        let this = &*self.build;
        let me = self.me();
        let o = me.outer;
        let renderer = Vars::renderer();
        let in_ = renderer.get_land_time_in() * me.launch_duration();
        me.launch_time.set(me.launch_duration() - in_);
        let _tsize = Mathf::sample(&THRUSTER_SIZES, (in_ + 35.0) / me.launch_duration());

        let raw_fin = renderer.get_land_time_in();
        let charge_fin = 1.0 - Mathf::clamp((1.0 - raw_fin) / (o.charge_duration.get() / (o.launch_duration.get() + o.charge_duration.get())), 0.0, 1.0);
        let charge_fout = 1.0 - charge_fin;

        if in_ > o.launch_duration.get() && Mathf::chance_delta(o.lightning_launch_chance.get() * interp::pow3In.apply(charge_fout) as f64) {
            let (x, y) = (this.x(), this.y());
            let a = Mathf::random_range(0.0, 360.0);
            o.lightning_sound.borrow().at_pos_volume(this, 1.0 + Mathf::range(0.1), o.lightning_sound_volume.get());
            Lightning::create(this.team(), o.lightning_color.get(), o.lightning_damage.get(), x + Angles::trnsx(a, o.lightning_offset.get()), y + Angles::trnsy(a, o.lightning_offset.get()), a, Mathf::random_int_range(o.lightning_length_min.get(), o.lightning_length_max.get()));
        }
    }

    fn launch_duration(&self) -> f32 {
        self.me().launch_duration()
    }

    fn draw_launch(&self) {
        let this = &*self.build;
        let me = self.me();
        let o = me.outer;
        let (x, y) = (this.x(), this.y());
        let clouds = Core::assets().get_typed::<arc_core::graphics::texture::Texture>("sprites/clouds.png");
        let renderer = Vars::renderer();

        let raw_fin = renderer.get_land_time_in();
        let raw_time = me.launch_duration() - renderer.get_land_time();
        let ratio = o.charge_duration.get() / (o.launch_duration.get() + o.charge_duration.get());
        let fin = 1.0 - Mathf::clamp((1.0 - raw_fin) - ratio, 0.0, 1.0) / (1.0 - ratio);

        let camera_scl = renderer.get_display_scale();

        let fout = 1.0 - fin;
        let scl = Scl::scl(4.0) / camera_scl;
        let pfin = interp::pow3Out.apply(fin);
        let pf = interp::pow2In.apply(fout);

        // draw particles
        Draw::color_c(&Pal::lightTrail);
        Angles::rand_len_vectors_fin(1, pfin, 100, 800.0 * scl * pfin, &mut |ax, ay, ffin, _ffout| {
            Lines::stroke(scl * ffin * pf * 3.0);
            Lines::line_angle(x + ax, y + ay, Mathf::angle(ax, ay), (ffin * 20.0 + 1.0) * scl);
        });
        Draw::color();

        if raw_time >= o.charge_duration.get() {
            me.draw_landing(this, fin, x, y);
        }

        Draw::color();
        Draw::mixcol_a(&arc_core::graphics::color::Color::white, interp::pow5In.apply(fout));

        // accent tint indicating that the core was just constructed
        if renderer.is_launching() {
            let f = Mathf::clamp(1.0 - fout * 12.0, 0.0, 1.0);
            if f > 0.001 {
                Draw::mixcol_a(&Pal::accent, f);
            }
        }

        // draw clouds
        let cloud_color = Vars::state().rules.cloud_color;
        if cloud_color.a > 0.0001 {
            let sscl = (1.0 + Mathf::clamp(fin + CFIN_OFFSET, 0.0, 1.0) * CFIN_SCL).max(0.0) * camera_scl;

            let cam = Core::camera();
            let mut tr = arc_core::graphics::g2d::texture_region::TextureRegion::new_texture(&clouds);
            tr.set_uv(
                (cam.position.x - cam.width / 2.0 * sscl) / CLOUD_SCALING,
                (cam.position.y - cam.height / 2.0 * sscl) / CLOUD_SCALING,
                (cam.position.x + cam.width / 2.0 * sscl) / CLOUD_SCALING,
                (cam.position.y + cam.height / 2.0 * sscl) / CLOUD_SCALING,
            );

            tr.scroll(10.0 * me.cloud_seed.get(), 10.0 * me.cloud_seed.get());

            Draw::alpha(Mathf::sample(&CLOUD_ALPHAS, fin + CALPHA_FIN_OFFSET) * CLOUD_ALPHA);
            Draw::mixcol_a(&cloud_color, cloud_color.a);
            Draw::rect_wh(&tr, cam.position.x, cam.position.y, cam.width, cam.height);
            Draw::reset();
        }
    }

    fn draw_launch_global_z(&self) {
        let me = self.me();
        let o = me.outer;
        let renderer = Vars::renderer();
        let raw_fin = renderer.get_land_time_in();
        let ratio = o.charge_duration.get() / (o.launch_duration.get() + o.charge_duration.get());

        let charge_fin = 1.0 - Mathf::clamp((1.0 - raw_fin) / ratio, 0.0, 1.0);
        let fin = 1.0 - Mathf::clamp((1.0 - raw_fin) - ratio, 0.0, 1.0) / (1.0 - ratio);
        let fout = 1.0 - fin;
        let mut charge_fout = 1.0 - charge_fin;

        // fade out rings during launch.
        charge_fout = Mathf::clamp(charge_fout - fout * 2.0, 0.0, 1.0);

        let spacing = 1.0 / (o.charge_rings.get() as f32 + o.charge_ring_merge.get());

        for i in 0..o.charge_rings.get() {
            let cfin = Mathf::clamp((charge_fout * o.ring_speedup.get() - spacing * i as f32) / (spacing * (1.0 + o.charge_ring_merge.get())), 0.0, 1.0);
            if cfin > 0.0 {
                me.draw_ring(&*self.build, o.ring_rad_base.get() + o.ring_rad_spacing.get() * Mathf::pow(i as f32, o.ring_rad_pow.get()), cfin);
            }
        }
    }
}
