// port of: Mindustry-160.8/core/src/mindustry/entities/abilities/LiquidExplodeAbility.java

use std::rc::Rc;
use crate::gen_::*;
use arc_core::math::mathf::Mathf;
use arc_core::util::noise::simplex::Simplex;
use crate::entities::puddles::Puddles;
use crate::vars::Vars;
use std::cell::Cell;

use crate::entities::abilities::ability::{leak, Ability, AbilityT, AbilityVt};

/// `LiquidExplodeAbility`
#[derive(Clone)]
pub struct LiquidExplodeAbility {
    pub ability: Ability,
    pub liquid: Cell<Option<&'static dyn crate::type_::liquid::LiquidT>>,
    pub amount: Cell<f32>,
    pub rad_amount_scale: Cell<f32>,
    pub rad_scale: Cell<f32>,
    pub noise_mag: Cell<f32>,
    pub noise_scl: Cell<f32>,
}

impl std::ops::Deref for LiquidExplodeAbility {
    type Target = Ability;

    fn deref(&self) -> &Ability {
        &self.ability
    }
}

crate::impl_ability!(LiquidExplodeAbility, ability);

impl LiquidExplodeAbility {
    /// The class table of the ability behavior.
    pub const AVT: AbilityVt = AbilityVt {
        add_stats: Self::add_stats_vt,
 death: Self::death, ..Ability::AVT };

    /// The fields and the constructor body of `LiquidExplodeAbility()`.
    pub fn new_part() -> LiquidExplodeAbility {
        LiquidExplodeAbility {
            ability: Ability::new_part(),
            liquid: Cell::new(crate::content::liquids::Liquids::water_opt()),
            amount: Cell::new(120.0),
            rad_amount_scale: Cell::new(5.0),
            rad_scale: Cell::new(1.0),
            noise_mag: Cell::new(6.5),
            noise_scl: Cell::new(5.0),
        }
    }

    /// `LiquidExplodeAbility()`
    pub fn new() -> &'static LiquidExplodeAbility {
        leak(Self::new_part())
    }
}

impl LiquidExplodeAbility {
    /// `death(Unit unit)`
    pub fn death(this: &dyn AbilityT, unit: &Rc<dyn Unitc>) {
        let me = this.part::<LiquidExplodeAbility>();
        let liquid = me.liquid.get().unwrap_or_else(|| panic!("NullPointerException: liquid"));
        // TODO what if noise is radial, so it looks like a splat?
        let tx = unit.tile_x();
        let ty = unit.tile_y();
        let rad = std::cmp::max((unit.hit_size() / Vars::tilesize as f32 * me.rad_scale.get()) as i32, 1);
        let real_noise = unit.hit_size() / me.noise_mag.get();

        for x in -rad..=rad {
            for y in -rad..=rad {
                if (x * x + y * y) as f32 <= (rad * rad) as f32 - Simplex::noise2d(0, 2.0, 0.5, (1.0 / me.noise_scl.get()) as f64, (x + tx) as f64, (y + ty) as f64) * real_noise * real_noise {
                    let scaling = (1.0 - Mathf::dst(x as f32, y as f32, 0.0, 0.0) / rad as f32) * me.rad_amount_scale.get();
                    if let Some(tile) = Vars::world().tile(tx + x, ty + y) {
                        Puddles::deposit(&tile, liquid, me.amount.get() * scaling);
                    }
                }
            }
        }
    }
}

#[allow(unused_variables)]
impl LiquidExplodeAbility {
    fn add_stats_vt(this: &dyn AbilityT, t: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::util::strings::Strings;
        use arc_core::rt::message_format::FmtArg;
        let a = this.part::<LiquidExplodeAbility>();
        let fx = |v: f32, n: i32| FmtArg::Str(Strings::auto_fixed(v, n));
        (Ability::AVT.add_stats)(this, t);
        use crate::ctype::unlockable_content::UnlockableExt;
        let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = a.liquid.get().expect("liquid");
        t.add_str(&format!("{}[stat]{}", if u.has_emoji() { u.emoji() } else { String::new() }, u.unlockable_part().localized_name.borrow()));
    }
}
