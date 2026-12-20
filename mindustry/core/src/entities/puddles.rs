// port of: Mindustry-160.8/core/src/mindustry/entities/Puddles.java

use std::rc::Rc;

use arc_core::math::angles::Angles;
use arc_core::math::mathf::{java_fmax, Mathf};
use arc_core::util::time::Time;

use crate::content::fx::Fx;
use crate::entities::fires::Fires;
use crate::gen_::*;
use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::meta::env::Env;
use crate::world::tile::Tile;

/// `Puddles`
pub struct Puddles;

#[allow(non_upper_case_globals)]
impl Puddles {
    pub const maxLiquid: f32 = 70.0;

    /// Deposits a Puddle between tile and source.
    /// `deposit(Tile tile, Tile source, Liquid liquid, float amount)`
    pub fn deposit_source(tile: Option<&Rc<Tile>>, source: &Rc<Tile>, liquid: &'static dyn LiquidT, amount: f32) {
        Self::deposit_initial(tile, source, liquid, amount, true);
    }

    /// Deposits a Puddle at a tile.
    /// `deposit(Tile tile, Liquid liquid, float amount)`
    pub fn deposit(tile: &Rc<Tile>, liquid: &'static dyn LiquidT, amount: f32) {
        Self::deposit_initial(Some(tile), tile, liquid, amount, true);
    }

    /// Returns the Puddle on the specified tile. May return null.
    /// `get(Tile tile)`
    pub fn get(tile: Option<&Rc<Tile>>) -> Option<Rc<dyn Puddlec>> {
        tile.and_then(|t| Vars::world().tiles().get_puddle(t.array()))
    }

    /// `deposit(Tile tile, Tile source, Liquid liquid, float amount, boolean initial)`
    pub fn deposit_initial(tile: Option<&Rc<Tile>>, source: &Rc<Tile>, liquid: &'static dyn LiquidT, amount: f32, initial: bool) {
        Self::deposit_cap(tile, source, liquid, amount, initial, false);
    }

    /// `deposit(Tile tile, Tile source, Liquid liquid, float amount, boolean initial, boolean cap)`
    pub fn deposit_cap(tile: Option<&Rc<Tile>>, source: &Rc<Tile>, liquid: &'static dyn LiquidT, amount: f32, initial: bool, cap: bool) {
        let Some(tile) = tile else { return };
        let ax = (tile.worldx() + source.worldx()) / 2.0;
        let ay = (tile.worldy() + source.worldy()) / 2.0;

        if liquid.will_boil() {
            if Mathf::chance_delta(0.16) {
                liquid.vapor_effect.get().at_color(ax, ay, liquid.gas_color.get());
            }
            return;
        }

        if Vars::state().rules.has_env(Env::space) {
            if Mathf::chance_delta(0.11) && !Rc::ptr_eq(tile, source) {
                crate::content::bullets::Bullets::space_liquid().create_data(
                    None,
                    source.team(),
                    ax,
                    ay,
                    Angles::angle(source.worldx(), source.worldy(), tile.worldx(), tile.worldy()) + Mathf::range(50.0),
                    -1.0,
                    Mathf::random_range(0.0, 0.2),
                    Mathf::random_range(0.6, 1.0),
                    Some(Rc::new(liquid)),
                );
            }
            return;
        }

        if tile.floor().is_liquid.get() && tile.floor().liquid_drop.get().is_some_and(|d| !Self::can_stay_on(liquid, d)) {
            let drop = tile.floor().liquid_drop.get().unwrap();
            Self::react_puddle(Some(drop), liquid, amount, tile, ax, ay);

            let p = Self::get(Some(tile));
            if initial {
                if let Some(p) = p {
                    if p.last_ripple() <= Time::get().time - 40.0 {
                        Fx::ripple().at_rot_color(ax, ay, 1.0, drop.color.get());
                        p.set_last_ripple(Time::get().time);
                    }
                }
            }
            return;
        }

        if tile.floor().solid.get() {
            return;
        }

        let p = Self::get(Some(tile));
        match p {
            Some(p) if p.liquid().is_some() => {
                let p_liquid = p.liquid().unwrap();
                if Self::same(p_liquid, liquid) {
                    p.set_accepting(java_fmax(amount, p.accepting()));

                    if initial && p.last_ripple() <= Time::get().time - 40.0 && p.amount() >= Self::maxLiquid / 2.0 {
                        Fx::ripple().at_rot_color(ax, ay, 1.0, p_liquid.color.get());
                        p.set_last_ripple(Time::get().time);
                    }
                } else {
                    let ptile = p.tile().unwrap_or_else(|| panic!("NullPointerException: Puddle.tile"));
                    let mut added = Self::react_puddle(Some(p_liquid), liquid, amount, &ptile, (p.x() + source.worldx()) / 2.0, (p.y() + source.worldy()) / 2.0);
                    if cap {
                        added = Mathf::clamp(Self::maxLiquid - p.amount(), 0.0, added);
                    }
                    p.set_amount(p.amount() + added);
                }
            }
            _ => {
                if !Vars::net().client() {
                    // do not create puddles clientside as that destroys syncing
                    let puddle = Puddle::create();
                    puddle.set_tile(Some(tile.clone()));
                    puddle.set_liquid(Some(liquid));
                    puddle.set_amount(arc_core::math::mathf::java_fmin(amount, Self::maxLiquid));
                    puddle.set(ax, ay);
                    Self::register(&(puddle.clone() as Rc<dyn Puddlec>));
                    puddle.add();
                }
            }
        }
    }

