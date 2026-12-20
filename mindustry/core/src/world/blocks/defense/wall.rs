// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/Wall.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::blending::Blending;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::vars::Vars;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
#[allow(unused_imports)]
use arc_core::graphics::g2d::texture_region::TextureRegion;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use crate::entities::lightning::Lightning;
use crate::gen_::Bulletc;
use crate::gen_::Entityc;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Wall`
pub struct Wall {
    pub block: Block,
    /// Lighting chance. -1 to disable
    pub lightning_chance: Cell<f32>,
    pub lightning_damage: Cell<f32>,
    pub lightning_length: Cell<i32>,
    pub lightning_color: Cell<Color>,
    pub lightning_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// Bullet deflection chance. -1 to disable
    pub chance_deflect: Cell<f32>,
    pub flash_hit: Cell<bool>,
    pub flash_color: Cell<Color>,
    pub deflect_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    /// If true, this block uses autotiling; variants are not supported. See https://github.com/GglLfr/tile-gen
    pub autotile: Cell<bool>,
    pub autotile_regions: RefCell<Vec<TextureRegion>>,
}

impl std::ops::Deref for Wall {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Wall, block, Wall::VT, unlockable);
crate::impl_block!(Wall, Wall::BVT);

impl Wall {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.Wall", init: Self::init_content, load: Self::load_wall, ..Block::VT };
    /// `load()`
    pub fn load_wall(this: &dyn crate::ctype::content::ContentT) {
        (Block::VT.load)(this);
        let w = this.find_class::<Wall>().expect("ClassCastException: not a Wall");
        if w.autotile.get() {
            *w.autotile_regions.borrow_mut() = crate::world::blocks::tile_bitmask::TileBitmask::load(&w.name);
        }
    }

    pub const BVT: BlockVt = BlockVt {        icons: Self::icons_vt,
 build_type: Some(WallBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `Wall(String name)`.
    pub fn new_part(name: &str) -> Wall {
        let this = Wall {
            block: Block::new_part(name),
            lightning_chance: Cell::new(-1.0),
            lightning_damage: Cell::new(20.0),
            lightning_length: Cell::new(17),
            lightning_color: Cell::new(crate::graphics::pal::Pal::surge),
            lightning_sound: RefCell::new(crate::gen_::Sounds::shootArc()),
            chance_deflect: Cell::new(-1.0),
            flash_hit: Cell::new(false),
            flash_color: Cell::new(Color::white),
            deflect_sound: RefCell::new(crate::gen_::Sounds::none()),
            autotile: Cell::new(false),
            autotile_regions: RefCell::new(Vec::new()),
        };
        this.solid.set(true);
        this.destructible.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::walls);
        this.build_cost_multiplier.set(6.0);
        this.can_overdrive.set(false);
        this.draw_disabled.set(false);
        this.crush_damage_multiplier.set(5.0);
        this.priority.set(crate::entities::target_priority::TargetPriority::wall);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this
    }

    /// `Wall(String name)`
    pub fn new(name: &str) -> &'static Wall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Wall {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<Wall>().expect("ClassCastException: not a Wall");
        if this.size.get() == 2 && std::ptr::eq(&**this.destroy_sound.borrow(), &*crate::gen_::Sounds::unset()) {
            *this.destroy_sound.borrow_mut() = crate::gen_::Sounds::blockExplodeWall();
        }

        if !this.flash_hit.get() {
            this.draw_dynamic.set(false);
        }

        this.draw_cached.set(true);
        crate::world::block::Block::init_block(c);
    }
}

/// `Wall.WallBuild`
pub struct WallBuild {
    pub building: Building,
    /// the outer block (`Wall.this`)
    pub outer: &'static Wall,
    pub autotile_bits: Cell<i32>,
    pub hit: Cell<f32>,
}

impl std::ops::Deref for WallBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(WallBuild, building, WallBuild::VT);

impl WallBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_cached: Self::draw_cached,
        on_proximity_update: Self::on_proximity_update,
        on_proximity_removed: Self::on_proximity_removed,
        on_proximity_added: Self::on_proximity_added,
        collision: Self::collision,
        simple_class_name: |_| "WallBuild".to_string(),
        ..Building::VT
    };

    /// `updateAutotileBits()`
    pub fn update_autotile_bits(this: &dyn Buildingc) {
        let me = Self::of(this);
        let prev = me.autotile_bits.get();
        let mut bits = 0;
        let size = this.block().size.get();
        let tile = this.tile();
        for i in 0..8 {
            let p = arc_core::math::geom::geometry::d8[i as usize];
            let other = tile.nearby(p.x * size, p.y * size);
            if let Some(ob) = other.and_then(|o| o.build()) {
                if std::ptr::addr_eq(ob.block() as *const dyn crate::world::block::BlockT, this.block() as *const dyn crate::world::block::BlockT) && std::ptr::eq(ob.team(), this.team()) {
                    bits |= 1 << i;
                }
            }
        }
        me.autotile_bits.set(bits);
        if prev != bits {
            this.recache();
        }
    }

    /// `updateOtherBits()`
    pub fn update_other_bits(this: &dyn Buildingc) {
        let size = this.block().size.get();
        let tile = this.tile();
        for i in 0..8 {
            let p = arc_core::math::geom::geometry::d8[i as usize];
            let other = tile.nearby(p.x * size, p.y * size);
            if let Some(o) = other {
                if let Some(ob) = o.build() {
                    if o.is_center() && std::ptr::addr_eq(ob.block() as *const dyn crate::world::block::BlockT, this.block() as *const dyn crate::world::block::BlockT) && std::ptr::eq(ob.team(), this.team()) && ob.find_class::<WallBuild>().is_some() {
                        Self::update_autotile_bits(&*ob);
                    }
                }
            }
        }
    }

    /// `onProximityUpdate()`
    pub fn on_proximity_update(this: &dyn Buildingc) {
        (Building::VT.on_proximity_update)(this);

        if Self::of(this).outer.autotile.get() && !Vars::headless() {
            Self::update_autotile_bits(this);
        }
    }

    /// `onProximityRemoved()`
    pub fn on_proximity_removed(this: &dyn Buildingc) {
        (Building::VT.on_proximity_removed)(this);

        if Self::of(this).outer.autotile.get() && !Vars::headless() {
            Self::update_other_bits(this);
        }
    }

    /// `onProximityAdded()`
    pub fn on_proximity_added(this: &dyn Buildingc) {
        (Building::VT.on_proximity_added)(this);

        if Self::of(this).outer.autotile.get() && !Vars::headless() && !Vars::world().is_generating() {
            Self::update_other_bits(this);
        }
    }

    /// `drawCached()`
    pub fn draw_cached(this: &dyn Buildingc) {
        let me = Self::of(this);
        if me.outer.autotile.get() {
            let regions = me.outer.autotile_regions.borrow();
            let region = &regions[crate::world::blocks::tile_bitmask::TileBitmask::values[me.autotile_bits.get() as usize] as usize];
            Draw::rect_region(region, this.x(), this.y());
        } else {
            (Building::VT.draw)(this);
        }
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        // draw flashing white overlay if enabled
        if o.flash_hit.get() && me.hit.get() >= 0.001 {
            Draw::color_c(&o.flash_color.get());
            Draw::alpha(me.hit.get() * 0.5);
            Draw::blend(Blending::additive);
            let s = Vars::tilesize as f32 * this.block().size.get() as f32;
            Fill::rect(this.x(), this.y(), s, s);
            Draw::blend_reset();
            Draw::reset();

            if !Vars::state().is_paused() {
                me.hit.set(Mathf::clamp01(me.hit.get() - Time::get().delta / 10.0));
            }
        }
    }

    /// The fields of a new `WallBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> WallBuild {
        let c: &'static dyn ContentT = outer;
        WallBuild {
            building: Building::new_part(),
            outer: c.find_class::<Wall>().expect("ClassCastException: not a Wall"),
            autotile_bits: Cell::new(0),
            hit: Cell::new(0.0),
        }
    }

    /// `new WallBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(WallBuild)build`
    pub fn of(this: &dyn Buildingc) -> &WallBuild {
        this.find_class::<WallBuild>().expect("ClassCastException: not a WallBuild")
    }

    /// `collision(Bullet bullet)`
    pub fn collision(this: &dyn Buildingc, bullet: &Rc<dyn Bulletc>) -> bool {
        (Building::VT.collision)(this, bullet);
        let me = Self::of(this);
        let o = me.outer;
        me.hit.set(1.0);

        // create lightning if necessary
        if o.lightning_chance.get() > 0.0 && Mathf::chance(o.lightning_chance.get() as f64) {
            Lightning::create(this.team(), o.lightning_color.get(), o.lightning_damage.get(), this.x(), this.y(), bullet.rotation() + 180.0, o.lightning_length.get());
            o.lightning_sound.borrow().at_pos_pitch(&*this.tile(), Mathf::random_range(0.9, 1.1));
        }

        // deflect bullets if necessary
        if o.chance_deflect.get() > 0.0 {
            // slow bullets are not deflected
            if bullet.vel().len() <= 0.1 || !bullet.type_().reflectable.get() {
                return true;
            }

            // bullet reflection chance depends on bullet damage
            if !Mathf::chance((o.chance_deflect.get() / bullet.damage()) as f64) {
                return true;
            }

            // translate bullet back to where it was upon collision
            o.deflect_sound.borrow().at_pos_pitch(&*this.tile(), Mathf::random_range(0.9, 1.1));

            let (vx, vy) = { let v = bullet.vel(); (v.x, v.y) };
            bullet.trns(-vx, -vy);

            let pen_x = (this.x() - bullet.x()).abs();
            let pen_y = (this.y() - bullet.y()).abs();

            if pen_x > pen_y {
                bullet.vel().x *= -1.0;
            } else {
                bullet.vel().y *= -1.0;
            }

            bullet.set_owner(this.rc_buildingc().map(|b| b as Rc<dyn Entityc>));
            bullet.set_team(this.team());
            bullet.set_time(bullet.time() + 1.0);
            // disable bullet collision by returning false
            return false;
        }

        true
    }
}

#[allow(unused_variables)]
impl Wall {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<Wall>().expect("ClassCastException: not a Wall");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        if a.chance_deflect.get() > 0.0 {
            stats.add_float_unit(Stat::baseDeflectChance(), a.chance_deflect.get(), StatUnit::none());
        }
        if a.lightning_chance.get() > 0.0 {
            stats.add_float_unit(Stat::lightningChance(), a.lightning_chance.get() * 100.0, StatUnit::percent());
            stats.add_float_unit(Stat::lightningDamage(), a.lightning_damage.get(), StatUnit::none());
        }
    }

}

impl Wall {
    /// `icons()`
    fn icons_vt(this: &dyn crate::world::block::BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let atlas = arc_core::core::Core::atlas();
        let name = &this.block().name;
        vec![atlas.find(&if atlas.has(name) { name.to_string() } else { format!("{}1", name) })]
    }
}
