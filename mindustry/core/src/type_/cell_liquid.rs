// port of: Mindustry-160.8/core/src/mindustry/type/CellLiquid.java

use std::cell::Cell;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::type_::liquid::{Liquid, LiquidT};

/// `CellLiquid`
pub struct CellLiquid {
    pub liquid: Liquid,
    pub color_from: Cell<Color>,
    pub color_to: Cell<Color>,
    pub cells: Cell<i32>,
    pub spread_target: Cell<Option<&'static dyn LiquidT>>,
    pub max_spread: Cell<f32>,
    pub spread_conversion: Cell<f32>,
    pub spread_damage: Cell<f32>,
    pub remove_scaling: Cell<f32>,
}

impl std::ops::Deref for CellLiquid {
    type Target = Liquid;

    fn deref(&self) -> &Liquid {
        &self.liquid
    }
}

crate::impl_content!(CellLiquid, liquid, CellLiquid::VT, unlockable);

impl crate::type_::liquid::LiquidT for CellLiquid {
    fn liquid(&self) -> &Liquid {
        &self.liquid
    }

    /// `drawPuddle(Puddle puddle)`
    fn draw_puddle(&self, puddle: &std::rc::Rc<dyn crate::gen_::Puddlec>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::math::mathf::{java_fmax, Mathf};
        use arc_core::math::rand::Rand;
        use arc_core::util::time::Time;

        self.liquid.draw_puddle_base(puddle);

        let Some(ptile) = puddle.tile() else { return };
        let base_layer = if ptile.block().solid.get() || ptile.build().is_some() { crate::graphics::layer::Layer::blockOver } else { crate::graphics::layer::Layer::debris - 0.5 };

        let id = puddle.id();
        let (amount, x, y) = (puddle.amount(), puddle.x(), puddle.y());
        let f = Mathf::clamp(amount / (crate::entities::puddles::Puddles::maxLiquid / 1.5), 0.0, 1.0);
        let smag = if ptile.floor().is_liquid.get() { 0.8 } else { 0.0 };
        let sscl = 25.0;
        let length = java_fmax(f, 0.3) * 9.0;
        let time = Time::get().time;

        let mut rand = Rand::new();
        rand.set_seed(id as i64);
        for i in 0..self.cells.get() {
            Draw::z(base_layer + i as f32 / 1000.0 + (id % 100) as f32 / 10000.0);
            let mut v = arc_core::math::geom::vec2::Vec2::default();
            let ang = rand.random(360.0);
            let len = rand.random(length);
            v.trns(ang, len);
            let (vx, vy) = (x + v.x, y + v.y);

            Draw::color_lerp(&self.color_from.get(), &self.color_to.get(), rand.random(1.0));

            let r1 = rand.random_range(0.35, 1.0);
            let r2 = rand.random(1.0);
            Fill::circle(
                vx + Mathf::sin_scl(time + (i * 532) as f32, sscl, smag),
                vy + Mathf::sin_scl(time + (i * 53) as f32, sscl, smag),
                f * 3.8 * r1 * Mathf::absin(time + (((i + id) % 60) * 54) as f32, 75.0 * (1.0 + r2), 1.0),
            );
        }

        Draw::color();
    }