    /// `hasLiquid(Tile tile, Liquid liquid)`
    pub fn has_liquid(tile: Option<&Rc<Tile>>, liquid: &'static dyn LiquidT) -> bool {
        let Some(tile) = tile else { return false };
        Self::get(Some(tile)).is_some_and(|p| p.liquid().is_some_and(|l| Self::same(l, liquid)) && p.amount() >= 0.5)
    }

    /// `remove(Tile tile)`
    pub fn remove(tile: Option<&Rc<Tile>>) {
        let Some(tile) = tile else { return };
        Vars::world().tiles().set_puddle(tile.array(), None);
    }

    /// `register(Puddle puddle)`
    pub fn register(puddle: &Rc<dyn Puddlec>) {
        let tile = puddle.tile().unwrap_or_else(|| panic!("NullPointerException: Puddle.tile"));
        Vars::world().tiles().set_puddle(tile.array(), Some(puddle.clone()));
    }

    fn same(a: &'static dyn LiquidT, b: &'static dyn LiquidT) -> bool {
        std::ptr::addr_eq(a as *const dyn LiquidT, b as *const dyn LiquidT)
    }

    /// Reacts two liquids together at a location.
    /// `reactPuddle(Liquid dest, Liquid liquid, float amount, Tile tile, float x, float y)` (private)
    fn react_puddle(dest: Option<&'static dyn LiquidT>, liquid: &'static dyn LiquidT, amount: f32, tile: &Rc<Tile>, x: f32, y: f32) -> f32 {
        let Some(dest) = dest else { return 0.0 };

        if (dest.flammability.get() > 0.3 && liquid.temperature.get() > 0.7) || (liquid.flammability.get() > 0.3 && dest.temperature.get() > 0.7) {
            // flammable liquid + hot liquid
            Fires::create(Some(tile));

            if Mathf::chance(0.006 * amount as f64) {
                crate::content::bullets::Bullets::fireball().create_net(crate::game::team::Team::derelict(), x, y, Mathf::random_f(360.0), -1.0, 1.0, 1.0);
            }
        } else if dest.temperature.get() > 0.7 && liquid.temperature.get() < 0.55 {
            // cold liquid poured onto hot Puddle
            if Mathf::chance(0.5 * amount as f64) {
                Fx::steam().at(x, y);
            }
            return -0.1 * amount;
        } else if liquid.temperature.get() > 0.7 && dest.temperature.get() < 0.55 {
            // hot liquid poured onto cold Puddle
            if Mathf::chance(0.8 * amount as f64) {
                Fx::steam().at(x, y);
            }
            return -0.7 * amount;
        }

        dest.react(liquid, amount, tile, x, y)
    }

    /// Returns whether the first liquid can 'stay' on the second one.
    /// `canStayOn(Liquid liquid, Liquid other)` (private)
    fn can_stay_on(liquid: &'static dyn LiquidT, other: &'static dyn LiquidT) -> bool {
        liquid.can_stay_on.borrow().iter().any(|l| Self::same(*l, other))
    }
}
