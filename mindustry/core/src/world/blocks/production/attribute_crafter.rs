// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/AttributeCrafter.java


use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use crate::game::team::Team;
use crate::world::blocks::production::generic_crafter::{GenericCrafterBuild, GenericCrafterBuildVt};
use crate::world::tile::Tile;
use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::production::generic_crafter::GenericCrafter;

/// `AttributeCrafter`
pub struct AttributeCrafter {
    pub generic_crafter: GenericCrafter,
    /// Base efficiency of the crafter.
    pub base_efficiency: Cell<f32>,
    /// Maximum efficiency/output boost from attributes.
    pub max_boost: Cell<f32>,
    /// Minimum efficiency required to place this block.
    pub min_efficiency: Cell<f32>,
    /// Whether to show this bar in the UI.
    pub display_efficiency: Cell<bool>,
    /// Whether to show this bar in the UI.
    pub display_scaled_output: Cell<bool>,
    /// Whether liquid consumption scales with efficiency.
    pub scale_liquid_consumption: Cell<bool>,
    /// Scaled output (yield) multiplier, scales with attribute. <=0 to disable.
    pub output_scale: Cell<f32>,
    /// Scaled efficiency (speed) multiplier, scales with attribute. <=0 to disable.
    pub boost_scale: Cell<f32>,
    pub attribute: Cell<&'static crate::world::meta::attribute::Attribute>,
}

impl std::ops::Deref for AttributeCrafter {
    type Target = GenericCrafter;

    fn deref(&self) -> &GenericCrafter {
        &self.generic_crafter
    }
}

crate::impl_content!(AttributeCrafter, generic_crafter, AttributeCrafter::VT, unlockable);
crate::impl_block!(AttributeCrafter, AttributeCrafter::BVT);

impl AttributeCrafter {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.AttributeCrafter", ..GenericCrafter::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,
 build_type: Some(AttributeCrafterBuild::create), can_place_on: Self::can_place_on_vt, ..GenericCrafter::BVT };

    /// The fields and the constructor body of `AttributeCrafter(String name)`.
    pub fn new_part(name: &str) -> AttributeCrafter {
        AttributeCrafter {
            generic_crafter: GenericCrafter::new_part(name),
            base_efficiency: Cell::new(1.0),
            max_boost: Cell::new(1.0),
            min_efficiency: Cell::new(-1.0),
            display_efficiency: Cell::new(true),
            display_scaled_output: Cell::new(true),
            scale_liquid_consumption: Cell::new(false),
            output_scale: Cell::new(0.0),
            boost_scale: Cell::new(1.0),
            attribute: Cell::new(crate::world::meta::attribute::Attribute::heat()),
        }
    }

    /// `AttributeCrafter(String name)`
    pub fn new(name: &str) -> &'static AttributeCrafter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl AttributeCrafter {
    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, _rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<AttributeCrafter>().expect("AttributeCrafter");
        let mut temp = arc_core::struct_::seq::Seq::new();
        let mut sum = 0.0;
        let attr = me.attribute.get();
        tile.get_linked_tiles_as_seq(this, &mut temp).each(|other| sum += other.floor().attributes.borrow_mut().get(attr));
        me.base_efficiency.get() + sum >= me.min_efficiency.get()
    }
}

/// `AttributeCrafter.AttributeCrafterBuild`
pub struct AttributeCrafterBuild {
    pub generic_crafter_build: GenericCrafterBuild,
    /// the outer block (`AttributeCrafter.this`)
    pub outer: &'static AttributeCrafter,
    pub attrsum: Cell<f32>,
}

impl std::ops::Deref for AttributeCrafterBuild {
    type Target = GenericCrafterBuild;

    fn deref(&self) -> &GenericCrafterBuild {
        &self.generic_crafter_build
    }
}

crate::gen_::building::impl_building!(AttributeCrafterBuild, generic_crafter_build, AttributeCrafterBuild::VT);

impl AttributeCrafterBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_progress_increase: Self::get_progress_increase,
        efficiency_scale: Self::efficiency_scale,
        picked_up: Self::picked_up,
        on_proximity_update: Self::on_proximity_update,
        simple_class_name: |_| "AttributeCrafterBuild".to_string(),
        ..GenericCrafterBuild::VT
    };

    /// The fields of a new `AttributeCrafterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> AttributeCrafterBuild {
        let c: &'static dyn ContentT = outer;
        AttributeCrafterBuild {
            generic_crafter_build: { let g = GenericCrafterBuild::new_part(outer); g.gcvt.set(&AttributeCrafterBuild::GCVT); g },
            outer: c.find_class::<AttributeCrafter>().expect("ClassCastException: not a AttributeCrafter"),
            attrsum: Cell::new(0.0),
        }
    }

    /// `new AttributeCrafterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(AttributeCrafterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &AttributeCrafterBuild {
        this.find_class::<AttributeCrafterBuild>().expect("ClassCastException: not a AttributeCrafterBuild")
    }

    pub const GCVT: GenericCrafterBuildVt = GenericCrafterBuildVt { scale_output: Self::scale_output, ..GenericCrafterBuild::GCVT };

    /// `getProgressIncrease(float base)`
    pub fn get_progress_increase(this: &dyn Buildingc, base: f32) -> f32 {
        (GenericCrafterBuild::VT.get_progress_increase)(this, base) * Self::efficiency_multiplier(this)
    }

    /// `outputMultiplier()`
    pub fn output_multiplier(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        let o = me.outer;
        o.base_efficiency.get() + o.max_boost.get().min(o.output_scale.get() * me.attrsum.get()) + o.attribute.get().env()
    }

    /// `efficiencyMultiplier()`
    pub fn efficiency_multiplier(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        let o = me.outer;
        o.base_efficiency.get() + o.max_boost.get().min(o.boost_scale.get() * me.attrsum.get()) + o.attribute.get().env()
    }

    /// `efficiencyScale()`
    pub fn efficiency_scale(this: &dyn Buildingc) -> f32 {
        if Self::of(this).outer.scale_liquid_consumption.get() {
            Self::efficiency_multiplier(this)
        } else {
            (Building::VT.efficiency_scale)(this)
        }
    }

    /// `scaleOutput(float amount)`
    pub fn scale_output(this: &dyn Buildingc, amount: f32) -> f32 {
        if Self::of(this).outer.output_scale.get() > 0.0 {
            amount * Self::output_multiplier(this)
        } else {
            amount
        }
    }

    /// `pickedUp()`
    pub fn picked_up(this: &dyn Buildingc) {
        Self::of(this).attrsum.set(0.0);
        GenericCrafterBuild::of(this).warmup.set(0.0);
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);
        let t = this.tile();
        me.attrsum.set(me.outer.sum_attribute(Some(me.outer.attribute.get()), t.x.get() as i32, t.y.get() as i32));
    }
}

