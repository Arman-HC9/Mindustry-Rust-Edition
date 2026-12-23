// port of: Mindustry-160.8/core/src/mindustry/world/blocks/production/BeamDrill.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use arc_core::math::angles::Angles;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use crate::game::team::Team;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::tile::Tile;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `BeamDrill`
#[mindustry_attrs::loads]
pub struct BeamDrill {
    pub block: Block,
    #[load("@-beam", fallback = "drill-laser")]
    pub laser: RefCell<TextureRegion>,
    #[load("@-beam-end", fallback = "drill-laser-end")]
    pub laser_end: RefCell<TextureRegion>,
    #[load("@-beam-center", fallback = "drill-laser-center")]
    pub laser_center: RefCell<TextureRegion>,
    #[load("@-beam-boost", fallback = "drill-laser-boost")]
    pub laser_boost: RefCell<TextureRegion>,
    #[load("@-beam-boost-end", fallback = "drill-laser-boost-end")]
    pub laser_end_boost: RefCell<TextureRegion>,
    #[load("@-beam-boost-center", fallback = "drill-laser-boost-center")]
    pub laser_center_boost: RefCell<TextureRegion>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
    #[load("@-glow")]
    pub glow_region: RefCell<TextureRegion>,
    pub drill_time: Cell<f32>,
    pub range: Cell<i32>,
    pub tier: Cell<i32>,
    pub laser_width: Cell<f32>,
    /// How many times faster the drill will progress when boosted by an optional consumer.
    pub optional_boost_intensity: Cell<f32>,
    /// Special exemption item that this drill can't mine.
    pub blocked_item: Cell<Option<&'static crate::type_::item::Item>>,
    pub blocked_items: RefCell<Option<Vec<&'static crate::type_::item::Item>>>,
    pub spark_color: Cell<Color>,
    pub glow_color: Cell<Color>,
    pub glow_intensity: Cell<f32>,
    pub pulse_intensity: Cell<f32>,
    pub glow_scl: Cell<f32>,
    pub sparks: Cell<i32>,
    pub spark_range: Cell<f32>,
    pub spark_life: Cell<f32>,
    pub spark_recurrence: Cell<f32>,
    pub spark_spread: Cell<f32>,
    pub spark_size: Cell<f32>,
    pub boost_heat_color: Cell<Color>,
    pub heat_color: Cell<Color>,
    pub heat_pulse: Cell<f32>,
    pub heat_pulse_scl: Cell<f32>,
    pub drill_multipliers: RefCell<arc_core::struct_::object_float_map::ObjectFloatMap<&'static crate::type_::item::Item>>,
}

impl std::ops::Deref for BeamDrill {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(BeamDrill, block, BeamDrill::VT, unlockable);
crate::impl_block!(BeamDrill, BeamDrill::BVT);

impl BeamDrill {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.production.BeamDrill", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_plan_region: Self::dpr,
        draw_place: Self::draw_place_vt,
 build_type: Some(BeamDrillBuild::create), can_place_on: Self::can_place_on_vt, outputs_items: |_| true, rotated_output: |_, _, _| false,  icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill");
        vec![this.block().region.borrow().clone(), b.top_region.borrow().clone()]
    }

