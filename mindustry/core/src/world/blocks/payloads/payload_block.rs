// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadBlock.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::angles::Angles;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use crate::gen_::{Groups, Unitc};
use crate::vars::Vars;
use crate::world::blocks::payloads::payload::{read_payload, write_payload, Payload};
use crate::world::blocks::payloads::build_payload::BuildPayload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `PayloadBlock`
pub struct PayloadBlock {
    pub block: Block,
    pub payload_speed: Cell<f32>,
    pub payload_rotate_speed: Cell<f32>,
    pub region_suffix: RefCell<String>,
    pub top_region: RefCell<TextureRegion>,
    pub out_region: RefCell<TextureRegion>,
    pub in_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for PayloadBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(PayloadBlock, block, PayloadBlock::VT, unlockable);
crate::impl_block!(PayloadBlock, PayloadBlock::BVT);

impl PayloadBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.payloads.PayloadBlock", load: Self::load_payload_block, ..Block::VT };

    /// `load()`
    pub fn load_payload_block(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        let me = this.find_class::<PayloadBlock>().expect("ClassCastException: not a PayloadBlock");
        *me.top_region.borrow_mut() = me.find_factory_region("-top");
        *me.out_region.borrow_mut() = me.find_factory_region("-out");
        *me.in_region.borrow_mut() = me.find_factory_region("-in");
    }

    /// `findFactoryRegion(String suf)`
    pub fn find_factory_region(&self, suf: &str) -> TextureRegion {
        use arc_core::core::Core;
        let b = &self.block;
        let atlas = Core::atlas();
        let mut region = atlas.find(&format!("{}{}", b.name, suf));

        if !region.found() {
            if let Some(m) = b.minfo.borrow().mod_.as_ref() {
                region = atlas.find(&format!("{}-factory{}-{}{}", m.name, suf, b.size.get(), self.region_suffix.borrow()));
            }
        }
        if !region.found() {
            region = atlas.find(&format!("factory{}-{}{}", suf, b.size.get(), self.region_suffix.borrow()));
        }

        region
    }
    pub const BVT: BlockVt = BlockVt { build_type: Some(PayloadBlockBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `PayloadBlock(String name)`.
    pub fn new_part(name: &str) -> PayloadBlock {
        let this = PayloadBlock {
            block: Block::new_part(name),
            payload_speed: Cell::new(0.7),
            payload_rotate_speed: Cell::new(3.0),
            region_suffix: RefCell::new(String::from("")),
            top_region: RefCell::new(Default::default()),
            out_region: RefCell::new(Default::default()),
            in_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.sync.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::payloads);
        this.accepts_unit_payloads.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space | crate::world::meta::env::Env::underwater);
        this
    }

    /// `PayloadBlock(String name)`
    pub fn new(name: &str) -> &'static PayloadBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl PayloadBlock {
    /// `blends(Building build, int direction)`
    pub fn blends(build: &dyn Buildingc, direction: i32) -> bool {
        let size = build.block().size.get();
        let trns = size / 2 + 1;
        let ts = Vars::tilesize as f32;
        let accept = build.nearby_xy(Geometry::d4x(direction) * trns, Geometry::d4y(direction) * trns);
        let Some(accept) = accept else { return false };
        let ab = accept.block();
        if !ab.outputs_payload.get() {
            return false;
        }

        let front_is_build = || accept.front().is_some_and(|f| std::ptr::addr_eq(Rc::as_ptr(&f), build as *const dyn Buildingc));
        if ab.size.get() == size {
            // check alignment
            ((accept.tile_x() - build.tile_x()).abs() % size == 0)
                && ((accept.tile_y() - build.tile_y()).abs() % size == 0)
                && ((ab.rotate.get()
                    && accept.tile_x() + Geometry::d4x(accept.rotation()) * size == build.tile_x()
                    && accept.tile_y() + Geometry::d4y(accept.rotation()) * size == build.tile_y())
                    || !ab.rotate.get()
                    || !ab.output_facing.get())

        } else {
            (if accept.rotation() % 2 == 0 {
                // check orientation; make sure it's aligned properly with this block.
                (accept.y() - build.y()).abs() <= (size as f32 * ts - ab.size.get() as f32 * ts).abs() / 2.0 // check Y alignment
            } else {
                (accept.x() - build.x()).abs() <= (size as f32 * ts - ab.size.get() as f32 * ts).abs() / 2.0 // check X alignment
            }) && (!ab.rotate.get() || front_is_build() || !ab.output_facing.get()) // make sure it's facing this block
        }
    }

    /// `pushOutput(Payload payload, float progress)`
    /// Returns the last vector that it wrote in `Tmp.v1` (see `moveOutPayload`).
    pub fn push_output(payload: &Rc<dyn Payload>, progress: f32) -> Option<Vec2> {
        let thresh = 0.55;
        let mut last = None;

        if progress >= thresh {
            let leg_step = payload.as_any().downcast_ref::<UnitPayload>().is_some_and(|u| u.unit.type_().allow_leg_step.get());
            let size = payload.size();
            let radius = size / 2.0;
            let (x, y) = (payload.x(), payload.y());
            let scl = Mathf::clamp01(((progress - thresh) / (1.0 - thresh)) * 1.1);

            Groups::unit().intersect_each(x - size / 2.0, y - size / 2.0, size, size, &mut |u| {
                let dst = u.dst_pos(&**payload);
                let rs = radius + u.hit_size() / 2.0;
                if u.is_grounded() && u.type_().allow_leg_step.get() == leg_step && dst < rs {
                    let mut v = Vec2::new(u.x() - x, u.y() - y);
                    v.set_length((rs - dst).min(1.0)).scl(scl);
                    u.vel().add_xy(v.x, v.y);
                    last = Some(v);
                }
            });
        }
        last
    }
}

/// `PayloadBlock.PayloadBlockBuild`
/// The methods of `PayloadBlockBuild` that subclasses override.
pub struct PayloadBlockBuildVt {
    pub accept_unit_payload: fn(&dyn Buildingc, &Rc<dyn Unitc>) -> bool,
    pub dump_payload: fn(&dyn Buildingc),
    /// `updatePayload()`
    pub update_payload: fn(&dyn Buildingc),
}

pub struct PayloadBlockBuild {
    pub building: Building,
    /// the outer block (`PayloadBlock.this`)
    pub outer: &'static PayloadBlock,
    pub payload: RefCell<Option<Rc<dyn Payload>>>,
    pub pay_vector: RefCell<Vec2>,
    pub pay_rotation: Cell<f32>,
    pub carried: Cell<bool>,
    pub pvt: Cell<&'static PayloadBlockBuildVt>,
}

impl std::ops::Deref for PayloadBlockBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(PayloadBlockBuild, building, PayloadBlockBuild::VT);

impl PayloadBlockBuild {
    /// `drawPayload()`
    pub fn draw_payload(this: &dyn Buildingc) {
        use arc_core::graphics::g2d::draw::Draw;
        let me = Self::of(this);
        let payload = me.payload.borrow().clone();
        if let Some(payload) = payload {
            Self::update_payload(this);
            Draw::z(crate::graphics::layer::Layer::blockOver);
            payload.draw();
        }
    }

