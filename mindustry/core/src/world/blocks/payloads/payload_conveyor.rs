// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadConveyor.java

#[allow(unused_imports)]
use arc_core::math::interp::Interp;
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
use crate::world::blocks::payloads::payload::{read_payload, write_payload, Payload};
use crate::world::blocks::payloads::payload_block::PayloadBlock;
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::gen_::Unitc;
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `PayloadConveyor`
#[mindustry_attrs::loads]
pub struct PayloadConveyor {
    pub block: Block,
    pub move_time: Cell<f32>,
    pub move_force: Cell<f32>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-edge")]
    pub edge_region: RefCell<TextureRegion>,
    pub interp: Cell<&'static dyn arc_core::math::interp::Interp>,
    pub payload_limit: Cell<f32>,
    pub push_units: Cell<bool>,
}

impl std::ops::Deref for PayloadConveyor {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(PayloadConveyor, block, PayloadConveyor::VT, unlockable);
crate::impl_block!(PayloadConveyor, PayloadConveyor::BVT);

impl PayloadConveyor {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.payloads.PayloadConveyor", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
        icons: |this| vec![arc_core::core::Core::atlas().find(&format!("{}-icon", this.block().name))],
 build_type: Some(PayloadConveyorBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `PayloadConveyor(String name)`.
    pub fn new_part(name: &str) -> PayloadConveyor {
        let this = PayloadConveyor {
            block: Block::new_part(name),
            move_time: Cell::new(45.0),
            move_force: Cell::new(201.0),
            top_region: RefCell::new(Default::default()),
            edge_region: RefCell::new(Default::default()),
            interp: Cell::new(&arc_core::math::interp::pow5),
            payload_limit: Cell::new(3.0),
            push_units: Cell::new(true),
        };
        this.group.set(crate::world::meta::block_group::BlockGroup::payloads);
        this.size.set(3);
        this.rotate.set(true);
        this.update.set(true);
        this.outputs_payload.set(true);
        this.accepts_unit_payloads.set(true);
        this.priority.set(crate::entities::target_priority::TargetPriority::transport);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space | crate::world::meta::env::Env::underwater);
        this.sync.set(true);
        this.under_bullets.set(true);
        this
    }

    /// `PayloadConveyor(String name)`
    pub fn new(name: &str) -> &'static PayloadConveyor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl PayloadConveyor {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<PayloadConveyor>().expect("PayloadConveyor");
        this.clip_size.set(arc_core::math::mathf::java_fmax(this.clip_size.get(), this.size.get() as f32 * Vars::tilesize as f32 * 2.1));
    }
}

/// The methods of `PayloadConveyorBuild` that subclasses override.
pub struct PayloadConveyorBuildVt {
    pub move_failed: fn(&dyn Buildingc),
    pub moved: fn(&dyn Buildingc),
}

/// `PayloadConveyor.PayloadConveyorBuild`
pub struct PayloadConveyorBuild {
    pub building: Building,
    /// the outer block (`PayloadConveyor.this`)
    pub outer: &'static PayloadConveyor,
    pub item: RefCell<Option<Rc<dyn Payload>>>,
    pub progress: Cell<f32>,
    pub item_rotation: Cell<f32>,
    pub animation: Cell<f32>,
    pub cur_interp: Cell<f32>,
    pub last_interp: Cell<f32>,
    pub next: RefCell<Option<Rc<dyn Buildingc>>>,
    pub blocked: Cell<bool>,
    pub step: Cell<i32>,
    pub step_accepted: Cell<i32>,
    pub cvt: Cell<&'static PayloadConveyorBuildVt>,
}

impl std::ops::Deref for PayloadConveyorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(PayloadConveyorBuild, building, PayloadConveyorBuild::VT);

