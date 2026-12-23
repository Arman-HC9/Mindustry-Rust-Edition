// port of: Mindustry-160.8/core/src/mindustry/world/blocks/payloads/PayloadMassDriver.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::math::angles::Angles;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::entities::effect_class::Effect;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::payload_block::{PayloadBlockBuild, PayloadBlockBuildVt};
use crate::world::blocks::rot_block::RotBlock;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::payloads::payload_block::PayloadBlock;

/// `PayloadMassDriver`
#[mindustry_attrs::loads]
pub struct PayloadMassDriver {
    pub payload_block: PayloadBlock,
    pub range: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub length: Cell<f32>,
    pub knockback: Cell<f32>,
    pub reload: Cell<f32>,
    pub charge_time: Cell<f32>,
    pub max_payload_size: Cell<f32>,
    pub grab_width: Cell<f32>,
    pub grab_height: Cell<f32>,
    pub shoot_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub smoke_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub receive_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub receive_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub shoot_sound_volume: Cell<f32>,
    pub shake: Cell<f32>,
    /// the effect that draws the payload while it flies from one driver to the other
    pub transfer_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    #[load("@-base")]
    pub base_region: RefCell<TextureRegion>,
    #[load("@-cap")]
    pub cap_region: RefCell<TextureRegion>,
    #[load("@-left")]
    pub left_region: RefCell<TextureRegion>,
    #[load("@-right")]
    pub right_region: RefCell<TextureRegion>,
    #[load("@-cap-outline")]
    pub cap_outline_region: RefCell<TextureRegion>,
    #[load("@-left-outline")]
    pub left_outline_region: RefCell<TextureRegion>,
    #[load("@-right-outline")]
    pub right_outline_region: RefCell<TextureRegion>,
    #[load("bridge-arrow")]
    pub arrow: RefCell<TextureRegion>,
}

impl std::ops::Deref for PayloadMassDriver {
    type Target = PayloadBlock;

    fn deref(&self) -> &PayloadBlock {
        &self.payload_block
    }
}

crate::impl_content!(PayloadMassDriver, payload_block, PayloadMassDriver::VT, unlockable);
crate::impl_block!(PayloadMassDriver, PayloadMassDriver::BVT);

impl PayloadMassDriver {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.payloads.PayloadMassDriver", init: Self::init_content, ..PayloadBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        get_regions_to_outline: |this, out| {
            let c: &dyn crate::ctype::content::ContentT = this;
            let b = c.find_class::<PayloadMassDriver>().expect("ClassCastException: not a PayloadMassDriver");
            out.extend([b.left_region.borrow().clone(), b.right_region.borrow().clone(), b.cap_region.borrow().clone()]);
        },
        draw_plan_region: Self::dpr,
        draw_place: Self::draw_place_vt,
 build_type: Some(PayloadDriverBuild::create), ..PayloadBlock::BVT };

    /// The fields and the constructor body of `PayloadMassDriver(String name)`.
    pub fn new_part(name: &str) -> PayloadMassDriver {
        let this = PayloadMassDriver {
            payload_block: PayloadBlock::new_part(name),
            range: Cell::new(100.0),
            rotate_speed: Cell::new(5.0),
            length: Cell::new(89.0 / 8.0),
            knockback: Cell::new(5.0),
            reload: Cell::new(30.0),
            charge_time: Cell::new(100.0),
            max_payload_size: Cell::new(3.0),
            grab_width: Cell::new(8.0),
            grab_height: Cell::new(11.0/4.0),
            shoot_effect: Cell::new(crate::content::fx::Fx::shoot_big2().this()),
            smoke_effect: Cell::new(crate::content::fx::Fx::shoot_payload_driver().this()),
            receive_effect: Cell::new(crate::content::fx::Fx::payload_receive().this()),
            shoot_sound: RefCell::new(crate::gen_::Sounds::massdriver()),
            receive_sound: RefCell::new(crate::gen_::Sounds::massdriverReceive()),
            shoot_sound_volume: Cell::new(0.7),
            shake: Cell::new(3.0),
            transfer_effect: Cell::new(
                Effect::new_clip(11.0, 600.0, |e| {
                    let Some(data) = e.data::<PayloadMassDriverData>() else { return };
                    use arc_core::math::{interp::Interp, scaled::Scaled};
                    let t = arc_core::math::interp::sineIn.apply(e.fin());
                    let (x, y) = (data.x + (data.ox - data.x) * t, data.y + (data.oy - data.y) * t);
                    data.payload.set(x, y, e.rotation);
                    data.payload.draw();
                })
                .layer(crate::graphics::layer::Layer::flyingUnitLow - 1.0)
                .this(),
            ),
            base_region: RefCell::new(Default::default()),
            cap_region: RefCell::new(Default::default()),
            left_region: RefCell::new(Default::default()),
            right_region: RefCell::new(Default::default()),
            cap_outline_region: RefCell::new(Default::default()),
            left_outline_region: RefCell::new(Default::default()),
            right_outline_region: RefCell::new(Default::default()),
            arrow: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.configurable.set(true);
        this.has_power.set(true);
        this.outline_icon.set(true);
        this.sync.set(true);
        this.rotate.set(true);
        this.outputs_payload.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::units);
        this.region_rotated1.set(1);
        this.config(ConfigKind::Point2, |tile, value| {
            if let JObj::Point2(point) = value {
                PayloadDriverBuild::of(&**tile).link.set(Point2::pack(point.x + tile.tile_x(), point.y + tile.tile_y()));
            }
        });
        this.config(ConfigKind::Int, |tile, value| {
            if let JObj::Int(point) = value {
                PayloadDriverBuild::of(&**tile).link.set(*point);
            }
        });
        this
    }

    /// `PayloadMassDriver(String name)`
    pub fn new(name: &str) -> &'static PayloadMassDriver {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `PayloadMassDriver.PayloadDriverState`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PayloadDriverState {
    idle,
    accepting,
    shooting,
}

