// port of: Mindustry-160.8/core/src/mindustry/type/Liquid.java

//! A better name for this class would be "fluid", but it's too late for that.
//!
//! Port notes: liquids have subclasses (CellLiquid), so they are referenced as `&'static dyn LiquidT` (the outer
//! object, which keeps the subclass's class table); the constructor stores it in the `Liquid` part (`self_liquid`).

use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::content::fx::Fx;
use crate::content::status_effects::StatusEffects;
use crate::entities::effect_class::EffectT;
use crate::type_::status_effect::StatusEffect;
use arc_core::util::time::Time;

use crate::ctype::content::{leak, same, ContentT, ContentVt};
use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::{UnlockableContent, UnlockableExt, UnlockableT};
use crate::logic::l_access::LAccess;
use crate::logic::l_var::LObj;
use crate::logic::senseable::{Senseable, Sensed};
use crate::world::meta::stat::Stat;

/// A `Liquid` of any class.
pub trait LiquidT: UnlockableT {
    /// The `Liquid` part.
    fn liquid(&self) -> &Liquid;

    /// @return true if this liquid will boil in this global environment.
    /// `willBoil()`
    fn will_boil(&self) -> bool {
        crate::world::meta::attribute::Attribute::heat().env() >= self.liquid().boil_point.get()
    }

    /// Draws a puddle of this liquid on the floor.
    /// `drawPuddle(Puddle puddle)`
    fn draw_puddle(&self, puddle: &std::rc::Rc<dyn crate::gen_::Puddlec>) {
        self.liquid().draw_puddle_base(puddle);
    }

    /// Runs when puddles update.
    /// `update(Puddle puddle)`
    fn update_puddle(&self, _puddle: &std::rc::Rc<dyn crate::gen_::Puddlec>) {}

    /// `react(Liquid other, float amount, Tile tile, float x, float y)` (TODO proper API for this, do not use yet!)
    fn react(&self, _other: &'static dyn LiquidT, _amount: f32, _tile: &std::rc::Rc<crate::world::tile::Tile>, _x: f32, _y: f32) -> f32 {
        0.0
    }
}

impl std::ops::Deref for dyn LiquidT {
    type Target = Liquid;

    fn deref(&self) -> &Liquid {
        self.liquid()
    }
}

/// Implements [`LiquidT`] for `Liquid` and its subclasses.
#[macro_export]
macro_rules! impl_liquid {
    ($ty:ty) => {
        impl $crate::type_::liquid::LiquidT for $ty {
            fn liquid(&self) -> &$crate::type_::liquid::Liquid {
                (self as &dyn $crate::ctype::content::ContentT).find_class::<$crate::type_::liquid::Liquid>().unwrap()
            }
        }
    };
}

impl Liquid {
    /// `drawPuddle(Puddle puddle)` of `Liquid` (the `super` call of subclasses)
    pub fn draw_puddle_base(&self, puddle: &std::rc::Rc<dyn crate::gen_::Puddlec>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::math::mathf::Mathf;
        use arc_core::math::rand::Rand;

        let (amount, x, y) = (puddle.amount(), puddle.x(), puddle.y());
        let f = Mathf::clamp(amount / (crate::entities::puddles::Puddles::maxLiquid / 1.5), 0.0, 1.0);
        let smag = if puddle.tile().is_some_and(|t| t.floor().is_liquid.get()) { 0.8 } else { 0.0 };
        let sscl = 25.0;
        let id = self.id.get() as i32;
        let time = Time::get().time;

        let mut c = self.color.get();
        c.shift_value(-0.05);
        Draw::color_c(&c);
        Fill::circle(x + Mathf::sin_scl(time + (id * 532) as f32, sscl, smag), y + Mathf::sin_scl(time + (id * 53) as f32, sscl, smag), f * 8.0);

        let length = f * 6.0;
        let mut rand = Rand::new();
        rand.set_seed(id as i64);
        for i in 0..3 {
            let mut v = arc_core::math::geom::vec2::Vec2::default();
            let ang = rand.random(360.0);
            let len = rand.random(length);
            v.trns(ang, len);
            let (vx, vy) = (x + v.x, y + v.y);

            Fill::circle(vx + Mathf::sin_scl(time + (i * 532) as f32, sscl, smag), vy + Mathf::sin_scl(time + (i * 53) as f32, sscl, smag), f * 5.0);
        }

        Draw::color();

        let light = self.light_color.get();
        if light.a > 0.001 && f > 0.0 {
            crate::graphics::drawf::Drawf::light(x, y, 30.0 * f, &light, self.color.get().a * f * 0.8);
        }
    }
}

