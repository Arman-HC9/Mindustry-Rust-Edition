// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/TargetDummy.java

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::fx::Fx;
use crate::game::team::Team;
use crate::gen_::{Entityc, Unitc};
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use crate::world::blocks::unit_tether_block::UnitTetherBlock;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `TargetDummy`
#[mindustry_attrs::loads]
pub struct TargetDummy {
    pub block: Block,
    pub dps_update_time: Cell<i32>,
    pub pull_scale: Cell<f32>,
    pub empty_str: RefCell<String>,
    #[load("@-tether-end", fallback = "@")]
    pub tether_end: RefCell<TextureRegion>,
    #[load("@-tether", fallback = "@")]
    pub tether: RefCell<TextureRegion>,
    #[load("@-preview", fallback = "@")]
    pub preview_region: RefCell<TextureRegion>,
    pub unit_type: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
}

impl std::ops::Deref for TargetDummy {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(TargetDummy, block, TargetDummy::VT, unlockable);
crate::impl_block!(TargetDummy, TargetDummy::BVT);

impl TargetDummy {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.defense.TargetDummy", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,
        draw_default_plan_region: Self::draw_default_plan_region_vt,
 build_type: Some(TargetDummyBuild::create), ..Block::BVT };
    pub const maxDummySize: f32 = 30.0;


    /// The fields and the constructor body of `TargetDummy(String name)`.
    pub fn new_part(name: &str) -> TargetDummy {
        let this = TargetDummy {
            block: Block::new_part(name),
            dps_update_time: Cell::new(0),
            pull_scale: Cell::new(0.33),
            empty_str: RefCell::new(String::from("---")),
            tether_end: RefCell::new(Default::default()),
            tether: RefCell::new(Default::default()),
            preview_region: RefCell::new(Default::default()),
            unit_type: Cell::new(crate::content::unit_types::UnitTypes::dummy_opt()),
        };
        this.dps_update_time.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.update.set(true);
        this.always_update_in_units.set(true);
        this.configurable.set(true);
        this.logic_configurable.set(true);
        this.under_bullets.set(true);
        this.targetable.set(false);
        this.allowed_in_payloads.set(false);
        this.can_overdrive.set(false);
        this.save_config.set(true);
        this.config(ConfigKind::Ints, |tile, value| {
            let JObj::Ints(config) = value else { return };
            if config.len() != 5 {
                return; // invalid, must have 5 values exactly
            }
            let t = TargetDummyBuild::of(&**tile);
            t.unit_team.set(tile.team());
            if config[0] == 1 {
                t.unit_team.set(Team::get(t.dummy_team(&**tile)));
            }
            t.boosting.set(config[1] == 1);
            t.unit_armor.set(Mathf::clamp_int(config[2], 0, 100_000) as f32);
            t.reset_time.set(config[3] as f32);
            t.dummy_size.set(Mathf::clamp(f32::from_bits(config[4] as u32), 0.1, TargetDummy::maxDummySize * Vars::tilesize as f32));
            if t.dummy_size.get().is_nan() || t.dummy_size.get().is_infinite() {
                t.dummy_size.set(8.0);
            }
        });
        this
    }