impl PayloadConveyorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        can_control_select: Self::can_control_select,
        on_control_select: Self::on_control_select,
        take_payload: |this| Self::of(this).item.borrow_mut().take(),
        on_proximity_update: Self::on_proximity_update,
        get_payload: |this| Self::of(this).item.borrow().clone(),
        update_tile: Self::update_tile,
        on_destroyed: Self::on_destroyed,
        unit_on: Self::unit_on,
        accept_payload: Self::accept_payload,
        handle_payload: Self::handle_payload,
        sense_content: Self::sense_content,
        on_removed: Self::on_removed,
        write: Self::write,
        read_revision: Self::read_revision,
        payload_draw: |this| Draw::rect_region(&this.block().full_icon.borrow().clone().unwrap_or_default(), this.x(), this.y()),
        simple_class_name: |_| "PayloadConveyorBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use arc_core::math::geom::rect::Rect;
        use arc_core::math::geom::vec2::Vec2;
        let me = Self::of(this);
        let o = me.outer;
        (Building::VT.draw)(this);

        let dst = 0.8;

        let glow = java_fmax((dst - ((me.fract() - 0.5).abs() * 2.0)) / dst, 0.0);
        Draw::mixcol_a(&this.team().color.get(), glow);

        let s = Vars::tilesize as f32 * this.block().size.get() as f32;
        let (trnext, trprev, rot) = (s * me.fract(), s * (me.fract() - 1.0), this.rotdeg());
        let tile = this.tile();
        let top = o.top_region.borrow().clone();

        // next
        let (mut r1, mut r2) = (Rect::default(), Rect::default());
        tile.get_hitbox(&mut r1);
        tile.get_hitbox(&mut r2).move_by(trnext, 0.0);
        let clipped = Self::clip_region(&r1, &r2, &top);
        let width_next = (s - clipped.width as f32 * clipped.scl()) * 0.5;
        let height_next = (s - clipped.height as f32 * clipped.scl()) * 0.5;
        let mut v1 = Vec2::new(width_next, height_next);
        v1.rotate(rot);
        Draw::rect_rot(&clipped, this.x() + v1.x, this.y() + v1.y, rot);

        // prev
        tile.get_hitbox(&mut r1);
        tile.get_hitbox(&mut r2).move_by(trprev, 0.0);
        let clipped = Self::clip_region(&r1, &r2, &top);
        let width_prev = (clipped.width as f32 * clipped.scl() - s) * 0.5;
        let height_prev = (clipped.height as f32 * clipped.scl() - s) * 0.5;
        v1.set_xy(width_prev, height_prev);
        v1.rotate(rot);
        Draw::rect_rot(&clipped, this.x() + v1.x, this.y() + v1.y, rot);

        for i in 0..4 {
            if me.blends(this, i) && i != this.rotation() {
                Draw::alpha(1.0 - arc_core::math::interp::pow5In.apply(me.fract()));
                // prev from back
                v1.set_xy(width_prev, height_prev);
                v1.rotate((i * 90 + 180) as f32);
                Draw::rect_rot(&clipped, this.x() + v1.x, this.y() + v1.y, (i * 90 + 180) as f32);
            }
        }

        Draw::reset();

        for i in 0..4 {
            if !me.blends(this, i) {
                Draw::rect_rot(&o.edge_region.borrow(), this.x(), this.y(), (i * 90) as f32);
            }
        }

        Draw::z(Layer::blockOver);

        let item = me.item.borrow().clone();
        if let Some(item) = item {
            item.draw();
        }
    }

    /// `clipRegion(Rect bounds, Rect sprite, TextureRegion region)`
    pub fn clip_region(bounds: &arc_core::math::geom::rect::Rect, sprite: &arc_core::math::geom::rect::Rect, region: &TextureRegion) -> TextureRegion {
        let mut over = arc_core::math::geom::rect::Rect::default();

        let overlaps = arc_core::math::geom::intersector::Intersector::intersect_rectangles(bounds, sprite, &mut over);

        let mut out = TextureRegion { texture: region.texture.clone(), scale: region.scale, ..Default::default() };

        if overlaps {
            let w = region.u2 - region.u;
            let h = region.v2 - region.v;
            let (x, y) = (region.u, region.v);
            let new_x = (over.x - sprite.x) / sprite.width * w + x;
            let new_y = (over.y - sprite.y) / sprite.height * h + y;
            let (new_w, new_h) = ((over.width / sprite.width) * w, (over.height / sprite.height) * h);

            out.set_uv(new_x, new_y, new_x + new_w, new_y + new_h);
        } else {
            out.set_uv(0.0, 0.0, 0.0, 0.0);
        }

        out
    }

    /// The fields of a new `PayloadConveyorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadConveyorBuild {
        let c: &'static dyn ContentT = outer;
        PayloadConveyorBuild {
            building: Building::new_part(),
            outer: c.find_class::<PayloadConveyor>().expect("ClassCastException: not a PayloadConveyor"),
            item: RefCell::new(None),
            progress: Cell::new(0.0),
            item_rotation: Cell::new(0.0),
            animation: Cell::new(0.0),
            cur_interp: Cell::new(0.0),
            last_interp: Cell::new(0.0),
            next: RefCell::new(None),
            blocked: Cell::new(false),
            step: Cell::new(-1),
            step_accepted: Cell::new(-1),
            cvt: Cell::new(&Self::CVT),
        }
    }

    /// `new PayloadConveyorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadConveyorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadConveyorBuild {
        this.find_class::<PayloadConveyorBuild>().expect("ClassCastException: not a PayloadConveyorBuild")
    }

    pub const CVT: PayloadConveyorBuildVt = PayloadConveyorBuildVt { move_failed: |_| {}, moved: |_| {} };

    /// `canControlSelect(Unit unit)`
    pub fn can_control_select(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) -> bool {
        let me = Self::of(this);
        me.item.borrow().is_none()
            && unit.type_().allowed_in_payloads.get()
            && !unit.spawned_by_core()
            && unit.hit_size() / Vars::tilesize as f32 <= me.outer.payload_limit.get()
            && unit.tile_on().and_then(|t| t.build()).is_some_and(|b| std::ptr::addr_eq(Rc::as_ptr(&b), this as *const dyn Buildingc))
    }

    /// `onControlSelect(Unit player)`
    pub fn on_control_select(this: &dyn Buildingc, player: &Rc<dyn Unitc>) {
        let me = Self::of(this);
        let mut got = None;
        this.handle_unit_payload(player, &mut |p| got = Some(p));
        *me.item.borrow_mut() = got;
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);
        let size = me.outer.size.get();
        let rot = this.rotation();
        let ts = Vars::tilesize as f32;

        let accept = this.nearby_xy(Geometry::d4x(rot) * (size / 2 + 1), Geometry::d4y(rot) * (size / 2 + 1));
        let ok = accept.as_ref().is_some_and(|a| {
            let asize = a.block().size.get();
            (asize == size && this.tile_x() + Geometry::d4x(rot) * size == a.tile_x() && this.tile_y() + Geometry::d4y(rot) * size == a.tile_y())
                || (asize > size
                    && (if rot % 2 == 0 {
                        // check orientation
                        (a.y() - this.y()).abs() <= (asize as f32 * ts - size as f32 * ts) / 2.0 // check Y alignment
                    } else {
                        (a.x() - this.x()).abs() <= (asize as f32 * ts - size as f32 * ts) / 2.0 // check X alignment
                    }))
        });
        *me.next.borrow_mut() = if ok { accept } else { None };

        me.check_blocked(this);
    }

    /// `checkBlocked()`
    pub fn check_blocked(&self, this: &dyn Buildingc) {
        let ntrns = 1 + self.outer.size.get() / 2;
        let rot = this.rotation();
        let next = this.tile().nearby(Geometry::d4x(rot) * ntrns, Geometry::d4y(rot) * ntrns);
        let a = next.as_ref().is_some_and(|n| n.solid() && !(n.block().outputs_payload.get() || n.block().accepts_payload.get()));
        let b = self.next.borrow().as_ref().is_some_and(|n| n.payload_check(rot));
        self.blocked.set(a || b);
    }

    /// `time()`
    pub fn time() -> f32 {
        Time::get().time
    }

    /// `curStep()`
    pub fn cur_step(&self) -> i32 {
        (Self::time() / self.outer.move_time.get()) as i32
    }

    /// `fract()`
    pub fn fract(&self) -> f32 {
        self.outer.interp.get().apply(self.progress.get() / self.outer.move_time.get())
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;

        let item = me.item.borrow().clone();
        if let Some(item) = item {
            item.update(None, this.rc_buildingc().as_ref());
            if item.is_dead() {
                *me.item.borrow_mut() = None;
            }
        }

        if this.enabled() {
            me.last_interp.set(me.cur_interp.get());
            me.cur_interp.set(me.fract());
            if me.last_interp.get() > me.cur_interp.get() {
                me.last_interp.set(0.0);
            }
            me.progress.set(Self::time() % o.move_time.get());
        }

        me.update_payload(this);

        if !this.enabled() {
            return;
        }

        let __tmp = me.item.borrow().clone();
        if let Some(item) = __tmp {
            if me.next.borrow().is_none() {
                PayloadBlock::push_output(&item, me.progress.get() / o.move_time.get());
            }
        }

        let cur_step = me.cur_step();
        if cur_step > me.step.get() {
            let valid = me.step.get() != -1;
            me.step.set(cur_step);
            let had = me.item.borrow().is_some();

            if valid && me.step_accepted.get() != cur_step && had {
                me.check_blocked(this);
                let item = me.item.borrow().clone().unwrap();
                let next = me.next.borrow().clone();
                if let Some(next) = next {
                    next.update_tile();
                    // the update may have unlinked it
                    let next = me.next.borrow().clone();
                    if let Some(next) = next {
                        let me_rc = this.rc_buildingc().expect("building");
                        if next.accept_payload(&me_rc, &item) {
                            next.handle_payload(&me_rc, &item);
                            *me.item.borrow_mut() = None;
                            (me.cvt.get().moved)(this);
                        }
                    }
                } else if !me.blocked.get() {
                    // dump item forward
                    if item.dump() {
                        *me.item.borrow_mut() = None;
                        (me.cvt.get().moved)(this);
                        crate::core::net_server::NetServer::sync_building(this.rc_buildingc().as_ref());
                    }
                }
            }

            if had && me.item.borrow().is_some() {
                (me.cvt.get().move_failed)(this);
            }
        }
    }

    /// `onDestroyed()`
    pub fn on_destroyed(this: &dyn Buildingc) {
        let item = Self::of(this).item.borrow().clone();
        if let Some(i) = item {
            i.destroyed();
        }
        (Building::VT.on_destroyed)(this);
    }

    /// `unitOn(Unit unit)`
    pub fn unit_on(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) {
        let me = Self::of(this);
        let o = me.outer;
        if !o.push_units.get() || !this.enabled() || me.last_interp.get() == 0.0 {
            return;
        }

        let delta = (me.cur_interp.get() - me.last_interp.get()) * o.size.get() as f32 * Vars::tilesize as f32;
        let mut v = Vec2::new(0.0, 0.0);
        v.trns(this.rotdeg(), delta * o.move_force.get()).scl(1.0 / unit.mass().max(201.0));
        unit.move_xy(v.x, v.y);
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        let me = Self::of(this);
        me.item.borrow().is_none()
            && payload.fits(me.outer.payload_limit.get())
            && (std::ptr::addr_eq(Rc::as_ptr(source), this as *const dyn Buildingc) || (this.enabled() && me.progress.get() <= 5.0))
    }

    /// `handlePayload(Building source, Payload payload)`
    pub fn handle_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) {
        let me = Self::of(this);
        *me.item.borrow_mut() = Some(payload.clone());
        me.step_accepted.set(me.cur_step());
        me.item_rotation.set(if std::ptr::addr_eq(Rc::as_ptr(source), this as *const dyn Buildingc) { this.rotdeg() } else { source.angle_to(this) });
        me.animation.set(0.0);

        me.update_payload(this);
    }

    /// `sense(Content content)`
    pub fn sense_content(this: &dyn Buildingc, content: &'static dyn ContentT) -> f64 {
        if let Some(i) = Self::of(this).item.borrow().as_ref() {
            if let Some(up) = i.as_any().downcast_ref::<UnitPayload>() {
                if std::ptr::addr_eq(up.unit.type_() as *const _ as *const dyn ContentT, content as *const dyn ContentT) {
                    return 1.0;
                }
            }
            if let Some(bp) = i.as_any().downcast_ref::<BuildPayload>() {
                if std::ptr::addr_eq(bp.build.block() as *const _ as *const dyn ContentT, content as *const dyn ContentT) {
                    return 1.0;
                }
            }
        }
        (Building::VT.sense_content)(this, content)
    }

    /// `onRemoved()`
    pub fn on_removed(this: &dyn Buildingc) {
        (Building::VT.on_removed)(this);
        let item = Self::of(this).item.borrow().clone();
        if let Some(i) = item {
            i.dump();
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.progress.get());
        write.f(me.item_rotation.get());
        write_payload(me.item.borrow().as_ref(), write);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.progress.set(read.f());
        me.item_rotation.set(read.f());
        *me.item.borrow_mut() = read_payload(read);
    }

    /// `updatePayload()`
    pub fn update_payload(&self, this: &dyn Buildingc) {
        if let Some(item) = self.item.borrow().as_ref() {
            if self.animation.get() > self.fract() {
                self.animation.set(Mathf::lerp(self.animation.get(), 0.8, 0.15));
            }

            self.animation.set(self.animation.get().max(self.fract()));

            let fract = self.animation.get();
            let rot = Mathf::slerp(self.item_rotation.get(), this.rotdeg(), fract);
            let ts = Vars::tilesize as f32;
            let size = self.outer.size.get() as f32;
            let mut v = Vec2::new(0.0, 0.0);
            if fract < 0.5 {
                v.trns(self.item_rotation.get() + 180.0, (0.5 - fract) * ts * size);
            } else {
                v.trns(this.rotdeg(), (fract - 0.5) * ts * size);
            }

            item.set(this.x() + v.x, this.y() + v.y, rot);
        }
    }

    /// `blends(int direction)`
    pub fn blends(&self, this: &dyn Buildingc, direction: i32) -> bool {
        if direction == this.rotation() {
            return !self.blocked.get() || self.next.borrow().is_some();
        }
        PayloadBlock::blends(this, direction)
    }
}

#[allow(unused_variables)]
impl PayloadConveyor {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadConveyor>().expect("ClassCastException: not a PayloadConveyor");
        use arc_core::math::geom::geometry::Geometry;
        let ntrns = this_.size.get();
        for i in 0..4 {
            let Some(tile) = crate::vars::Vars::world().tile(x + Geometry::d4x(i) * ntrns, y + Geometry::d4y(i) * ntrns) else { continue };
            if let Some(build) = tile.build() {
                if tile.is_center() && build.block().outputs_payload.get() && build.block().size.get() == this_.size.get() && (i == rotation || (tile.block().rotate.get() && i == (build.rotation() + 2) % 4)) {
                    crate::graphics::drawf::Drawf::selected(tile.xi(), tile.yi(), tile.block().block(), build.team().color.get());
                }
            }
        }
    }

}

#[allow(unused_variables)]
impl PayloadConveyor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PayloadConveyor>().expect("ClassCastException: not a PayloadConveyor");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add(Stat::payloadCapacity(), StatValues::squared(a.payload_limit.get(), StatUnit::blocksSquared()));
    }

}