pub struct Liquid {
    pub unlockable: UnlockableContent,
    /// If true, this fluid is treated as a gas (and does not create puddles)
    pub gas: Cell<bool>,
    /// Color used in pipes and on the ground.
    pub color: Cell<Color>,
    /// Color of this liquid in gas form.
    pub gas_color: Cell<Color>,
    /// Color used in bars.
    pub bar_color: Cell<Option<Color>>,
    /// Color used to draw lights. Note that the alpha channel is used to dictate brightness.
    pub light_color: Cell<Color>,
    /// 0-1, 0 is completely not flammable, anything above that may catch fire when exposed to heat, 0.5+ is very
    /// flammable.
    pub flammability: Cell<f32>,
    /// temperature: 0.5 is 'room' temperature, 0 is very cold, 1 is molten hot
    pub temperature: Cell<f32>,
    /// how much heat this liquid can store. 0.4=water (decent), anything lower is probably less dense and bad at
    /// cooling.
    pub heat_capacity: Cell<f32>,
    /// how thick this liquid is. 0.5=water (relatively viscous), 1 would be something like tar (very slow).
    pub viscosity: Cell<f32>,
    /// how prone to exploding this liquid is, when heated. 0 = nothing, 1 = nuke
    pub explosiveness: Cell<f32>,
    /// whether this fluid reacts in blocks at all (e.g. slag with water)
    pub block_reactive: Cell<bool>,
    /// if false, this liquid cannot be a coolant
    pub coolant: Cell<bool>,
    /// if true, this liquid can move through blocks as a puddle.
    pub move_through_blocks: Cell<bool>,
    /// if true, this liquid can be incinerated in the incinerator block.
    pub incinerable: Cell<bool>,
    /// The associated status effect (null when the liquid is created before `StatusEffects.load()`, like Java).
    pub effect: Cell<Option<&'static StatusEffect>>,
    /// Effect shown in puddles.
    pub particle_effect: Cell<&'static dyn EffectT>,
    /// Particle effect rate spacing in ticks.
    pub particle_spacing: Cell<f32>,
    /// Temperature at which this liquid vaporizes. This isn't just boiling.
    pub boil_point: Cell<f32>,
    /// If true, puddle size is capped.
    pub cap_puddles: Cell<bool>,
    /// Effect when this liquid vaporizes.
    pub vapor_effect: Cell<&'static dyn EffectT>,
    /// If true, this liquid is hidden in most UI.
    pub hidden: Cell<bool>,
    /// Liquids this puddle can stay on, e.g. oil on water. (`ObjectSet`: set semantics, insertion order)
    pub can_stay_on: RefCell<Vec<&'static dyn LiquidT>>,
    /// The outer object.
    self_liquid: Cell<Option<&'static dyn LiquidT>>,
}

impl std::ops::Deref for Liquid {
    type Target = UnlockableContent;

    fn deref(&self) -> &UnlockableContent {
        &self.unlockable
    }
}

crate::impl_content!(Liquid, unlockable, Liquid::VT, unlockable);
crate::impl_liquid!(Liquid);

#[allow(non_upper_case_globals)]
impl Liquid {
    //must be static and global so conduits don't conflict - DO NOT INTERACT WITH THESE IN MODS OR I WILL PERSONALLY YELL
    //AT YOU
    pub const animationFrames: i32 = 50;
    pub const animationScaleGas: f32 = 190.0;
    pub const animationScaleLiquid: f32 = 230.0;

    pub const VT: ContentVt = ContentVt {
        class_name: "mindustry.type.Liquid",
        init: Self::init_content,
        is_hidden: Self::is_hidden,
        set_stats: Self::set_stats,
        to_string: Self::to_string,
        get_content_type: |_| ContentType::liquid,
        ..UnlockableContent::VT
    };

