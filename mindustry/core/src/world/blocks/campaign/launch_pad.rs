// port of: Mindustry-160.8/core/src/mindustry/world/blocks/campaign/LaunchPad.java

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::interp;
use arc_core::math::mathf::Mathf;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::interval::Interval;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::events::Events;
use mindustry_attrs::*;

use crate::content::fx::Fx;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::entities::effect_class::Effect;
use crate::game::event_type::LaunchItemEvent;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::*;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::logic::l_access::LAccess;
use crate::type_::item::Item;
use crate::type_::item_seq::ItemSeq;
use crate::type_::item_stack::ItemStack;
use crate::ui::bar::Bar;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::liquid::liquid_block::LiquidBlock;

/// `LaunchPad`
#[mindustry_attrs::loads]
pub struct LaunchPad {
    pub block: Block,
    /// Time between launches.
    pub launch_time: Cell<f32>,
    pub launch_sound_pitch_rand: Cell<f32>,
    pub launch_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    #[load("@-light")]
    pub light_region: RefCell<TextureRegion>,
    #[load("@-pod", fallback = "launchpod")]
    pub pod_region: RefCell<TextureRegion>,
    #[load("@-preview", fallback = "@")]
    pub preview_region: RefCell<TextureRegion>,
    pub light_color: Cell<Color>,
    pub accept_multiple_items: Cell<bool>,
    pub light_step: Cell<f32>,
    pub light_steps: Cell<i32>,
    pub liquid_pad: Cell<f32>,
    pub draw_liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub bottom_color: Cell<Color>,
}

impl std::ops::Deref for LaunchPad {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LaunchPad, block, LaunchPad::VT, unlockable);
crate::impl_block!(LaunchPad, LaunchPad::BVT);

impl LaunchPad {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.campaign.LaunchPad", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { icons: Self::icons_vt, build_type: Some(LaunchPadBuild::create), set_bars: Self::set_bars_vt, outputs_items: |_| false, ..Block::BVT };

    /// The fields and the constructor body of `LaunchPad(String name)`.
    pub fn new_part(name: &str) -> LaunchPad {
        let this = LaunchPad {
            block: Block::new_part(name),
            launch_time: Cell::new(1.0),
            launch_sound_pitch_rand: Cell::new(0.1),
            launch_sound: RefCell::new(crate::gen_::Sounds::padLaunch()),
            light_region: RefCell::new(Default::default()),
            pod_region: RefCell::new(Default::default()),
            preview_region: RefCell::new(Default::default()),
            light_color: Cell::new(Color::value_of("eab678")),
            accept_multiple_items: Cell::new(false),
            light_step: Cell::new(1.0),
            light_steps: Cell::new(3),
            liquid_pad: Cell::new(2.0),
            draw_liquid: Cell::new(None),
            bottom_color: Cell::new(crate::graphics::pal::Pal::darkerMetal),
        };
        this.has_items.set(true);
        this.solid.set(true);
        this.update.set(true);
        this.configurable.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::launchPad]);
        this
    }

    /// `LaunchPad(String name)`
    pub fn new(name: &str) -> &'static LaunchPad {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl LaunchPad {
    fn set_bars_vt(this: &dyn BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn ContentT).find_class::<LaunchPad>().expect("LaunchPad");
        a.add_bar(
            "items",
            Rc::new(|entity| {
                let e = entity.clone();
                let e2 = entity.clone();
                Some(Bar::new_prov(
                    Rc::new(move || Core::bundle().format("bar.items", &[e.items().as_ref().unwrap().total().into()])),
                    Rc::new(|| Pal::items),
                    Rc::new(move || e2.items().as_ref().unwrap().total() as f32 / e2.block().item_capacity.get() as f32),
                ))
            }),
        );
        a.add_bar(
            "progress",
            Rc::new(|entity| {
                let build = entity.find_class::<LaunchPadBuild>()?;
                let _ = build;
                let (e1, e2) = (entity.clone(), entity.clone());
                Some(Bar::new_prov(
                    Rc::new(|| Core::bundle().get("bar.launchcooldown")),
                    Rc::new(|| Pal::ammo),
                    Rc::new(move || {
                        let b = LaunchPadBuild::of(&*e1);
                        Mathf::clamp(b.launch_counter.get() / LaunchPadBuild::outer(&*e2).launch_time.get(), 0.0, 1.0)
                    }),
                ))
            }),
        );
    }

    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<LaunchPad>().expect("ClassCastException: not a LaunchPad");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::launchTime(), a.launch_time.get() / 60.0, StatUnit::seconds());
    }

}

