// port of: Mindustry-160.8/core/src/mindustry/world/blocks/distribution/MassDriver.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::angles::Angles;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::entities::effect_class::Effect;
use crate::gen_::Bulletc;
use crate::io::type_io::JObj;
use crate::logic::l_access::LAccess;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::rot_block::RotBlock;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `MassDriver`
#[mindustry_attrs::loads]
pub struct MassDriver {
    pub block: Block,
    pub range: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    pub translation: Cell<f32>,
    pub min_distribute: Cell<i32>,
    pub knockback: Cell<f32>,
    pub reload: Cell<f32>,
    pub bullet: Cell<&'static crate::entities::bullet::mass_driver_bolt::MassDriverBolt>,
    pub bullet_speed: Cell<f32>,
    pub bullet_lifetime: Cell<f32>,
    pub shoot_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub smoke_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub receive_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub shoot_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub receive_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub shoot_sound_volume: Cell<f32>,
    pub shake: Cell<f32>,
    #[load("@-base")]
    pub base_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for MassDriver {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(MassDriver, block, MassDriver::VT, unlockable);
crate::impl_block!(MassDriver, MassDriver::BVT);

impl MassDriver {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
        class_name: "mindustry.world.blocks.distribution.MassDriver",
        load: Self::load_mass_driver,
        ..Block::VT
    };

    /// `load()`
    fn load_mass_driver(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        // double loading is fine
        let b = this.find_class::<MassDriver>().expect("ClassCastException: not a MassDriver");
        crate::ctype::content::ContentExt::load(b.bullet.get());
    }
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        draw_place: Self::draw_place_vt,
 build_type: Some(MassDriverBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `MassDriver(String name)`.
    pub fn new_part(name: &str) -> MassDriver {
        let this = MassDriver {
            block: Block::new_part(name),
            range: Cell::new(0.0),
            rotate_speed: Cell::new(5.0),
            translation: Cell::new(7.0),
            min_distribute: Cell::new(10),
            knockback: Cell::new(4.0),
            reload: Cell::new(100.0),
            bullet: Cell::new(crate::entities::bullet::mass_driver_bolt::MassDriverBolt::new()),
            bullet_speed: Cell::new(5.5),
            bullet_lifetime: Cell::new(200.0),
            shoot_effect: Cell::new(crate::content::fx::Fx::shoot_big2().this()),
            smoke_effect: Cell::new(crate::content::fx::Fx::shoot_big_smoke2().this()),
            receive_effect: Cell::new(crate::content::fx::Fx::mine_big().this()),
            shoot_sound: RefCell::new(crate::gen_::Sounds::massdriver()),
            receive_sound: RefCell::new(crate::gen_::Sounds::massdriverReceive()),
            shoot_sound_volume: Cell::new(0.5),
            shake: Cell::new(3.0),
            base_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.configurable.set(true);
        this.has_items.set(true);
        this.has_power.set(true);
        this.outline_icon.set(true);
        this.sync.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.config(ConfigKind::Point2, |tile, value| {
            if let JObj::Point2(point) = value {
                MassDriverBuild::of(&**tile).link.set(Point2::pack(point.x + tile.tile_x(), point.y + tile.tile_y()));
            }
        });
        this.config(ConfigKind::Int, |tile, value| {
            if let JObj::Int(point) = value {
                MassDriverBuild::of(&**tile).link.set(*point);
            }
        });
        this
    }

    /// `MassDriver(String name)`
    pub fn new(name: &str) -> &'static MassDriver {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `MassDriver.DriverState`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DriverState {
    /// nothing is shooting at this mass driver and it does not have any target
    idle,
    /// currently getting shot at, unload items
    accepting,
    shooting,
}

impl DriverState {
    pub const all: [DriverState; 3] = [DriverState::idle, DriverState::accepting, DriverState::shooting];
}

/// `MassDriver.DriverBulletData` (the data of the bullets a driver shoots)
pub struct DriverBulletData {
    pub from: Option<Rc<dyn Buildingc>>,
    pub to: Option<Rc<dyn Buildingc>>,
    pub items: Vec<i32>,
}

impl DriverBulletData {
    /// `new DriverBulletData()`
    pub fn new() -> DriverBulletData {
        DriverBulletData { from: None, to: None, items: vec![0; Vars::content().items_size() as usize] }
    }
}

impl Default for DriverBulletData {
    fn default() -> Self {
        Self::new()
    }
}

/// `MassDriver.MassDriverBuild`
pub struct MassDriverBuild {
    pub building: Building,
    /// the outer block (`MassDriver.this`)
    pub outer: &'static MassDriver,
    pub link: Cell<i32>,
    pub rotation_angle: Cell<f32>,
    pub reload_counter: Cell<f32>,
    pub state: Cell<DriverState>,
    pub waiting_shooters: RefCell<Vec<Rc<dyn Buildingc>>>,
}

impl std::ops::Deref for MassDriverBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(MassDriverBuild, building, MassDriverBuild::VT);

impl MassDriverBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        as_rot_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        sense: Self::sense,
        accept_item: |this, _, _| this.items().as_ref().unwrap().total() < this.block().item_capacity.get() && Self::link_valid(this),
        config: Self::config,
        draw_configure: Self::draw_configure,
        on_configure_build_tapped: Self::on_configure_build_tapped,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "MassDriverBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let size = this.block().size.get() as f32;
        Draw::rect_region(&o.base_region.borrow(), this.x(), this.y());

        Draw::z(Layer::turret);

        let rotation = me.rotation_angle.get();
        let kb = me.reload_counter.get() * o.knockback.get();
        Drawf::shadow_region_rotation(
            &this.block().region.borrow(),
            this.x() + Angles::trnsx(rotation + 180.0, kb) - (size / 2.0),
            this.y() + Angles::trnsy(rotation + 180.0, kb) - (size / 2.0),
            rotation - 90.0,
        );
        Draw::rect_rot(&this.block().region.borrow(), this.x() + Angles::trnsx(rotation + 180.0, kb), this.y() + Angles::trnsy(rotation + 180.0, kb), rotation - 90.0);
    }

    /// The fields of a new `MassDriverBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> MassDriverBuild {
        let c: &'static dyn ContentT = outer;
        MassDriverBuild {
            building: Building::new_part(),
            outer: c.find_class::<MassDriver>().expect("ClassCastException: not a MassDriver"),
            link: Cell::new(-1),
            rotation_angle: Cell::new(90.0),
            reload_counter: Cell::new(0.0),
            state: Cell::new(DriverState::idle),
            waiting_shooters: RefCell::new(Vec::new()),
        }
    }

