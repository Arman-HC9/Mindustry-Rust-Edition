// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/Reconstructor.java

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
use crate::logic::l_access::LAccess;
use crate::world::blocks::units::unit_block::UnitBuild;
use crate::world::blocks::payloads::payload_block::{PayloadBlockBuild, PayloadBlockBuildVt};
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use arc_core::events::Events;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use crate::ai::unit_command::UnitCommand;
use crate::game::event_type::UnitCreateEvent;
use crate::gen_::Unitc;
use crate::io::type_io::{JObj, TypeIO};
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::meta::block_status::BlockStatus;
use crate::type_::item::Item;
use crate::content::fx::Fx;
use crate::entities::effect_class::Effect;
use crate::world::consumers::consume_items::ConsumeItems;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::units::unit_block::UnitBlock;

/// `Reconstructor`
pub struct Reconstructor {
    pub unit_block: UnitBlock,
    pub construct_time: Cell<f32>,
    pub create_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub create_sound_volume: Cell<f32>,
    pub show_all_commands: Cell<bool>,
    pub upgrades: RefCell<Vec<Vec<&'static dyn crate::type_::unit_type::UnitTypeT>>>,
    pub capacities: RefCell<Vec<i32>>,
}

impl std::ops::Deref for Reconstructor {
    type Target = UnitBlock;

    fn deref(&self) -> &UnitBlock {
        &self.unit_block
    }
}

crate::impl_content!(Reconstructor, unit_block, Reconstructor::VT, unlockable);
crate::impl_block!(Reconstructor, Reconstructor::BVT);

impl Reconstructor {
    /// `afterPatch()`
    fn after_patch_reconstructor(c: &dyn crate::ctype::content::ContentT) {
        c.find_class::<Reconstructor>().expect("ClassCastException: not a Reconstructor").init_capacities();
        (UnitBlock::VT.after_patch)(c);
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_reconstructor,
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.units.Reconstructor", init: Self::init_content, ..UnitBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        check_content_array_capacity: |this, items, liquids| {
            (UnitBlock::BVT.check_content_array_capacity)(this, items, liquids);
            (this as &dyn ContentT).find_class::<Reconstructor>().expect("ClassCastException: not a Reconstructor").capacities.borrow_mut().resize(items as usize, 0);
        },
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
 build_type: Some(ReconstructorBuild::create), ..UnitBlock::BVT };

    /// The fields and the constructor body of `Reconstructor(String name)`.
    pub fn new_part(name: &str) -> Reconstructor {
        let this = Reconstructor {
            unit_block: UnitBlock::new_part(name),
            construct_time: Cell::new((60 * 2) as f32),
            create_sound: RefCell::new(crate::gen_::Sounds::unitCreate()),
            create_sound_volume: Cell::new(1.0),
            show_all_commands: Cell::new(true),
            upgrades: RefCell::new(Vec::new()),
            capacities: RefCell::new(Vec::new()),
        };
        this.region_rotated1.set(1);
        this.region_rotated2.set(2);
        this.commandable.set(true);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopUnitBuilding();
        this.configurable.set(true);
        this.config(ConfigKind::UnitCommand, |tile, value| {
            if let JObj::UnitCommand(cmd) = value {
                ReconstructorBuild::of(&**tile).command.set(Some(*cmd));
            }
        });
        this.config_clear(|tile| ReconstructorBuild::of(&**tile).command.set(None));
        this
    }

    /// `Reconstructor(String name)`
    pub fn new(name: &str) -> &'static Reconstructor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Reconstructor {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<Reconstructor>().expect("Reconstructor");
        this.init_capacities();
        crate::world::block::Block::init_block(c);
    }

    /// `initCapacities()`
    pub fn init_capacities(&self) {
        let mut caps = vec![0; Vars::content().items().len()];
        self.item_capacity.set(10);

        if let Some(c) = self.find_consumer(|c| c.as_any().is::<ConsumeItems>()) {
            let cons = c.as_any().downcast_ref::<ConsumeItems>().unwrap();
            for stack in cons.items.borrow().iter() {
                let id = stack.item.id.get() as usize;
                caps[id] = std::cmp::max(caps[id], stack.amount * 2);
                self.item_capacity.set(std::cmp::max(self.item_capacity.get(), stack.amount * 2));
            }
        }
        *self.capacities.borrow_mut() = caps;

        for c in self.consume_builder.borrow().iter() {
            *c.consume().multiplier.borrow_mut() = Rc::new(|b: &dyn Buildingc| Vars::state().rules.unit_cost(b.team()));
        }
    }

    /// `addUpgrade(UnitType from, UnitType to)`
    pub fn add_upgrade(&self, from: &'static dyn UnitTypeT, to: &'static dyn UnitTypeT) {
        self.upgrades.borrow_mut().push(vec![from, to]);
    }

    /// `upgrade(UnitType type)`
    pub fn upgrade(&self, type_: &dyn UnitTypeT) -> Option<&'static dyn UnitTypeT> {
        self.upgrades.borrow().iter().find(|u| std::ptr::addr_eq(u[0] as *const dyn UnitTypeT, type_ as *const dyn UnitTypeT)).map(|u| u[1])
    }
}

