// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadRouter.java


#[allow(unused_imports)]
use crate::logic::l_access::LAccess;
#[allow(unused_imports)]
use arc_core::math::mathf::java_fmax;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::ctype::content_type::ContentType;
use crate::ctype::content::ContentExt;
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::gen_::Unitc;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::payload_conveyor::{PayloadConveyorBuild, PayloadConveyorBuildVt};
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use crate::world::blocks::storage::core_block::CoreBlock;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_conveyor::PayloadConveyor;

/// `PayloadRouter`
#[mindustry_attrs::loads]
pub struct PayloadRouter {
    pub payload_conveyor: PayloadConveyor,
    pub invert: Cell<bool>,
    #[load("@-over")]
    pub over_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for PayloadRouter {
    type Target = PayloadConveyor;

    fn deref(&self) -> &PayloadConveyor {
        &self.payload_conveyor
    }
}

crate::impl_content!(PayloadRouter, payload_conveyor, PayloadRouter::VT, unlockable);
crate::impl_block!(PayloadRouter, PayloadRouter::BVT);

impl PayloadRouter {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadRouter", ..PayloadConveyor::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_plan_region: Self::dpr,
        build_type: Some(PayloadRouterBuild::create),
        get_plan_configs: |this, options| {
            let r = (this as &dyn ContentT).find_class::<PayloadRouter>().expect("ClassCastException: not a PayloadRouter");
            options.extend(Vars::content().blocks().into_iter().map(|b| Block::of(b).this()).filter(|b| r.can_sort_block(*b)).map(|b| b as &'static dyn UnlockableT));
            options.extend(Vars::content().units().into_iter().map(|u| crate::type_::unit_type::UnitType::of(u).this()).filter(|u| r.can_sort_unit(*u)).map(|u| u as &'static dyn UnlockableT));
        },
        ..PayloadConveyor::BVT
    };

    /// The fields and the constructor body of `PayloadRouter(String name)`.
    pub fn new_part(name: &str) -> PayloadRouter {
        let this = PayloadRouter {
            payload_conveyor: PayloadConveyor::new_part(name),
            invert: Cell::new(false),
            over_region: RefCell::new(Default::default()),
        };
        this.outputs_payload.set(true);
        this.output_facing.set(false);
        this.configurable.set(true);
        this.clear_on_double_tap.set(true);
        this.config(ConfigKind::Block, |tile, value| {
            if let JObj::Content(c) = value {
                PayloadRouterBuild::of(&**tile).sorted.set(Vars::content().block_by_id(c.id.get() as i32).map(|b| b as &'static dyn UnlockableT));
            }
        });
        this.config(ConfigKind::UnitType, |tile, value| {
            if let JObj::Content(c) = value {
                PayloadRouterBuild::of(&**tile).sorted.set(Vars::content().unit(c.id.get() as i32).map(|u| u as &'static dyn UnlockableT));
            }
        });
        this.config_clear(|tile| PayloadRouterBuild::of(&**tile).sorted.set(None));
        this
    }

    /// `PayloadRouter(String name)`
    pub fn new(name: &str) -> &'static PayloadRouter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl PayloadRouter {
    /// `canSort(Block b)`
    pub fn can_sort_block(&self, b: &'static dyn BlockT) -> bool {
        b.is_visible() && b.size.get() <= self.size.get() && (b as &dyn ContentT).find_class::<CoreBlock>().is_none() && !Vars::state().rules.is_banned_block(b) && b.environment_buildable()
    }

    /// `canSort(UnitType t)`
    pub fn can_sort_unit(&self, t: &'static dyn crate::type_::unit_type::UnitTypeT) -> bool {
        !t.is_hidden() && !t.is_banned() && t.supports_env(Vars::state().rules.env)
    }
}

/// `PayloadRouter.PayloadRouterBuild`
pub struct PayloadRouterBuild {
    pub payload_conveyor_build: PayloadConveyorBuild,
    /// the outer block (`PayloadRouter.this`)
    pub outer: &'static PayloadRouter,
    pub sorted: Cell<Option<&'static dyn UnlockableT>>,
    pub rec_dir: Cell<i32>,
    pub matches: Cell<bool>,
    pub smooth_rot: Cell<f32>,
    pub control_time: Cell<f32>,
}

impl std::ops::Deref for PayloadRouterBuild {
    type Target = PayloadConveyorBuild;

    fn deref(&self) -> &PayloadConveyorBuild {
        &self.payload_conveyor_build
    }
}

crate::gen_::building::impl_building!(PayloadRouterBuild, payload_conveyor_build, PayloadRouterBuild::VT);

impl PayloadRouterBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        control: Self::control_vt,
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        add: Self::add,
        on_control_select: Self::on_control_select,
        handle_payload: Self::handle_payload,
        update_tile: Self::update_tile,
        config: |this| Self::of(this).sorted.get().map(|s| JObj::Content(s as &'static dyn ContentT)),
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadRouterBuild".to_string(),
        ..PayloadConveyorBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());

        let dst = 0.8;

        Draw::mixcol_a(&this.team().color.get(), java_fmax((dst - ((me.payload_conveyor_build.fract() - 0.5).abs() * 2.0)) / dst, 0.0));
        Draw::rect_rot(&o.payload_conveyor.top_region.borrow(), this.x(), this.y(), me.smooth_rot.get());
        Draw::reset();

        Draw::rect_region(&o.over_region.borrow(), this.x(), this.y());

        Draw::z(Layer::blockOver);

        let item = me.payload_conveyor_build.item.borrow().clone();
        if let Some(item) = item {
            item.draw();
        }
    }

    /// The fields of a new `PayloadRouterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadRouterBuild {
        let c: &'static dyn ContentT = outer;
        PayloadRouterBuild {
            payload_conveyor_build: { let c = PayloadConveyorBuild::new_part(outer); c.cvt.set(&PayloadRouterBuild::CVT); c },
            outer: c.find_class::<PayloadRouter>().expect("ClassCastException: not a PayloadRouter"),
            sorted: Cell::new(None),
            rec_dir: Cell::new(0),
            matches: Cell::new(false),
            smooth_rot: Cell::new(0.0),
            control_time: Cell::new(-1.0),
        }
    }

    /// `new PayloadRouterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadRouterBuild)build`
    /// `control(LAccess type, double p1, double p2, double p3, double p4)`
    fn control_vt(this: &dyn Buildingc, type_: LAccess, p1: f64, p2: f64, p3: f64, p4: f64) {
        (Building::VT.control)(this, type_, p1, p2, p3, p4);
        if type_ == LAccess::config {
            let prev = this.rotation();
            this.set_rotation(Mathf::mod_int(p1 as i32, 4));
            // when manually controlled, routers do not turn automatically for a while, same as turrets
            Self::of(this).control_time.set(60.0 * 6.0);
            if prev != this.rotation() {
                this.on_proximity_update();
            }
        }
    }

    /// `(PayloadRouterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadRouterBuild {
        this.find_class::<PayloadRouterBuild>().expect("ClassCastException: not a PayloadRouterBuild")
    }

    pub const CVT: PayloadConveyorBuildVt = PayloadConveyorBuildVt { move_failed: |this| Self::pick_next(this), ..PayloadConveyorBuild::CVT };

    /// `add()`
    pub fn add(this: &dyn Buildingc) {
        (PayloadConveyorBuild::VT.add)(this);
        Self::of(this).smooth_rot.set(this.rotdeg());
    }

    /// `pickNext()`
    pub fn pick_next(this: &dyn Buildingc) {
        let me = Self::of(this);
        let c = PayloadConveyorBuild::of(this);

        if c.item.borrow().is_some() && me.control_time.get() <= 0.0 {
            if me.matches.get() {
                this.set_rotation(me.rec_dir.get());
                this.on_proximity_update();
            } else {
                let mut rotations = 0;
                loop {
                    this.set_rotation((this.rotation() + 1) % 4);
                    if !me.matches.get() && me.sorted.get().is_some() && this.rotation() == me.rec_dir.get() {
                        this.set_rotation(this.rotation() + 1);
                    }

                    this.on_proximity_update();

                    // `next instanceof PayloadConveyorBuild && !(next instanceof PayloadRouterBuild)`
                    let next = c.next.borrow().clone();
                    if let Some(n) = &next {
                        if n.find_class::<PayloadConveyorBuild>().is_some() && n.find_class::<PayloadRouterBuild>().is_none() {
                            n.update_tile();
                        }
                    }

                    let cont = {
                        let next = c.next.borrow().clone();
                        let item = c.item.borrow().clone();
                        c.blocked.get() || next.is_none() || !next.unwrap().accept_payload(&this.rc_buildingc().expect("building"), item.as_ref().expect("item"))
                    };
                    rotations += 1;
                    if !(cont && rotations < 4) {
                        break;
                    }
                }
            }
        } else {
            this.on_proximity_update();
        }
    }

    /// `onControlSelect(Unit player)`
    pub fn on_control_select(this: &dyn Buildingc, player: &Rc<dyn Unitc>) {
        (PayloadConveyorBuild::VT.on_control_select)(this, player);
        let me = Self::of(this);
        me.rec_dir.set(this.rotation());
        me.check_match();
    }

    /// `handlePayload(Building source, Payload payload)`
    pub fn handle_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) {
        (PayloadConveyorBuild::VT.handle_payload)(this, source, payload);
        let me = Self::of(this);

        // don't overwrite logic recDir
        if me.control_time.get() < 0.0 {
            me.rec_dir.set(source.relative_to_build(this) as i32);
        }

        me.check_match();
        Self::pick_next(this);
    }

    /// `checkMatch()`
    pub fn check_match(&self) {
        let c = &self.payload_conveyor_build;
        let sorted = self.sorted.get();
        let item = c.item.borrow().clone();
        let m = sorted.is_some()
            && (item.as_ref().and_then(|i| i.as_any().downcast_ref::<BuildPayload>()).is_some_and(|b| std::ptr::addr_eq(b.block() as *const _ as *const dyn ContentT, sorted.unwrap() as *const dyn UnlockableT as *const dyn ContentT))
                || item.as_ref().and_then(|i| i.as_any().downcast_ref::<UnitPayload>()).is_some_and(|u| std::ptr::addr_eq(u.unit.type_() as *const _ as *const dyn ContentT, sorted.unwrap() as *const dyn UnlockableT as *const dyn ContentT)));
        self.matches.set(if self.outer.invert.get() { !m } else { m });
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadConveyorBuild::VT.update_tile)(this);
        let me = Self::of(this);
        me.control_time.set(me.control_time.get() - Time::get().delta);
        me.smooth_rot.set(Mathf::slerp_delta(me.smooth_rot.get(), this.rotdeg(), 0.2));
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadConveyorBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.b(me.sorted.get().map_or(-1, |s| s.get_content_type().ordinal()));
        write.s(me.sorted.get().map_or(-1, |s| s.id.get() as i32));
        write.b(me.rec_dir.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadConveyorBuild::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            let me = Self::of(this);
            let ctype = read.b();
            let sort = read.s() as i32;
            let found = if ctype == -1 { None } else { Vars::content().get_by_id(ContentType::all[ctype as usize], sort) };
            me.sorted.set(found.and_then(|c| match c.get_content_type() {
                ContentType::block => Some(crate::world::block::Block::of(c).this() as &'static dyn UnlockableT),
                ContentType::unit => Some(crate::type_::unit_type::UnitType::of(c).this() as &'static dyn UnlockableT),
                _ => None,
            }));
            me.rec_dir.set(read.b() as i32);
            me.check_match();
        }
    }
}

#[allow(unused_variables)]
impl PayloadRouter {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadRouter>().expect("ClassCastException: not a PayloadRouter");
        (PayloadConveyor::BVT.draw_plan_region)(this, plan, list);
        arc_core::graphics::g2d::draw::Draw::rect_region(&this_.over_region.borrow(), plan.drawx(), plan.drawy());
    }

}

impl PayloadRouterBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ctype::unlockable_content::UnlockableT;
        let me = Self::of(this);
        let outer: &'static crate::world::blocks::payloads::payload_router::PayloadRouter = me.outer;
        let weak = this.rc_buildingc().map(|b| std::rc::Rc::downgrade(&b));
        let b2 = weak.clone();
        let holder: std::rc::Rc<dyn Fn() -> Option<&'static dyn UnlockableT>> = std::rc::Rc::new(move || {
            let b = weak.as_ref()?.upgrade()?;
            match b.config() {
                Some(crate::io::type_io::JObj::Content(c)) => c.as_unlockable(),
                _ => None,
            }
        });
        let consumer: std::rc::Rc<dyn Fn(Option<&'static dyn UnlockableT>)> = std::rc::Rc::new(move |c| {
            if let Some(b) = b2.as_ref().and_then(|w| w.upgrade()) {
                b.configure(c.map(|c| crate::io::type_io::JObj::Content(c.content())));
            }
        });
        let mut list: Vec<&'static dyn UnlockableT> = crate::vars::Vars::content().blocks().into_iter().filter(|b| outer.can_sort_block(*b)).map(|b| b as &'static dyn UnlockableT).collect();
        list.extend(crate::vars::Vars::content().units().into_iter().filter(|u| outer.can_sort_unit(*u)).map(|u| u as &'static dyn UnlockableT));
        crate::world::blocks::item_selection::ItemSelection::build_table_full(Some(this.block().this()), table, list, holder, consumer, true, 5, 4);
    }
}

#[allow(unused_variables, unused_imports)]
impl PayloadRouterBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        this.draw_item_selection(me.sorted.get().map(|s| s.unlockable_part()));
    }
}