    /// The fields, before the constructor body runs: `color = new Color(color)`.
    pub fn new_part(name: &str, color: Color) -> Liquid {
        Liquid {
            unlockable: UnlockableContent::new_part(name),
            gas: Cell::new(false),
            color: Cell::new(color),
            gas_color: Cell::new(Color::lightGray),
            bar_color: Cell::new(None),
            light_color: Cell::new(Color::clear),
            flammability: Cell::new(0.0),
            temperature: Cell::new(0.5),
            heat_capacity: Cell::new(0.5),
            viscosity: Cell::new(0.5),
            explosiveness: Cell::new(0.0),
            block_reactive: Cell::new(true),
            coolant: Cell::new(true),
            move_through_blocks: Cell::new(false),
            incinerable: Cell::new(true),
            effect: Cell::new(StatusEffects::none_opt()),
            particle_effect: Cell::new(Fx::none().this()),
            particle_spacing: Cell::new(60.0),
            boil_point: Cell::new(2.0),
            cap_puddles: Cell::new(true),
            vapor_effect: Cell::new(Fx::vapor().this()),
            hidden: Cell::new(false),
            can_stay_on: RefCell::new(Vec::new()),
            self_liquid: Cell::new(None),
        }
    }

    /// The constructor body, for this class and its subclasses.
    pub fn init(this: &'static dyn LiquidT) {
        UnlockableContent::init(this);
        this.liquid().self_liquid.set(Some(this));
    }

    /// `Liquid(String name, Color color)`
    pub fn new_color(name: &str, color: Color) -> &'static Liquid {
        let liquid = leak(Liquid::new_part(name, color));
        Liquid::init(liquid);
        liquid
    }

    /// For modding only. (`Liquid(String name)`)
    pub fn new(name: &str) -> &'static Liquid {
        Self::new_color(name, Color::black)
    }

    /// This liquid as the outer object (`this`).
    pub fn this(&self) -> &'static dyn LiquidT {
        self.self_liquid.get().unwrap_or_else(|| panic!("liquid used before its constructor ran"))
    }

    /// The liquid of a content object (`(Liquid)content`).
    pub fn of(this: &dyn ContentT) -> &Liquid {
        this.find_class::<Liquid>().unwrap()
    }

    fn init_content(this: &dyn ContentT) {
        (UnlockableContent::VT.init)(this);
        let l = Self::of(this);
        if l.gas.get() {
            //always "boils", it's a gas
            l.boil_point.set(-1.0);
            //ensure no accidental global mutation
            let mut color = l.color.get();
            //all gases are transparent
            color.a = 0.6;
            l.color.set(color);
            //for gases, gas color is implicitly their color
            l.gas_color.set(color);
            if l.bar_color.get().is_none() {
                let mut bar = color;
                bar.a = 1.0;
                l.bar_color.set(Some(bar));
            }
        }
    }

    fn is_hidden(this: &dyn ContentT) -> bool {
        Self::of(this).hidden.get()
    }

    pub fn get_animation_frame(&self) -> i32 {
        ((Time::get().time / (if self.gas.get() { Self::animationScaleGas } else { Self::animationScaleLiquid })
            * Self::animationFrames as f32
            + (self.id.get() as i32 * 5) as f32) as i32)
            % Self::animationFrames
    }

    pub fn can_extinguish(&self) -> bool {
        self.flammability.get() < 0.1 && self.temperature.get() <= 0.5
    }

    /// `barColor()`
    pub fn bar_color(&self) -> Color {
        self.bar_color.get().unwrap_or(self.color.get())
    }

    /// `canStayOn.add(liquid)`
    pub fn add_can_stay_on(&self, liquid: &'static dyn LiquidT) {
        let mut set = self.can_stay_on.borrow_mut();
        if !set.iter().any(|l| same(*l, liquid)) {
            set.push(liquid);
        }
    }

    fn set_stats(this: &dyn ContentT) {
        let l = Self::of(this);
        let mut stats = l.stats.borrow_mut();
        stats.add_percent(Stat::explosiveness(), l.explosiveness.get());
        stats.add_percent(Stat::flammability(), l.flammability.get());
        stats.add_percent(Stat::temperature(), l.temperature.get());
        stats.add_percent(Stat::heatCapacity(), l.heat_capacity.get());
        stats.add_percent(Stat::viscosity(), l.viscosity.get());
    }

    fn to_string(this: &dyn ContentT) -> String {
        Self::of(this).localized_name.borrow().clone()
    }
}

impl Senseable for Liquid {
    /// `sense(LAccess sensor)`
    fn sense(&self, sensor: LAccess) -> f64 {
        match sensor {
            LAccess::color => self.color.get().to_double_bits(),
            LAccess::id => self.get_logic_id() as f64,
            _ => f64::NAN,
        }
    }

    /// `senseObject(LAccess sensor)`
    fn sense_object(&self, sensor: LAccess) -> Sensed {
        if sensor == LAccess::name { Sensed::Value(Some(LObj::Str(self.name.as_str().into()))) } else { Sensed::NoSensed }
    }
}
