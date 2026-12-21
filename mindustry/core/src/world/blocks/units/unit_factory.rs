// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/UnitFactory.java

#[allow(unused_imports)]
use arc_core::core::Core;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::ui::styles::Styles;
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
use crate::world::blocks::payloads::payload_block::PayloadBlockBuild;
use crate::world::blocks::payloads::payload::Payload;
use crate::world::blocks::payloads::unit_payload::UnitPayload;
use arc_core::events::Events;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use crate::ai::unit_command::UnitCommand;
use crate::game::event_type::UnitCreateEvent;
use crate::io::type_io::{JObj, TypeIO};
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::meta::block_status::BlockStatus;
use crate::type_::item::Item;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::units::unit_block::UnitBlock;

/// `UnitFactory`
pub struct UnitFactory {
    pub unit_block: UnitBlock,
    pub create_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub create_sound_volume: Cell<f32>,
    pub plans: RefCell<Vec<UnitPlan>>,
    pub capacities: RefCell<Vec<i32>>,
}

impl std::ops::Deref for UnitFactory {
    type Target = UnitBlock;

    fn deref(&self) -> &UnitBlock {
        &self.unit_block
    }
}

crate::impl_content!(UnitFactory, unit_block, UnitFactory::VT, unlockable);
crate::impl_block!(UnitFactory, UnitFactory::BVT);