    /// `TargetDummy(String name)`
    pub fn new(name: &str) -> &'static TargetDummy {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}


/// `TargetDummy.TargetDummyBuild`
pub struct TargetDummyBuild {
    pub building: Building,
    /// the outer block (`TargetDummy.this`)
    pub outer: &'static TargetDummy,
    pub read_unit_id: Cell<i32>,
    pub unit: RefCell<Option<Rc<dyn Unitc>>>,
    pub reset_time: Cell<f32>,
    pub total: Cell<f32>,
    pub reset: Cell<f32>,
    pub time: Cell<f32>,
    pub dummy_size: Cell<f32>,
    pub dps: Cell<f32>,
    pub total_display: Cell<f32>,
    pub time_display: Cell<f32>,
    pub hits: Cell<i32>,
    pub hits_display: Cell<i32>,
    pub boosting: Cell<bool>,
    pub unit_armor: Cell<f32>,
    pub unit_team: Cell<&'static Team>,
}

impl std::ops::Deref for TargetDummyBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(TargetDummyBuild, building, TargetDummyBuild::VT);

impl TargetDummyBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw_vt,
        draw_select: Self::draw_select_vt,
        build_configuration: Self::build_configuration,
        as_unit_tether_block: |this| Some(Self::of(this)),
        can_pickup: |_| false,
        created: |this| { let me = Self::of(this); if std::ptr::eq(me.unit_team.get(), Team::derelict()) { me.unit_team.set(this.team()); } },
        update_tile: Self::update_tile,
        collide: |_, _| false,
        collision: |_, _| false,
        damage: |_, _| {},
        config: Self::config,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "TargetDummyBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `TargetDummyBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> TargetDummyBuild {
        let c: &'static dyn ContentT = outer;
        TargetDummyBuild {
            building: Building::new_part(),
            outer: c.find_class::<TargetDummy>().expect("ClassCastException: not a TargetDummy"),
            read_unit_id: Cell::new(-1),
            unit: RefCell::new(None),
            reset_time: Cell::new(120.0),
            total: Cell::new(0.0),
            reset: Cell::new(120.0),
            time: Cell::new(0.0),
            dummy_size: Cell::new(12.0),
            dps: Cell::new(0.0),
            total_display: Cell::new(0.0),
            time_display: Cell::new(0.0),
            hits: Cell::new(0),
            hits_display: Cell::new(0),
            boosting: Cell::new(false),
            unit_armor: Cell::new(0.0),
            unit_team: Cell::new(Team::derelict()),
        }
    }

    /// `new TargetDummyBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(TargetDummyBuild)build`
    pub fn of(this: &dyn Buildingc) -> &TargetDummyBuild {
        this.find_class::<TargetDummyBuild>().expect("ClassCastException: not a TargetDummyBuild")
    }

    /// `dummyHit(float damage)`
    pub fn dummy_hit(&self, damage: f32) {
        self.reset.set(0.0);
        self.total.set(self.total.get() + damage);
        self.hits.set(self.hits.get() + 1);
    }

    /// `dummyTeam()`
    pub fn dummy_team(&self, this: &dyn Buildingc) -> i32 {
        if !std::ptr::eq(self.unit_team.get(), this.team()) {
            return this.team().id; // Return to own team
        }
        let wave = Vars::state().rules.wave_team;
        if !std::ptr::eq(this.team(), wave) { wave.id } else { (this.team().id % (Team::all().len() as i32 - 1)) + 1 }
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let delta = Time::get().delta;

        {
            let dead = me.unit.borrow().as_ref().is_some_and(|u| u.dead() || !u.is_added());
            if dead {
                *me.unit.borrow_mut() = None;
            }
        }

        if me.read_unit_id.get() != -1 {
            let found = crate::gen_::Groups::unit().get_by_id(me.read_unit_id.get()).map(|u| u as Rc<dyn Unitc>);
            *me.unit.borrow_mut() = found.clone();
            if found.is_some() || !Vars::net().client() {
                me.read_unit_id.set(-1);
            }
        }

        if std::ptr::eq(me.unit_team.get(), Team::derelict()) {
            me.unit_team.set(this.team());
        }

        if me.unit.borrow().is_none() && !Vars::net().client() {
            let ty = o.unit_type.get().unwrap_or_else(|| crate::content::unit_types::UnitTypes::dummy());
            let unit = ty.create(this.team());
            if let Some(td) = unit.as_target_dummyc() {
                td.set_building(this.rc_buildingc());
            }

            unit.set(this.x(), this.y());
            unit.set_rotation(90.0);
            unit.add();
            let id = unit.id();
            *me.unit.borrow_mut() = Some(unit);
            crate::gen_::call::Call::unit_tether_block_spawned(Some(this.tile()), id);
        }

        let __tmp = me.unit.borrow().clone();
        if let Some(unit) = __tmp {
            unit.update_boosting(me.boosting.get());
            unit.set_armor(me.unit_armor.get());
            unit.set_team(me.unit_team.get());
            unit.set_hit_size(me.dummy_size.get());

            let mut v = Vec2::new(this.x(), this.y());
            v.sub_xy(unit.x(), unit.y()).limit(this.dst_pos(&*unit) * o.pull_scale.get());
            unit.vel().add_xy(v.x, v.y);
            if unit.is_remote() {
                unit.move_vec(v);
            }

            if unit.moving() {
                let a = unit.vel().angle();
                unit.look_at(a);
            }
        }

        me.time.set(me.time.get() + delta);
        me.reset.set(me.reset.get() + delta);

        if this.timer_index(o.dps_update_time.get(), 20.0) {
            me.dps.set(me.total.get() / me.time.get() * 60.0);
            me.total_display.set(me.total.get());
            me.time_display.set(me.time.get() / 60.0);
            me.hits_display.set(me.hits.get());
        }

        if me.reset.get() >= me.reset_time.get() {
            me.total.set(0.0);
            me.time.set(0.0);
            me.dps.set(0.0);
            me.hits.set(0);
        }
    }

    /// `spawned(int id)`
    pub fn spawned(&self, this: &dyn Buildingc, id: i32) {
        Fx::spawn().at(this.x(), this.y());
        if Vars::net().client() {
            self.read_unit_id.set(id);
        }
    }

    /// `config()`
    pub fn config(this: &dyn Buildingc) -> Option<JObj> {
        let me = Self::of(this);
        Some(JObj::Ints(vec![
            Mathf::num(!std::ptr::eq(me.unit_team.get(), this.team())),
            Mathf::num(me.boosting.get()),
            me.unit_armor.get() as i32,
            me.reset_time.get() as i32,
            me.dummy_size.get().to_bits() as i32,
        ]))
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.i(me.unit.borrow().as_ref().map_or(-1, |u| u.id()));
        write.bool(me.boosting.get());
        write.f(me.unit_armor.get());
        write.f(me.reset_time.get());
        write.f(me.dummy_size.get());
        write.i(me.unit_team.get().id);
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.read_unit_id.set(read.i());
        me.boosting.set(read.bool());
        me.unit_armor.set(read.f());
        me.reset_time.set(read.f());
        me.dummy_size.set(read.f());
        me.unit_team.set(Team::get(read.i()));
    }
}

