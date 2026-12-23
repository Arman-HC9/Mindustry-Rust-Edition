// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/UnitSpawnAbility.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
#[allow(unused_imports)]
use arc_core::math::geom::vec2::Vec2;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::gen_::*;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use crate::entities::units_class::Units;
use crate::game::event_type::UnitCreateEvent;
use std::cell::Cell;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `UnitSpawnAbility`
#[derive(Clone)]
pub struct UnitSpawnAbility {
    pub ability: Ability,
    pub unit: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
    pub spawn_time: Cell<f32>,
    pub spawn_x: Cell<f32>,
    pub spawn_y: Cell<f32>,
    pub spawn_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub parentize_effects: Cell<bool>,
    pub timer: Cell<f32>,
}

impl std::ops::Deref for UnitSpawnAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(UnitSpawnAbility, ability);

impl UnitSpawnAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
        localized: |this| {
            let unit = this.part::<UnitSpawnAbility>().unit.get().expect("NullPointerException: unit");
            arc_core::core::Core::bundle().format("ability.unitspawn", &[arc_core::rt::message_format::FmtArg::Str(unit.localized_name.borrow().clone())])
        },
 update: Self::update, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<UnitSpawnAbility>();
        let utype = me.unit.get().expect("NullPointerException: unit");
        if crate::entities::units_class::Units::can_create(unit.team(), utype) {
            let (ux, uy, urot) = (unit.x(), unit.y(), unit.rotation());
            let (spawn_x, spawn_y, timer, spawn_time) = (me.spawn_x.get(), me.spawn_y.get(), me.timer.get(), me.spawn_time.get());
            let icon = utype.full_icon.borrow().clone().expect("NullPointerException: fullIcon");
            Draw::draw(Draw::get_z(), std::rc::Rc::new(move || {
                let x = ux + Angles::trnsx_xy(urot, spawn_y, -spawn_x);
                let y = uy + Angles::trnsy_xy(urot, spawn_y, -spawn_x);
                Drawf::construct_region(x, y, &icon, urot - 90.0, timer / spawn_time, 1.0, timer);
            }));
        }
    }


    /// The fields and the constructor body of `UnitSpawnAbility(UnitType unit, float spawnTime, float spawnX, float spawnY)`.
    pub fn new_part_unit_spawn_time_spawn_x_spawn_y(unit: &'static dyn crate::type_::unit_type::UnitTypeT, spawn_time: f32, spawn_x: f32, spawn_y: f32) -> UnitSpawnAbility {
        let this = UnitSpawnAbility {
            ability: Ability::new_part(),
            unit: Cell::new(None),
            spawn_time: Cell::new(60.0),
            spawn_x: Cell::new(0.0),
            spawn_y: Cell::new(0.0),
            spawn_effect: Cell::new(crate::content::fx::Fx::spawn().this()),
            parentize_effects: Cell::new(false),
            timer: Cell::new(0.0),
        };
        this.unit.set(Some(unit));
        this.spawn_time.set(spawn_time);
        this.spawn_x.set(spawn_x);
        this.spawn_y.set(spawn_y);
        this
    }

    /// `UnitSpawnAbility(UnitType unit, float spawnTime, float spawnX, float spawnY)`
    pub fn new_unit_spawn_time_spawn_x_spawn_y(unit: &'static dyn crate::type_::unit_type::UnitTypeT, spawn_time: f32, spawn_x: f32, spawn_y: f32) -> &'static UnitSpawnAbility {
        leak(Self::new_part_unit_spawn_time_spawn_x_spawn_y(unit, spawn_time, spawn_x, spawn_y))
    }

    /// The fields and the constructor body of `UnitSpawnAbility()`.
    pub fn new_part() -> UnitSpawnAbility {
        UnitSpawnAbility {
            ability: Ability::new_part(),
            unit: Cell::new(None),
            spawn_time: Cell::new(60.0),
            spawn_x: Cell::new(0.0),
            spawn_y: Cell::new(0.0),
            spawn_effect: Cell::new(crate::content::fx::Fx::spawn().this()),
            parentize_effects: Cell::new(false),
            timer: Cell::new(0.0),
        }
    }

    /// `UnitSpawnAbility()`
    pub fn new() -> &'static UnitSpawnAbility {
        leak(Self::new_part())
    }
}

impl UnitSpawnAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<UnitSpawnAbility>();
        let ty = me.unit.get().unwrap_or_else(|| panic!("NullPointerException: unit"));
        me.timer.set(me.timer.get() + Time::get().delta * Vars::state().rules.unit_build_speed(unit.team()));

        if me.timer.get() >= me.spawn_time.get() && Units::can_create(unit.team(), ty) {
            let x = unit.x() + Angles::trnsx_xy(unit.rotation(), me.spawn_y.get(), -me.spawn_x.get());
            let y = unit.y() + Angles::trnsy_xy(unit.rotation(), me.spawn_y.get(), -me.spawn_x.get());
            me.spawn_effect.get().at_full(x, y, 0.0, Color::white, if me.parentize_effects.get() { Some(crate::entities::effect_class::entity_data(unit.clone())) } else { None });
            let u = ty.create(unit.team());
            u.set(x, y);
            u.set_rotation(unit.rotation());
            Events::fire(&UnitCreateEvent { unit: u.clone(), spawner: None, spawner_unit: Some(unit.clone()) });
            if !Vars::net().client() {
                u.add();
                Units::notify_unit_spawn(&u);
            }

            me.timer.set(0.0);
        }
    }
}

#[allow(unused_variables)]
impl UnitSpawnAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<UnitSpawnAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&this.ability_stat("buildtime", &[fx(a.spawn_time.get() / 60.0, 2)]));
        t.row();
        use crate::ctype::unlockable_content::UnlockableExt;
        let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = a.unit.get().expect("unit");
        t.add_str(&format!("{}[stat]{}", if u.has_emoji() { u.emoji() } else { String::new() }, u.unlockable_part().localized_name.borrow()));
    }
}