/// `Reconstructor.ReconstructorBuild`
pub struct ReconstructorBuild {
    pub unit_build: UnitBuild,
    /// the outer block (`Reconstructor.this`)
    pub outer: &'static Reconstructor,
    pub command_pos: Cell<Option<Vec2>>,
    pub command: Cell<Option<&'static UnitCommand>>,
    pub constructing_flag: Cell<bool>,
}

impl std::ops::Deref for ReconstructorBuild {
    type Target = UnitBuild;

    fn deref(&self) -> &UnitBuild {
        &self.unit_build
    }
}

crate::gen_::building::impl_building!(ReconstructorBuild, unit_build, ReconstructorBuild::VT);

impl ReconstructorBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if Self::can_set_command(this) { (Building::VT.get_cursor)(this) } else { arc_core::graphics_class::SystemCursor::arrow },
        draw: Self::draw,
        should_show_configure: |this, _| Self::can_set_command(this),
        build_configuration: Self::build_configuration,
        get_command_position: |this| Self::of(this).command_pos.get(),
        on_command: Self::on_command,
        accept_payload: Self::accept_payload,
        status: Self::status,
        get_maximum_accepted: Self::get_maximum_accepted,
        overwrote: Self::overwrote,
        sense_object: Self::sense_object,
        update_tile: Self::update_tile,
        sense: Self::sense,
        should_consume: |this| Self::of(this).constructing_flag.get() && this.enabled() && this.team().activate_unit_factories(),
        config: |this| Self::of(this).command.get().map(|c| JObj::UnitCommand(c)),
        version: |_| 3,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ReconstructorBuild".to_string(),
        ..UnitBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let pbk = &o.unit_block.payload_block;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());

        // draw input
        let mut fallback = true;
        for i in 0..4 {
            if PayloadBlockBuild::blends(this, i) && i != this.rotation() {
                Draw::rect_rot(&pbk.in_region.borrow(), this.x(), this.y(), (i * 90 - 180) as f32);
                fallback = false;
            }
        }
        if fallback {
            Draw::rect_rot(&pbk.in_region.borrow(), this.x(), this.y(), (this.rotation() * 90) as f32);
        }

        Draw::rect_rot(&pbk.out_region.borrow(), this.x(), this.y(), this.rotdeg());

        if me.constructing(this) && PayloadBlockBuild::of(this).has_arrived() {
            let payload = PayloadBlockBuild::of(this).payload.borrow().clone().expect("NullPointerException: payload");
            let pay = payload.as_any().downcast_ref::<UnitPayload>().expect("UnitPayload");
            let (x, y) = (this.x(), this.y());
            let (progress, speed_scl, time) = (me.unit_build.progress.get(), me.unit_build.speed_scl.get(), me.unit_build.time.get());
            let construct_time = o.construct_time.get();
            let utype = pay.unit.type_();
            let upgrade = o.upgrade(utype).expect("NullPointerException: upgrade");
            let prot = payload.rotation();
            let me_rc = this.rc_buildingc().expect("ClassCastException: not a Building");
            Draw::draw(Layer::blockOver, std::rc::Rc::new(move || {
                Draw::alpha(1.0 - progress / construct_time);
                Draw::rect_rot(&utype.full_icon.borrow().clone().expect("NullPointerException: fullIcon"), x, y, prot - 90.0);
                Draw::reset();
                Drawf::construct_content(&*me_rc, upgrade.unlockable(), prot - 90.0, progress / construct_time, speed_scl, time);
            }));
        } else {
            Draw::z(Layer::blockOver);

            PayloadBlockBuild::draw_payload(this);
        }

        Draw::z(Layer::blockOver + 0.1);
        Draw::rect_region(&pbk.top_region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `ReconstructorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ReconstructorBuild {
        let c: &'static dyn ContentT = outer;
        ReconstructorBuild {
            unit_build: { let u = UnitBuild::new_part(outer); u.payload_block_build.pvt.set(&ReconstructorBuild::PVT); u },
            outer: c.find_class::<Reconstructor>().expect("ClassCastException: not a Reconstructor"),
            command_pos: Cell::new(None),
            command: Cell::new(None),
            constructing_flag: Cell::new(false),
        }
    }

    /// `new ReconstructorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ReconstructorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ReconstructorBuild {
        this.find_class::<ReconstructorBuild>().expect("ClassCastException: not a ReconstructorBuild")
    }

    pub const PVT: PayloadBlockBuildVt = PayloadBlockBuildVt { accept_unit_payload: Self::accept_unit_payload, ..UnitBuild::PVT };

    /// `acceptUnitPayload(Unit unit)`
    pub fn accept_unit_payload(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) -> bool {
        let me = Self::of(this);
        me.has_upgrade(this, unit.type_()) && !me.outer.upgrade(unit.type_()).is_some_and(|u| u.is_banned())
    }

    /// `onCommand(Vec2 target)`
    pub fn on_command(this: &dyn Buildingc, target: Vec2) {
        let me = Self::of(this);
        let mut t = target;
        if let Some(cmd) = me.command.get() {
            if cmd.snap_to_building.get() {
                if let Some(build) = Vars::world().build_world(t.x, t.y) {
                    if std::ptr::eq(build.team(), this.team()) {
                        t.x = build.x();
                        t.y = build.y();
                    }
                }
            }
        }
        me.command_pos.set(Some(t));
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::scene::element::ElementExt;
        use arc_core::scene::ui::button_group::ButtonGroup;
        use arc_core::scene::ui::image_button::ImageButton;
        let me = Self::of(this);
        let unit = me.unit(this);

        if !me.outer.show_all_commands.get() && unit.is_none() {
            return;
        }
        let Some(build) = this.rc_buildingc() else { return };

        let group = ButtonGroup::<ImageButton>::new();
        group.set_min_check_count(0);
        let mut i = 0;
        let columns = 5;

        table.set_background(Some(crate::ui::styles::Styles::black6()));

        let list: Vec<&'static UnitCommand> = match unit {
            None => Vars::content().unit_commands(),
            Some(u) => u.commands.borrow().clone(),
        };
        for item in list {
            let b2 = build.clone();
            let button = table
                .button_icon_style_size(
                    Some(item.get_icon()),
                    crate::ui::styles::Styles::clear_none_togglei(),
                    44.0,
                    Rc::new(move || {
                        b2.configure(Some(JObj::UnitCommand(item)));
                        b2.deselect();
                    }),
                )
                .tooltip(&item.localized())
                .group(&group)
                .get();

            let (bw, b3) = (Rc::downgrade(&button), build.clone());
            button.update(Rc::new(move || {
                if let Some(button) = bw.upgrade() {
                    let me = Self::of(&*b3);
                    button.set_checked(me.command.get().is_some_and(|c| std::ptr::eq(c, item)) || (me.command.get().is_none() && unit.is_some_and(|u| u.default_command.get().is_some_and(|d| std::ptr::eq(d, item)))));
                }
            }));

            i += 1;
            if i % columns == 0 {
                table.row();
            }
        }
    }

    /// `canSetCommand()`
    pub fn can_set_command(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let output = me.unit(this);
        if me.outer.show_all_commands.get() {
            output.is_none_or(|o| o.allow_change_commands.get())
        } else {
            output.is_some_and(|o| o.commands.borrow().len() > 1)
        }
    }

    /// `acceptPayload(Building source, Payload payload)`
    pub fn accept_payload(this: &dyn Buildingc, source: &Rc<dyn Buildingc>, payload: &Rc<dyn Payload>) -> bool {
        let pb = PayloadBlockBuild::of(this);
        let Some(pay) = payload.as_any().downcast_ref::<UnitPayload>() else { return false };
        let same_src = std::ptr::addr_eq(Rc::as_ptr(source), this as *const dyn Buildingc);
        if !(pb.payload.borrow().is_none() && (this.enabled() || same_src) && this.relative_to_build(&**source) as i32 != this.rotation()) {
            return false;
        }

        let upgrade = Self::of(this).outer.upgrade(pay.unit.type_());
        use crate::ctype::unlockable_content::UnlockableExt;
        if let Some(u) = upgrade {
            // (`UnitPayload.showOverlay(TextureRegionDrawable)` ignores the headless game, where the icons are not loaded)
            if !u.unlocked_now_host() && !this.team().is_ai() && !Vars::headless() {
                // flash "not researched"
                if let Some(r) = crate::gen_::Icon::tree().as_texture_region_drawable().and_then(|d| d.get_region()) {
                    pay.show_overlay(r);
                }
                arc_core::events::Events::fire_enum(crate::game::event_type::Trigger::cannotUpgrade);
            }

            if u.is_banned() && !Vars::headless() {
                // flash an X, meaning 'banned'
                if let Some(r) = crate::gen_::Icon::cancel().as_texture_region_drawable().and_then(|d| d.get_region()) {
                    pay.show_overlay(r);
                }
            }
        }
        upgrade.is_some_and(|u| (this.team().is_ai() || u.unlocked_now_host()) && !u.is_banned())
    }

    /// `status()`
    pub fn status(this: &dyn Buildingc) -> BlockStatus {
        if !this.team().activate_unit_factories() {
            return BlockStatus::inactiveUnitFactory;
        }
        (UnitBuild::VT.status)(this)
    }

    /// `getMaximumAccepted(Item item)`
    pub fn get_maximum_accepted(this: &dyn Buildingc, item: &'static Item) -> i32 {
        let cap = Self::of(this).outer.capacities.borrow().get(item.id.get() as usize).copied().unwrap_or(0);
        Mathf::round(cap as f32 * Vars::state().rules.unit_cost(this.team()))
    }

    /// `overwrote(Seq<Building> builds)`
    pub fn overwrote(this: &dyn Buildingc, builds: &arc_core::struct_::seq::Seq<Rc<dyn Buildingc>>) {
        if builds.size() > 0 {
            let first = builds.first();
            if std::ptr::addr_eq(first.block() as *const dyn BlockT, this.block() as *const dyn BlockT) {
                if let (Some(a), Some(b)) = (this.items().as_ref(), first.items().as_ref()) {
                    a.add_module(b);
                }
            }
        }
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> crate::logic::senseable::Sensed {
        if sensor == LAccess::config {
            return crate::logic::senseable::Sensed::Value(Self::of(this).unit(this).map(|u| crate::logic::l_var::LObj::Content(u)));
        }
        (UnitBuild::VT.sense_object)(this, sensor)
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let ub = UnitBuild::of(this);
        let pb = PayloadBlockBuild::of(this);

        me.constructing_flag.set(me.constructing(this));
        let mut valid = false;

        let payload = pb.payload.borrow().clone();
        if let Some(payload) = payload {
            let pay = payload.as_any().downcast_ref::<UnitPayload>().expect("UnitPayload");
            if !me.has_upgrade(this, pay.unit.type_()) {
                PayloadBlockBuild::move_out_payload(this);
            } else if PayloadBlockBuild::move_in_payload(this) {
                // update progress
                if this.efficiency() > 0.0 {
                    valid = true;
                    ub.progress.set(ub.progress.get() + this.edelta() * Vars::state().rules.unit_build_speed(this.team()));
                }

                // upgrade the unit
                if ub.progress.get() >= o.construct_time.get() {
                    let upgraded = o.upgrade(pay.unit.type_()).expect("upgrade").create(pay.unit.team());
                    if upgraded.is_commandable() {
                        let ai = upgraded.command();
                        if let Some(pos) = me.command_pos.get() {
                            crate::ai::types::command_ai::CommandAI::command_position(&*ai, Some(pos));
                        }
                        let cmd = if me.command.get().is_none() { upgraded.type_().default_command.get() } else { me.command.get() };
                        if let Some(cmd) = cmd {
                            ai.set_command(cmd);
                        }
                    }
                    o.create_sound.borrow().at_pos_volume(this, 1.0 + Mathf::range(0.06), o.create_sound_volume.get());
                    ub.progress.set(ub.progress.get() % 1.0);
                    Effect::shake(2.0, 3.0, this);
                    Fx::producesmoke().at_pos(this);
                    this.consume();
                    *pb.payload.borrow_mut() = Some(Rc::new(UnitPayload::new(upgraded.clone())) as Rc<dyn Payload>);
                    Events::fire(&UnitCreateEvent { unit: upgraded, spawner: this.rc_buildingc(), spawner_unit: None });
                }
            }
        }

        ub.speed_scl.set(Mathf::lerp_delta(ub.speed_scl.get(), Mathf::num(valid) as f32, 0.05));
        ub.time.set(ub.time.get() + this.edelta() * ub.speed_scl.get() * Vars::state().rules.unit_build_speed(this.team()));
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::progress {
            return Mathf::clamp01(me.fraction()) as f64;
        }
        if sensor == LAccess::itemCapacity {
            return Mathf::round(this.block().item_capacity.get() as f32 * Vars::state().rules.unit_cost(this.team())) as f64;
        }
        (UnitBuild::VT.sense)(this, sensor)
    }

    /// `fraction()`
    pub fn fraction(&self) -> f32 {
        self.unit_build.progress.get() / self.outer.construct_time.get()
    }

    fn payload_unit_type(this: &dyn Buildingc) -> Option<&'static dyn UnitTypeT> {
        PayloadBlockBuild::of(this).payload.borrow().as_ref().and_then(|p| p.as_any().downcast_ref::<UnitPayload>().map(|u| u.unit.type_()))
    }

    /// `unit()`
    pub fn unit(&self, this: &dyn Buildingc) -> Option<&'static dyn UnitTypeT> {
        use crate::ctype::unlockable_content::UnlockableExt;
        let t = self.outer.upgrade(Self::payload_unit_type(this)?);
        t.filter(|t| t.unlocked_now_host() || this.team().is_ai())
    }

    /// `constructing()`
    pub fn constructing(&self, this: &dyn Buildingc) -> bool {
        Self::payload_unit_type(this).is_some_and(|t| self.has_upgrade(this, t))
    }

    /// `hasUpgrade(UnitType type)`
    pub fn has_upgrade(&self, this: &dyn Buildingc, type_: &dyn UnitTypeT) -> bool {
        use crate::ctype::unlockable_content::UnlockableExt;
        let t = self.outer.upgrade(type_);
        t.is_some_and(|t| t.unlocked_now_host() || this.team().is_ai()) && !type_.is_banned()
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (UnitBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.f(UnitBuild::of(this).progress.get());
        TypeIO::write_vec_nullable(write, me.command_pos.get());
        TypeIO::write_command(write, me.command.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (UnitBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        if revision >= 1 {
            UnitBuild::of(this).progress.set(read.f());
        }
        if revision >= 2 {
            me.command_pos.set(TypeIO::read_vec_nullable(read));
        }
        if revision >= 3 {
            me.command.set(TypeIO::read_command(read));
        }
    }
}

#[allow(unused_variables)]
impl Reconstructor {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        use arc_core::graphics::g2d::draw::Draw;
        let rot = (plan.rotation.get() * 90) as f32;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&pb.in_region.borrow(), plan.drawx(), plan.drawy(), rot);
        Draw::rect_rot(&pb.out_region.borrow(), plan.drawx(), plan.drawy(), rot);
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

#[allow(unused_variables)]
impl Reconstructor {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (UnitBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Reconstructor>().expect("ClassCastException: not a Reconstructor");
        a.add_bar("progress", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.progress", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(ReconstructorBuild::of(&*e1).fraction() * 100.0, 0))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || ReconstructorBuild::of(&*e2).fraction()),
            ))
        }));
        a.add_bar("units", crate::world::block::unit_cap_bar(std::rc::Rc::new(|e| ReconstructorBuild::of(&**e).unit(&**e))));
    }

}

