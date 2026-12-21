// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/GenericCrafter.java

// PORT-INCOMPLETE: drawOverlay/getRegionsToOutline (renderer).

use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::world::blocks::liquid::conduit::ConduitBuild;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `GenericCrafter`
pub struct GenericCrafter {
    pub block: Block,
    /// if true, crafters with multiple liquid outputs will dump excess when there's still space for at least one liquid type
    pub dump_extra_liquid: Cell<bool>,
    pub ignore_liquid_fullness: Cell<bool>,
    pub craft_time: Cell<f32>,
    pub craft_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub update_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub update_effect_chance: Cell<f32>,
    pub update_effect_spread: Cell<f32>,
    pub warmup_speed: Cell<f32>,
    pub legacy_read_warmup: Cell<bool>,
    pub liquid_output_directions: RefCell<Vec<i32>>,
    pub drawer: Cell<&'static dyn crate::world::draw::draw_block::DrawBlockT>,
    pub output_item: RefCell<Option<crate::type_::item_stack::ItemStack>>,
    pub output_items: RefCell<Option<Vec<crate::type_::item_stack::ItemStack>>>,
    pub output_liquid: RefCell<Option<crate::type_::liquid_stack::LiquidStack>>,
    pub output_liquids: RefCell<Option<Vec<crate::type_::liquid_stack::LiquidStack>>>,
}

impl std::ops::Deref for GenericCrafter {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(GenericCrafter, block, GenericCrafter::VT, unlockable);
crate::impl_block!(GenericCrafter, GenericCrafter::BVT);

impl GenericCrafter {
    /// `afterPatch()`
    fn after_patch_crafter(c: &dyn crate::ctype::content::ContentT) {
        (Block::VT.after_patch)(c);
        let b = c.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        if b.output_items.borrow().is_some() {
            b.has_items.set(true);
        }
        let liquids = b.output_liquids.borrow().is_some();
        b.outputs_liquid.set(liquids);
        if liquids {
            b.has_liquids.set(true);
        }
    }

    pub const VT: ContentVt = ContentVt {
        after_patch: Self::after_patch_crafter,
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.GenericCrafter", init: Self::init_content, load: Self::load_drawer, ..Block::VT };
    /// `load()`: the parent's, then `drawer.load(this)`
    pub fn load_drawer(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        let b = this.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        b.drawer.get().load(b.this());
    }

    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
        draw_overlay: Self::draw_overlay_vt,
        get_regions_to_outline: |this, out| {
            let c: &dyn crate::ctype::content::ContentT = this;
            c.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter").drawer.get().get_regions_to_outline(this, out)
        },
 build_type: Some(GenericCrafterBuild::create), outputs_items: Self::outputs_items_vt, rotated_output_dest: Self::rotated_output_dest_vt, icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        b.drawer.get().final_icons(this)
    }

