// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadDeconstructor.java


#[allow(unused_imports)]
use arc_core::math::mathf::java_fmax;
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use std::cell::RefCell;
use arc_core::math::angles::Angles;
use arc_core::math::mathf::Mathf;
use crate::content::fx::Fx;
use crate::entities::puddles::Puddles;
use crate::gen_::Unitc;
use crate::vars::Vars;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::payload::{read_payload, write_payload, Payload};
use crate::world::blocks::payloads::payload_block::{PayloadBlockBuild, PayloadBlockBuildVt};
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `PayloadDeconstructor`
pub struct PayloadDeconstructor {
    pub payload_block: PayloadBlock,
    pub max_payload_size: Cell<f32>,
    pub deconstruct_speed: Cell<f32>,
    pub dump_rate: Cell<i32>,
    /// Any payload with build requirements equalling or exceeding this value is accepted regardless.
    pub item_buffer: Cell<i32>,
}

impl std::ops::Deref for PayloadDeconstructor {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(PayloadDeconstructor, payload_block, PayloadDeconstructor::VT, unlockable);
crate::impl_block!(PayloadDeconstructor, PayloadDeconstructor::BVT);

impl PayloadDeconstructor {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadDeconstructor", ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,
 build_type: Some(PayloadDeconstructorBuild::create), ..PayloadBlock::BVT };

    /// The fields and the constructor body of `PayloadDeconstructor(String name)`.
    pub fn new_part(name: &str) -> PayloadDeconstructor {
        let this = PayloadDeconstructor {
            payload_block: PayloadBlock::new_part(name),
            max_payload_size: Cell::new(4.0),
            deconstruct_speed: Cell::new(2.5),
            dump_rate: Cell::new(4),
            item_buffer: Cell::new(0),
        };
        this.outputs_payload.set(false);
        this.accepts_payload.set(true);
        this.update.set(true);
        this.rotate.set(false);
        this.solid.set(true);
        this.size.set(5);
        this.payload_speed.set(1.0);
        this.clip_size.set(120.0);
        this.has_items.set(true);
        this.has_power.set(true);
        this.item_capacity.set(100);
        this
    }

    /// `PayloadDeconstructor(String name)`
    pub fn new(name: &str) -> &'static PayloadDeconstructor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PayloadDeconstructor.PayloadDeconstructorBuild`
pub struct PayloadDeconstructorBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`PayloadDeconstructor.this`)
    pub outer: &'static PayloadDeconstructor,
    pub deconstructing: RefCell<Option<Rc<dyn Payload>>>,
    pub accum: RefCell<Option<Vec<f32>>>,
    pub progress: Cell<f32>,
    pub time: Cell<f32>,
    pub speed_scl: Cell<f32>,
    pub overlay_time: Cell<f32>,
}

impl std::ops::Deref for PayloadDeconstructorBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(PayloadDeconstructorBuild, payload_block_build, PayloadDeconstructorBuild::VT);

