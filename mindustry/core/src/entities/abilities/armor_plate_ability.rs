// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/ArmorPlateAbility.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::graphics::color::Color;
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
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
use std::rc::Rc;
use crate::gen_::*;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `ArmorPlateAbility`
#[derive(Clone)]
pub struct ArmorPlateAbility {
    pub ability: Ability,
    pub plate_region: RefCell<TextureRegion>,
    pub shine_region: RefCell<TextureRegion>,
    pub plate_suffix: RefCell<String>,
    pub shine_suffix: RefCell<String>,
    /// Color of the shine. If null, uses team color.
    pub color: Cell<Option<Color>>,
    pub shine_speed: Cell<f32>,
    pub z: Cell<f32>,
    /// Whether to draw the plate region.
    pub draw_plate: Cell<bool>,
    /// Whether to draw the shine over the plate region.
    pub draw_shine: Cell<bool>,
    pub health_multiplier: Cell<f32>,
    pub warmup: Cell<f32>,
}

impl std::ops::Deref for ArmorPlateAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(ArmorPlateAbility, ability);

impl ArmorPlateAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, draw: Self::draw, ..Ability::AVT };

    /// `draw(Unit unit)`
    pub fn draw(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        use arc_core::core::Core;
        use crate::graphics::shaders::Shaders;
        let me = this.part::<ArmorPlateAbility>();
        if !me.draw_plate.get() && !me.draw_shine.get() {
            return;
        }

        if me.warmup.get() > 0.001 {
            if !me.plate_region.borrow().found() {
                let atlas = Core::atlas();
                let utype = unit.type_();
                let plate = atlas.find_or(&format!("{}{}", utype.name, me.plate_suffix.borrow()), &utype.region.borrow());
                let shine = atlas.find_or(&format!("{}{}", utype.name, me.shine_suffix.borrow()), &plate);
                *me.plate_region.borrow_mut() = plate;
                *me.shine_region.borrow_mut() = shine;
            }

            let pz = Draw::get_z();
            if me.z.get() > 0.0 {
                Draw::z(me.z.get());
            }

            if me.draw_plate.get() {
                Draw::alpha(me.warmup.get());
                Draw::rect_rot(&me.plate_region.borrow(), unit.x(), unit.y(), unit.rotation() - 90.0);
                Draw::alpha(1.0);
            }

            if me.draw_shine.get() {
                let (shine, warmup, color) = (me.shine_region.borrow().clone(), me.warmup.get(), me.color.get());
                let (x, y, rot, team_color) = (unit.x(), unit.y(), unit.rotation(), unit.team().color.get());
                let speed = me.shine_speed.get();
                Draw::draw(Draw::get_z(), std::rc::Rc::new(move || {
                    let armor = Shaders::armor();
                    *armor.region.borrow_mut() = shine.clone();
                    armor.progress.set(warmup);
                    armor.time.set(-Time::get().time / 20.0 * speed);

                    Draw::color_c(&color.unwrap_or(team_color));
                    Draw::shader(armor.clone());
                    Draw::rect_rot(&shine, x, y, rot - 90.0);
                    Draw::shader_reset();

                    Draw::reset();
                }));
            }

            Draw::z(pz);
        }
    }


    /// The fields and the constructor body of `ArmorPlateAbility()`.
    pub fn new_part() -> ArmorPlateAbility {
        ArmorPlateAbility {
            ability: Ability::new_part(),
            plate_region: RefCell::new(Default::default()),
            shine_region: RefCell::new(Default::default()),
            plate_suffix: RefCell::new(String::from("-armor")),
            shine_suffix: RefCell::new(String::from("-shine")),
            color: Cell::new(None),
            shine_speed: Cell::new(1.0),
            z: Cell::new(-1.0),
            draw_plate: Cell::new(true),
            draw_shine: Cell::new(true),
            health_multiplier: Cell::new(0.2),
            warmup: Cell::new(0.0),
        }
    }

    /// `ArmorPlateAbility()`
    pub fn new() -> &'static ArmorPlateAbility {
        leak(Self::new_part())
    }
}

impl ArmorPlateAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<ArmorPlateAbility>();
        me.warmup.set(Mathf::lerp_delta(me.warmup.get(), if unit.is_shooting() { 1.0 } else { 0.0 }, 0.1));
        unit.set_health_multiplier(unit.health_multiplier() + me.warmup.get() * me.health_multiplier.get());
    }
}

#[allow(unused_variables)]
impl ArmorPlateAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<ArmorPlateAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        t.add_str(&this.ability_stat("damagereduction", &[fx(-a.health_multiplier.get() * 100.0, 1)]));
    }
}
