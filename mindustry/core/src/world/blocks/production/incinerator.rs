// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/Incinerator.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::type_::item::Item;
use crate::type_::liquid::LiquidT;
use crate::world::block::BlockT;
use crate::world::meta::block_status::BlockStatus;

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Incinerator`
pub struct Incinerator {
    pub block: Block,
    pub effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub flame_color: Cell<Color>,
}

impl std::ops::Deref for Incinerator {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Incinerator, block, Incinerator::VT, unlockable);
crate::impl_block!(Incinerator, Incinerator::BVT);

impl Incinerator {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.production.Incinerator", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(IncineratorBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `Incinerator(String name)`.
    pub fn new_part(name: &str) -> Incinerator {
        let this = Incinerator {
            block: Block::new_part(name),
            effect: Cell::new(crate::content::fx::Fx::fuelburn().this()),
            flame_color: Cell::new(Color::value_of("ffad9d")),
        };
        this.has_power.set(true);
        this.has_liquids.set(true);
        this.update.set(true);
        this.solid.set(true);
        this
    }

    /// `Incinerator(String name)`
    pub fn new(name: &str) -> &'static Incinerator {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Incinerator.IncineratorBuild`
pub struct IncineratorBuild {
    pub building: Building,
    /// the outer block (`Incinerator.this`)
    pub outer: &'static Incinerator,
    pub heat: Cell<f32>,
}

impl std::ops::Deref for IncineratorBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(IncineratorBuild, building, IncineratorBuild::VT);

impl IncineratorBuild {
    pub const VT: BuildingVt = BuildingVt {
        update_tile: Self::update_tile,
        status: |this| {
            if !this.enabled() {
                BlockStatus::logicDisable
            } else if Self::of(this).heat.get() > 0.5 {
                BlockStatus::active
            } else {
                BlockStatus::noInput
            }
        },
        draw: Self::draw,
        handle_item: Self::handle_item,
        accept_item: |this, _source, _item| Self::of(this).heat.get() > 0.5 && this.enabled(),
        handle_liquid: Self::handle_liquid,
        accept_liquid: |this, _source, liquid| Self::of(this).heat.get() > 0.5 && liquid.incinerable.get() && this.enabled(),
        simple_class_name: |_| "IncineratorBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `IncineratorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> IncineratorBuild {
        let c: &'static dyn ContentT = outer;
        IncineratorBuild {
            building: Building::new_part(),
            outer: c.find_class::<Incinerator>().expect("ClassCastException: not a Incinerator"),
            heat: Cell::new(0.0),
        }
    }

    /// `new IncineratorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(IncineratorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &IncineratorBuild {
        this.find_class::<IncineratorBuild>().expect("ClassCastException: not a IncineratorBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        me.heat.set(Mathf::approach_delta(me.heat.get(), this.efficiency(), 0.04));
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        (Building::VT.draw)(this);

        if me.heat.get() > 0.0 {
            let g = 0.3;
            let r = 0.06;

            Draw::alpha(((1.0 - g) + Mathf::absin(Time::get().time, 8.0, g) + Mathf::random_f(r) - r) * me.heat.get());

            Draw::tint(&me.outer.flame_color.get());
            Fill::circle(this.x(), this.y(), 2.0);
            Draw::color_rgba(1.0, 1.0, 1.0, me.heat.get());
            Fill::circle(this.x(), this.y(), 1.0);

            Draw::color();
        }
    }

    /// `handleItem(Building source, Item item)`
    pub fn handle_item(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, _item: &'static Item) {
        if Mathf::chance(0.3) {
            Self::of(this).outer.effect.get().at(this.x(), this.y());
        }
    }

    /// `handleLiquid(Building source, Liquid liquid, float amount)`
    pub fn handle_liquid(this: &dyn Buildingc, _source: &Rc<dyn Buildingc>, _liquid: &'static dyn LiquidT, _amount: f32) {
        if Mathf::chance(0.02) {
            Self::of(this).outer.effect.get().at(this.x(), this.y());
        }
    }
}
