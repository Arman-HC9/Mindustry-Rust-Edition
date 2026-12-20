// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/LiquidRegenAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::graphics::color::Color;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::{java_fmin, Mathf};
use arc_core::util::time::Time;
use crate::entities::puddles::Puddles;
use crate::vars::Vars;
use std::cell::Cell;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `LiquidRegenAbility`
#[derive(Clone)]
pub struct LiquidRegenAbility {
    pub ability: Ability,
    pub liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub slurp_speed: Cell<f32>,
    pub regen_per_slurp: Cell<f32>,
    pub slurp_effect_chance: Cell<f32>,
    pub slurp_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
}

impl std::ops::Deref for LiquidRegenAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(LiquidRegenAbility, ability);

impl LiquidRegenAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 update: Self::update, ..Ability::AVT };

    /// The fields and the constructor body of `LiquidRegenAbility()`.
    pub fn new_part() -> LiquidRegenAbility {
        LiquidRegenAbility {
            ability: Ability::new_part(),
            liquid: Cell::new(None),
            slurp_speed: Cell::new(5.0),
            regen_per_slurp: Cell::new(6.0),
            slurp_effect_chance: Cell::new(0.4),
            slurp_effect: Cell::new(crate::content::fx::Fx::heal().this()),
        }
    }

    /// `LiquidRegenAbility()`
    pub fn new() -> &'static LiquidRegenAbility {
        leak(Self::new_part())
    }
}

impl LiquidRegenAbility {
    /// `update(Unit unit)`
    pub fn update(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<LiquidRegenAbility>();
        let liquid = me.liquid.get().unwrap_or_else(|| panic!("NullPointerException: liquid"));
        let delta = Time::get().delta;
        // TODO timer?
        // TODO effects?
        if unit.damaged() && !unit.is_flying() {
            let mut healed = false;
            let tx = unit.tile_x();
            let ty = unit.tile_y();
            let rad = std::cmp::max((unit.hit_size() / Vars::tilesize as f32 * 0.6) as i32, 1);

            for x in -rad..=rad {
                for y in -rad..=rad {
                    if x * x + y * y <= rad * rad {
                        if let Some(tile) = Vars::world().tile(tx + x, ty + y) {
                            if let Some(puddle) = Puddles::get(Some(&tile)) {
                                if puddle.liquid().is_some_and(|l| std::ptr::addr_eq(l as *const dyn crate::type_::liquid::LiquidT, liquid as *const dyn crate::type_::liquid::LiquidT)) {
                                    let fraction_taken = java_fmin(puddle.amount(), me.slurp_speed.get() * delta);
                                    puddle.set_amount(puddle.amount() - java_fmin(puddle.amount(), me.slurp_speed.get() * delta));
                                    unit.heal_amount(fraction_taken * me.regen_per_slurp.get());
                                    healed = true;
                                }
                            }
                        }
                    }
                }
            }

            if healed && Mathf::chance_delta(me.slurp_effect_chance.get() as f64) {
                let mut v1 = Vec2::default();
                v1.rnd(Mathf::random_f(unit.hit_size() / 2.0));
                me.slurp_effect.get().at_full(unit.x() + v1.x, unit.y() + v1.y, unit.rotation(), Color::white, Some(crate::entities::effect_class::entity_data(unit.clone())));
            }
        }
    }
}

#[allow(unused_variables)]
impl LiquidRegenAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<LiquidRegenAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        use crate::ctype::unlockable_content::UnlockableExt;
        let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = a.liquid.get().expect("liquid");
        t.add_str(&format!("{}[stat]{}", if u.has_emoji() { u.emoji() } else { String::new() }, u.unlockable_part().localized_name.borrow()));
        t.row();
        t.add_str(&this.ability_stat("slurpheal", &[fx(a.regen_per_slurp.get(), 2)]));
    }
}