    pub const VT: BuildingVt = BuildingVt {
        can_control_select: Self::can_control_select,
        on_control_select: Self::on_control_select,
        accept_payload: |this, _, _| Self::of(this).payload.borrow().is_none(),
        handle_payload: Self::handle_payload,
        get_payload: |this| Self::of(this).payload.borrow().clone(),
        picked_up: |this| Self::of(this).carried.set(true),
        draw_team_top: |this| Self::of(this).carried.set(false),
        take_payload: |this| Self::of(this).payload.borrow_mut().take(),
        on_removed: Self::on_removed,
        update_tile: Self::update_tile,
        on_destroyed: Self::on_destroyed,
        sense_content: Self::sense_content,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadBlockBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `PayloadBlockBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadBlockBuild {
        let c: &'static dyn ContentT = outer;
        PayloadBlockBuild {
            building: Building::new_part(),
            outer: c.find_class::<PayloadBlock>().expect("ClassCastException: not a PayloadBlock"),
            payload: RefCell::new(None),
            pay_vector: RefCell::new(Vec2::new(0.0, 0.0)),
            pay_rotation: Cell::new(0.0),
            carried: Cell::new(false),
            pvt: Cell::new(&Self::PVT),
        }
    }

    /// `new PayloadBlockBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadBlockBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadBlockBuild {
        this.find_class::<PayloadBlockBuild>().expect("ClassCastException: not a PayloadBlockBuild")
    }

    pub const PVT: PayloadBlockBuildVt = PayloadBlockBuildVt { accept_unit_payload: |_, _| false, update_payload: Self::update_payload_base, dump_payload: |this| Self::of(this).dump_payload_here(this) };

    /// `acceptUnitPayload(Unit unit)`
    pub fn accept_unit_payload(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) -> bool {
        (Self::of(this).pvt.get().accept_unit_payload)(this, unit)
    }

    /// `canControlSelect(Unit unit)`
    pub fn can_control_select(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) -> bool {
        let me = Self::of(this);
        if unit.spawned_by_core() || !unit.type_().allowed_in_payloads.get() || me.payload.borrow().is_some() || !Self::accept_unit_payload(this, unit) {
            return false;
        }
        let ts = Vars::tilesize as f32;
        let size = this.block().size.get() as f32;
        if unit.is_grounded() && !unit.type_().allow_leg_step.get() && this.block().solid.get() {
            unit.within_pos(this, size * ts * 0.7 + unit.hit_size() / 2.0)
        } else {
            unit.tile_on().and_then(|t| t.build()).is_some_and(|b| std::ptr::addr_eq(Rc::as_ptr(&b), this as *const dyn Buildingc))
        }
    }

    /// `onControlSelect(Unit player)`
    pub fn on_control_select(this: &dyn Buildingc, player: &Rc<dyn Unitc>) {
        let me = Self::of(this);
        let (x, y) = (player.x(), player.y());
        let mut got: Option<Rc<dyn Payload>> = None;
        this.handle_unit_payload(player, &mut |p| got = Some(p));
        *me.payload.borrow_mut() = got;
        let half = this.block().size.get() as f32 * Vars::tilesize as f32 / 2.0;
        me.pay_vector.borrow_mut().set_xy(x, y).sub_xy(this.x(), this.y()).clamp_rect(-half, -half, half, half);
        me.pay_rotation.set(player.rotation());
    }

    /// `handlePayload(Building source, Payload payload)`
    pub fn handle_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) {
        let me = Self::of(this);
        let ts = Vars::tilesize as f32;
        let size = this.block().size.get() as f32;
        if let Some(up) = payload.as_any().downcast_ref::<UnitPayload>() {
            let unit = &up.unit;
            let clamp_pos = size * ts * 0.7 + unit.hit_size() / 2.0;
            me.pay_vector.borrow_mut().set_xy(unit.x(), unit.y()).sub_xy(this.x(), this.y()).clamp_rect(-clamp_pos, -clamp_pos, clamp_pos, clamp_pos);
        } else {
            let half = size * ts / 2.0;
            me.pay_vector.borrow_mut().set_xy(source.x(), source.y()).sub_xy(this.x(), this.y()).clamp_rect(-half, -half, half, half);
        }

        *me.payload.borrow_mut() = Some(payload.clone());
        me.pay_rotation.set(payload.rotation());

        Self::update_payload(this);
    }