impl PayloadDeconstructorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        handle_payload: Self::handle_payload,
        accept_payload: Self::accept_payload,
        update_tile: Self::update_tile,
        sense_content: Self::sense_content,
        sense: Self::sense,
        should_consume: |this| Self::of(this).deconstructing.borrow().is_some() && this.enabled(),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadDeconstructorBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let pbk = &me.outer.payload_block;
        let pb = PayloadBlockBuild::of(this);
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());

        // draw input
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) {
                Draw::rect_rot(&pbk.in_region.borrow(), this.x(), this.y(), (i * 90 - 180) as f32);
            }
        }

        Draw::z(Layer::blockOver);
        PayloadBlockBuild::draw_payload(this);
        let deconstructing = me.deconstructing.borrow().clone();
        if let Some(deconstructing) = deconstructing {
            let v = *pb.pay_vector.borrow();
            deconstructing.set(this.x() + v.x, this.y() + v.y, pb.pay_rotation.get());

            Draw::z(Layer::blockOver);
            deconstructing.drawShadow(1.0 - me.progress.get());

            // TODO looks really bad
            let (x, y, time, progress, pay_rotation) = (this.x(), this.y(), me.time.get(), me.progress.get(), pb.pay_rotation.get());
            let size = this.block().size.get() as f32;
            let is_build = deconstructing.as_any().downcast_ref::<BuildPayload>().is_some();
            Draw::draw(Layer::blockOver, std::rc::Rc::new(move || {
                Drawf::construct_color(x, y, &deconstructing.icon(), Pal::remove, if is_build { 0.0 } else { pay_rotation - 90.0 }, 1.0 - progress, 1.0 - progress, time);
                Draw::color_c(&Pal::remove);
                Draw::alpha(1.0);

                Lines::line_angle_center(x + Mathf::sin_scl(time, 20.0, Vars::tilesize as f32 / 2.0 * size - 3.0), y, 90.0, size * Vars::tilesize as f32 - 6.0);

                Draw::reset();
            }));
        }

        // draw warning
        if me.overlay_time.get() > 0.0 && me.deconstructing.borrow().is_none() {
            use arc_core::math::interp::Interp;
            let z = Draw::get_z();
            Draw::z(Layer::flyingUnitLow + 2.0);
            if let Some(region) = crate::gen_::Icon::warning().as_texture_region_drawable().and_then(|d| d.get_region()) {
                Draw::color_c(&arc_core::graphics::color::Color::scarlet);
                Draw::alpha(0.8 * arc_core::math::interp::exp5Out.apply(me.overlay_time.get()));

                let size = 8.0;
                Draw::rect_wh(&region, this.x(), this.y(), size, size);
            }

            Draw::reset();

            me.overlay_time.set(java_fmax(me.overlay_time.get() - Time::get().delta / UnitPayload::overlayDuration, 0.0));
            Draw::z(z);
        }

        Draw::rect_region(&pbk.top_region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `PayloadDeconstructorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadDeconstructorBuild {
        let c: &'static dyn ContentT = outer;
        PayloadDeconstructorBuild {
            payload_block_build: { let p = PayloadBlockBuild::new_part(outer); p.pvt.set(&PayloadDeconstructorBuild::PVT); p },
            outer: c.find_class::<PayloadDeconstructor>().expect("ClassCastException: not a PayloadDeconstructor"),
            deconstructing: RefCell::new(None),
            accum: RefCell::new(None),
            progress: Cell::new(0.0),
            time: Cell::new(0.0),
            speed_scl: Cell::new(0.0),
            overlay_time: Cell::new(0.0),
        }
    }

    /// `new PayloadDeconstructorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadDeconstructorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadDeconstructorBuild {
        this.find_class::<PayloadDeconstructorBuild>().expect("ClassCastException: not a PayloadDeconstructorBuild")
    }
    pub const OVERLAY_DURATION: f32 = 40.0;
    pub const PVT: PayloadBlockBuildVt = PayloadBlockBuildVt { accept_unit_payload: Self::accept_unit_payload, ..PayloadBlockBuild::PVT };

    /// `acceptUnitPayload(Unit unit)`
    pub fn accept_unit_payload(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) -> bool {
        let me = Self::of(this);
        PayloadBlockBuild::of(this).payload.borrow().is_none()
            && me.deconstructing.borrow().is_none()
            && unit.type_().allowed_in_payloads.get()
            && !unit.spawned_by_core()
            && !crate::type_::unit_type::UnitType::of(unit.type_()).get_total_requirements().is_empty()
            && unit.hit_size() / Vars::tilesize as f32 <= me.outer.max_payload_size.get()
    }

    fn cost_mult(this: &dyn Buildingc, payload: &dyn Payload) -> f32 {
        if payload.as_any().is::<BuildPayload>() { Vars::state().rules.build_cost_multiplier } else { Vars::state().rules.unit_cost(this.team()) }
    }

    /// `handlePayload(Building source, Payload payload)`
    pub fn handle_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) {
        (PayloadBlockBuild::VT.handle_payload)(this, source, payload);
        *Self::of(this).accum.borrow_mut() = None;
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        let me = Self::of(this);
        let o = me.outer;
        let mut is_full = false;

        if !std::ptr::addr_eq(Rc::as_ptr(source), this as *const dyn Buildingc) {
            for req in payload.requirements() {
                let real_amount = req.amount as f32 * Self::cost_mult(this, &**payload);
                if this.items().as_ref().unwrap().get(req.item) as f32 + real_amount >= this.block().item_capacity.get() as f32 {
                    is_full = true;
                }

                if real_amount >= o.item_buffer.get() as f32 {
                    is_full = false;
                    break;
                }
            }

            if is_full && me.deconstructing.borrow().is_none() {
                me.overlay_time.set(2.5);
            }
        }

        !is_full
            && me.deconstructing.borrow().is_none()
            && PayloadBlockBuild::of(this).payload.borrow().is_none()
            && (PayloadBlockBuild::VT.accept_payload)(this, source, payload)
            && !payload.requirements().is_empty()
            && payload.fits(o.max_payload_size.get())
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let o = me.outer;
        let pb = PayloadBlockBuild::of(this);

        if this.items().as_ref().unwrap().total() > 0 {
            for _ in 0..o.dump_rate.get() {
                this.dump_accumulate();
            }
        }

        if me.deconstructing.borrow().is_none() {
            me.progress.set(0.0);
        }

        pb.pay_rotation.set(Angles::move_toward(pb.pay_rotation.get(), 90.0, o.payload_rotate_speed.get() * this.edelta()));

        let deconstructing = me.deconstructing.borrow().clone();
        if let Some(dec) = deconstructing {
            let reqs = dec.requirements();
            {
                let mut a = me.accum.borrow_mut();
                if a.as_ref().is_none_or(|a| a.len() != reqs.len()) {
                    *a = Some(vec![0.0; reqs.len()]);
                }
            }

            let mut can_progress = true;
            for req in reqs.iter() {
                if this.items().as_ref().unwrap().get(req.item) >= this.block().item_capacity.get() {
                    can_progress = false;
                    break;
                }
            }

            if can_progress {
                let shift = this.edelta() * o.deconstruct_speed.get() / dec.build_time();
                let real_shift = shift.min(1.0 - me.progress.get());

                if me.progress.get() == 0.0 && shift > 0.0 {
                    if let Some(pay) = dec.as_any().downcast_ref::<BuildPayload>() {
                        let build = &pay.build;
                        let (amount, current) = match build.liquids().as_ref() {
                            Some(l) => (l.current_amount(), Some(l.current())),
                            None => (0.0, None),
                        };
                        if amount > 0.0 {
                            let size = this.block().size.get();
                            let per_cell = amount / (size * size) as f32 * 2.0;
                            this.tile().get_linked_tiles(|other| Puddles::deposit(&other, current.unwrap(), per_cell));
                        }
                    }
                }

                me.progress.set(me.progress.get() + shift);
                me.time.set(me.time.get() + this.edelta());
                let mult = Self::cost_mult(this, &*dec);
                let mut a = me.accum.borrow_mut();
                let a = a.as_mut().unwrap();
                for i in 0..reqs.len() {
                    a[i] += reqs[i].amount as f32 * mult * real_shift;
                }
            }

            me.speed_scl.set(Mathf::lerp_delta(me.speed_scl.get(), if can_progress { 1.0 } else { 0.0 }, 0.1));

            for i in 0..reqs.len() {
                let have = this.items().as_ref().unwrap().get(reqs[i].item);
                let taken = {
                    let a = me.accum.borrow();
                    std::cmp::min(a.as_ref().unwrap()[i] as i32, this.block().item_capacity.get() - have)
                };
                if taken > 0 {
                    this.items().as_mut().unwrap().add(reqs[i].item, taken);
                    me.accum.borrow_mut().as_mut().unwrap()[i] -= taken as f32;
                }
            }

            if me.progress.get() >= 1.0 {
                can_progress = true;

                for i in 0..reqs.len() {
                    let v = me.accum.borrow().as_ref().unwrap()[i];
                    if Mathf::equal_tol(v, 1.0, 0.0001) {
                        if this.items().as_ref().unwrap().total() < this.block().item_capacity.get() {
                            this.items().as_mut().unwrap().add(reqs[i].item, 1);
                            me.accum.borrow_mut().as_mut().unwrap()[i] = 0.0;
                        } else {
                            can_progress = false;
                            break;
                        }
                    }
                }

                if can_progress {
                    Fx::break_block().at_rot(this.x(), this.y(), dec.size() / Vars::tilesize as f32);
                    *me.deconstructing.borrow_mut() = None;
                    *me.accum.borrow_mut() = None;
                }
            }
        } else if PayloadBlockBuild::move_in_payload_rotate(this, false) && pb.payload.borrow().is_some() {
            let p = pb.payload.borrow_mut().take().unwrap();
            *me.accum.borrow_mut() = Some(vec![0.0; p.requirements().len()]);
            *me.deconstructing.borrow_mut() = Some(p);
            me.progress.set(0.0);
        }
    }

    /// `sense(Content content)`
    pub fn sense_content(this: &dyn Buildingc, content: &'static dyn ContentT) -> f64 {
        let d = Self::of(this).deconstructing.borrow().clone();
        if let Some(d) = d {
            if let Some(up) = d.as_any().downcast_ref::<UnitPayload>() {
                return if std::ptr::addr_eq(up.unit.type_() as *const _ as *const dyn ContentT, content as *const dyn ContentT) { 1.0 } else { 0.0 };
            }
            if let Some(bp) = d.as_any().downcast_ref::<BuildPayload>() {
                return if std::ptr::addr_eq(bp.build.block() as *const _ as *const dyn ContentT, content as *const dyn ContentT) { 1.0 } else { 0.0 };
            }
        }
        (PayloadBlockBuild::VT.sense_content)(this, content)
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Self::of(this).progress.get() as f64;
        }
        (PayloadBlockBuild::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadBlockBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.progress.get());

        match me.accum.borrow().as_ref() {
            Some(a) => {
                write.s(a.len() as i32);
                for v in a.iter() {
                    write.f(*v);
                }
            }
            None => write.s(0),
        }

        write_payload(me.deconstructing.borrow().as_ref(), write);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadBlockBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.progress.set(read.f());
        let accums = read.s() as i32;
        if accums > 0 {
            let mut a = vec![0.0; accums as usize];
            for v in a.iter_mut() {
                *v = read.f();
            }
            *me.accum.borrow_mut() = Some(a);
        }
        *me.deconstructing.borrow_mut() = read_payload(read);
    }
}

#[allow(unused_variables)]
impl PayloadDeconstructor {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (PayloadBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadDeconstructor>().expect("ClassCastException: not a PayloadDeconstructor");
        a.add_bar("progress", std::rc::Rc::new(move |e| {
            let (e1, e2) = (e.clone(), e.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.progress", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(PayloadDeconstructorBuild::of(&*e1).progress.get() * 100.0, 0))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || PayloadDeconstructorBuild::of(&*e2).progress.get()),
            ))
        }));
    }

}

impl PayloadDeconstructor {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadDeconstructor>().expect("PayloadDeconstructor");
        vec![a.region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