    /// The fields and the constructor body of `BeamDrill(String name)`.
    pub fn new_part(name: &str) -> BeamDrill {
        let this = BeamDrill {
            block: Block::new_part(name),
            laser: RefCell::new(Default::default()),
            laser_end: RefCell::new(Default::default()),
            laser_center: RefCell::new(Default::default()),
            laser_boost: RefCell::new(Default::default()),
            laser_end_boost: RefCell::new(Default::default()),
            laser_center_boost: RefCell::new(Default::default()),
            top_region: RefCell::new(Default::default()),
            glow_region: RefCell::new(Default::default()),
            drill_time: Cell::new(200.0),
            range: Cell::new(5),
            tier: Cell::new(1),
            laser_width: Cell::new(0.65),
            optional_boost_intensity: Cell::new(2.5),
            blocked_item: Cell::new(None),
            blocked_items: RefCell::new(None),
            spark_color: Cell::new(Color::value_of("fd9e81")),
            glow_color: Cell::new(Color::white),
            glow_intensity: Cell::new(0.2),
            pulse_intensity: Cell::new(0.07),
            glow_scl: Cell::new(3.0),
            sparks: Cell::new(7),
            spark_range: Cell::new(10.0),
            spark_life: Cell::new(27.0),
            spark_recurrence: Cell::new(4.0),
            spark_spread: Cell::new(45.0),
            spark_size: Cell::new(3.5),
            boost_heat_color: Cell::new({ let mut c = Color::sky; c.mul_f(0.87); c }),
            heat_color: Cell::new(Color::rgbaf(1.0, 0.35, 0.35, 0.9)),
            heat_pulse: Cell::new(0.3),
            heat_pulse_scl: Cell::new(7.0),
            drill_multipliers: RefCell::new(arc_core::struct_::object_float_map::ObjectFloatMap::new()),
        };
        this.has_items.set(true);
        this.rotate.set(true);
        this.update.set(true);
        this.solid.set(true);
        this.draw_arrow.set(false);
        this.region_rotated1.set(1);
        this.ignore_line_rotation.set(true);
        this.ambient_sound_volume.set(0.05);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopMineBeam();
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::drill]);
        this
    }

    /// `BeamDrill(String name)`
    pub fn new(name: &str) -> &'static BeamDrill {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl BeamDrill {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill");
        this.update_clip_radius((this.range.get() + 2) as f32 * Vars::tilesize as f32);
        crate::world::block::Block::init_block(c);
        if this.blocked_items.borrow().is_none() {
            if let Some(b) = this.blocked_item.get() {
                *this.blocked_items.borrow_mut() = Some(vec![b]);
            }
        }
    }

    /// `getDrillTime(Item item)`
    pub fn get_drill_time(&self, item: &'static Item) -> f32 {
        self.drill_time.get() / self.drill_multipliers.borrow().get_or(&item, 1.0)
    }

    fn can_drill(&self, drop: &'static Item) -> bool {
        drop.hardness.get() <= self.tier.get() && !self.blocked_items.borrow().as_ref().is_some_and(|l| l.iter().any(|i| std::ptr::eq(*i, drop)))
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_vt(this: &dyn BlockT, tile: &Rc<Tile>, _team: &'static Team, rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<BeamDrill>().expect("BeamDrill");
        let mut p = Point2::new(0, 0);
        for i in 0..me.size.get() {
            me.nearby_side(tile.x.get() as i32, tile.y.get() as i32, rotation, i, &mut p);
            for j in 0..me.range.get() {
                let other = Vars::world().tile(p.x + Geometry::d4x(rotation) * j, p.y + Geometry::d4y(rotation) * j);
                if let Some(other) = other {
                    if other.solid() {
                        if other.wall_drop().is_some_and(|d| me.can_drill(d)) {
                            return true;
                        }
                        break;
                    }
                }
            }
        }
        false
    }
}

/// `BeamDrill.BeamDrillBuild`
pub struct BeamDrillBuild {
    pub building: Building,
    /// the outer block (`BeamDrill.this`)
    pub outer: &'static BeamDrill,
    pub facing: RefCell<Vec<Option<Rc<Tile>>>>,
    pub lasers: RefCell<Vec<Option<Point2>>>,
    pub last_item: Cell<Option<&'static Item>>,
    pub time: Cell<f32>,
    pub warmup: Cell<f32>,
    pub boost_warmup: Cell<f32>,
    pub last_drill_speed: Cell<f32>,
    pub facing_amount: Cell<i32>,
}

impl std::ops::Deref for BeamDrillBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(BeamDrillBuild, building, BeamDrillBuild::VT);

