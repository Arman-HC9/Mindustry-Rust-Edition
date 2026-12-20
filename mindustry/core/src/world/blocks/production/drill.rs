// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/Drill.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use arc_core::math::mathf::Mathf;
use crate::game::team::Team;
use crate::logic::l_var::LObj;
use crate::logic::senseable::Sensed;
use crate::type_::item::Item;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Drill`
#[mindustry_attrs::loads]
pub struct Drill {
    pub block: Block,
    pub hardness_drill_multiplier: Cell<f32>,
    /// Maximum tier of blocks this drill can mine.
    pub tier: Cell<i32>,
    /// Base time to drill one ore, in frames.
    pub drill_time: Cell<f32>,
    /// How many times faster the drill will progress when boosted by liquid.
    pub liquid_boost_intensity: Cell<f32>,
    /// Speed at which the drill speeds up.
    pub warmup_speed: Cell<f32>,
    /// Special exemption item that this drill can't mine.
    pub blocked_item: Cell<Option<&'static crate::type_::item::Item>>,
    /// Special exemption items that this drill can't mine.
    pub blocked_items: RefCell<Option<Vec<&'static crate::type_::item::Item>>>,
    /// `getDrillTime(Item)` (overridden by `BurstDrill`)
    pub drill_time_fn: Cell<fn(&Drill, &'static crate::type_::item::Item) -> f32>,
    pub return_item: Cell<Option<&'static crate::type_::item::Item>>,
    pub return_count: Cell<i32>,
    /// Whether to draw the item this drill is mining.
    pub draw_mine_item: Cell<bool>,
    /// Effect played when an item is produced. This is colored.
    pub drill_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Drill effect randomness. Block size by default.
    pub drill_effect_rnd: Cell<f32>,
    /// Chance of displaying the effect. Useful for extremely fast drills.
    pub drill_effect_chance: Cell<f32>,
    /// Speed the drill bit rotates at.
    pub rotate_speed: Cell<f32>,
    /// Effect randomly played while drilling.
    pub update_effect: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    /// Chance the update effect will appear.
    pub update_effect_chance: Cell<f32>,
    pub draw_rim: Cell<bool>,
    pub draw_spin_sprite: Cell<bool>,
    pub heat_color: Cell<Color>,
    #[load("@-rim")]
    pub rim_region: RefCell<TextureRegion>,
    #[load("@-rotator")]
    pub rotator_region: RefCell<TextureRegion>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-item", fallback = "drill-item-@size")]
    pub item_region: RefCell<TextureRegion>,
    pub drill_multipliers: RefCell<arc_core::struct_::object_float_map::ObjectFloatMap<&'static crate::type_::item::Item>>,
}

impl std::ops::Deref for Drill {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Drill, block, Drill::VT, unlockable);
crate::impl_block!(Drill, Drill::BVT);

impl Drill {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.Drill", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        icons: Self::icons_vt,
        set_bars: Self::set_bars_vt,

        draw_plan_config: Self::dpc,
        draw_place: Self::draw_place_vt,
 build_type: Some(DrillBuild::create), can_place_on: Self::can_place_on_vt, ..Block::BVT };

    /// The fields and the constructor body of `Drill(String name)`.
    pub fn new_part(name: &str) -> Drill {
        let this = Drill {
            block: Block::new_part(name),
            hardness_drill_multiplier: Cell::new(50.0),
            tier: Cell::new(0),
            drill_time: Cell::new(300.0),
            liquid_boost_intensity: Cell::new(1.6),
            warmup_speed: Cell::new(0.015),
            blocked_item: Cell::new(None),
            blocked_items: RefCell::new(None),
            drill_time_fn: Cell::new(Drill::get_drill_time_base),
            return_item: Cell::new(None),
            return_count: Cell::new(0),
            draw_mine_item: Cell::new(true),
            drill_effect: Cell::new(crate::content::fx::Fx::mine().this()),
            drill_effect_rnd: Cell::new(-1.0),
            drill_effect_chance: Cell::new(0.02),
            rotate_speed: Cell::new(2.0),
            update_effect: Cell::new(crate::content::fx::Fx::pulverize_small().this()),
            update_effect_chance: Cell::new(0.02),
            draw_rim: Cell::new(false),
            draw_spin_sprite: Cell::new(true),
            heat_color: Cell::new(Color::value_of("ff5512")),
            rim_region: RefCell::new(Default::default()),
            rotator_region: RefCell::new(Default::default()),
            top_region: RefCell::new(Default::default()),
            item_region: RefCell::new(Default::default()),
            drill_multipliers: RefCell::new(arc_core::struct_::object_float_map::ObjectFloatMap::new()),
        };
        this.update.set(true);
        this.solid.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::drills);
        this.has_liquids.set(true);
        this.has_items.set(true);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopDrill();
        this.ambient_sound_volume.set(0.019);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::drill]);
        this
    }

    /// `Drill(String name)`
    pub fn new(name: &str) -> &'static Drill {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Drill {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        crate::world::block::Block::init_block(c);
        let this = c.find_class::<Drill>().expect("ClassCastException: not a Drill");
        if this.blocked_items.borrow().is_none() {
            if let Some(b) = this.blocked_item.get() {
                *this.blocked_items.borrow_mut() = Some(vec![b]);
            }
        }

        if this.drill_effect_rnd.get() < 0.0 {
            this.drill_effect_rnd.set(this.size.get() as f32);
        }
    }

    /// `getDrop(Tile tile)`
    pub fn get_drop(&self, tile: &Tile) -> Option<&'static Item> {
        tile.drop()
    }

    /// `getDrillTime(Item item)`
    pub fn get_drill_time(&self, item: &'static Item) -> f32 {
        (self.drill_time_fn.get())(self, item)
    }

    /// `getDrillTime(Item item)` of `Drill`
    pub fn get_drill_time_base(this: &Drill, item: &'static Item) -> f32 {
        (this.drill_time.get() + this.hardness_drill_multiplier.get() * item.hardness.get() as f32) / this.drill_multipliers.borrow().get_or(&item, 1.0)
    }

    fn is_blocked(&self, item: &'static Item) -> bool {
        self.blocked_items.borrow().as_ref().is_some_and(|l| l.iter().any(|i| std::ptr::eq(*i, item)))
    }

    /// `canMine(Tile tile)`
    pub fn can_mine(&self, tile: Option<&Tile>) -> bool {
        let Some(tile) = tile else { return false };
        if tile.block().is_static() {
            return false;
        }
        match tile.drop() {
            Some(drops) => drops.hardness.get() <= self.tier.get() && !self.is_blocked(drops),
            None => false,
        }
    }

    /// `countOre(Tile tile)`
    pub fn count_ore(&self, tile: &Rc<Tile>) {
        self.return_item.set(None);
        self.return_count.set(0);

        // the ore counts, in the order the items are first met
        let mut counts: Vec<(&'static Item, i32)> = Vec::new();
        let mut temp = arc_core::struct_::seq::Seq::new();
        tile.get_linked_tiles_as_seq(self.this(), &mut temp).each(|other| {
            if self.can_mine(Some(other)) {
                let d = self.get_drop(other).expect("NullPointerException: drop");
                match counts.iter_mut().find(|(i, _)| std::ptr::eq(*i, d)) {
                    Some(e) => e.1 += 1,
                    None => counts.push((d, 1)),
                }
            }
        });

        let mut item_array: Vec<&'static Item> = counts.iter().map(|(i, _)| *i).collect();
        let amount = |i: &&'static Item| counts.iter().find(|(x, _)| std::ptr::eq(*x, *i)).map_or(0, |e| e.1);

        // sort by priority, then by amount, then by id
        item_array.sort_by(|a, b| {
            let ty = (!a.low_priority.get()).cmp(&!b.low_priority.get());
            if ty != std::cmp::Ordering::Equal {
                return ty;
            }
            let amounts = amount(a).cmp(&amount(b));
            if amounts != std::cmp::Ordering::Equal {
                return amounts;
            }
            a.id.get().cmp(&b.id.get())
        });

        if item_array.is_empty() {
            return;
        }

        let last = *item_array.last().unwrap();
        self.return_item.set(Some(last));
        self.return_count.set(amount(&last));
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, _rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<Drill>().expect("Drill");
        if me.is_multiblock() {
            let mut temp = arc_core::struct_::seq::Seq::new();
            let mut any = false;
            tile.get_linked_tiles_as_seq(this, &mut temp).each(|other| {
                if me.can_mine(Some(other)) {
                    any = true;
                }
            });
            any
        } else {
            me.can_mine(Some(tile))
        }
    }
}

/// `Drill.DrillBuild`
pub struct DrillBuild {
    pub building: Building,
    /// the outer block (`Drill.this`)
    pub outer: &'static Drill,
    pub progress: Cell<f32>,
    pub warmup: Cell<f32>,
    pub time_drilled: Cell<f32>,
    pub last_drill_speed: Cell<f32>,
    pub dominant_items: Cell<i32>,
    pub dominant_item: Cell<Option<&'static Item>>,
}

impl std::ops::Deref for DrillBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(DrillBuild, building, DrillBuild::VT);

impl DrillBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        draw_cracks: Self::draw_cracks,
        should_consume: |this| this.items().as_ref().unwrap().total() < this.block().item_capacity.get() && this.enabled() && Self::of(this).dominant_item.get().is_some(),
        should_ambient_sound: |this| this.efficiency() > 0.01 && this.items().as_ref().unwrap().total() < this.block().item_capacity.get(),
        ambient_volume: |this| this.efficiency() * (this.block().size.get() * this.block().size.get()) as f32 / 4.0,
        picked_up: |this| Self::of(this).dominant_item.set(None),
        on_proximity_update: Self::on_proximity_update,
        sense_object: Self::sense_object,
        update_tile: Self::update_tile,
        progress: Self::progress_vt,
        sense: Self::sense,
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "DrillBuild".to_string(),
        ..Building::VT
    };

    /// `drawCracks()`: nothing (see `drawDefaultCracks`)
    pub fn draw_cracks(_this: &dyn Buildingc) {}

    /// `drawDefaultCracks()`
    pub fn draw_default_cracks(this: &dyn Buildingc) {
        (Building::VT.draw_cracks)(this);
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let s = 0.3;
        let ts = 0.6;

        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::z(Layer::blockCracks);
        Self::draw_default_cracks(this);

        Draw::z(Layer::blockAfterCracks);
        if o.draw_rim.get() {
            Draw::color_c(&o.heat_color.get());
            Draw::alpha(me.warmup.get() * ts * (1.0 - s + Mathf::absin_time(3.0, s)));
            Draw::blend(Blending::additive);
            Draw::rect_region(&o.rim_region.borrow(), this.x(), this.y());
            Draw::blend_reset();
            Draw::color();
        }

        if o.draw_spin_sprite.get() {
            Drawf::spin_sprite(&o.rotator_region.borrow(), this.x(), this.y(), me.time_drilled.get() * o.rotate_speed.get());
        } else {
            Draw::rect_rot(&o.rotator_region.borrow(), this.x(), this.y(), me.time_drilled.get() * o.rotate_speed.get());
        }

        Draw::rect_region(&o.top_region.borrow(), this.x(), this.y());

        if let Some(item) = me.dominant_item.get() {
            if o.draw_mine_item.get() {
                Draw::color_c(&item.color.get());
                Draw::rect_region(&o.item_region.borrow(), this.x(), this.y());
                Draw::color();
            }
        }
    }

    /// The fields of a new `DrillBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DrillBuild {
        let c: &'static dyn ContentT = outer;
        DrillBuild {
            building: Building::new_part(),
            outer: c.find_class::<Drill>().expect("ClassCastException: not a Drill"),
            progress: Cell::new(0.0),
            warmup: Cell::new(0.0),
            time_drilled: Cell::new(0.0),
            last_drill_speed: Cell::new(0.0),
            dominant_items: Cell::new(0),
            dominant_item: Cell::new(None),
        }
    }

    /// `new DrillBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DrillBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DrillBuild {
        this.find_class::<DrillBuild>().expect("ClassCastException: not a DrillBuild")
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);
        let me = Self::of(this);
        me.outer.count_ore(&this.tile());
        me.dominant_item.set(me.outer.return_item.get());
        me.dominant_items.set(me.outer.return_count.get());
    }

    /// `senseObject(LAccess sensor)`
    pub fn sense_object(this: &dyn Buildingc, sensor: LAccess) -> Sensed {
        if sensor == LAccess::firstItem {
            return Sensed::Value(Self::of(this).dominant_item.get().map(|i| LObj::Content(i)));
        }
        (Building::VT.sense_object)(this, sensor)
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if this.timer_index(this.block().timer_dump.get(), this.block().dump_time.get() as f32 / this.time_scale()) {
            let d = me.dominant_item.get().filter(|d| this.items().as_ref().unwrap().has(d));
            this.dump_item(d);
        }

        let Some(dominant) = me.dominant_item.get() else { return };

        me.time_drilled.set(me.time_drilled.get() + me.warmup.get() * this.delta());

        let delay = o.get_drill_time(dominant);

        if this.items().as_ref().unwrap().total() < this.block().item_capacity.get() && me.dominant_items.get() > 0 && this.efficiency() > 0.0 {
            let speed = Mathf::lerp(1.0, o.liquid_boost_intensity.get(), this.optional_efficiency()) * this.efficiency();

            me.last_drill_speed.set((speed * me.dominant_items.get() as f32 * me.warmup.get()) / delay);
            me.warmup.set(Mathf::approach_delta(me.warmup.get(), speed, o.warmup_speed.get()));
            me.progress.set(me.progress.get() + this.delta() * me.dominant_items.get() as f32 * speed * me.warmup.get());

            if Mathf::chance_delta((o.update_effect_chance.get() * me.warmup.get()) as f64) {
                o.update_effect.get().at(this.x() + Mathf::range(o.size.get() as f32 * 2.0), this.y() + Mathf::range(o.size.get() as f32 * 2.0));
            }
        } else {
            me.last_drill_speed.set(0.0);
            me.warmup.set(Mathf::approach_delta(me.warmup.get(), 0.0, o.warmup_speed.get()));
            return;
        }

        if me.dominant_items.get() > 0 && me.progress.get() >= delay && this.items().as_ref().unwrap().total() < this.block().item_capacity.get() {
            let amount = (me.progress.get() / delay) as i32;
            for _ in 0..amount {
                this.offload(dominant);
            }

            me.progress.set(me.progress.get() % delay);

            if this.was_visible() && Mathf::chance_delta((o.drill_effect_chance.get() * me.warmup.get()) as f64) {
                o.drill_effect.get().at_color(this.x() + Mathf::range(o.drill_effect_rnd.get()), this.y() + Mathf::range(o.drill_effect_rnd.get()), dominant.color.get());
            }
        }
    }

    /// `progress()`
    pub fn progress_vt(this: &dyn Buildingc) -> f32 {
        let me = Self::of(this);
        match me.dominant_item.get() {
            None => 0.0,
            Some(d) => Mathf::clamp01(me.progress.get() / me.outer.get_drill_time(d)),
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        let me = Self::of(this);
        if sensor == LAccess::progress && me.dominant_item.get().is_some() {
            return me.progress.get() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.progress.get());
        write.f(me.warmup.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            let me = Self::of(this);
            me.progress.set(read.f());
            me.warmup.set(read.f());
        }
    }
}