impl PayloadDriverState {
    pub const all: [PayloadDriverState; 3] = [PayloadDriverState::idle, PayloadDriverState::accepting, PayloadDriverState::shooting];
}

/// `PayloadMassDriver.PayloadMassDriverData`
pub struct PayloadMassDriverData {
    pub x: f32,
    pub y: f32,
    pub ox: f32,
    pub oy: f32,
    pub payload: Rc<dyn crate::world::blocks::payloads::payload::Payload>,
}

impl PayloadMassDriver {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<PayloadMassDriver>().expect("PayloadMassDriver");
        this.update_clip_radius(this.range.get() + 4.0);
    }
}

/// `PayloadMassDriver.PayloadDriverBuild`
pub struct PayloadDriverBuild {
    pub payload_block_build: PayloadBlockBuild,
    /// the outer block (`PayloadMassDriver.this`)
    pub outer: &'static PayloadMassDriver,
    pub link: Cell<i32>,
    pub turret_rotation: Cell<f32>,
    pub reload_counter: Cell<f32>,
    pub charge: Cell<f32>,
    pub target_size: Cell<f32>,
    pub cur_size: Cell<f32>,
    pub pay_length: Cell<f32>,
    pub effect_delay_timer: Cell<f32>,
    pub last_other: RefCell<Option<Rc<dyn Buildingc>>>,
    pub loaded: Cell<bool>,
    pub charging: Cell<bool>,
    pub state: Cell<PayloadDriverState>,
    pub waiting_shooters: RefCell<Vec<Rc<dyn Buildingc>>>,
    pub rec_payload: RefCell<Option<Rc<dyn Payload>>>,
}

impl std::ops::Deref for PayloadDriverBuild {
    type Target = PayloadBlockBuild;

    fn deref(&self) -> &PayloadBlockBuild {
        &self.payload_block_build
    }
}

crate::gen_::building::impl_building!(PayloadDriverBuild, payload_block_build, PayloadDriverBuild::VT);

impl PayloadDriverBuild {
    pub const VT: BuildingVt = BuildingVt {
        as_rot_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        sense: Self::sense,
        accept_payload: Self::accept_payload,
        config: Self::config,
        draw: Self::draw,
        draw_configure: Self::draw_configure,
        on_configure_build_tapped: Self::on_configure_build_tapped,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "PayloadDriverBuild".to_string(),
        ..PayloadBlockBuild::VT
    };