    /// The fields and the constructor body of `GenericCrafter(String name)`.
    pub fn new_part(name: &str) -> GenericCrafter {
        let this = GenericCrafter {
            block: Block::new_part(name),
            dump_extra_liquid: Cell::new(true),
            ignore_liquid_fullness: Cell::new(false),
            craft_time: Cell::new(80.0),
            craft_effect: Cell::new(crate::content::fx::Fx::none().this()),
            update_effect: Cell::new(crate::content::fx::Fx::none().this()),
            update_effect_chance: Cell::new(0.04),
            update_effect_spread: Cell::new(4.0),
            warmup_speed: Cell::new(0.019),
            legacy_read_warmup: Cell::new(false),
            liquid_output_directions: RefCell::new(vec![-1]),
            drawer: Cell::new(crate::world::draw::draw_default::DrawDefault::new()),
            output_item: RefCell::new(None),
            output_items: RefCell::new(None),
            output_liquid: RefCell::new(None),
            output_liquids: RefCell::new(None),
        };
        this.update.set(true);
        this.solid.set(true);
        this.has_items.set(true);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopMachine();
        this.sync.set(true);
        this.ambient_sound_volume.set(0.03);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::factory]);
        this.draw_arrow.set(false);
        this
    }

    /// `GenericCrafter(String name)`
    pub fn new(name: &str) -> &'static GenericCrafter {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl GenericCrafter {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        Self::init_outputs(this);
        crate::world::block::Block::init_block(c);
    }

    /// The part of `init()` before `super.init()`.
    pub fn init_outputs(this: &GenericCrafter) {
        if this.output_items.borrow().is_none() {
            if let Some(o) = this.output_item.borrow().as_ref() {
                *this.output_items.borrow_mut() = Some(vec![o.clone()]);
            }
        }

        if this.output_liquids.borrow().is_none() {
            if let Some(o) = this.output_liquid.borrow().as_ref() {
                *this.output_liquids.borrow_mut() = Some(vec![o.clone()]);
            }
        }

        if this.output_liquid.borrow().is_none() {
            let first = this.output_liquids.borrow().as_ref().and_then(|l| l.first().cloned());
            if let Some(first) = first {
                *this.output_liquid.borrow_mut() = Some(first);
            }
        }

        this.outputs_liquid.set(this.output_liquids.borrow().is_some());

        if this.output_items.borrow().is_some() {
            this.has_items.set(true);
        }
        if this.output_liquids.borrow().is_some() {
            this.has_liquids.set(true);
        }
    }

    /// `outputsItems()`
    pub fn outputs_items_vt(this: &dyn BlockT) -> bool {
        (this as &dyn ContentT).find_class::<GenericCrafter>().expect("GenericCrafter").output_items.borrow().is_some()
    }

    /// `rotatedOutput(int fromX, int fromY, Tile destination)`
    pub fn rotated_output_dest_vt(this: &dyn BlockT, from_x: i32, from_y: i32, destination: &Tile) -> bool {
        let me = (this as &dyn ContentT).find_class::<GenericCrafter>().expect("GenericCrafter");
        if !destination.build().is_some_and(|b| b.find_class::<ConduitBuild>().is_some()) {
            return false;
        }
        let Some(crafter) = crate::vars::Vars::world().build(from_x, from_y) else { return false };
        let relative = Mathf::mod_int(crafter.relative_to_tile(destination) as i32 - crafter.rotation(), 4);

        for &dir in me.liquid_output_directions.borrow().iter() {
            if dir == -1 || dir == relative {
                return false;
            }
        }
        true
    }
}

/// The methods of `GenericCrafterBuild` that subclasses override.
pub struct GenericCrafterBuildVt {
    pub warmup_target: fn(&dyn Buildingc) -> f32,
    pub scale_output: fn(&dyn Buildingc, f32) -> f32,
    pub craft: fn(&dyn Buildingc),
    pub dump_outputs: fn(&dyn Buildingc),
}

/// `GenericCrafter.GenericCrafterBuild`
pub struct GenericCrafterBuild {
    pub building: Building,
    /// the outer block (`GenericCrafter.this`)
    pub outer: &'static GenericCrafter,
    pub progress: Cell<f32>,
    pub total_progress: Cell<f32>,
    pub warmup: Cell<f32>,
    pub output_accumulator: RefCell<Option<Vec<f32>>>,
    pub gcvt: Cell<&'static GenericCrafterBuildVt>,
}

impl std::ops::Deref for GenericCrafterBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(GenericCrafterBuild, building, GenericCrafterBuild::VT);