    /// `new MassDriverBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(MassDriverBuild)build`
    pub fn of(this: &dyn Buildingc) -> &MassDriverBuild {
        this.find_class::<MassDriverBuild>().expect("ClassCastException: not a MassDriverBuild")
    }

    /// `currentShooter()`
    pub fn current_shooter(&self) -> Option<Rc<dyn Buildingc>> {
        self.waiting_shooters.borrow().first().cloned()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let outer = me.outer;
        let link = Vars::world().build_pos(me.link.get());
        let has_link = Self::link_valid(this);

        if has_link {
            me.link.set(link.as_ref().unwrap().pos());
        }

        // reload regardless of state
        if me.reload_counter.get() > 0.0 {
            me.reload_counter.set(Mathf::clamp01(me.reload_counter.get() - this.edelta() / outer.reload.get()));
        }

        let min_distribute = outer.min_distribute.get();
        let capacity = this.block().item_capacity.get();
        let total = |t: &dyn Buildingc| t.items().as_ref().unwrap().total();

        // cleanup waiting shooters that are not valid
        let current = me.current_shooter();
        if let Some(current) = current {
            if !me.shooter_valid(this, &current) {
                me.waiting_shooters.borrow_mut().retain(|s| !Rc::ptr_eq(s, &current));
            }
        }

        // switch states
        if me.state.get() == DriverState::idle {
            // start accepting when idle and there's space
            if !me.waiting_shooters.borrow().is_empty() && (capacity - total(this) >= min_distribute) {
                me.state.set(DriverState::accepting);
            } else if has_link {
                // switch to shooting if there's a valid link.
                me.state.set(DriverState::shooting);
            }
        }

        // dump when idle or accepting
        if me.state.get() == DriverState::idle || me.state.get() == DriverState::accepting {
            this.dump_accumulate();
        }

        // skip when there's no power
        if this.efficiency() <= 0.0 {
            return;
        }

        if me.state.get() == DriverState::accepting {
            // if there's nothing shooting at this, bail - OR, if the items are full, bail
            let Some(shooter) = me.current_shooter() else {
                me.state.set(DriverState::idle);
                return;
            };
            if capacity - total(this) < min_distribute {
                me.state.set(DriverState::idle);
                return;
            }

            // align to shooter rotation
            me.rotation_angle.set(Angles::move_toward(me.rotation_angle.get(), Angles::angle(this.x(), this.y(), shooter.x(), shooter.y()), outer.rotate_speed.get() * this.efficiency()));
        } else if me.state.get() == DriverState::shooting {
            // if there's nothing to shoot at OR someone wants to shoot at this thing, bail
            if !has_link || (!me.waiting_shooters.borrow().is_empty() && (capacity - total(this) >= min_distribute)) {
                me.state.set(DriverState::idle);
                return;
            }

            let link = link.unwrap();
            let target_rotation = Angles::angle(this.x(), this.y(), link.x(), link.y());

            if total(this) >= min_distribute // must shoot minimum amount of items
                && link.block().item_capacity.get() - total(&*link) >= min_distribute // must have minimum amount of space
            {
                let other = MassDriverBuild::of(&*link);
                if let Some(me_rc) = this.rc_buildingc() {
                    let mut w = other.waiting_shooters.borrow_mut();
                    if !w.iter().any(|s| Rc::ptr_eq(s, &me_rc)) {
                        w.push(me_rc.clone());
                    }
                }

                // fire when it's the first in the queue and angles are ready.
                if me.reload_counter.get() <= 0.0001 {
                    // align to target location
                    me.rotation_angle.set(Angles::move_toward(me.rotation_angle.get(), target_rotation, outer.rotate_speed.get() * this.efficiency()));

                    // fire when it's the first in the queue and angles are ready.
                    let is_first = other.current_shooter().is_some_and(|c| std::ptr::addr_eq(Rc::as_ptr(&c), this as *const dyn Buildingc));
                    if is_first
                        && other.state.get() == DriverState::accepting
                        && Angles::near(me.rotation_angle.get(), target_rotation, 2.0)
                        && Angles::near(other.rotation_angle.get(), target_rotation + 180.0, 2.0)
                    {
                        me.fire(this, &link);
                        let time_to_arrive = (outer.bullet_lifetime.get() / this.time_scale()).min(Mathf::dst(this.x(), this.y(), link.x(), link.y()) / (outer.bullet_speed.get() * this.time_scale()));
                        let me_rc = this.rc_buildingc().unwrap();
                        let link2 = link.clone();
                        Time::run(time_to_arrive, move || {
                            let o = MassDriverBuild::of(&*link2);
                            o.waiting_shooters.borrow_mut().retain(|s| !Rc::ptr_eq(s, &me_rc));
                            o.state.set(DriverState::idle);
                        });
                        me.state.set(DriverState::idle);
                    }
                }
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::progress {
            return Mathf::clamp01(1.0 - Self::of(this).reload_counter.get()) as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    fn fire(&self, this: &dyn Buildingc, target: &Rc<dyn Buildingc>) {
        let outer = self.outer;
        // reload regardless of state
        self.reload_counter.set(1.0);

        let mut data = DriverBulletData::new();
        data.from = this.rc_buildingc();
        data.to = Some(target.clone());
        let mut total_used = 0;
        let mut i = 0;
        while let Some(item) = Vars::content().item(i) {
            let max_transfer = std::cmp::min(this.items().as_ref().unwrap().get(item), this.block().item_capacity.get() - total_used);
            data.items[i as usize] = max_transfer;
            total_used += max_transfer;
            this.items().as_mut().unwrap().remove(item, max_transfer);
            i += 1;
        }

        let angle = Angles::angle(this.x(), this.y(), target.x(), target.y());
        let (tx, ty) = (this.x() + Angles::trnsx(angle, outer.translation.get()), this.y() + Angles::trnsy(angle, outer.translation.get()));

        outer.bullet.get().this().create_data(
            this.rc_buildingc().map(|b| b as Rc<dyn crate::gen_::Entityc>),
            this.team(),
            tx,
            ty,
            angle,
            total_used as f32 / 2.0,
            outer.bullet_speed.get() * this.time_scale(),
            outer.bullet_lifetime.get() / this.time_scale(),
            Some(Rc::new(RefCell::new(data))),
        );

        outer.shoot_effect.get().at_rot(tx, ty, angle);
        outer.smoke_effect.get().at_rot(tx, ty, angle);

        Effect::shake(outer.shake.get(), outer.shake.get(), this);
        outer.shoot_sound.borrow().at_volume(this.x(), this.y(), 1.0 + Mathf::range(0.2), outer.shoot_sound_volume.get());
    }

    /// `handlePayload(Bullet bullet, DriverBulletData data)`
    pub fn handle_payload(this: &dyn Buildingc, bullet: &Rc<dyn Bulletc>, data: &mut DriverBulletData) {
        let me = Self::of(this);
        let outer = me.outer;
        let capacity = this.block().item_capacity.get();
        let mut total_items = this.items().as_ref().unwrap().total();

        // add all the items possible
        for i in 0..data.items.len() {
            let max_add = std::cmp::min(data.items[i], capacity * 2 - total_items);
            if let Some(item) = Vars::content().item(i as i32) {
                this.items().as_mut().unwrap().add(item, max_add);
            }
            data.items[i] -= max_add;
            total_items += max_add;

            if total_items >= capacity * 2 {
                break;
            }
        }

        Effect::shake(outer.shake.get(), outer.shake.get(), this);
        outer.receive_effect.get().at_pos(&**bullet);

        outer.receive_sound.borrow().at_volume(this.x(), this.y(), 1.0 + Mathf::range(0.2), outer.shoot_sound_volume.get());

        me.reload_counter.set(1.0);
        // (`bullet.remove()` is done by the caller: removing reads the data that is borrowed here)
    }

    fn shooter_valid(&self, this: &dyn Buildingc, other: &Rc<dyn Buildingc>) -> bool {
        other.find_class::<MassDriverBuild>().is_some_and(|entity| {
            other.is_valid()
                && other.efficiency() > 0.0
                && std::ptr::addr_eq(other.block() as *const dyn BlockT, this.block() as *const dyn BlockT)
                && entity.link.get() == this.pos()
                && this.within_pos(&**other, self.outer.range.get())
        })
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
        } else if std::ptr::addr_eq(other.block() as *const dyn BlockT, this.block() as *const dyn BlockT) && other.dst_pos(&*this.tile()) <= me.outer.range.get() && std::ptr::eq(other.team(), this.team()) {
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
            other.find_class::<MassDriverBuild>().is_some()
                && std::ptr::addr_eq(other.block() as *const dyn BlockT, this.block() as *const dyn BlockT)
                && std::ptr::eq(other.team(), this.team())
                && this.within_pos(&*other, me.outer.range.get())
        })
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
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.i(me.link.get());
        write.f(me.rotation_angle.get());
        write.b(DriverState::all.iter().position(|s| *s == me.state.get()).unwrap() as i32);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.link.set(read.i());
        me.rotation_angle.set(read.f());
        me.state.set(DriverState::all[read.b() as usize]);
    }
}

impl RotBlock for MassDriverBuild {
    /// `buildRotation()`
    fn build_rotation(&self) -> f32 {
        self.rotation_angle.get()
    }
}

#[allow(unused_variables)]
impl MassDriver {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<MassDriver>().expect("ClassCastException: not a MassDriver");
        use arc_core::graphics::g2d::{draw::Draw};
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts, y as f32 * ts, this_.range.get(), crate::graphics::pal::Pal::accent);
        Self::draw_link_preview(this, x, y);
        Draw::reset();
    }