impl UnitTetherBlock for TargetDummyBuild {
    /// `spawned(int id)`
    fn spawned(&self, id: i32) {
        let me = Entityc::rc_buildingc(self).expect("building");
        TargetDummyBuild::spawned(self, &*me, id);
    }
}

impl TargetDummy {

    fn draw_default_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<TargetDummy>().expect("ClassCastException: not a TargetDummy");
        Block::draw_default_plan_region_base(this, plan, list);
        let ut = this_.unit_type.get().expect("NullPointerException: unitType");
        let ut = (ut as &dyn crate::ctype::content::ContentT).find_class::<crate::type_::unit_type::UnitType>().expect("UnitType");
        arc_core::graphics::g2d::draw::Draw::rect_region(&ut.full_icon.borrow().clone().unwrap_or_default(), plan.drawx(), plan.drawy());
    }

}

impl TargetDummy {
    /// `setBars()`
    fn set_bars_vt(this: &dyn BlockT) {
        use crate::ui::bar::Bar;
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn ContentT).find_class::<TargetDummy>().expect("ClassCastException: not a TargetDummy");
        a.remove_bar("health");

        a.add_bar("dps", Rc::new(|entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(Bar::new_prov(
                Rc::new(move || TargetDummyBuild::of(&*e1).display_dps(false)),
                Rc::new(|| crate::graphics::pal::Pal::ammo),
                Rc::new(move || {
                    let me = TargetDummyBuild::of(&*e2);
                    1.0 - (me.reset.get() / me.reset_time.get())
                }),
            ))
        }));
    }
}

#[allow(unused_variables, unused_imports)]
impl TargetDummyBuild {
    /// `draw()`
    pub fn draw_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::{drawf::Drawf, layer::Layer};
        use arc_core::graphics::g2d::draw::Draw;
        (Building::VT.draw)(this);
        let me = Self::of(this);
        let o = me.outer;
        let (x, y) = (Posc::x(this), Posc::y(this));
        let team = Teamc::team(this);

        let unit = me.unit.borrow().clone();
        if let (true, Some(unit)) = (o.tether.borrow().found(), unit) {
            let ut = o.unit_type.get().expect("NullPointerException: unitType");
            let z = if unit.elevation() > 0.5 { unit.type_().flying_layer.get() - 0.01 } else { ut.ground_layer.get() + Mathf::clamp(ut.hit_size.get() / 4000.0, 0.0, 0.01) };
            Draw::z(z - 0.01);
            Draw::color_c(&team.color.get());
            Drawf::laser_edge(&o.tether.borrow(), &o.tether_end.borrow(), x, y, unit.x(), unit.y());
            Draw::color();
        }

