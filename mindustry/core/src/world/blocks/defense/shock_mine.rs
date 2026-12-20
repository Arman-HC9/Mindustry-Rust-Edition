// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/ShockMine.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::math::mathf::Mathf;
use crate::content::bullets::Bullets;
use crate::entities::lightning::Lightning;
use crate::gen_::Unitc;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `ShockMine`
#[mindustry_attrs::loads]
pub struct ShockMine {
    pub block: Block,
    pub timer_damage: Cell<i32>,
    pub cooldown: Cell<f32>,
    pub tile_damage: Cell<f32>,
    pub damage: Cell<f32>,
    pub length: Cell<i32>,
    pub tendrils: Cell<i32>,
    pub lightning_color: Cell<Color>,
    pub shots: Cell<i32>,
    pub inaccuracy: Cell<f32>,
    pub bullet: Cell<Option<&'static dyn crate::entities::bullet::bullet_type::BulletTypeT>>,
    pub team_alpha: Cell<f32>,
    #[load("@-team-top")]
    pub team_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for ShockMine {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(ShockMine, block, ShockMine::VT, unlockable);
crate::impl_block!(ShockMine, ShockMine::BVT);

impl ShockMine {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.ShockMine", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ShockMineBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `ShockMine(String name)`.
    pub fn new_part(name: &str) -> ShockMine {
        let this = ShockMine {
            block: Block::new_part(name),
            timer_damage: Cell::new(0),
            cooldown: Cell::new(80.0),
            tile_damage: Cell::new(5.0),
            damage: Cell::new(13.0),
            length: Cell::new(10),
            tendrils: Cell::new(6),
            lightning_color: Cell::new(crate::graphics::pal::Pal::lancerLaser),
            shots: Cell::new(6),
            inaccuracy: Cell::new(0.0),
            bullet: Cell::new(None),
            team_alpha: Cell::new(0.3),
            team_region: RefCell::new(Default::default()),
        };
        this.timer_damage.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.update.set(false);
        this.destructible.set(true);
        this.solid.set(false);
        this.targetable.set(false);
        this
    }

    /// `ShockMine(String name)`
    pub fn new(name: &str) -> &'static ShockMine {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `ShockMine.ShockMineBuild`
pub struct ShockMineBuild {
    pub building: Building,
    /// the outer block (`ShockMine.this`)
    pub outer: &'static ShockMine,
}

impl std::ops::Deref for ShockMineBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(ShockMineBuild, building, ShockMineBuild::VT);

impl ShockMineBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        draw_team: |_| {},
        draw_cracks: |_| {},
        unit_on: Self::unit_on,
        simple_class_name: |_| "ShockMineBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);
        let o = Self::of(this).outer;
        Draw::color_ca(&this.team().color.get(), o.team_alpha.get());
        Draw::rect_region(&o.team_region.borrow(), this.x(), this.y());
        Draw::color();
    }

    /// The fields of a new `ShockMineBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ShockMineBuild {
        let c: &'static dyn ContentT = outer;
        ShockMineBuild {
            building: Building::new_part(),
            outer: c.find_class::<ShockMine>().expect("ClassCastException: not a ShockMine"),
        }
    }

    /// `new ShockMineBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ShockMineBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ShockMineBuild {
        this.find_class::<ShockMineBuild>().expect("ClassCastException: not a ShockMineBuild")
    }

    /// `unitOn(Unit unit)`
    pub fn unit_on(this: &dyn Buildingc, unit: &Rc<dyn Unitc>) {
        let o = Self::of(this).outer;
        if this.enabled() && !std::ptr::eq(unit.team(), this.team()) && this.timer_index(o.timer_damage.get(), o.cooldown.get()) {
            Self::triggered(this);
            this.damage(o.tile_damage.get());
        }
    }

    /// `triggered()`
    pub fn triggered(this: &dyn Buildingc) {
        let o = Self::of(this).outer;
        for _ in 0..o.tendrils.get() {
            Lightning::create_type(Bullets::damage_lightning_ground(), this.team(), o.lightning_color.get(), o.damage.get(), this.x(), this.y(), Mathf::random_f(360.0), o.length.get());
        }

        if let Some(bullet) = o.bullet.get() {
            let me = this.rc_buildingc().expect("building");
            let shots = o.shots.get();
            for i in 0..shots {
                bullet.create_angle(Some(me.clone() as Rc<dyn crate::gen_::Entityc>), this.team(), this.x(), this.y(), (360.0 / shots as f32) * i as f32 + Mathf::random_f(o.inaccuracy.get()));
            }
        }
    }
}

#[allow(unused_variables)]
impl ShockMine {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ShockMine>().expect("ClassCastException: not a ShockMine");
        (Block::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        let (tendrils, damage) = (a.tendrils.get(), a.damage.get());
        stats.add(Stat::damage(), std::rc::Rc::new(move |table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>| {
            table.add_str(&arc_core::core::Core::bundle().format("bullet.lightning", &[arc_core::rt::message_format::FmtArg::Long(tendrils as i64), arc_core::rt::message_format::FmtArg::Str(arc_core::util::strings::Strings::auto_fixed(damage, 2))]).replace("[stat]", "[white]"));
        }));
    }

}