    /// The tail of `drawPlace` shared with `PayloadMassDriver`: when a mass driver is selected while placing this one, draws a dotted line
    /// towards it while it is in range.
    pub fn draw_link_preview(this: &dyn BlockT, x: i32, y: i32) {
        use arc_core::graphics::g2d::lines::Lines;
        use arc_core::math::mathf::Mathf;
        use crate::vars::Vars;
        let ts = Vars::tilesize as f32;
        let range = (this as &dyn crate::ctype::content::ContentT).find_class::<MassDriver>().map_or_else(
            || (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_mass_driver::PayloadMassDriver>().expect("range").range.get(),
            |m| m.range.get(),
        );
        // check if a mass driver is selected while placing this driver
        let Some(input) = Vars::control().input_opt() else { return };
        if !input.config.is_shown() {
            return;
        }
        let Some(selected) = input.config.get_selected() else { return };
        if !crate::ctype::content::same(selected.block(), this.block().this()) || !selected.within_xy(x as f32 * ts, y as f32 * ts, range) {
            return;
        }

        // if so, draw a dotted line towards it while it is in range
        let sin = Mathf::absin(arc_core::util::time::Time::get().time, 6.0, 1.0);
        let offset = this.block().offset.get();
        let (mut vx, mut vy) = (x as f32 * ts + offset - selected.x(), y as f32 * ts + offset - selected.y());
        let limit = (this.block().size.get() as f32 / 2.0 + 1.0) * ts + sin + 0.5;
        let len = (vx * vx + vy * vy).sqrt();
        if len > limit {
            vx *= limit / len;
            vy *= limit / len;
        }
        let (x2, y2, x1, y1) = (x as f32 * ts - vx, y as f32 * ts - vy, selected.x() + vx, selected.y() + vy);
        let segs = (selected.dst_xy(x as f32 * ts, y as f32 * ts) / ts) as i32;

        Lines::stroke_color(4.0, &crate::graphics::pal::Pal::gray);
        Lines::dash_line(x1, y1, x2, y2, segs);
        Lines::stroke_color(2.0, &crate::graphics::pal::Pal::placing);
        Lines::dash_line(x1, y1, x2, y2, segs);
    }

}

#[allow(unused_variables)]
impl MassDriver {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<MassDriver>().expect("ClassCastException: not a MassDriver");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::shootRange(), a.range.get() / (crate::vars::Vars::tilesize as f32), StatUnit::blocks());
        let (reload, cap) = (a.reload.get(), a.item_capacity.get() as f32);
        stats.add(Stat::reload(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            table.add_str(&format!("{}{} ~ {} {}", arc_core::util::strings::Strings::auto_fixed(60.0 / reload, 2), StatUnit::perSecond().localized(), arc_core::util::strings::Strings::auto_fixed(cap * (60.0 / reload), 2), StatUnit::itemsSecond().localized()));
        }));
        stats.add_num(Stat::receiveRate(), 60.0, StatUnit::itemsSecond());
    }

}

impl MassDriver {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<MassDriver>().expect("MassDriver");
        vec![a.base_region.borrow().clone(), a.region.borrow().clone()]
    }
}