impl UnitFactory {
    /// `afterPatch()`
    fn after_patch_factory(c: &dyn crate::ctype::content::ContentT) {
        c.find_class::<UnitFactory>().expect("ClassCastException: not a UnitFactory").init_capacities();
        (UnitBlock::VT.after_patch)(c);
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_factory,
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.units.UnitFactory", init: Self::init_content, ..UnitBlock::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
        icons: |this| {
            let f = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitFactory>().expect("ClassCastException: not a UnitFactory");
            vec![this.block().region.borrow().clone(), f.payload_block.out_region.borrow().clone(), f.payload_block.top_region.borrow().clone()]
        },
        get_plan_configs: |this, options| {
            use crate::ctype::unlockable_content::UnlockableExt;
            let f = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitFactory>().expect("UnitFactory");
            for plan in f.plans.borrow().iter() {
                if let Some(u) = plan.unit.filter(|u| !u.is_banned()) {
                    options.push(u as &'static dyn crate::ctype::unlockable_content::UnlockableT);
                }
            }
        },
        build_type: Some(UnitFactoryBuild::create),
        outputs_items: |_| false,
        check_content_array_capacity: |this, items, liquids| {
            (UnitBlock::BVT.check_content_array_capacity)(this, items, liquids);
            let f = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitFactory>().expect("ClassCastException: not a UnitFactory");
            f.capacities.borrow_mut().resize(items as usize, 0);
        },
        ..UnitBlock::BVT
    };

    /// The fields and the constructor body of `UnitFactory(String name)`.
    pub fn new_part(name: &str) -> UnitFactory {
        let this = UnitFactory {
            unit_block: UnitBlock::new_part(name),
            create_sound: RefCell::new(crate::gen_::Sounds::unitCreate()),
            create_sound_volume: Cell::new(1.0),
            plans: RefCell::new(Vec::new()),
            capacities: RefCell::new(Vec::new()),
        };
        this.update.set(true);
        this.has_power.set(true);
        this.has_items.set(true);
        this.solid.set(true);
        this.configurable.set(true);
        this.clear_on_double_tap.set(true);
        this.outputs_payload.set(true);
        this.rotate.set(true);
        this.region_rotated1.set(1);
        this.commandable.set(true);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopUnitBuilding();
        this.ambient_sound_volume.set(0.09);
        this.config(ConfigKind::Int, |tile, value| {
            let JObj::Int(i) = value else { return };
            let o = (tile.block() as &dyn ContentT).find_class::<UnitFactory>().expect("UnitFactory");
            if !o.configurable.get() {
                return;
            }
            let build = UnitFactoryBuild::of(&**tile);
            if build.current_plan.get() == *i {
                return;
            }
            build.current_plan.set(if *i < 0 || *i >= o.plans.borrow().len() as i32 { -1 } else { *i });
            UnitBuild::of(&**tile).progress.set(0.0);
            if let Some(cmd) = build.command.get() {
                let ok = build.unit().is_some_and(|u| u.commands.borrow().iter().any(|c| std::ptr::eq(*c, cmd)));
                if !ok {
                    build.command.set(None);
                }
            }
        });
        this.config(ConfigKind::UnitType, |tile, value| {
            let JObj::Content(c) = value else { return };
            let o = (tile.block() as &dyn ContentT).find_class::<UnitFactory>().expect("UnitFactory");
            if !o.configurable.get() {
                return;
            }
            let val = Vars::content().unit(c.id.get() as i32).expect("unit type");
            let next = o.plans.borrow().iter().position(|p| p.unit.is_some_and(|u| std::ptr::addr_eq(u as *const dyn UnitTypeT, val as *const dyn UnitTypeT))).map_or(-1, |n| n as i32);
            let build = UnitFactoryBuild::of(&**tile);
            if build.current_plan.get() == next {
                return;
            }
            build.current_plan.set(next);
            UnitBuild::of(&**tile).progress.set(0.0);
            if let Some(cmd) = build.command.get() {
                if !val.commands.borrow().iter().any(|c| std::ptr::eq(*c, cmd)) {
                    build.command.set(None);
                }
            }
        });
        this.config(ConfigKind::UnitCommand, |tile, value| {
            if let JObj::UnitCommand(cmd) = value {
                UnitFactoryBuild::of(&**tile).command.set(Some(*cmd));
            }
        });
        this.config_clear(|tile| UnitFactoryBuild::of(&**tile).command.set(None));

        // the item requirements of the current plan
        this.consume(crate::world::consumers::consume::leak(crate::world::consumers::consume_item_dynamic::ConsumeItemDynamic::new(std::rc::Rc::new(|e: &dyn crate::gen_::Buildingc| {
            let f = UnitFactoryBuild::of(e);
            let plans = f.outer.plans.borrow();
            let cp = f.current_plan.get();
            if cp != -1 { plans[std::cmp::min(cp as usize, plans.len() - 1)].requirements.clone() } else { Vec::new() }
        }))));
        this
    }

    /// `UnitFactory(String name)`
    pub fn new(name: &str) -> &'static UnitFactory {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `UnitFactory.UnitPlan`
#[derive(Clone)]
pub struct UnitPlan {
    pub unit: Option<&'static dyn crate::type_::unit_type::UnitTypeT>,
    pub requirements: Vec<crate::type_::item_stack::ItemStack>,
    pub time: f32,
}

impl UnitPlan {
    /// `UnitPlan(UnitType unit, float time, ItemStack[] requirements)`
    pub fn new(unit: &'static dyn crate::type_::unit_type::UnitTypeT, time: f32, requirements: Vec<crate::type_::item_stack::ItemStack>) -> UnitPlan {
        UnitPlan { unit: Some(unit), requirements, time }
    }

    /// `UnitPlan()`
    pub fn new_empty() -> UnitPlan {
        UnitPlan { unit: None, requirements: Vec::new(), time: 0.0 }
    }
}

impl UnitFactory {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<UnitFactory>().expect("UnitFactory");
        this.init_capacities();
        crate::world::block::Block::init_block(c);
    }

    /// `initCapacities()`
    pub fn init_capacities(&self) {
        let mut caps = vec![0; Vars::content().items().len()];
        self.item_capacity.set(10); // unit factories can't control their own capacity externally, setting the value does nothing
        for plan in self.plans.borrow().iter() {
            for stack in plan.requirements.iter() {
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
}

/// `UnitFactory.UnitFactoryBuild`
pub struct UnitFactoryBuild {
    pub unit_build: UnitBuild,
    /// the outer block (`UnitFactory.this`)
    pub outer: &'static UnitFactory,
    pub command_pos: Cell<Option<Vec2>>,
    pub command: Cell<Option<&'static UnitCommand>>,
    pub current_plan: Cell<i32>,
}

impl std::ops::Deref for UnitFactoryBuild {
    type Target = UnitBuild;

    fn deref(&self) -> &UnitBuild {
        &self.unit_build
    }
}

crate::gen_::building::impl_building!(UnitFactoryBuild, unit_build, UnitFactoryBuild::VT);

impl UnitFactoryBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        display: Self::display,
        draw: Self::draw,
        created: Self::created,
        get_command_position: |this| Self::of(this).command_pos.get(),
        on_command: Self::on_command,
        sense_object: Self::sense_object,
        sense: Self::sense,
        accept_payload: |_, _, _| false,
        config: |this| Some(JObj::Int(Self::of(this).current_plan.get())),
        update_tile: Self::update_tile,
        should_consume: Self::should_consume,
        status: Self::status,
        get_maximum_accepted: Self::get_maximum_accepted,
        accept_item: Self::accept_item,
        version: |_| 3,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "UnitFactoryBuild".to_string(),
        ..UnitBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let pb = PayloadBlockBuild::of(this);
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&o.unit_block.payload_block.out_region.borrow(), this.x(), this.y(), this.rotdeg());

        if me.current_plan.get() != -1 {
            let plan = o.plans.borrow()[me.current_plan.get() as usize].clone();
            let (progress, speed_scl, time) = (me.unit_build.progress.get(), me.unit_build.speed_scl.get(), me.unit_build.time.get());
            let rot = this.rotdeg();
            let me_rc = this.rc_buildingc().expect("ClassCastException: not a Building");
            Draw::draw(Layer::blockOver, std::rc::Rc::new(move || {
                Drawf::construct_content(&*me_rc, plan.unit.expect("NullPointerException: unit").unlockable(), rot - 90.0, progress / plan.time, speed_scl, time);
            }));
        }

        Draw::z(Layer::blockOver);

        pb.pay_rotation.set(this.rotdeg());
        PayloadBlockBuild::draw_payload(this);

        Draw::z(Layer::blockOver + 0.1);

        Draw::rect_region(&o.unit_block.payload_block.top_region.borrow(), this.x(), this.y());
    }

    /// The fields of a new `UnitFactoryBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnitFactoryBuild {
        let c: &'static dyn ContentT = outer;
        UnitFactoryBuild {
            unit_build: UnitBuild::new_part(outer),
            outer: c.find_class::<UnitFactory>().expect("ClassCastException: not a UnitFactory"),
            command_pos: Cell::new(None),
            command: Cell::new(None),
            current_plan: Cell::new(-1),
        }
    }

