// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/ShieldWall.java


#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::fill::Fill;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::vars::Vars;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::world::blocks::defense::wall::WallBuild;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::wall::Wall;

/// `ShieldWall`
#[mindustry_attrs::loads]
pub struct ShieldWall {
    pub wall: Wall,
    pub shield_health: Cell<f32>,
    pub break_cooldown: Cell<f32>,
    pub regen_speed: Cell<f32>,
    pub glow_color: Cell<Color>,
    pub glow_mag: Cell<f32>,
    pub glow_scl: Cell<f32>,
    #[load("@-glow")]
    pub glow_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for ShieldWall {
    type Target = Wall;

    fn deref(&self) -> &Wall {
        &self.wall
    }
}

crate::impl_content!(ShieldWall, wall, ShieldWall::VT, unlockable);
crate::impl_block!(ShieldWall, ShieldWall::BVT);

impl ShieldWall {
    pub const VT: ContentVt = ContentVt {
        set_stats: Self::set_stats_vt,
 class_name: "mindustry.world.blocks.defense.ShieldWall", init: Self::init_content, ..Wall::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(ShieldWallBuild::create_shield), ..Wall::BVT };

    /// The fields and the constructor body of `ShieldWall(String name)`.
    pub fn new_part(name: &str) -> ShieldWall {
        let this = ShieldWall {
            wall: Wall::new_part(name),
            shield_health: Cell::new(900.0),
            break_cooldown: Cell::new(60.0 * 10.0),
            regen_speed: Cell::new(2.0),
            glow_color: Cell::new({ let mut c = Color::value_of("ff7531"); c.set_a(0.5); c }),
            glow_mag: Cell::new(0.6),
            glow_scl: Cell::new(8.0),
            glow_region: RefCell::new(Default::default()),
        };
        this.update.set(true);
        this
    }

    /// `ShieldWall(String name)`
    pub fn new(name: &str) -> &'static ShieldWall {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl ShieldWall {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        (crate::world::blocks::defense::wall::Wall::VT.init)(c);
        c.find_class::<ShieldWall>().expect("ShieldWall").draw_dynamic.set(true);
    }
}

/// `ShieldWall.ShieldWallBuild`
pub struct ShieldWallBuild {
    pub wall_build: WallBuild,
    /// the outer block (`ShieldWall.this`)
    pub outer: &'static ShieldWall,
    pub shield: Cell<f32>,
    pub shield_radius: Cell<f32>,
    pub break_timer: Cell<f32>,
}

impl std::ops::Deref for ShieldWallBuild {
    type Target = WallBuild;

    fn deref(&self) -> &WallBuild {
        &self.wall_build
    }
}

crate::gen_::building::impl_building!(ShieldWallBuild, wall_build, ShieldWallBuild::VT);

impl ShieldWallBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        picked_up: |this| Self::of(this).shield_radius.set(0.0),
        damage: Self::damage,
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "ShieldWallBuild".to_string(),
        ..WallBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if me.shield_radius.get() > 0.0 {
            let radius = me.shield_radius.get() * Vars::tilesize as f32 * this.block().size.get() as f32 / 2.0;
            let hit = me.hit.get();

            Draw::z(Layer::shields);

            Draw::color_lerp(&this.team().color.get(), &Color::white, Mathf::clamp01(hit));

            if Vars::renderer().animate_shields.get() {
                Fill::square(this.x(), this.y(), radius);
            } else {
                Lines::stroke(1.5);
                Draw::alpha(0.09 + Mathf::clamp01(0.08 * hit));
                Fill::square(this.x(), this.y(), radius);
                Draw::alpha(1.0);
                Lines::poly_rot(this.x(), this.y(), 4, radius, 45.0);
                Draw::reset();
            }

            Draw::reset();

            Drawf::additive_alpha_rotation_layer(
                &o.glow_region.borrow(),
                o.glow_color.get(),
                (1.0 - o.glow_mag.get() + Mathf::absin_time(o.glow_scl.get(), o.glow_mag.get())) * me.shield_radius.get(),
                this.x(),
                this.y(),
                0.0,
                Layer::blockAdditive,
            );
        }
    }

    /// The fields of a new `ShieldWallBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> ShieldWallBuild {
        let c: &'static dyn ContentT = outer;
        ShieldWallBuild {
            wall_build: WallBuild::new_part(outer),
            outer: c.find_class::<ShieldWall>().expect("ClassCastException: not a ShieldWall"),
            shield: Cell::new(0.0),
            shield_radius: Cell::new(0.0),
            break_timer: Cell::new(0.0),
        }
    }

    /// `new ShieldWallBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(ShieldWallBuild)build`
    pub fn of(this: &dyn Buildingc) -> &ShieldWallBuild {
        this.find_class::<ShieldWallBuild>().expect("ClassCastException: not a ShieldWallBuild")
    }

    /// `new ShieldWallBuild()`: `shield = shieldHealth`
    pub fn create_shield(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        let b = Self::create(outer);
        let me = Self::of(&*b);
        me.shield.set(me.outer.shield_health.get());
        b
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        let wall = WallBuild::of(this);

        if me.break_timer.get() > 0.0 {
            me.break_timer.set(me.break_timer.get() - Time::get().delta);
        } else {
            me.shield.set(Mathf::clamp(me.shield.get() + o.regen_speed.get() * this.edelta(), 0.0, o.shield_health.get()));
        }

        if wall.hit.get() > 0.0 {
            wall.hit.set(wall.hit.get() - Time::get().delta / 10.0);
            wall.hit.set(wall.hit.get().max(0.0));
        }

        me.shield_radius.set(Mathf::lerp_delta(me.shield_radius.get(), if me.broken(this) { 0.0 } else { 1.0 }, 0.12));
    }

    /// `broken()`
    pub fn broken(&self, this: &dyn Buildingc) -> bool {
        self.break_timer.get() > 0.0 || !this.can_consume()
    }

    /// `damage(float damage)`
    pub fn damage(this: &dyn Buildingc, damage: f32) {
        let me = Self::of(this);
        let wall = WallBuild::of(this);
        let shield_taken = if me.broken(this) { 0.0 } else { me.shield.get().min(damage) };
        me.shield.set(me.shield.get() - shield_taken);

        if shield_taken > 0.0 {
            wall.hit.set(1.0);
        }

        if me.shield.get() <= 0.00001 && shield_taken > 0.0 {
            me.break_timer.set(me.outer.break_cooldown.get());
        }

        if damage - shield_taken > 0.0 {
            (WallBuild::VT.damage)(this, damage - shield_taken);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (WallBuild::VT.write)(this, write);
        write.f(Self::of(this).shield.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (WallBuild::VT.read_revision)(this, read, revision);
        let me = Self::of(this);
        me.shield.set(read.f());
        if me.shield.get() > 0.0 {
            me.shield_radius.set(1.0);
        }
    }
}

#[allow(unused_variables)]
impl ShieldWall {
    fn set_stats_vt(this: &dyn crate::ctype::content::ContentT) {
        #[allow(unused_imports)]
        use crate::world::meta::{stat::Stat, stat_unit::StatUnit, stat_values::StatValues};
        let a = this.find_class::<ShieldWall>().expect("ClassCastException: not a ShieldWall");
        (Wall::VT.set_stats)(this);
        let mut stats = a.stats.borrow_mut();
        stats.add_float(Stat::shieldHealth(), a.shield_health.get());
    }

}
