// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/Radar.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use crate::vars::Vars;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::math::mathf::Mathf;
use std::cell::{Cell, RefCell};

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `Radar`
#[mindustry_attrs::loads]
pub struct Radar {
    pub block: Block,
    pub discovery_time: Cell<f32>,
    pub rotate_speed: Cell<f32>,
    #[load("@-base")]
    pub base_region: RefCell<TextureRegion>,
    #[load("@-glow")]
    pub glow_region: RefCell<TextureRegion>,
    pub glow_color: Cell<Color>,
    pub glow_scl: Cell<f32>,
    pub glow_mag: Cell<f32>,
}

impl std::ops::Deref for Radar {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Radar, block, Radar::VT, unlockable);
crate::impl_block!(Radar, Radar::BVT);

impl Radar {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.defense.Radar", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_place: Self::draw_place_vt,
 build_type: Some(RadarBuild::create),  icons: Self::icons_vt, ..Block::BVT };

    /// `icons()`
    pub fn icons_vt(this: &dyn BlockT) -> Vec<arc_core::graphics::g2d::texture_region::TextureRegion> {
        let c: &dyn crate::ctype::content::ContentT = this;
        let b = c.find_class::<Radar>().expect("ClassCastException: not a Radar");
        vec![b.base_region.borrow().clone(), this.block().region.borrow().clone()]
    }

    /// The fields and the constructor body of `Radar(String name)`.
    pub fn new_part(name: &str) -> Radar {
        let this = Radar {
            block: Block::new_part(name),
            discovery_time: Cell::new(60.0 * 10.0),
            rotate_speed: Cell::new(2.0),
            base_region: RefCell::new(Default::default()),
            glow_region: RefCell::new(Default::default()),
            glow_color: Cell::new(crate::graphics::pal::Pal::turretHeat),
            glow_scl: Cell::new(5.0),
            glow_mag: Cell::new(0.6),
        };
        this.update.set(true);
        this.solid.set(true);
        *this.flags.borrow_mut() = arc_core::struct_::enum_set::EnumSet::of(&[crate::world::meta::block_flag::BlockFlag::hasFogRadius]);
        this.outline_icon.set(true);
        this.fog_radius.set(10);
        this
    }

    /// `Radar(String name)`
    pub fn new(name: &str) -> &'static Radar {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `Radar.RadarBuild`
pub struct RadarBuild {
    pub building: Building,
    /// the outer block (`Radar.this`)
    pub outer: &'static Radar,
    pub progress: Cell<f32>,
    pub last_radius: Cell<f32>,
    pub smooth_efficiency: Cell<f32>,
    pub total_progress: Cell<f32>,
}

impl std::ops::Deref for RadarBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(RadarBuild, building, RadarBuild::VT);

impl RadarBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw_select: Self::draw_select_vt,
        draw: Self::draw,
        fog_radius: |this| { let me = Self::of(this); me.outer.fog_radius.get() as f32 * me.progress.get() * me.smooth_efficiency.get() },
        update_tile: Self::update_tile,
        can_pickup: |_| false,
        progress: |this| Self::of(this).progress.get(),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "RadarBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&o.base_region.borrow(), this.x(), this.y());
        Draw::rect_rot(&this.block().region.borrow(), this.x(), this.y(), o.rotate_speed.get() * me.total_progress.get());

        let gc = o.glow_color.get();
        Drawf::additive_alpha_rotation_layer(&o.glow_region.borrow(), gc, gc.a * (1.0 - o.glow_mag.get() + Mathf::absin_time(o.glow_scl.get(), o.glow_mag.get())), this.x(), this.y(), o.rotate_speed.get() * me.total_progress.get(), Layer::blockAdditive);
    }

    /// The fields of a new `RadarBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> RadarBuild {
        let c: &'static dyn ContentT = outer;
        RadarBuild {
            building: Building::new_part(),
            outer: c.find_class::<Radar>().expect("ClassCastException: not a Radar"),
            progress: Cell::new(0.0),
            last_radius: Cell::new(0.0),
            smooth_efficiency: Cell::new(1.0),
            total_progress: Cell::new(0.0),
        }
    }

    /// `new RadarBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(RadarBuild)build`
    pub fn of(this: &dyn Buildingc) -> &RadarBuild {
        this.find_class::<RadarBuild>().expect("ClassCastException: not a RadarBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        me.smooth_efficiency.set(Mathf::lerp_delta(me.smooth_efficiency.get(), this.efficiency(), 0.05));

        if (this.fog_radius() - me.last_radius.get()).abs() >= 0.5 {
            Vars::fog_control().force_update(this.team(), this);
            me.last_radius.set(this.fog_radius());
        }

        me.progress.set(me.progress.get() + this.edelta() / me.outer.discovery_time.get());
        me.progress.set(Mathf::clamp01(me.progress.get()));

        me.total_progress.set(me.total_progress.get() + this.efficiency() * this.edelta());
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.f(Self::of(this).progress.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        Self::of(this).progress.set(read.f());
    }
}

impl Radar {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Radar>().expect("ClassCastException: not a Radar");
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.fog_radius.get() as f32 * ts, crate::graphics::pal::Pal::accent);
    }

}

#[allow(unused_variables, unused_imports)]
impl RadarBuild {
    /// `drawSelect()`
    pub fn draw_select_vt(this: &dyn Buildingc) {
        use crate::gen_::{Posc, Teamc};
        use crate::graphics::drawf::Drawf;
        use crate::graphics::pal::Pal;
        let me = Self::of(this);
        let (x, y) = (Posc::x(this), Posc::y(this));
        Drawf::dash_circle(x, y, this.fog_radius() * crate::vars::Vars::tilesize as f32, Pal::accent);
    }
}