        Draw::z(Layer::overlayUI);
        let text = format!("{}\n({})\n{}", me.display_dps(true), me.display_total(), me.display_hits());
        let size = o.size.get() as f32;
        Drawf::text_scale(&text, x, y + size / (2.5 * 2.0), &team.color.get(), size / 2.5);
    }

    /// `displayDPS(boolean round)`
    pub fn display_dps(&self, round: bool) -> String {
        use arc_core::rt::message_format::FmtArg;
        let bundle = arc_core::core::Core::bundle();
        if self.time.get() > 0.0 {
            let v = if round {
                if self.dps.get() > 0.0 { Mathf::round(self.dps.get()).to_string() } else { self.outer.empty_str.borrow().clone() }
            } else {
                arc_core::util::strings::Strings::auto_fixed(self.total.get() / self.time.get() * 60.0, 2)
            };
            bundle.format("bar.dps", &[FmtArg::Str(v)])
        } else {
            bundle.format("bar.dps", &[FmtArg::Str(self.outer.empty_str.borrow().clone())])
        }
    }

    /// `displayTotal()`
    pub fn display_total(&self) -> String {
        use arc_core::rt::message_format::FmtArg;
        let bundle = arc_core::core::Core::bundle();
        if self.time.get() > 0.0 {
            bundle.format("bar.damagetimetotal", &[FmtArg::Long(Mathf::round(self.total_display.get()) as i64), FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(self.time_display.get(), 2))])
        } else {
            bundle.format("bar.damagetimetotal", &[FmtArg::Str(self.outer.empty_str.borrow().clone()), FmtArg::Str(self.outer.empty_str.borrow().clone())])
        }
    }

    /// `displayHits()`
    pub fn display_hits(&self) -> String {
        use arc_core::rt::message_format::FmtArg;
        let bundle = arc_core::core::Core::bundle();
        if self.time.get() > 0.0 {
            bundle.format("bar.hits", &[FmtArg::Long(self.hits_display.get() as i64)])
        } else {
            bundle.format("bar.hits", &[FmtArg::Str(self.outer.empty_str.borrow().clone())])
        }
    }

    /// `configureInt(int index, int value)`: helper to send the rest of values, since config does not support arrays
    pub fn configure_int(this: &dyn Buildingc, index: usize, value: i32) {
        if let Some(JObj::Ints(mut values)) = Self::config(this) {
            values[index] = value;
            this.configure(Some(JObj::Ints(values)));
        }
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::scene::ui::text_field::{digits_only, floats_only};
        use arc_core::util::strings::Strings;
        use crate::world::meta::stat_unit::StatUnit;
        let Some(b) = this.rc_buildingc() else { return };
        let me = Self::of(this);
        let (enemy, boosting, armor, reset_time, dummy_size) = (!std::ptr::eq(me.unit_team.get(), this.team()), me.boosting.get(), me.unit_armor.get() as i32, me.reset_time.get(), me.dummy_size.get());
        let bundle = arc_core::core::Core::bundle();
        let ts = Vars::tilesize as f32;
        table
            .table_cons(move |t| {
                t.background(Some(crate::ui::styles::Styles::black6()));
                t.defaults().left();

                let b1 = b.clone();
                t.check(&bundle.get("rules.enemyteam"), Some(Rc::new(move |v| Self::configure_int(&*b1, 0, Mathf::num(v))))).checked(enemy).colspan(3).row();
                let b1 = b.clone();
                t.check(&bundle.get("stat.flying"), Some(Rc::new(move |v| Self::configure_int(&*b1, 1, Mathf::num(v))))).checked(boosting).colspan(3).row();
                t.add_str(&bundle.get("stat.armor"));
                let b1 = b.clone();
                t.field_filter(Some(&armor.to_string()), Some(digits_only()), Some(Rc::new(move |s: String| Self::configure_int(&*b1, 2, Strings::parse_int(&s)))))
                    .valid(Rc::new(|val: &str| Strings::parse_int_or(val, i32::MAX) < 100_000))
                    .width(200.0)
                    .pad_left(8.0)
                    .colspan(2)
                    .row();
                t.add_str(&bundle.get("stat.resettime"));
                let b1 = b.clone();
                t.field_filter(Some(&Strings::auto_fixed(reset_time / 60.0, 2)), Some(floats_only()), Some(Rc::new(move |s: String| Self::configure_int(&*b1, 3, (Strings::parse_float(&s) * 60.0) as i32))))
                    .valid(Rc::new(|val: &str| Strings::can_parse_positive_float(val)))
                    .pad_left(8.0)
                    .grow_x();
                t.add_str(&StatUnit::seconds().localized()).pad_left(8.0).row();
                t.add_str(&bundle.get("stat.hitsize"));
                let b1 = b.clone();
                t.field_filter(Some(&(dummy_size / ts).to_string()), Some(floats_only()), Some(Rc::new(move |s: String| Self::configure_int(&*b1, 4, (Strings::parse_float(&s) * ts).to_bits() as i32))))
                    .valid(Rc::new(|val: &str| {
                        let parsed = Strings::parse_float_or(val, f32::MAX);
                        (0.1..=TargetDummy::maxDummySize).contains(&parsed)
                    }))
                    .pad_left(8.0)
                    .grow_x();
                t.add_str(&StatUnit::blocks().localized()).pad_left(8.0);
            })
            .top()
            .grow()
            .margin(8.0);
    }

    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::square_rotation_color(x, y, me.dummy_size.get() / std::f32::consts::SQRT_2 - 1.0, 0.0, Teamc::team(this).color.get());
    }
}

impl TargetDummy {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<TargetDummy>().expect("TargetDummy");
        vec![a.preview_region.borrow().clone()]
    }
}