#[allow(unused_variables)]
impl Reconstructor {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Reconstructor>().expect("ClassCastException: not a Reconstructor");
        a.stats.borrow_mut().time_period = a.construct_time.get();
        (UnitBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_num(Stat::productionTime(), a.construct_time.get() / 60.0, StatUnit::seconds());
        let upgrades: Vec<Vec<&'static dyn crate::type_::unit_type::UnitTypeT>> = a.upgrades.borrow().clone();
        stats.add(Stat::output(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            use arc_core::scene::element::ElementRef;
            use arc_core::util::scaling::Scaling;
            use crate::ctype::unlockable_content::UnlockableExt;
            table.row();
            for upgrade in &upgrades {
                let (u0, u1): (&'static dyn crate::ctype::unlockable_content::UnlockableT, &'static dyn crate::ctype::unlockable_content::UnlockableT) = (upgrade[0], upgrade[1]);
                if u0.unlocked_now() && u1.unlocked_now() {
                    table.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), |t| {
                        t.left();
                        t.image_region(&u0.unlockable_part().ui_icon.borrow().clone().unwrap_or_default()).size(40.0).pad(10.0).left().scaling(Scaling::fit).with(|i| StatValues::with_tooltip_default(&(i.clone() as ElementRef), Some(u0)));
                        t.table_cons(|info| {
                            info.add_str(&u0.unlockable_part().localized_name.borrow()).left();
                            info.row();
                        })
                        .pad(10.0)
                        .left();
                    })
                    .fill()
                    .pad_top(5.0)
                    .pad_bottom(5.0);
                    table.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), |t| {
                        t.image_color(Some(crate::gen_::Icon::right()), crate::graphics::pal::Pal::darkishGray).size(40.0).pad(10.0);
                    })
                    .fill()
                    .pad_top(5.0)
                    .pad_bottom(5.0);
                    table.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), |t| {
                        t.left();
                        t.image_region(&u1.unlockable_part().ui_icon.borrow().clone().unwrap_or_default()).size(40.0).pad(10.0).right().scaling(Scaling::fit).with(|i| StatValues::with_tooltip_default(&(i.clone() as ElementRef), Some(u1)));
                        t.table_cons(|info| {
                            info.add_str(&u1.unlockable_part().localized_name.borrow()).right();
                            info.row();
                        })
                        .pad(10.0)
                        .right();
                    })
                    .fill()
                    .pad_top(5.0)
                    .pad_bottom(5.0);
                    table.row();
                }
            }
        }));
    }

}

impl Reconstructor {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Reconstructor>().expect("Reconstructor");
        vec![a.region.borrow().clone(), a.in_region.borrow().clone(), a.out_region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