#[allow(unused_variables)]
impl AttributeCrafter {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (GenericCrafter::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<AttributeCrafter>().expect("ClassCastException: not a AttributeCrafter");
        if (!this_.display_efficiency.get() || this_.boost_scale.get() <= 0.0) && (!this_.display_scaled_output.get() || this_.output_scale.get() <= 0.0) {
            return;
        }
        let bundle = arc_core::core::Core::bundle();
        let attr = Some(this_.attribute.get());
        let mut text = String::new();
        if this_.display_efficiency.get() && this_.boost_scale.get() > 0.0 {
            let v = ((this_.base_efficiency.get() + this_.max_boost.get().min(this_.boost_scale.get() * this_.sum_attribute(attr, x, y))) * 100.0) as i64;
            text += &bundle.format("bar.efficiency", &[arc_core::rt::message_format::FmtArg::Long(v)]);
        }
        if this_.display_scaled_output.get() && this_.output_scale.get() > 0.0 {
            let v = ((1.0 + this_.max_boost.get().min(this_.output_scale.get() * this_.sum_attribute(attr, x, y))) * 100.0) as i64;
            text += "\n";
            text += &bundle.format("bar.yield", &[arc_core::rt::message_format::FmtArg::Long(v)]);
        }
        this_.draw_place_text(&text, x, y, valid);
    }

}

#[allow(unused_variables)]
impl AttributeCrafter {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<AttributeCrafter>().expect("ClassCastException: not a AttributeCrafter");
        (GenericCrafter::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let stat = if a.base_efficiency.get() <= 0.0001 { Stat::tiles() } else { Stat::affinities() };
        let sz = a.size.get() as f32;
        if a.output_scale.get() > 0.0 {
            let gc = this.find_class::<crate::world::blocks::production::generic_crafter::GenericCrafter>().expect("GenericCrafter");
            stats.add(stat, StatValues::blocks_attr_outputs(a.attribute.get(), a.floating.get(), a.boost_scale.get() * sz * sz, a.output_scale.get() * sz * sz, gc.output_items.borrow().clone(), gc.craft_time.get(), !a.display_efficiency.get(), true));
        } else {
            stats.add(stat, StatValues::blocks_attr(a.attribute.get(), a.floating.get(), a.boost_scale.get() * sz * sz, !a.display_efficiency.get()));
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (GenericCrafter::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<AttributeCrafter>().expect("ClassCastException: not a AttributeCrafter");
        if (!a.display_efficiency.get() || a.boost_scale.get() <= 0.0) && (!a.display_scaled_output.get() || a.output_scale.get() <= 0.0) {
            return;
        }
        if a.display_efficiency.get() && a.boost_scale.get() > 0.0 {
            a.add_bar("efficiency", std::rc::Rc::new(move |entity| {
                let (e1, e2) = (entity.clone(), entity.clone());
                Some(crate::ui::bar::Bar::new_prov(
                    std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.efficiency", &[arc_core::rt::message_format::FmtArg::Long((AttributeCrafterBuild::efficiency_multiplier(&*e1) * 100.0) as i32 as i64)])),
                    std::rc::Rc::new(|| crate::graphics::pal::Pal::lightOrange),
                    std::rc::Rc::new(move || AttributeCrafterBuild::efficiency_multiplier(&*e2)),
                ))
            }));
        }
        if a.display_scaled_output.get() && a.output_scale.get() > 0.0 {
            a.add_bar("yield", std::rc::Rc::new(move |entity| {
                let (e1, e2) = (entity.clone(), entity.clone());
                Some(crate::ui::bar::Bar::new_prov(
                    std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.yield", &[arc_core::rt::message_format::FmtArg::Long((AttributeCrafterBuild::output_multiplier(&*e1) * 100.0) as i32 as i64)])),
                    std::rc::Rc::new(|| crate::graphics::pal::Pal::lightOrange),
                    std::rc::Rc::new(move || AttributeCrafterBuild::output_multiplier(&*e2)),
                ))
            }));
        }
    }

}