    /// `update(Puddle puddle)`
    fn update_puddle(&self, puddle: &std::rc::Rc<dyn crate::gen_::Puddlec>) {
        use arc_core::math::geom::geometry::{d4, d4c};
        use arc_core::math::mathf::{java_fmin, Mathf};
        use arc_core::util::time::Time;

        use crate::entities::puddles::Puddles;
        use crate::game::event_type::Trigger;

        if !crate::vars::Vars::state().rules.fire {
            return;
        }

        let Some(spread_target) = self.spread_target.get() else { return };
        let delta = Time::get().delta;
        let max_liquid = Puddles::maxLiquid;
        let ptile = puddle.tile().unwrap_or_else(|| panic!("NullPointerException: Puddle.tile"));
        let scaling = arc_core::rt::fdlibm::pow(Mathf::clamp(puddle.amount() / max_liquid, 0.0, 1.0) as f64, 2.0) as f32;
        let mut reacted = false;

        for point in d4c.iter() {
            let tile = ptile.nearby_point(*point);
            if let Some(tile) = tile {
                if let Some(build) = tile.build() {
                    let has = build.liquids().as_ref().map_or(0.0, |l| l.get(spread_target)) > 0.0001;
                    if has {
                        let amount = java_fmin(build.liquids().as_ref().unwrap().get(spread_target), self.max_spread.get() * delta * scaling);
                        build.liquids().as_mut().unwrap().remove(spread_target, amount * self.remove_scaling.get());
                        Puddles::deposit(&tile, self.liquid.this(), amount * self.spread_conversion.get());
                        reacted = true;
                    }
                }
            }
        }

        // damage thing it is on
        if self.spread_damage.get() > 0.0 {
            if let Some(build) = ptile.build() {
                if build.liquids().as_ref().map_or(0.0, |l| l.get(spread_target)) > 0.0001 {
                    reacted = true;

                    // spread in 4 adjacent directions around thing it is on
                    let amount_spread = java_fmin(build.liquids().as_ref().unwrap().get(spread_target) * self.spread_conversion.get(), self.max_spread.get() * delta) / 2.0;
                    for dir in d4.iter() {
                        if let Some(other) = ptile.nearby_point(*dir) {
                            Puddles::deposit_initial(Some(&ptile), &other, puddle.liquid().unwrap(), amount_spread, true);
                        }
                    }

                    build.damage(self.spread_damage.get() * delta * scaling);
                }
            }
        }

        // spread to nearby puddles
        for point in d4.iter() {
            if let Some(tile) = ptile.nearby_point(*point) {
                if let Some(other) = Puddles::get(Some(&tile)) {
                    if other.liquid().is_some_and(|l| std::ptr::addr_eq(l as *const dyn LiquidT, spread_target as *const dyn LiquidT)) {
                        // TODO looks somewhat buggy when outputs are occurring
                        let amount = java_fmin(other.amount(), arc_core::math::mathf::java_fmax(self.max_spread.get() * delta * scaling, other.amount() * 0.25 * scaling));
                        other.set_amount(other.amount() - amount);
                        puddle.set_amount(puddle.amount() + amount);
                        reacted = true;

                        if other.amount() <= max_liquid / 3.0 {
                            other.remove();
                            Puddles::deposit_source(Some(&tile), &ptile, self.liquid.this(), arc_core::math::mathf::java_fmax(amount, max_liquid / 3.0));
                        }
                    }
                }
            }
        }

        if reacted && std::ptr::addr_eq(self.liquid.this() as *const dyn LiquidT, crate::content::liquids::Liquids::neoplasm() as *const dyn LiquidT) {
            arc_core::events::Events::fire_enum(Trigger::neoplasmReact);
        }
    }

    /// `react(Liquid other, float amount, Tile tile, float x, float y)`
    fn react(&self, other: &'static dyn LiquidT, amount: f32, _tile: &std::rc::Rc<crate::world::tile::Tile>, _x: f32, _y: f32) -> f32 {
        if self.spread_target.get().is_some_and(|t| std::ptr::addr_eq(t as *const dyn LiquidT, other as *const dyn LiquidT)) {
            return amount;
        }
        0.0
    }
}

impl CellLiquid {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.type.CellLiquid", ..Liquid::VT };

    pub fn new_part(name: &str, color: Color) -> CellLiquid {
        CellLiquid {
            liquid: Liquid::new_part(name, color),
            color_from: Cell::new(Color::white),
            color_to: Cell::new(Color::white),
            cells: Cell::new(6),
            spread_target: Cell::new(None),
            max_spread: Cell::new(0.75),
            spread_conversion: Cell::new(1.2),
            spread_damage: Cell::new(0.11),
            remove_scaling: Cell::new(0.25),
        }
    }

    /// `CellLiquid(String name, Color color)`
    pub fn new_color(name: &str, color: Color) -> &'static CellLiquid {
        let l = leak(CellLiquid::new_part(name, color));
        Liquid::init(l);
        l
    }

    /// `CellLiquid(String name)`
    pub fn new(name: &str) -> &'static CellLiquid {
        Self::new_color(name, Color::black)
    }
}