impl LaunchPad {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<LaunchPad>().expect("LaunchPad");
        vec![a.preview_region.borrow().clone()]
    }
}


/// `LaunchPad.LaunchPadBuild`
pub struct LaunchPadBuild {
    pub building: Building,
    /// the outer block (`LaunchPad.this`)
    pub outer: &'static LaunchPad,
    pub launch_counter: Cell<f32>,
}

impl std::ops::Deref for LaunchPadBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LaunchPadBuild, building, LaunchPadBuild::VT);

impl LaunchPadBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if !Vars::state().is_campaign() || Vars::net().client() { arc_core::graphics_class::SystemCursor::arrow } else { (Building::VT.get_cursor)(this) },
        should_consume: Self::should_consume,
        sense: Self::sense,
        draw: Self::draw,
        accept_item: Self::accept_item,
        update_tile: Self::update_tile,
        display: Self::display,
        should_show_configure: |_, _| Vars::state().is_campaign(),
        build_configuration: Self::build_configuration,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "LaunchPadBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `LaunchPadBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LaunchPadBuild {
        let c: &'static dyn ContentT = outer;
        LaunchPadBuild { building: Building::new_part(), outer: c.find_class::<LaunchPad>().expect("ClassCastException: not a LaunchPad"), launch_counter: Cell::new(0.0) }
    }

    /// `new LaunchPadBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LaunchPadBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LaunchPadBuild {
        this.find_class::<LaunchPadBuild>().expect("ClassCastException: not a LaunchPadBuild")
    }

    fn outer(this: &dyn Buildingc) -> &'static LaunchPad {
        Self::of(this).outer
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        // TODO add launch costs, maybe legacy version
        Self::of(this).launch_counter.get() < Self::outer(this).launch_time.get()
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Mathf::clamp(Self::of(this).launch_counter.get() / Self::outer(this).launch_time.get(), 0.0, 1.0) as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let o = Self::outer(this);
        let me = Self::of(this);
        let (x, y) = (this.x(), this.y());
        let size = this.block().size.get();
        let tilesize = Vars::tilesize as f32;
        if this.block().has_liquids.get() {
            if let Some(liq) = o.draw_liquid.get() {
                Draw::color_c(&o.bottom_color.get());
                Fill::square(x, y, size as f32 * tilesize / 2.0 - o.liquid_pad.get());
                Draw::color();
                let amount = this.liquids().as_ref().map_or(0.0, |l| l.get(liq)) / this.block().liquid_capacity.get();
                LiquidBlock::draw_tiled_frames_pad(size, x, y, o.liquid_pad.get(), o.liquid_pad.get(), o.liquid_pad.get(), o.liquid_pad.get(), liq, amount);
            }
        }

        (Building::VT.draw)(this);

        if o.light_region.borrow().found() {
            Draw::color_c(&o.light_color.get());
            let progress = (this.items().as_ref().unwrap().total() as f32 / this.block().item_capacity.get() as f32).min(me.launch_counter.get() / o.launch_time.get());

            for i in 0..4 {
                for j in 0..o.light_steps.get() {
                    let alpha = Mathf::curve_range(progress, j as f32 / o.light_steps.get() as f32, (j as f32 + 1.0) / o.light_steps.get() as f32);
                    let offset = -(j as f32 - 1.0) * o.light_step.get();

                    Draw::color_lerp(&Pal::metalGrayDark, &o.light_color.get(), alpha);
                    let e = Geometry::d8edge(i);
                    Draw::rect_rot(&o.light_region.borrow(), x + e.x as f32 * offset, y + e.y as f32 * offset, (i * 90) as f32);
                }
            }

            Draw::reset();
        }

        Drawf::shadow(x, y, size as f32 * tilesize);
        Draw::rect_region(&o.pod_region.borrow(), x, y);

        Draw::reset();
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let items = this.items();
        let items = items.as_ref().unwrap();
        items.total() < this.block().item_capacity.get() && (Self::outer(this).accept_multiple_items.get() || items.total() == 0 || items.first().is_some_and(|f| std::ptr::eq(f, item)))
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let o = Self::outer(this);
        let me = Self::of(this);

        // increment launchCounter then launch when full and base conditions are met
        me.launch_counter.set(me.launch_counter.get() + this.edelta());
        if me.launch_counter.get() >= o.launch_time.get() && this.items().as_ref().unwrap().total() >= this.block().item_capacity.get() {
            // if there are item requirements, use those.
            this.consume();
            o.launch_sound.borrow().at_pitch(this.x(), this.y(), 1.0 + Mathf::range(o.launch_sound_pitch_rand.get()));
            let entity = LaunchPayload::create();
            this.items().as_ref().unwrap().each(|item, amount| { entity.stacks().add(ItemStack::new(item, amount)); });
            entity.set(this.x(), this.y());
            entity.set_lifetime(120.0);
            entity.set_team(this.team());
            entity.add();
            Fx::launch_pod().at_pos(this);
            this.items().as_ref().unwrap().clear();
            Effect::shake(3.0, 3.0, this);
            me.launch_counter.set(0.0);
        }
    }

    /// `display(Table table)`
    pub fn display(this: &dyn Buildingc, table: &Rc<Table>) {
        (Building::VT.display)(this, table);

        let state = Vars::state();
        if !state.is_campaign() || Vars::net().client() || !std::ptr::eq(this.team(), Vars::player().team()) {
            return;
        }

        table.row();
        table
            .label(Rc::new(|| {
                let state = Vars::state();
                let dest = state.rules.sector.as_ref().and_then(|s| s.info.borrow().destination.clone());

                Core::bundle().format(
                    "launch.destination",
                    &[match dest {
                        Some(d) if d.has_base() => format!("[accent]{}", d.name()).into(),
                        _ => Core::bundle().get("sectors.nonelaunch").into(),
                    }],
                )
            }))
            .pad(4.0)
            .wrap()
            .width(200.0)
            .left();
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<Table>) {
        if !Vars::state().is_campaign() || Vars::net().client() {
            this.deselect();
            return;
        }

        let weak = this.rc_buildingc().map(|b| Rc::downgrade(&b));
        table
            .button_icon_style(
                crate::gen_::Icon::upOpen(),
                Styles::cleari(),
                Rc::new(move || {
                    if let Some(planet) = Vars::ui().planet.borrow().clone() {
                        if let Some(sector) = Vars::state().rules.sector.0.clone() {
                            planet.show_select(
                                sector,
                                Rc::new(|other| {
                                    let state = Vars::state();
                                    if state.is_campaign() && state.rules.sector.as_ref().is_some_and(|s| std::ptr::eq(other.planet, s.planet)) {
                                        let cur = state.rules.sector.0.clone().unwrap();
                                        let prev = cur.info.borrow().destination.clone();
                                        cur.info.borrow_mut().destination = Some(other.clone());
                                        if let Some(prev) = prev {
                                            if let Some(p) = Vars::state().get_planet() {
                                                crate::type_::sector::Sector::refresh_import_rates(&prev, p);
                                            }
                                        }
                                    }
                                }),
                            );
                        }
                    }
                    if let Some(b) = weak.as_ref().and_then(|w| w.upgrade()) {
                        b.deselect();
                    }
                }),
            )
            .size(40.0);
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.f(Self::of(this).launch_counter.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            Self::of(this).launch_counter.set(read.f());
        }
    }
}