impl GenericCrafterBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: |this| Self::of(this).outer.drawer.get().draw(this),
        draw_light: |this| { (Building::VT.draw_light)(this); Self::of(this).outer.drawer.get().draw_light(this); },
        should_consume: Self::should_consume,
        update_tile: Self::update_tile,
        get_progress_increase: Self::get_progress_increase,
        warmup: |this| Self::of(this).warmup.get(),
        total_progress: |this| Self::of(this).total_progress.get(),
        sense: Self::sense,
        progress: |this| Mathf::clamp01(Self::of(this).progress.get()),
        get_maximum_accepted: |this, _| this.block().item_capacity.get(),
        should_ambient_sound: |this| this.efficiency() > 0.0,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "GenericCrafterBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `GenericCrafterBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> GenericCrafterBuild {
        let c: &'static dyn ContentT = outer;
        GenericCrafterBuild {
            building: Building::new_part(),
            outer: c.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter"),
            progress: Cell::new(0.0),
            total_progress: Cell::new(0.0),
            warmup: Cell::new(0.0),
            output_accumulator: RefCell::new(None),
            gcvt: Cell::new(&Self::GCVT),
        }
    }

    /// `new GenericCrafterBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(GenericCrafterBuild)build`
    pub fn of(this: &dyn Buildingc) -> &GenericCrafterBuild {
        this.find_class::<GenericCrafterBuild>().expect("ClassCastException: not a GenericCrafterBuild")
    }

    pub const GCVT: GenericCrafterBuildVt = GenericCrafterBuildVt { warmup_target: |_| 1.0, scale_output: |_, amount| amount, craft: Self::craft_base, dump_outputs: Self::dump_outputs_base };

    /// Called after `new_part` for subclasses with their own table.
    pub fn init_accumulator(&self) {
        let n = self.outer.output_items.borrow().as_ref().map_or(0, |l| l.len());
        if n > 0 {
            *self.output_accumulator.borrow_mut() = Some(vec![0.0; n]);
        }
    }

    /// `shouldConsume()`
    pub fn should_consume(this: &dyn Buildingc) -> bool {
        let me = Self::of(this);
        let o = me.outer;
        let cap = this.block().item_capacity.get();
        if let Some(outs) = o.output_items.borrow().as_ref() {
            for output in outs {
                if this.items().as_ref().unwrap().get(output.item) as f32 + (me.gcvt.get().scale_output)(this, output.amount as f32) > cap as f32 {
                    return false;
                }
            }
        }

        if let Some(outs) = o.output_liquids.borrow().as_ref() {
            if !o.ignore_liquid_fullness.get() {
                let mut all_full = true;
                let lcap = this.block().liquid_capacity.get();
                for output in outs {
                    if this.liquids().as_ref().unwrap().get(output.liquid) >= lcap - 0.001 {
                        if !o.dump_extra_liquid.get() {
                            return false;
                        }
                    } else {
                        // if there's still space left, it's not full for all liquids
                        all_full = false;
                    }
                }

                // if there is no space left for any liquid, it can't reproduce
                if all_full {
                    return false;
                }
            }
        }

        this.enabled()
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if this.efficiency() > 0.0 {
            me.progress.set(me.progress.get() + this.get_progress_increase(o.craft_time.get()));
            me.warmup.set(Mathf::approach_delta(me.warmup.get(), (me.gcvt.get().warmup_target)(this), o.warmup_speed.get()));

            // continuously output based on efficiency
            if let Some(outs) = o.output_liquids.borrow().as_ref() {
                let inc = this.get_progress_increase(1.0);
                let lcap = this.block().liquid_capacity.get();
                let self_rc = this.rc_buildingc().expect("building");
                for output in outs {
                    let amt = (output.amount * inc).min(lcap - this.liquids().as_ref().unwrap().get(output.liquid));
                    this.handle_liquid(&self_rc, output.liquid, amt);
                }
            }

            if this.was_visible() && Mathf::chance_delta(o.update_effect_chance.get() as f64) {
                let spread = o.size.get() as f32 * o.update_effect_spread.get();
                o.update_effect.get().at(this.x() + Mathf::range(spread), this.y() + Mathf::range(spread));
            }
        } else {
            me.warmup.set(Mathf::approach_delta(me.warmup.get(), 0.0, o.warmup_speed.get()));
        }

        me.total_progress.set(me.total_progress.get() + me.warmup.get() * Time::get().delta);

        if me.progress.get() >= 1.0 {
            (me.gcvt.get().craft)(this);
        }

        (me.gcvt.get().dump_outputs)(this);
    }

    /// `getProgressIncrease(float baseTime)`
    pub fn get_progress_increase(this: &dyn Buildingc, base_time: f32) -> f32 {
        let me = Self::of(this);
        let o = me.outer;
        if o.ignore_liquid_fullness.get() {
            return (Building::VT.get_progress_increase)(this, base_time);
        }

        // limit progress increase by maximum amount of liquid it can produce
        let mut scaling = 1.0f32;
        let mut max = 1.0f32;
        if let Some(outs) = o.output_liquids.borrow().as_ref() {
            max = 0.0;
            let lcap = this.block().liquid_capacity.get();
            for s in outs {
                let value = (lcap - this.liquids().as_ref().unwrap().get(s.liquid)) / ((me.gcvt.get().scale_output)(this, s.amount) * this.edelta());
                scaling = scaling.min(value);
                max = max.max(value);
            }
        }

        (Building::VT.get_progress_increase)(this, base_time) * (if o.dump_extra_liquid.get() { max.min(1.0) } else { scaling })
    }

    /// `craft()`
    pub fn craft_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        this.consume();

        if let Some(outs) = o.output_items.borrow().as_ref() {
            {
                let mut acc = me.output_accumulator.borrow_mut();
                if acc.as_ref().is_none_or(|a| a.len() != outs.len()) {
                    *acc = Some(vec![0.0; outs.len()]);
                }
            }

            for (i, output) in outs.iter().enumerate() {
                let scaled = (me.gcvt.get().scale_output)(this, output.amount as f32);
                let floored = {
                    let mut acc = me.output_accumulator.borrow_mut();
                    let a = acc.as_mut().unwrap();
                    a[i] += scaled;
                    let floored = Mathf::floor(a[i]);
                    a[i] -= floored as f32;
                    floored
                };
                for _ in 0..floored {
                    this.offload(output.item);
                }
            }
        }

        if this.was_visible() {
            o.craft_effect.get().at(this.x(), this.y());
        }

        me.progress.set(me.progress.get() % 1.0);
    }

    /// `dumpOutputs()`
    pub fn dump_outputs_base(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if let Some(outs) = o.output_items.borrow().as_ref() {
            if this.timer_index(this.block().timer_dump.get(), this.block().dump_time.get() as f32 / this.time_scale()) {
                for output in outs {
                    let amount = std::cmp::max(1, Mathf::round((me.gcvt.get().scale_output)(this, output.amount as f32)));
                    for _ in 0..amount {
                        if !this.dump_item(Some(output.item)) {
                            break;
                        }
                    }
                }
            }
        }

        if let Some(outs) = o.output_liquids.borrow().as_ref() {
            let dirs = o.liquid_output_directions.borrow();
            for (i, out) in outs.iter().enumerate() {
                let dir = if dirs.len() > i { dirs[i] } else { -1 };
                this.dump_liquid_dir(out.liquid, 2.0, dir);
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let o = Self::of(this).outer;
        if sensor == LAccess::progress {
            return this.progress() as f64;
        }
        if sensor == LAccess::totalLiquids {
            if let Some(l) = o.output_liquid.borrow().as_ref() {
                return this.liquids().as_ref().unwrap().get(l.liquid) as f64;
            }
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.progress.get());
        write.f(me.warmup.get());
        if me.outer.legacy_read_warmup.get() {
            write.f(0.0);
        }
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.progress.set(read.f());
        me.warmup.set(read.f());
        if me.outer.legacy_read_warmup.get() {
            read.f();
        }
    }
}

#[allow(unused_variables)]
impl GenericCrafter {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        this_.drawer.get().draw_plan(this, plan, list);
    }

    fn draw_overlay_vt(this: &dyn BlockT, x: f32, y: f32, rotation: i32) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        use arc_core::math::geom::geometry::Geometry;
        let ts = crate::vars::Vars::tilesize as f32;
        if let Some(outs) = this_.output_liquids.borrow().as_ref() {
            let dirs = this_.liquid_output_directions.borrow();
            for i in 0..outs.len() {
                let dir = if dirs.len() > i { dirs[i] } else { -1 };

                if dir != -1 {
                    arc_core::graphics::g2d::draw::Draw::rect_wh(
                        &{ use crate::ctype::unlockable_content::UnlockableExt; (outs[i].liquid as &dyn crate::ctype::unlockable_content::UnlockableT).unlockable_part().full_icon.borrow().clone().unwrap_or_default() },
                        x + Geometry::d4x(dir + rotation) as f32 * (this_.size.get() as f32 * ts / 2.0 + 4.0),
                        y + Geometry::d4y(dir + rotation) as f32 * (this_.size.get() as f32 * ts / 2.0 + 4.0),
                        8.0,
                        8.0,
                    );
                }
            }
        }
    }

}

#[allow(unused_variables)]
impl GenericCrafter {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        a.stats.borrow_mut().time_period = a.craft_time.get();
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if (a.has_items.get() && a.item_capacity.get() > 0) || a.output_items.borrow().is_some() {
            stats.add_num(Stat::productionTime(), a.craft_time.get() / 60.0, StatUnit::seconds());
        }
        if let Some(oi) = a.output_items.borrow().as_ref() {
            stats.add(Stat::output(), StatValues::items_period(a.craft_time.get(), oi.clone()));
        }
        if let Some(ol) = a.output_liquids.borrow().as_ref() {
            stats.add(Stat::output(), StatValues::liquids(1.0, ol.clone()));
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<GenericCrafter>().expect("ClassCastException: not a GenericCrafter");
        // set up liquid bars for liquid outputs
        let outs: Vec<_> = a.output_liquids.borrow().as_ref().map(|o| o.iter().map(|s| s.liquid).collect()).unwrap_or_default();
        if !outs.is_empty() {
            // no need for dynamic liquid bar
            a.remove_bar("liquid");
            // then display output buffer
            for liquid in outs {
                a.add_liquid_bar(liquid);
            }
        }
    }

}