#[allow(unused_variables)]
impl Drill {

    fn dpc(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Drill>().expect("ClassCastException: not a Drill");
        use arc_core::graphics::g2d::draw::Draw;
        if !plan.world_context.get() {
            return;
        }
        let Some(tile) = plan.tile() else { return };

        this_.count_ore(&tile);
        let Some(item) = this_.return_item.get() else { return };
        if !this_.draw_mine_item.get() {
            return;
        }

        Draw::tint(&item.color.get());
        Draw::rect_region(&this_.item_region.borrow(), plan.drawx(), plan.drawy());
        Draw::color();
    }
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Drill>().expect("ClassCastException: not a Drill");
        use arc_core::graphics::g2d::draw::Draw;
        let Some(tile) = crate::vars::Vars::world().tile(x, y) else { return };
        let ts = crate::vars::Vars::tilesize as f32;

        this_.count_ore(&tile);

        if let Some(item) = this_.return_item.get() {
            let text = arc_core::core::Core::bundle().format_float("bar.drillspeed", 60.0 / this_.get_drill_time(item) * this_.return_count.get() as f32, 2);
            let width = this_.draw_place_text(&text, x, y, valid);
            let dx = x as f32 * ts + this_.offset.get() - width / 2.0 - 4.0;
            let dy = y as f32 * ts + this_.offset.get() + this_.size.get() as f32 * ts / 2.0 + 5.0;
            let s = crate::vars::Vars::iconSmall / 4.0;
            let icon = item.full_icon.borrow().clone().unwrap_or_default();
            Draw::mixcol_a(&arc_core::graphics::color::Color::darkGray, 1.0);
            Draw::rect_wh(&icon, dx, dy - 1.0, s, s);
            Draw::reset();
            Draw::rect_wh(&icon, dx, dy, s, s);

            if this_.draw_mine_item.get() {
                Draw::color_c(&item.color.get());
                Draw::rect_region(&this_.item_region.borrow(), tile.worldx() + this_.offset.get(), tile.worldy() + this_.offset.get());
                Draw::color();
            }
        } else {
            let mut item = None;
            tile.get_linked_tiles_as(this.this(), |t| {
                if item.is_none() {
                    if let Some(d) = crate::world::tile::Tile::drop(&t) {
                        if d.hardness.get() > this_.tier.get() || this_.blocked_items.borrow().as_ref().is_some_and(|b| b.iter().any(|x| std::ptr::eq(*x, d))) {
                            item = Some(d);
                        }
                    }
                }
            });
            if item.is_some() {
                this_.draw_place_text(&arc_core::core::Core::bundle().get("bar.drilltierreq"), x, y, valid);
            }
        }
    }

}