/// `LaunchPad.LaunchPayloadComp`
#[entity_def(LaunchPayloadc)]
#[implements(Drawc, Timedc, Teamc, Posc)]
#[component(base = true)]
pub struct LaunchPayloadComp {
    stacks: arc_core::struct_::seq::Seq<ItemStack>,
    #[transient]
    #[init(Interval::new())]
    in_: Interval,
}

impl LaunchPayloadComp {
    /// `draw()`
    pub fn draw<E: LaunchPayloadc + ?Sized>(this: &E) {
        let mut alpha = this.fout_interp(&interp::pow5Out);
        let mut scale = (1.0 - alpha) * 1.3 + 1.0;
        let (cx, cy) = (Self::cx(this), Self::cy(this));
        let rotation = this.fin() * (130.0 + Mathf::random_seed_range_sym(this.id() as i64, 50.0));

        Draw::z(Layer::effect + 0.001);

        Draw::color_c(&Pal::engine);

        let rad = 0.2 + this.fslope();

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

        let region = match this.block_on().as_any().downcast_ref::<LaunchPad>() {
            Some(p) => p.pod_region.borrow().clone(),
            None => Core::atlas().find("launchpod"),
        };
        scale *= region.scl();
        let (rw, rh) = (region.width as f32 * scale, region.height as f32 * scale);

        Draw::alpha(alpha);
        Draw::rect_origin(&region, cx, cy, rw, rh, rw / 2.0, rh / 2.0, rotation);

        let mut v = arc_core::math::geom::vec2::Vec2::default();
        v.trns(225.0, this.fin_interp(&interp::pow3In) * 250.0);

        Draw::z(Layer::flyingUnit + 1.0);
        Draw::color_rgba(0.0, 0.0, 0.0, 0.22 * alpha);
        Draw::rect_origin(&region, cx + v.x, cy + v.y, rw, rh, rw / 2.0, rh / 2.0, rotation);
        alpha = 0.0;
        let _ = alpha;

        Draw::reset();
    }