    /// `new UnitFactoryBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnitFactoryBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnitFactoryBuild {
        this.find_class::<UnitFactoryBuild>().expect("ClassCastException: not a UnitFactoryBuild")
    }

    /// `unit()`
    pub fn unit(&self) -> Option<&'static dyn UnitTypeT> {
        let cp = self.current_plan.get();
        if cp == -1 { None } else { self.outer.plans.borrow()[cp as usize].unit }
    }

    /// `fraction()`
    pub fn fraction(&self) -> f32 {
        let cp = self.current_plan.get();
        if cp == -1 { 0.0 } else { self.unit_build.progress.get() / self.outer.plans.borrow()[cp as usize].time }
    }

    /// `canSetCommand()`
    pub fn can_set_command(&self) -> bool {
        self.unit().is_some_and(|o| o.commands.borrow().len() > 1 && o.allow_change_commands.get())
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<Table>) {
        use arc_core::scene::ui::button_group::ButtonGroup;
        use arc_core::scene::ui::image_button::ImageButton;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let o = me.outer;
        let units: Vec<&'static dyn UnitTypeT> = o.plans.borrow().iter().filter_map(|p| p.unit).filter(|u| u.unlocked_now() && !u.is_banned()).collect();
        let Some(build) = this.rc_buildingc() else { return };

        if !units.is_empty() {
            let (b1, b2) = (build.clone(), build.clone());
            crate::world::blocks::item_selection::ItemSelection::build_table_block_size(
                this.block().this(),
                table,
                units.iter().map(|u| *u as &'static dyn crate::ctype::unlockable_content::UnlockableT).collect(),
                Rc::new(move || {
                    let me = Self::of(&*b1);
                    let cp = me.current_plan.get();
                    if cp == -1 { None } else { me.outer.plans.borrow()[cp as usize].unit.map(|u| u as &'static dyn crate::ctype::unlockable_content::UnlockableT) }
                }),
                Rc::new(move |unit| {
                    let Some(unit) = unit else { return };
                    let idx = Self::of(&*b2).outer.plans.borrow().iter().position(|p| p.unit.is_some_and(|u| std::ptr::addr_eq(u as *const dyn UnitTypeT, unit as *const dyn crate::ctype::unlockable_content::UnlockableT))).map_or(-1, |n| n as i32);
                    b2.configure(Some(JObj::Int(idx)));
                }),
                this.block().selection_rows.get(),
                this.block().selection_columns.get(),
            );

            table.row();

            let commands = Table::create();
            commands.top().left();

            let rebuild_commands: Rc<dyn Fn()> = {
                let (commands, build, nunits) = (commands.clone(), build.clone(), units.len() as i32);
                Rc::new(move || {
                    commands.clear();
                    commands.set_background(None);
                    let me = Self::of(&*build);
                    let unit = me.unit();
                    if let (Some(unit), true) = (unit, me.can_set_command()) {
                        commands.set_background(Some(Styles::black6()));
                        let group = ButtonGroup::<ImageButton>::new();
                        group.set_min_check_count(0);
                        let mut i = 0;
                        let columns = nunits.clamp(2, build.block().selection_columns.get());
                        let list: Vec<&'static UnitCommand> = unit.commands.borrow().clone();

                        commands.image_color(Some(Tex::whiteui()), Pal::gray).height(4.0).grow_x().colspan(columns).row();

                        for item in list.iter().copied() {
                            let b3 = build.clone();
                            let button = commands
                                .button_icon_style_size(Some(item.get_icon()), Styles::clear_none_togglei(), 40.0, Rc::new(move || b3.configure(Some(JObj::UnitCommand(item)))))
                                .tooltip(&item.localized())
                                .group(&group)
                                .get();

                            let (bw, b4) = (Rc::downgrade(&button), build.clone());
                            button.update(Rc::new(move || {
                                if let Some(button) = bw.upgrade() {
                                    let me = Self::of(&*b4);
                                    button.set_checked(me.command.get().is_some_and(|c| std::ptr::eq(c, item)) || (me.command.get().is_none() && unit.default_command.get().is_some_and(|d| std::ptr::eq(d, item))));
                                }
                            }));

                            i += 1;
                            if i % columns == 0 {
                                commands.row();
                            }
                        }

                        if (list.len() as i32) < columns {
                            for _ in 0..(columns - list.len() as i32) {
                                commands.add_empty().size(40.0);
                            }
                        }
                    }
                })
            };

            rebuild_commands();

            table.row();

            table.add(commands).fill_x().left();
        } else {
            table.table_background_cons(Some(Styles::black3()), |t| {
                t.add_str("@none").color(&arc_core::graphics::color::Color::lightGray);
            });
        }
    }

    /// `display(Table table)`
    pub fn display(this: &dyn Buildingc, table: &Rc<Table>) {
        use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
        (Building::VT.display)(this, table);
        let Some(build) = this.rc_buildingc() else { return };

        table.row();
        table
            .table_cons(move |t| {
                t.left();
                let b = build.clone();
                let image = t.image(None).size(32.0).pad_bottom(-4.0).pad_right(2.0).get();
                let iw = Rc::downgrade(&image);
                image.update(Rc::new(move || {
                    let Some(i) = iw.upgrade() else { return };
                    let me = Self::of(&*b);
                    let cp = me.current_plan.get();
                    if cp == -1 {
                        i.set_drawable(Some(Icon::cancel()));
                        i.set_color(&arc_core::graphics::color::Color::lightGray);
                    } else {
                        let icon = me.outer.plans.borrow()[cp as usize].unit.and_then(|u| u.unit_type().ui_icon.borrow().clone()).unwrap_or_default();
                        i.set_drawable(Some(Rc::new(TextureRegionDrawable::new_region(&icon))));
                        i.set_color(&arc_core::graphics::color::Color::white);
                    }
                    i.set_scaling(arc_core::util::scaling::Scaling::fit);
                }));
                let b = build.clone();
                t.label(Rc::new(move || {
                    let me = Self::of(&*b);
                    let cp = me.current_plan.get();
                    if cp == -1 { Core::bundle().get("none") } else { me.outer.plans.borrow()[cp as usize].unit.map(|u| u.unit_type().localized_name.borrow().clone()).unwrap_or_default() }
                }))
                .wrap()
                .width(230.0)
                .color(&arc_core::graphics::color::Color::lightGray);
            })
            .left();
    }

    /// `created()`
    pub fn created(this: &dyn Buildingc) {
        let me = Self::of(this);
        if me.current_plan.get() == -1 {
            me.current_plan.set(me.outer.plans.borrow().iter().position(|u| u.unit.is_some()).map_or(-1, |n| n as i32));
        }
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

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> crate::logic::senseable::Sensed {
        if sensor == LAccess::config {
            let me = Self::of(this);
            return crate::logic::senseable::Sensed::Value(me.unit().map(|u| crate::logic::l_var::LObj::Content(u)));
        }
        (UnitBuild::VT.sense_object)(this, sensor)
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

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let ub = UnitBuild::of(this);
        let pb = PayloadBlockBuild::of(this);

        if !o.configurable.get() {
            me.current_plan.set(0);
        }

        if me.current_plan.get() < 0 || me.current_plan.get() >= o.plans.borrow().len() as i32 {
            me.current_plan.set(-1);
        }

        if this.efficiency() > 0.0 && me.current_plan.get() != -1 {
            let speed = Vars::state().rules.unit_build_speed(this.team());
            ub.time.set(ub.time.get() + this.edelta() * ub.speed_scl.get() * speed);
            ub.progress.set(ub.progress.get() + this.edelta() * speed);
            ub.speed_scl.set(Mathf::lerp_delta(ub.speed_scl.get(), 1.0, 0.05));
        } else {
            ub.speed_scl.set(Mathf::lerp_delta(ub.speed_scl.get(), 0.0, 0.05));
        }

        PayloadBlockBuild::move_out_payload(this);

        if me.current_plan.get() != -1 && pb.payload.borrow().is_none() {
            let (unit_type, time) = {
                let plans = o.plans.borrow();
                let plan = &plans[me.current_plan.get() as usize];
                (plan.unit.expect("unit"), plan.time)
            };

            // make sure to reset plan when the unit got banned after placement
            if unit_type.is_banned() {
                me.current_plan.set(-1);
                return;
            }

            if ub.progress.get() >= time {
                ub.progress.set(ub.progress.get() % 1.0);

                let unit = unit_type.create(this.team());
                if unit.is_commandable() {
                    // a unit that was spawned can/should receive the same command
                    let ai = unit.command();
                    if let Some(pos) = me.command_pos.get() {
                        crate::ai::types::command_ai::CommandAI::command_position(&*ai, Some(pos));
                    }
                    let cmd = if me.command.get().is_none() { unit.type_().default_command.get() } else { me.command.get() };
                    if let Some(cmd) = cmd {
                        ai.set_command(cmd);
                    }
                }

                o.create_sound.borrow().at_pos_volume(this, 1.0 + Mathf::range(0.06), o.create_sound_volume.get());
                *pb.payload.borrow_mut() = Some(Rc::new(UnitPayload::new(unit.clone())) as Rc<dyn Payload>);
                *pb.pay_vector.borrow_mut() = Vec2::new(0.0, 0.0);
                this.consume();
                Events::fire(&UnitCreateEvent { unit, spawner: this.rc_buildingc(), spawner_unit: None });
            }

            ub.progress.set(Mathf::clamp(ub.progress.get(), 0.0, time));
        } else {
            ub.progress.set(0.0);
        }
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        if Self::of(this).current_plan.get() == -1 {
            return false;
        }
        this.enabled() && PayloadBlockBuild::of(this).payload.borrow().is_none() && this.team().activate_unit_factories()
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
        let me = Self::of(this);
        let cap = me.outer.capacities.borrow().get(item.id.get() as usize).copied().unwrap_or(0);
        Mathf::round(cap as f32 * Vars::state().rules.unit_cost(this.team()))
    }

    /// `acceptItem(Building source, Item item)`
    pub fn accept_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, item: &'static Item) -> bool {
        let me = Self::of(this);
        let cp = me.current_plan.get();
        cp != -1 && this.items().as_ref().unwrap().get(item) < Self::get_maximum_accepted(this, item) && me.outer.plans.borrow()[cp as usize].requirements.iter().any(|s| std::ptr::eq(s.item, item))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (UnitBuild::VT.write)(this, write);
        let me = Self::of(this);
        write.f(UnitBuild::of(this).progress.get());
        write.s(me.current_plan.get());
        TypeIO::write_vec_nullable(write, me.command_pos.get());
        TypeIO::write_command(write, me.command.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (UnitBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        UnitBuild::of(this).progress.set(read.f());
        me.current_plan.set(read.s() as i32);
        if revision >= 2 {
            me.command_pos.set(TypeIO::read_vec_nullable(read));
        }
        if revision >= 3 {
            me.command.set(TypeIO::read_command(read));
        }
    }
}

#[allow(unused_variables)]
impl UnitFactory {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let pb = (this as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::payloads::payload_block::PayloadBlock>().expect("PayloadBlock");
        use arc_core::graphics::g2d::draw::Draw;
        let rot = (plan.rotation.get() * 90) as f32;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&pb.out_region.borrow(), plan.drawx(), plan.drawy(), rot);
        Draw::rect_region(&pb.top_region.borrow(), plan.drawx(), plan.drawy());
    }

}

#[allow(unused_variables)]
impl UnitFactory {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (UnitBlock::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitFactory>().expect("ClassCastException: not a UnitFactory");
        a.add_bar("progress", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.progress", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(UnitFactoryBuild::of(&*e1).fraction() * 100.0, 0))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || UnitFactoryBuild::of(&*e2).fraction()),
            ))
        }));
        a.add_bar("units", crate::world::block::unit_cap_bar(std::rc::Rc::new(|e| UnitFactoryBuild::of(&**e).unit())));
    }

}