    /// The fields of a new `PayloadDriverBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> PayloadDriverBuild {
        let c: &'static dyn ContentT = outer;
        PayloadDriverBuild {
            payload_block_build: { let p = PayloadBlockBuild::new_part(outer); p.pvt.set(&PayloadDriverBuild::PVT); p },
            outer: c.find_class::<PayloadMassDriver>().expect("ClassCastException: not a PayloadMassDriver"),
            link: Cell::new(-1),
            turret_rotation: Cell::new(90.0),
            reload_counter: Cell::new(0.0),
            charge: Cell::new(0.0),
            target_size: Cell::new(c.find_class::<PayloadMassDriver>().expect("block").grab_width.get() * 2.0),
            cur_size: Cell::new(c.find_class::<PayloadMassDriver>().expect("block").grab_width.get() * 2.0),
            pay_length: Cell::new(0.0),
            effect_delay_timer: Cell::new(-1.0),
            last_other: RefCell::new(None),
            loaded: Cell::new(false),
            charging: Cell::new(false),
            state: Cell::new(PayloadDriverState::idle),
            waiting_shooters: RefCell::new(Vec::new()),
            rec_payload: RefCell::new(None),
        }
    }

    /// `new PayloadDriverBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(PayloadDriverBuild)build`
    pub fn of(this: &dyn Buildingc) -> &PayloadDriverBuild {
        this.find_class::<PayloadDriverBuild>().expect("ClassCastException: not a PayloadDriverBuild")
    }

    pub const PVT: PayloadBlockBuildVt = PayloadBlockBuildVt { accept_unit_payload: |this, unit| unit.hit_size() <= Self::of(this).outer.max_payload_size.get() * Vars::tilesize as f32, update_payload: Self::update_payload_driver, ..PayloadBlockBuild::PVT };

    /// `currentShooter()`
    pub fn current_shooter(&self) -> Option<Rc<dyn Buildingc>> {
        self.waiting_shooters.borrow().first().cloned()
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::layer::Layer;
        use crate::graphics::pal::Pal;
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::geom::vec2::Vec2;
        use arc_core::math::interp::Interp;
        let me = Self::of(this);
        let o = me.outer;
        let pb = &o.payload_block;
        let (x, y, size) = (this.x(), this.y(), this.block().size.get() as f32);
        let turret_rotation = me.turret_rotation.get();
        let recoil = me.reload_counter.get() * o.knockback.get();
        let (tx, ty, r) = (x + Angles::trnsx(turret_rotation + 180.0, recoil), y + Angles::trnsy(turret_rotation + 180.0, recoil), turret_rotation - 90.0);

        Draw::rect_region(&o.base_region.borrow(), x, y);

        // draw input
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) && i != this.rotation() {
                Draw::rect_rot(&pb.in_region.borrow(), x, y, (i * 90 - 180) as f32);
            }
        }

        Draw::rect_rot(&pb.out_region.borrow(), x, y, this.rotdeg());

        let payload = PayloadBlockBuild::of(this).payload.borrow().clone();
        if let Some(payload) = payload {
            PayloadBlockBuild::update_payload(this);

            if me.effect_delay_timer.get() <= 0.0 {
                Draw::z(if me.loaded.get() { Layer::blockOver + 0.2 } else { Layer::blockOver });
                payload.draw();
            }
        }

        Draw::z(Layer::blockOver + 0.1);
        Draw::rect_region(&pb.top_region.borrow(), x, y);

        Draw::z(Layer::turret);
        Drawf::shadow_region_rotation(&this.block().region.borrow(), tx - (size / 2.0), ty - (size / 2.0), r);

        let (cur_size, length) = (me.cur_size.get(), o.length.get());
        let (mut v1, mut v2) = (Vec2::default(), Vec2::default());
        v1.trns_xy(turret_rotation, 0.0, -(cur_size / 2.0 - o.grab_width.get()));
        v2.trns_xy(turret_rotation, -(cur_size / 2.0 - o.grab_height.get() - length).max(0.0), 0.0);
        let (rx, ry) = (tx + v1.x + v2.x, ty + v1.y + v2.y);
        let (lx, ly) = (tx - v1.x + v2.x, ty - v1.y + v2.y);

        Draw::rect_rot(&o.cap_outline_region.borrow(), tx, ty, r);
        Draw::rect_rot(&o.left_outline_region.borrow(), lx, ly, r);
        Draw::rect_rot(&o.right_outline_region.borrow(), rx, ry, r);

        Draw::rect_rot(&o.left_region.borrow(), lx, ly, r);
        Draw::rect_rot(&o.right_region.borrow(), rx, ry, r);
        Draw::rect_rot(&o.cap_region.borrow(), tx, ty, r);

        Draw::z(Layer::effect);

        if me.charge.get() > 0.0 && Self::link_valid(this) {
            let link = Vars::world().build_pos(me.link.get()).expect("NullPointerException: link");

            let fin = arc_core::math::interp::pow2Out.apply(me.charge.get() / o.charge_time.get());
            let (fout, len) = (1.0 - fin, length * 1.8);
            let w = cur_size / 2.0 + 7.0 * fout;
            let (mut right, mut left) = (Vec2::default(), Vec2::default());
            right.trns_xy(turret_rotation, len, w);
            left.trns_xy(turret_rotation, len, -w);

            Lines::stroke_color(fin * 1.2, &Pal::accent);
            Lines::line(x + left.x, y + left.y, link.x() - right.x, link.y() - right.y);
            Lines::line(x + right.x, y + right.y, link.x() - left.x, link.y() - left.y);

            for i in 0..4 {
                let mut v3 = Vec2::new(x, y);
                v3.lerp_xy(link.x(), link.y(), 0.5 + (i - 2) as f32 * 0.1);
                Draw::scl_f(fin * 1.1);
                Draw::rect_rot(&o.arrow.borrow(), v3.x, v3.y, turret_rotation);
                Draw::scl_reset();
            }

            Draw::reset();
        }
    }

    /// `drawConfigure()`
    pub fn draw_configure(this: &dyn Buildingc) {
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::lines::Lines;
        let me = Self::of(this);
        let (x, y) = (this.x(), this.y());
        let ts = Vars::tilesize as f32;
        let size = this.block().size.get() as f32;
        let sin = arc_core::math::mathf::Mathf::absin(arc_core::util::time::Time::get().time, 6.0, 1.0);

        Draw::color_c(&Pal::accent);
        Lines::stroke(1.0);
        Drawf::circles_color(x, y, (size / 2.0 + 1.0) * ts + sin - 2.0, Pal::accent);

        for shooter in me.waiting_shooters.borrow().iter() {
            Drawf::circles_color(shooter.x(), shooter.y(), (size / 2.0 + 1.0) * ts + sin - 2.0, Pal::place);
            Drawf::arrow_color(shooter.x(), shooter.y(), x, y, size * ts + sin, 4.0 + sin, Pal::place);
        }

        if Self::link_valid(this) {
            if let Some(target) = Vars::world().build_pos(me.link.get()) {
                Drawf::circles_color(target.x(), target.y(), (target.block().size.get() as f32 / 2.0 + 1.0) * ts + sin - 2.0, Pal::place);
                Drawf::arrow(x, y, target.x(), target.y(), size * ts + sin, 4.0 + sin);
            }
        }

        Drawf::dash_circle(x, y, me.outer.range.get(), Pal::accent);
    }

    /// `onConfigureBuildTapped(Building other)`
    pub fn on_configure_build_tapped(this: &dyn Buildingc, other: &Rc<dyn Buildingc>) -> bool {
        let me = Self::of(this);
        if this.rc_buildingc().is_some_and(|b| Rc::ptr_eq(&b, other)) {
            if me.link.get() == -1 {
                this.deselect();
            }
            this.configure(Some(JObj::Int(-1)));
            return false;
        }

        if me.link.get() == other.pos() {
            this.configure(Some(JObj::Int(-1)));
            return false;
        } else if other.find_class::<PayloadDriverBuild>().is_some() && other.dst_pos(&*this.tile()) <= me.outer.range.get() && std::ptr::eq(other.team(), this.team()) {
            this.configure(Some(JObj::Int(other.pos())));
            return false;
        }

        true
    }

    /// `linkValid()`
    pub fn link_valid(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        if me.link.get() == -1 {
            return false;
        }
        Vars::world().build_pos(me.link.get()).is_some_and(|other| {
            other.find_class::<PayloadDriverBuild>().is_some()
                && std::ptr::addr_eq(other.block() as *const dyn BlockT, this.block() as *const dyn BlockT)
                && std::ptr::eq(other.team(), this.team())
                && this.within_pos(&*other, me.outer.range.get())
        })
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        (PayloadBlockBuild::VT.accept_payload)(this, source, payload) && payload.size() <= Self::of(this).outer.max_payload_size.get() * Vars::tilesize as f32
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (PayloadBlockBuild::VT.update_tile)(this);
        let me = Self::of(this);
        let o = me.outer;
        let pb = PayloadBlockBuild::of(this);
        let delta = Time::get().delta;
        let link = Vars::world().build_pos(me.link.get());
        let has_link = Self::link_valid(this);

        if !me.charging.get() {
            me.charge.set(me.charge.get() - delta * 10.0);
            if me.charge.get() < 0.0 {
                me.charge.set(0.0);
            }
        }

        me.cur_size.set(Mathf::lerp_delta(me.cur_size.get(), me.target_size.get(), 0.05));
        me.target_size.set(o.grab_width.get() * 2.0);

        if let Some(p) = pb.payload.borrow().as_ref() {
            me.target_size.set(p.size());
        }

        // update effect timer for the receiving side
        let pos = me.effect_delay_timer.get() > 0.0;
        me.effect_delay_timer.set(me.effect_delay_timer.get() - delta);

        let other_last = me.last_other.borrow().clone();
        if let (true, Some(other_b)) = (me.effect_delay_timer.get() <= 0.0 && pos, other_last.as_ref()) {
            let other = PayloadDriverBuild::of(&**other_b);
            let cx = Angles::trnsx(other.turret_rotation.get(), o.length.get());
            let cy = Angles::trnsy(other.turret_rotation.get(), o.length.get());
            o.receive_effect.get().at_rot(this.x() - cx / 2.0, this.y() - cy / 2.0, me.turret_rotation.get());
            me.reload_counter.set(1.0);
            Effect::shake(o.shake.get(), o.shake.get(), this);
            o.receive_sound.borrow().at_volume(this.x(), this.y(), 1.0 + Mathf::range(0.2), o.shoot_sound_volume.get());
        }

        me.charging.set(false);

        if has_link {
            me.link.set(link.as_ref().unwrap().pos());
        }

        // reload regardless of state
        me.reload_counter.set(me.reload_counter.get() - this.edelta() / o.reload.get());
        if me.reload_counter.get() < 0.0 {
            me.reload_counter.set(0.0);
        }

        // cleanup waiting shooters that are not valid
        let current = me.current_shooter();
        if let Some(current) = &current {
            let valid = current.find_class::<PayloadDriverBuild>().is_some_and(|entity| {
                current.is_valid()
                    && current.efficiency() > 0.0
                    && std::ptr::addr_eq(current.block() as *const dyn BlockT, this.block() as *const dyn BlockT)
                    && entity.link.get() == this.pos()
                    && this.within_pos(&**current, o.range.get())
            });
            if !valid {
                me.waiting_shooters.borrow_mut().remove(0);
            }
        }

        // switch states
        if me.state.get() == PayloadDriverState::idle {
            // start accepting when idle and there's space
            if !me.waiting_shooters.borrow().is_empty() && pb.payload.borrow().is_none() {
                me.state.set(PayloadDriverState::accepting);
            } else if has_link {
                // switch to shooting if there's a valid link.
                me.state.set(PayloadDriverState::shooting);
            }
        }

        // dump when idle or accepting
        if (me.state.get() == PayloadDriverState::idle || me.state.get() == PayloadDriverState::accepting) && pb.payload.borrow().is_some() {
            if me.loaded.get() {
                me.pay_length.set(me.pay_length.get() - o.payload_speed.get() * this.delta());
                if me.pay_length.get() <= 0.0 {
                    me.loaded.set(false);
                    *pb.pay_vector.borrow_mut() = arc_core::math::geom::vec2::Vec2::new(0.0, 0.0);
                    pb.pay_rotation.set(Angles::move_toward(pb.pay_rotation.get(), me.turret_rotation.get() + 180.0, o.payload_rotate_speed.get() * this.delta()));
                }
            } else if me.effect_delay_timer.get() <= 0.0 {
                PayloadBlockBuild::move_out_payload(this);
            }
        }

        // skip when there's no power
        if this.efficiency() <= 0.0 {
            return;
        }

        if me.state.get() == PayloadDriverState::accepting {
            // if there's nothing shooting at this or there's a payload, bail
            let Some(shooter) = me.current_shooter() else {
                me.state.set(PayloadDriverState::idle);
                return;
            };
            if pb.payload.borrow().is_some() {
                me.state.set(PayloadDriverState::idle);
                return;
            }

            // set target size, so the mass driver grabs the payload
            if let Some(p) = shooter.get_payload() {
                me.target_size.set(match me.rec_payload.borrow().as_ref() {
                    None => p.size(),
                    Some(r) => r.size(),
                });
            }

            // align to shooter rotation
            me.turret_rotation.set(Angles::move_toward(me.turret_rotation.get(), this.angle_to(&*shooter), o.rotate_speed.get() * this.efficiency()));
        } else if me.state.get() == PayloadDriverState::shooting {
            // if there's nothing to shoot at OR someone wants to shoot at this thing, bail
            if !has_link || (!me.waiting_shooters.borrow().is_empty() && pb.payload.borrow().is_none()) {
                me.state.set(PayloadDriverState::idle);
                return;
            }

            let link = link.unwrap();
            let target_rotation = this.angle_to(&*link);
            let mut moved_out = false;

            pb.pay_rotation.set(Angles::move_toward(pb.pay_rotation.get(), me.turret_rotation.get(), o.payload_rotate_speed.get() * this.delta()));

            if me.loaded.get() {
                let load_length = o.length.get() - me.reload_counter.get() * o.knockback.get();
                me.pay_length.set(me.pay_length.get() + o.payload_speed.get() * this.delta());
                if me.pay_length.get() >= load_length {
                    me.pay_length.set(load_length);
                    moved_out = true;
                }
            } else if PayloadBlockBuild::move_in_payload(this) {
                me.pay_length.set(0.0);
                me.loaded.set(true);
            }

            // reload regardless of state
            if moved_out && pb.payload.borrow().is_some() && link.get_payload().is_none() {
                let other = PayloadDriverBuild::of(&*link);
                let me_rc = this.rc_buildingc().expect("building");
                if !other.waiting_shooters.borrow().iter().any(|s| Rc::ptr_eq(s, &me_rc)) {
                    other.waiting_shooters.borrow_mut().push(me_rc.clone());
                }

                if me.reload_counter.get() <= 0.0 {
                    // align to target location
                    me.turret_rotation.set(Angles::move_toward(me.turret_rotation.get(), target_rotation, o.rotate_speed.get() * this.efficiency()));

                    // fire when it's the first in the queue and angles are ready.
                    let first_is_me = other.current_shooter().is_some_and(|c| Rc::ptr_eq(&c, &me_rc));
                    if first_is_me
                        && other.state.get() == PayloadDriverState::accepting
                        && other.reload_counter.get() <= 0.0
                        && Angles::within(me.turret_rotation.get(), target_rotation, 1.0)
                        && Angles::within(other.turret_rotation.get(), target_rotation + 180.0, 1.0)
                    {
                        me.charge.set(me.charge.get() + this.edelta());
                        me.charging.set(true);

                        if me.charge.get() >= o.charge_time.get() {
                            // effects
                            let cx = Angles::trnsx(me.turret_rotation.get(), o.length.get());
                            let cy = Angles::trnsy(me.turret_rotation.get(), o.length.get());
                            o.shoot_effect.get().at_rot(this.x() + cx, this.y() + cy, me.turret_rotation.get());
                            o.smoke_effect.get().at_rot(this.x(), this.y(), me.turret_rotation.get());
                            Effect::shake(o.shake.get(), o.shake.get(), this);
                            o.shoot_sound.borrow().at_volume(this.x(), this.y(), Mathf::random_range(0.9, 1.1), o.shoot_sound_volume.get());

                            let pay = pb.payload.borrow().clone().expect("payload");
                            o.transfer_effect.get().at_rot_data(
                                this.x() + cx,
                                this.y() + cy,
                                me.turret_rotation.get(),
                                Some(Rc::new(PayloadMassDriverData { x: this.x() + cx, y: this.y() + cy, ox: link.x() - cx, oy: link.y() - cy, payload: pay.clone() })),
                            );
                            *other.rec_payload.borrow_mut() = Some(pay.clone());
                            other.effect_delay_timer.set(o.transfer_effect.get().lifetime.get());
                            link.handle_payload(&me_rc, &pay);
                            *other.last_other.borrow_mut() = Some(me_rc.clone());
                            other.payload_block_build.pay_vector.borrow_mut().set_xy(-cx, -cy);
                            other.payload_block_build.pay_rotation.set(me.turret_rotation.get());
                            other.pay_length.set(o.length.get());
                            other.loaded.set(true);
                            Self::update_payload_driver(&*link);
                            *other.rec_payload.borrow_mut() = None;

                            let first_is_me2 = other.current_shooter().is_some_and(|c| Rc::ptr_eq(&c, &me_rc));
                            if !other.waiting_shooters.borrow().is_empty() && first_is_me2 {
                                other.waiting_shooters.borrow_mut().remove(0);
                            }

                            other.state.set(PayloadDriverState::idle);

                            *pb.payload.borrow_mut() = None;
                            me.pay_length.set(0.0);
                            me.loaded.set(false);
                            me.state.set(PayloadDriverState::idle);
                            me.reload_counter.set(1.0);
                        }
                    }
                }
            }
        }
    }

    /// `updatePayload()`
    pub fn update_payload_driver(this: &dyn Buildingc) {
        let me = Self::of(this);
        let pb = PayloadBlockBuild::of(this);
        if let Some(p) = pb.payload.borrow().as_ref() {
            if me.loaded.get() {
                p.set(this.x() + Angles::trnsx(me.turret_rotation.get(), me.pay_length.get()), this.y() + Angles::trnsy(me.turret_rotation.get(), me.pay_length.get()), pb.pay_rotation.get());
            } else {
                let v = *pb.pay_vector.borrow();
                p.set(this.x() + v.x, this.y() + v.y, pb.pay_rotation.get());
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::progress {
            return Mathf::clamp01(1.0 - me.reload_counter.get() / me.outer.reload.get()) as f64;
        }
        (PayloadBlockBuild::VT.sense)(this, sensor)
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        let tile = this.tile();
        let mut p = Point2::unpack(Self::of(this).link.get());
        p.sub_xy(tile.x.get() as i32, tile.y.get() as i32);
        Some(JObj::Point2(p))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (PayloadBlockBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.i(me.link.get());
        write.f(me.turret_rotation.get());
        write.b(PayloadDriverState::all.iter().position(|s| *s == me.state.get()).unwrap() as i32);
        write.f(me.reload_counter.get());
        write.f(me.charge.get());
        write.bool(me.loaded.get());
        write.bool(me.charging.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (PayloadBlockBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.link.set(read.i());
        me.turret_rotation.set(read.f());
        me.state.set(PayloadDriverState::all[read.b() as usize]);
        if revision >= 1 {
            me.reload_counter.set(read.f());
            me.charge.set(read.f());
            me.loaded.set(read.bool());
            me.charging.set(read.bool());
        }
    }
}

impl RotBlock for PayloadDriverBuild {
    /// `buildRotation()`
    fn build_rotation(&self) -> f32 {
        Buildingc::rotation(self) as f32
    }
}

#[allow(unused_variables)]
impl PayloadMassDriver {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadMassDriver>().expect("ClassCastException: not a PayloadMassDriver");
        use arc_core::graphics::g2d::draw::Draw;
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        Draw::rect_region(&this_.base_region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&pb.out_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
    }
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (PayloadBlock::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadMassDriver>().expect("ClassCastException: not a PayloadMassDriver");
        use arc_core::graphics::g2d::{draw::Draw};
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts, y as f32 * ts, this_.range.get(), crate::graphics::pal::Pal::accent);
        crate::world::blocks::distribution::mass_driver::MassDriver::draw_link_preview(this, x, y);
        Draw::reset();
    }

}

#[allow(unused_variables)]
impl PayloadMassDriver {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<PayloadMassDriver>().expect("ClassCastException: not a PayloadMassDriver");
        (PayloadBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add(Stat::payloadCapacity(), StatValues::squared(a.max_payload_size.get(), StatUnit::blocksSquared()));
        stats.add_num(Stat::reload(), 60.0 / (a.charge_time.get() + a.reload.get()), StatUnit::perSecond());
        stats.add_num(Stat::shootRange(), a.range.get() / (crate::vars::Vars::tilesize as f32), StatUnit::blocks());
    }

}

impl PayloadMassDriver {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<PayloadMassDriver>().expect("PayloadMassDriver");
        vec![a.base_region.borrow().clone(), a.out_region.borrow().clone(), a.region.borrow().clone()]
    }
}