    fn cx<E: LaunchPayloadc + ?Sized>(this: &E) -> f32 {
        this.x() + this.fin_interp(&interp::pow2In) * (12.0 + Mathf::random_seed_range_sym(this.id() as i64 + 3, 4.0))
    }

    fn cy<E: LaunchPayloadc + ?Sized>(this: &E) -> f32 {
        this.y() + this.fin_interp(&interp::pow5In) * (100.0 + Mathf::random_seed_range_sym(this.id() as i64 + 2, 30.0))
    }

    /// `update()`
    pub fn update<E: LaunchPayloadc + ?Sized>(this: &E) {
        let r = 3.0;
        let fin = this.fin();
        if this.in_().get(4.0 - fin * 2.0) {
            Fx::rocket_smoke().at_rot(Self::cx(this) + Mathf::range(r), Self::cy(this) + Mathf::range(r), fin);
        }
    }

    /// `remove()`
    pub fn remove<E: LaunchPayloadc + ?Sized>(this: &E) {
        let state = Vars::state();
        if !state.is_campaign() || Vars::net().client() {
            return;
        }

        let Some(sector) = state.rules.sector.0.clone() else { return };
        let destsec = sector.info.borrow().destination.clone();

        // actually launch the items upon removal
        if let Some(destsec) = destsec {
            if std::ptr::eq(this.team(), state.rules.default_team) && !std::rc::Rc::ptr_eq(&destsec, &sector) {
                let mut dest = ItemSeq::new();

                for stack in this.stacks().iter() {
                    dest.add_stack(stack);

                    // update export statistics
                    sector.info.borrow_mut().handle_item_export_stack(stack);
                    Events::fire(&LaunchItemEvent { stack: stack.clone() });
                }

                if state.get_planet().is_some_and(|p| p.campaign_rules.borrow().legacy_launch_pads) {
                    destsec.add_items(&dest);
                }
            }
        }
    }
}