impl BeamDrillBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        update_tile: Self::update_tile,
        should_consume: |this| this.items().as_ref().unwrap().total() < this.block().item_capacity.get() && Self::of(this).facing_amount.get() > 0 && this.enabled(),
        on_proximity_update: |this| { let me = Self::of(this); me.update_lasers(this); me.update_facing(this); },
        version: |_| 1,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "BeamDrillBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        use arc_core::math::rand::Rand;
        use arc_core::math::geom::vec2::Vec2;
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        Draw::rect_rot(&o.top_region.borrow(), this.x(), this.y(), this.rotdeg());

        if this.is_payload() {
            return;
        }

        let rotation = this.rotation();
        let (dir_x, dir_y) = (Geometry::d4x(rotation) as f32, Geometry::d4y(rotation) as f32);
        let (ddx, ddy) = (Geometry::d4x(rotation + 1), Geometry::d4y(rotation + 1));
        let ts = Vars::tilesize as f32;
        let id = this.id();
        let time = Time::get().time;
        let size = this.block().size.get();
        let mut rand = Rand::new();

        for i in 0..size {
            let face = me.facing.borrow()[i as usize].clone();
            if let Some(face) = face {
                let Some(drop) = face.wall_drop() else { continue };
                let p = me.lasers.borrow()[i as usize].expect("NullPointerException: lasers");
                let lx = face.worldx() - (dir_x / 2.0) * ts;
                let ly = face.worldy() - (dir_y / 2.0) * ts;

                let width = (o.laser_width.get() + Mathf::absin(time + (i * 5) as f32 + ((id % 9) * 9) as f32, o.glow_scl.get(), o.pulse_intensity.get())) * me.warmup.get();

                Draw::z(Layer::power - 1.0);
                Draw::mixcol_a(&o.glow_color.get(), Mathf::absin(time + (i * 5) as f32 + (id * 9) as f32, o.glow_scl.get(), o.glow_intensity.get()));
                if (p.x - face.x.get() as i32).abs() + (p.y - face.y.get() as i32).abs() == 0 {
                    Draw::scl_f(width);

                    if me.boost_warmup.get() < 0.99 {
                        Draw::alpha(1.0 - me.boost_warmup.get());
                        Draw::rect_region(&o.laser_center.borrow(), lx, ly);
                    }

                    if me.boost_warmup.get() > 0.01 {
                        Draw::alpha(me.boost_warmup.get());
                        Draw::rect_region(&o.laser_center_boost.borrow(), lx, ly);
                    }

                    Draw::scl_reset();
                } else {
                    let lsx = (p.x as f32 - dir_x / 2.0) * ts;
                    let lsy = (p.y as f32 - dir_y / 2.0) * ts;

                    if me.boost_warmup.get() < 0.99 {
                        Draw::alpha(1.0 - me.boost_warmup.get());
                        Drawf::laser_edge_scale(&o.laser.borrow(), &o.laser_end.borrow(), lsx, lsy, lx, ly, width);
                    }

                    if me.boost_warmup.get() > 0.001 {
                        Draw::alpha(me.boost_warmup.get());
                        Drawf::laser_edge_scale(&o.laser_boost.borrow(), &o.laser_end_boost.borrow(), lsx, lsy, lx, ly, width);
                    }
                }
                Draw::color();
                Draw::mixcol();

                if crate::graphics::lod::STATE.get().l2 {
                    Draw::z(Layer::effect);
                    Lines::stroke(me.warmup.get());
                    rand.set_state(i as i64, id as i64);
                    let col = drop.color.get();
                    let mut spark = o.spark_color.get();
                    spark.lerp(&o.boost_heat_color.get(), me.boost_warmup.get());
                    for _ in 0..o.sparks.get() {
                        let fin = (time / o.spark_life.get() + rand.random(o.spark_recurrence.get() + 1.0)) % o.spark_recurrence.get();
                        let or = rand.range(2.0);
                        let mut v1 = Vec2::new(o.spark_range.get() * fin, 0.0);
                        v1.rotate(this.rotdeg() + rand.range(o.spark_spread.get()));

                        let mut result = spark;
                        result.lerp(&col, fin);
                        Draw::color_rgba(result.r, result.g, result.b, result.a * crate::graphics::lod::STATE.get().alpha2);
                        let (px, py) = (v1.x, v1.y);
                        if fin <= 1.0 {
                            Lines::line_angle(lx + px + or * ddx as f32, ly + py + or * ddy as f32, Angles::angle_origin(px, py), Mathf::slope(fin) * o.spark_size.get());
                        }
                    }
                    Draw::reset();
                }
            }
        }

        if o.glow_region.borrow().found() {
            Draw::z(Layer::blockAdditive);
            Draw::blend(Blending::additive);
            let mut c = o.heat_color.get();
            c.lerp(&o.boost_heat_color.get(), me.boost_warmup.get());
            Draw::color_ca(&c, me.warmup.get() * (o.heat_color.get().a * (1.0 - o.heat_pulse.get() + Mathf::absin_time(o.heat_pulse_scl.get(), o.heat_pulse.get()))));
            Draw::rect_rot(&o.glow_region.borrow(), this.x(), this.y(), this.rotdeg());
            Draw::blend_reset();
            Draw::color();
        }

        Draw::blend_reset();
        Draw::reset();
    }

    /// The fields of a new `BeamDrillBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> BeamDrillBuild {
        let c: &'static dyn ContentT = outer;
        BeamDrillBuild {
            building: Building::new_part(),
            outer: c.find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill"),
            facing: RefCell::new(vec![None; outer.size.get() as usize]),
            lasers: RefCell::new(vec![None; outer.size.get() as usize]),
            last_item: Cell::new(None),
            time: Cell::new(0.0),
            warmup: Cell::new(0.0),
            boost_warmup: Cell::new(0.0),
            last_drill_speed: Cell::new(0.0),
            facing_amount: Cell::new(0),
        }
    }

    /// `new BeamDrillBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(BeamDrillBuild)build`
    pub fn of(this: &dyn Buildingc) -> &BeamDrillBuild {
        this.find_class::<BeamDrillBuild>().expect("ClassCastException: not a BeamDrillBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        (Building::VT.update_tile)(this);
        let me = Self::of(this);
        let o = me.outer;

        if me.lasers.borrow()[0].is_none() {
            me.update_lasers(this);
        }

        me.warmup.set(Mathf::approach_delta(me.warmup.get(), Mathf::num(this.efficiency() > 0.0) as f32, 1.0 / 60.0));
        me.update_facing(this);

        let multiplier = Mathf::lerp(1.0, o.optional_boost_intensity.get(), this.optional_efficiency());
        // `getDrillTime(null)` is `drillTime / 1` in Java (the map lookup of a null key gives the default)
        let drill_time = me.last_item.get().map_or(o.drill_time.get() / 1.0, |i| o.get_drill_time(i));
        me.boost_warmup.set(Mathf::lerp_delta(me.boost_warmup.get(), this.optional_efficiency(), 0.1));
        me.last_drill_speed.set((me.facing_amount.get() as f32 * multiplier * this.time_scale()) / drill_time * this.efficiency());

        me.time.set(me.time.get() + this.edelta() * multiplier);

        if me.time.get() >= drill_time {
            let facing: Vec<Option<Rc<Tile>>> = me.facing.borrow().clone();
            for tile in facing.iter() {
                let drop = tile.as_ref().and_then(|t| t.wall_drop());
                if this.items().as_ref().unwrap().total() < this.block().item_capacity.get() {
                    if let Some(drop) = drop {
                        this.items().as_mut().unwrap().add(drop, 1);
                        this.produced_one(drop);
                    }
                }
            }
            me.time.set(me.time.get() % drill_time);
        }

        if this.timer_index(this.block().timer_dump.get(), this.block().dump_time.get() as f32 / this.time_scale()) {
            this.dump();
        }
    }

    /// `updateLasers()`
    pub fn update_lasers(&self, this: &dyn Buildingc) {
        for i in 0..self.outer.size.get() {
            let mut p = Point2::new(0, 0);
            self.outer.nearby_side(this.tile_x(), this.tile_y(), this.rotation(), i, &mut p);
            self.lasers.borrow_mut()[i as usize] = Some(p);
        }
    }

    /// `updateFacing()`
    pub fn update_facing(&self, this: &dyn Buildingc) {
        let o = self.outer;
        self.last_item.set(None);
        let mut multiple = false;
        let rotation = this.rotation();
        let dx = Geometry::d4x(rotation);
        let dy = Geometry::d4y(rotation);
        self.facing_amount.set(0);

        for p in 0..o.size.get() {
            let l = self.lasers.borrow()[p as usize].expect("NullPointerException: laser");
            let mut dest: Option<Rc<Tile>> = None;

            for i in 0..o.range.get() {
                let (rx, ry) = (l.x + dx * i, l.y + dy * i);
                if let Some(other) = Vars::world().tile(rx, ry) {
                    if other.solid() {
                        if let Some(drop) = other.wall_drop().filter(|d| o.can_drill(d)) {
                            self.facing_amount.set(self.facing_amount.get() + 1);
                            if self.last_item.get().is_some_and(|li| !std::ptr::eq(li, drop)) {
                                multiple = true;
                            }
                            self.last_item.set(Some(drop));
                            dest = Some(other);
                        }
                        break;
                    }
                }
            }

            self.facing.borrow_mut()[p as usize] = dest;
        }

        if multiple {
            self.last_item.set(None);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        let me = Self::of(this);
        write.f(me.time.get());
        write.f(me.warmup.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        if revision >= 1 {
            let me = Self::of(this);
            me.time.set(read.f());
            me.warmup.set(read.f());
        }
    }
}

#[allow(unused_variables)]
impl BeamDrill {

    fn dpr(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill");
        use arc_core::graphics::g2d::draw::Draw;
        Draw::rect_region(&this.block().region.borrow(), plan.drawx(), plan.drawy());
        Draw::rect_rot(&this_.top_region.borrow(), plan.drawx(), plan.drawy(), (plan.rotation.get() * 90) as f32);
    }

    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill");
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::geom::geometry::Geometry;
        let ts = crate::vars::Vars::tilesize as f32;
        let mut item: Option<&'static crate::type_::item::Item> = None;
        let mut invalid_item: Option<&'static crate::type_::item::Item> = None;
        let mut multiple = false;
        let mut count = 0;

        for i in 0..this_.size.get() {
            let mut p1 = arc_core::math::geom::point2::Point2::new(0, 0);
            this_.nearby_side(x, y, rotation, i, &mut p1);

            let mut j = 0;
            let mut found: Option<&'static crate::type_::item::Item> = None;
            while j < this_.range.get() {
                let (rx, ry) = (p1.x + Geometry::d4x(rotation) * j, p1.y + Geometry::d4y(rotation) * j);
                if let Some(other) = crate::vars::Vars::world().tile(rx, ry) {
                    if other.solid() {
                        if let Some(drop) = other.wall_drop() {
                            if drop.hardness.get() <= this_.tier.get() && !this_.blocked_items.borrow().as_ref().is_some_and(|b| b.iter().any(|x| std::ptr::eq(*x, drop))) {
                                found = Some(drop);
                                count += 1;
                            } else {
                                invalid_item = Some(drop);
                            }
                        }
                        break;
                    }
                }
                j += 1;
            }

            if let Some(f) = found {
                // check if multiple items will be drilled
                if item.is_some_and(|it| !std::ptr::eq(it, f)) {
                    multiple = true;
                }
                item = Some(f);
            }

            let len = j.min(this_.range.get() - 1);
            crate::graphics::drawf::Drawf::dash_line(
                if found.is_none() { crate::graphics::pal::Pal::remove } else { crate::graphics::pal::Pal::placing },
                p1.x as f32 * ts,
                p1.y as f32 * ts,
                (p1.x + Geometry::d4x(rotation) * len) as f32 * ts,
                (p1.y + Geometry::d4y(rotation) * len) as f32 * ts,
            );
        }

        if let Some(item) = item {
            let text = arc_core::core::Core::bundle().format_float("bar.drillspeed", 60.0 / this_.get_drill_time(item) * count as f32, 2);
            let width = this_.draw_place_text(&text, x, y, valid);
            if !multiple {
                let dx = x as f32 * ts + this_.offset.get() - width / 2.0 - 4.0;
                let dy = y as f32 * ts + this_.offset.get() + this_.size.get() as f32 * ts / 2.0 + 5.0;
                let s = crate::vars::Vars::iconSmall / 4.0;
                let icon = item.full_icon.borrow().clone().unwrap_or_default();
                Draw::mixcol_a(&arc_core::graphics::color::Color::darkGray, 1.0);
                Draw::rect_wh(&icon, dx, dy - 1.0, s, s);
                Draw::reset();
                Draw::rect_wh(&icon, dx, dy, s, s);
            }
        } else if invalid_item.is_some() {
            this_.draw_place_text(&arc_core::core::Core::bundle().get("bar.drilltierreq"), x, y, false);
        }
    }

}

#[allow(unused_variables)]
impl BeamDrill {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let me: &'static BeamDrill = crate::world::consumers::consume::static_ref(a);
        stats.add(Stat::drillTier(), StatValues::drillables(a.drill_time.get(), 0.0, a.size.get() as f32, Some(a.drill_multipliers.borrow().clone()), std::rc::Rc::new(move |b| {
            use crate::ctype::content::ContentT;
            let c: &dyn ContentT = b;
            let blocked = |d: &'static crate::type_::item::Item| me.blocked_items.borrow().as_ref().is_some_and(|bl| bl.iter().any(|x| std::ptr::eq(*x, d)));
            if b.is_floor() {
                let f = crate::world::blocks::environment::floor::Floor::of(c);
                if f.wall_ore.get() { if let Some(d) = f.item_drop.get() { return d.hardness.get() <= me.tier.get() && !blocked(d); } }
            }
            if let Some(w) = c.find_class::<crate::world::blocks::environment::static_wall::StaticWall>() {
                if let Some(d) = w.item_drop.get() { return d.hardness.get() <= me.tier.get() && !blocked(d); }
            }
            false
        })));
        stats.add_num(Stat::drillSpeed(), 60.0 / a.drill_time.get() * a.size.get() as f32, StatUnit::itemsSecond());
        if a.optional_boost_intensity.get() != 1.0 {
            if let Some(cb) = a.find_consumer(|f| f.as_liquid_base().is_some() && f.consume().booster.get()).and_then(|f| f.as_liquid_base()) {
                let amount = cb.liquid_base().amount.get();
                stats.replace(Stat::booster(), StatValues::speed_boosters(&format!("{{0}}{}", StatUnit::timesSpeed().localized()), amount, a.optional_boost_intensity.get(), false, std::rc::Rc::new(move |l| cb.consumes(l))));
            }
        }
    }
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<BeamDrill>().expect("ClassCastException: not a BeamDrill");
        a.add_bar("drillspeed", std::rc::Rc::new(move |entity| {
            let (e1, e2) = (entity.clone(), entity.clone());
            Some(crate::ui::bar::Bar::new_prov(
                std::rc::Rc::new(move || arc_core::core::Core::bundle().format("bar.drillspeed", &[arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::fixed(BeamDrillBuild::of(&*e1).last_drill_speed.get() * 60.0, 2))])),
                std::rc::Rc::new(|| crate::graphics::pal::Pal::ammo),
                std::rc::Rc::new(move || BeamDrillBuild::of(&*e2).warmup.get()),
            ))
        }));
    }

}

#[allow(unused_variables, unused_imports)]
impl BeamDrillBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        use crate::ctype::unlockable_content::UnlockableExt;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        this.draw_item_selection(me.last_item.get().map(|i| i.unlockable_part()));
    }
}