#[allow(unused_variables)]
impl UnitFactory {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<UnitFactory>().expect("ClassCastException: not a UnitFactory");
        (UnitBlock::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.remove(Stat::itemCapacity());
        let plans: Vec<(Option<&'static dyn crate::type_::unit_type::UnitTypeT>, Vec<crate::type_::item_stack::ItemStack>, f32)> = a.plans.borrow().iter().map(|p| (p.unit, p.requirements.clone(), p.time)).collect();
        stats.add(Stat::output(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            use arc_core::scene::element::ElementRef;
            use arc_core::util::scaling::Scaling;
            use crate::ctype::unlockable_content::UnlockableExt;
            table.row();
            for (unit, requirements, time) in &plans {
                let (unit, requirements, time) = (unit.expect("unit"), requirements.clone(), *time);
                let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = unit;
                table.table_background_cons(Some(crate::ui::styles::Styles::gray_panel()), move |t| {
                    if unit.is_banned() {
                        t.image_color(Some(crate::gen_::Icon::cancel()), crate::graphics::pal::Pal::remove).size(40.0);
                        return;
                    }
                    if u.unlocked_now() {
                        let icon = u.unlockable_part().ui_icon.borrow().clone().unwrap_or_default();
                        t.image_region(&icon).size(40.0).pad(10.0).left().scaling(Scaling::fit).with(|i| StatValues::with_tooltip_default(&(i.clone() as ElementRef), Some(u)));
                        t.table_cons(|info| {
                            info.add_str(&u.unlockable_part().localized_name.borrow()).left();
                            info.row();
                            info.add_str(&format!("{} {}", arc_core::util::strings::Strings::auto_fixed(time / 60.0, 1), arc_core::core::Core::bundle().get("unit.seconds"))).color(&arc_core::graphics::color::Color::lightGray);
                        })
                        .left();
                        t.table_cons(|req| {
                            req.right();
                            for (i, stack) in requirements.iter().enumerate() {
                                if i % 6 == 0 {
                                    req.row();
                                }
                                req.add(StatValues::display_item_float(stack.item, stack.amount as f32, time, true)).pad(5.0);
                            }
                        })
                        .right()
                        .grow()
                        .pad(10.0);
                    } else {
                        t.image_color(Some(crate::gen_::Icon::lock()), crate::graphics::pal::Pal::darkerGray).size(40.0);
                    }
                })
                .grow_x()
                .pad(5.0);
                table.row();
            }
        }));
    }

}

#[allow(unused_variables, unused_imports)]
impl UnitFactoryBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        (UnitBuild::VT.draw_select)(this);
        let plans = me.outer.plans.borrow();
        let cp = me.current_plan.get();
        if plans.len() > 1 && cp != -1 && (cp as usize) < plans.len() {
            this.draw_item_selection(plans[cp as usize].unit.map(|u| u.unlockable_part()));
        }
    }
}