    /// `onRemoved()`
    pub fn on_removed(this: &dyn Buildingc) {
        (Building::VT.on_removed)(this);
        let me = Self::of(this);
        let p = me.payload.borrow().clone();
        if let Some(p) = p {
            if !me.carried.get() {
                p.dump();
            }
        }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let p = me.payload.borrow().clone();
        if let Some(p) = p {
            p.update(None, this.rc_buildingc().as_ref());
            if p.is_dead() {
                *me.payload.borrow_mut() = None;
            }
        }
    }

    /// `onDestroyed()`
    pub fn on_destroyed(this: &dyn Buildingc) {
        let p = Self::of(this).payload.borrow().clone();
        if let Some(p) = p {
            p.destroyed();
        }
        (Building::VT.on_destroyed)(this);
    }

    /// `blends(int direction)`
    pub fn blends(this: &dyn Buildingc, direction: i32) -> bool {
        PayloadBlock::blends(this, direction)
    }

    /// `updatePayload()`
    pub fn update_payload(this: &dyn Buildingc) {
        (Self::of(this).pvt.get().update_payload)(this)
    }

    /// `updatePayload()` of `PayloadBlockBuild` (`super`)
    pub fn update_payload_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        if let Some(p) = me.payload.borrow().as_ref() {
            let v = *me.pay_vector.borrow();
            p.set(this.x() + v.x, this.y() + v.y, me.pay_rotation.get());
        }
    }

    /// @return true if the payload is in position.
    /// `moveInPayload()`
    pub fn move_in_payload(this: &dyn Buildingc) -> bool {
        Self::move_in_payload_rotate(this, true)
    }