#[allow(unused_variables)]
impl Drill {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Drill>().expect("ClassCastException: not a Drill");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let me: &'static Drill = crate::world::consumers::consume::static_ref(a);
        let sz = a.size.get() as f32;
        stats.add(Stat::drillTier(), StatValues::drillables(a.drill_time.get(), a.hardness_drill_multiplier.get(), sz * sz, Some(a.drill_multipliers.borrow().clone()), std::rc::Rc::new(move |b| {
            use crate::ctype::content::ContentT;
            if !b.is_floor() {
                return false;
            }
            let f = crate::world::blocks::environment::floor::Floor::of(b as &dyn ContentT);
            let Some(d) = f.item_drop.get() else { return false };
            !f.wall_ore.get()
                && d.hardness.get() <= me.tier.get()
                && !me.blocked_items.borrow().as_ref().is_some_and(|bl| bl.iter().any(|x| std::ptr::eq(*x, d)))
                && (crate::vars::Vars::indexer().is_block_present(b) || crate::vars::Vars::state().is_menu())
        })));
        stats.add_num(Stat::drillSpeed(), 60.0 / a.drill_time.get() * sz * sz, StatUnit::itemsSecond());
        if a.liquid_boost_intensity.get() != 1.0 {
            if let Some(cb) = a.find_consumer(|f| f.as_liquid_base().is_some() && f.consume().booster.get()).and_then(|f| f.as_liquid_base()) {
                let amount = cb.liquid_base().amount.get();
                stats.remove(Stat::booster());
                stats.add(Stat::booster(), StatValues::speed_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), amount, a.liquid_boost_intensity.get() * a.liquid_boost_intensity.get(), false, std::rc::Rc::new(move |l| cb.consumes(l))));
            }
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Drill>().expect("ClassCastException: not a Drill");
        a.add_bar("drillspeed", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.drillspeed", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::fixed(DrillBuild::of(&*e1).last_drill_speed.get() * 60.0 * e1.time_scale(), 2))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || DrillBuild::of(&*e2).warmup.get()),
            ))
        }));
    }

}

#[allow(unused_variables, unused_imports)]
impl DrillBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        this.draw_item_selection(me.dominant_item.get().map(|i| i.unlockable_part()));
    }
}

impl Drill {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<Drill>().expect("Drill");
        vec![a.region.borrow().clone(), a.rotator_region.borrow().clone(), a.top_region.borrow().clone()]
    }
}
