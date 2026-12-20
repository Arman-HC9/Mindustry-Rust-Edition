// port of: Mindustry-160.8/core/src/mindustry/world/blocks/power/LightBlock.java

#[allow(unused_imports)]
use crate::vars::Vars;
use arc_core::graphics::g2d::draw::Draw;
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
use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use crate::graphics::pal::Pal;
use crate::io::type_io::JObj;
use crate::world::block::ConfigKind;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};

/// `LightBlock`
#[mindustry_attrs::loads]
pub struct LightBlock {
    pub block: Block,
    pub brightness: Cell<f32>,
    pub radius: Cell<f32>,
    #[load("@-top")]
    pub top_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for LightBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(LightBlock, block, LightBlock::VT, unlockable);
crate::impl_block!(LightBlock, LightBlock::BVT);

impl LightBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.power.LightBlock", init: Self::init_content, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        minimap_color: |_, tile| match tile.build() {
            None => 0,
            // make sure A is 255
            Some(b) => LightBuild::of(&*b).color.get() | 0xff,
        },
        draw_place: Self::draw_place_vt,
        change_placement_path: Self::cpp,
 build_type: Some(LightBuild::create), ..Block::BVT };

    /// The fields and the constructor body of `LightBlock(String name)`.
    pub fn new_part(name: &str) -> LightBlock {
        let this = LightBlock {
            block: Block::new_part(name),
            brightness: Cell::new(0.9),
            radius: Cell::new(200.0),
            top_region: RefCell::new(Default::default()),
        };
        this.has_power.set(true);
        this.update.set(true);
        this.configurable.set(true);
        this.save_config.set(true);
        this.env_enabled.set(this.env_enabled.get() | crate::world::meta::env::Env::space);
        this.swap_diagonal_placement.set(true);
        this.config(ConfigKind::Int, |tile, value| {
            if let JObj::Int(v) = value {
                LightBuild::of(&**tile).color.set(*v);
            }
        });
        this
    }

    /// `LightBlock(String name)`
    pub fn new(name: &str) -> &'static LightBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl LightBlock {
    /// `init()`
    pub fn init_content(c: &dyn ContentT) {
        let this = c.find_class::<LightBlock>().expect("ClassCastException: not a LightBlock");
        this.light_radius.set(this.radius.get() * 2.5);
        this.light_clip_size.set(arc_core::math::mathf::java_fmax(this.light_clip_size.get(), this.light_radius.get() * 3.0));
        this.emit_light.set(true);
        crate::world::block::Block::init_block(c);
    }
}

/// `LightBlock.LightBuild`
pub struct LightBuild {
    pub building: Building,
    /// the outer block (`LightBlock.this`)
    pub outer: &'static LightBlock,
    pub color: Cell<i32>,
    pub smooth_time: Cell<f32>,
}

impl std::ops::Deref for LightBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(LightBuild, building, LightBuild::VT);

impl LightBuild {
    pub const VT: BuildingVt = BuildingVt {
        build_configuration: Self::build_configuration,
        draw: Self::draw,
        draw_light: Self::draw_light,
        sense: Self::sense,
        configured: |this, player, value| {
            (Building::VT.configured)(this, player, value);

            if !Vars::headless() {
                Vars::renderer().minimap.update_tile(&this.tile());
            }
        },
        control: |this, type_, p1, p2, p3, p4| {
            if type_ == LAccess::color {
                let mut c = Color::default();
                c.from_double(p1);
                Self::of(this).color.set(c.rgba8888());

                if !Vars::headless() {
                    Vars::renderer().minimap.update_tile(&this.tile());
                }
            }

            (Building::VT.control)(this, type_, p1, p2, p3, p4);
        },
        on_configure_build_tapped: |this, other| {
            if this.rc_buildingc().is_some_and(|b| Rc::ptr_eq(&b, other)) {
                this.deselect();
                return false;
            }

            true
        },
        update_tile: |this| { let me = Self::of(this); me.smooth_time.set(Mathf::lerp_delta(me.smooth_time.get(), this.time_scale(), 0.1)); },
        config: |this| Some(JObj::Int(Self::of(this).color.get())),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "LightBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        (Building::VT.draw)(this);
        let me = Self::of(this);
        let mut c = Color::default();
        c.set_rgba8888(me.color.get());
        c.a = 0.6;
        Draw::color_c(&c);
        Draw::rect_region(&me.outer.top_region.borrow(), this.x(), this.y());
        Draw::color();
    }

    /// `drawLight()`
    pub fn draw_light(this: &dyn Buildingc) {
        let me = Self::of(this);
        let mut c = Color::default();
        c.set_rgba8888(me.color.get());
        Drawf::light(this.x(), this.y(), this.block().light_radius.get() * me.smooth_time.get().min(2.0), &c, me.outer.brightness.get() * this.efficiency());
    }

    /// The fields of a new `LightBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> LightBuild {
        let c: &'static dyn ContentT = outer;
        LightBuild {
            building: Building::new_part(),
            outer: c.find_class::<LightBlock>().expect("ClassCastException: not a LightBlock"),
            color: Cell::new(Pal::accent.rgba()),
            smooth_time: Cell::new(1.0),
        }
    }

    /// `new LightBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(LightBuild)build`
    pub fn of(this: &dyn Buildingc) -> &LightBuild {
        this.find_class::<LightBuild>().expect("ClassCastException: not a LightBuild")
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::color {
            return Color::default().set_int(Self::of(this).color.get()).to_double_bits();
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.i(Self::of(this).color.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        Self::of(this).color.set(read.i());
    }
}

#[allow(unused_variables)]
impl LightBlock {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<LightBlock>().expect("ClassCastException: not a LightBlock");
        let ts = crate::vars::Vars::tilesize as f32;
        crate::graphics::drawf::Drawf::dash_circle(x as f32 * ts + this_.offset.get(), y as f32 * ts + this_.offset.get(), this_.radius.get() * 0.75, crate::graphics::pal::Pal::placing);
    }

    fn cpp(this: &dyn BlockT, points: &mut arc_core::struct_::seq::Seq<arc_core::math::geom::point2::Point2>, rotation: i32) {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<LightBlock>().expect("ClassCastException: not a LightBlock");
        let place_radius2 = arc_core::math::mathf::Mathf::pow(this_.radius.get() * 0.7 / crate::vars::Vars::tilesize as f32, 2.0) * 3.0;
        crate::input::placement::Placement::calculate_nodes(points, this.this(), rotation, |point, other| point.dst2(other) <= place_radius2);
    }

}

impl LightBuild {
    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        let weak = this.rc_buildingc().map(|b| Rc::downgrade(&b));
        table
            .button_icon_style_size(
                Some(crate::gen_::Icon::pencil()),
                crate::ui::styles::Styles::cleari(),
                40.0,
                Rc::new(move || {
                    let Some(b) = weak.as_ref().and_then(|w| w.upgrade()) else { return };
                    let me = Self::of(&*b);
                    let mut c = arc_core::graphics::color::Color::default();
                    c.set_rgba8888(me.color.get());
                    c.set_a(0.5);
                    let w2 = Rc::downgrade(&b);
                    crate::vars::Vars::ui().picker.borrow().as_ref().unwrap().show_alpha(
                        c,
                        false,
                        Rc::new(move |res: arc_core::graphics::color::Color| {
                            if let Some(b) = w2.upgrade() {
                                b.configure(Some(crate::io::type_io::JObj::Int(res.rgba())));
                            }
                        }),
                    );
                    b.deselect();
                }),
            )
            .size(40.0);
    }
}