    /// @return true if the payload is in position.
    /// `moveInPayload(boolean rotate)`
    pub fn move_in_payload_rotate(this: &dyn Buildingc, rotate: bool) -> bool {
        let me = Self::of(this);
        if me.payload.borrow().is_none() {
            return false;
        }

        Self::update_payload(this);

        if rotate {
            me.pay_rotation.set(Angles::move_toward(me.pay_rotation.get(), if this.block().rotate.get() { this.rotdeg() } else { 90.0 }, me.outer.payload_rotate_speed.get() * this.delta()));
        }
        me.pay_vector.borrow_mut().approach(&Vec2::ZERO, me.outer.payload_speed.get() * this.delta());

        me.has_arrived()
    }

    /// `moveOutPayload()`
    pub fn move_out_payload(this: &dyn Buildingc) {
        let me = Self::of(this);
        let Some(payload) = me.payload.borrow().clone() else { return };

        Self::update_payload(this);

        let ts = Vars::tilesize as f32;
        let size = this.block().size.get() as f32;
        let mut dest = Vec2::new(0.0, 0.0);
        dest.trns(this.rotdeg(), size * ts / 2.0);

        me.pay_rotation.set(Angles::move_toward(me.pay_rotation.get(), this.rotdeg(), me.outer.payload_rotate_speed.get() * this.delta()));
        me.pay_vector.borrow_mut().approach(&dest, me.outer.payload_speed.get() * this.delta());

        let front = this.front();
        let can_dump = front.as_ref().is_none_or(|f| !f.tile().solid());
        let can_move = front.as_ref().is_some_and(|f| f.block().outputs_payload.get() || f.block().accepts_payload.get());

        if can_dump && !can_move {
            let d = me.pay_vector.borrow().dst_xy(dest.x, dest.y);
            // (`dest` is `Tmp.v1` in Java, which `pushOutput` overwrites when it pushes a unit: the payload then waits)
            if let Some(v) = PayloadBlock::push_output(&payload, 1.0 - (d / (size * ts / 2.0))) {
                dest = v;
            }
        }

        if me.pay_vector.borrow().dst_xy(dest.x, dest.y) <= 0.001 {
            let half = size * ts / 2.0;
            me.pay_vector.borrow_mut().clamp_rect(-half, -half, half, half);

            if can_move {
                if this.move_payload(&payload) {
                    *me.payload.borrow_mut() = None;
                }
            } else if can_dump {
                (me.pvt.get().dump_payload)(this);
            }
        }
    }

    /// `dumpPayload()`
    pub fn dump_payload_here(&self, _this: &dyn Buildingc) {
        let Some(payload) = self.payload.borrow().clone() else { return };
        // translate payload forward slightly
        let tx = Angles::trnsx(payload.rotation(), 0.1);
        let ty = Angles::trnsy(payload.rotation(), 0.1);
        payload.set(payload.x() + tx, payload.y() + ty, payload.rotation());

        if payload.dump() {
            *self.payload.borrow_mut() = None;
        } else {
            payload.set(payload.x() - tx, payload.y() - ty, payload.rotation());
        }
    }

    /// `hasArrived()`
    pub fn has_arrived(&self) -> bool {
        self.pay_vector.borrow().is_zero_margin(0.01)
    }

    /// `sense(Content content)`
    pub fn sense_content(this: &dyn Buildingc, content: &'static dyn ContentT) -> f64 {
        let me = Self::of(this);
        if let Some(p) = me.payload.borrow().as_ref() {
            if let Some(up) = p.as_any().downcast_ref::<UnitPayload>() {
                if std::ptr::addr_eq(up.unit.type_() as *const _ as *const dyn ContentT, content as *const dyn ContentT) {
                    return 1.0;
                }
            }
            if let Some(bp) = p.as_any().downcast_ref::<BuildPayload>() {
                if std::ptr::addr_eq(bp.build.block() as *const _ as *const dyn ContentT, content as *const dyn ContentT) {
                    return 1.0;
                }
            }
        }
        (Building::VT.sense_content)(this, content)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        let v = *me.pay_vector.borrow();
        write.f(v.x);
        write.f(v.y);
        write.f(me.pay_rotation.get());
        write_payload(me.payload.borrow().as_ref(), write);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        let (x, y) = (read.f(), read.f());
        me.pay_vector.borrow_mut().set_xy(x, y);
        me.pay_rotation.set(read.f());
        *me.payload.borrow_mut() = read_payload(read);
    }
}
