// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/SeaBush.java


use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::environment::prop::Prop;

/// `SeaBush`
#[mindustry_attrs::loads]
pub struct SeaBush {
    pub prop: Prop,
    #[load("@-bot", fallback = "@")]
    pub bot_region: RefCell<TextureRegion>,
    #[load("@-center")]
    pub center_region: RefCell<TextureRegion>,
    pub lobes_min: Cell<i32>,
    pub lobes_max: Cell<i32>,
    pub bot_angle: Cell<f32>,
    pub origin: Cell<f32>,
    pub scl_min: Cell<f32>,
    pub scl_max: Cell<f32>,
    pub mag_min: Cell<f32>,
    pub mag_max: Cell<f32>,
    pub time_range: Cell<f32>,
    pub spread: Cell<f32>,
}

impl std::ops::Deref for SeaBush {
    type Target = Prop;

    fn deref(&self) -> &Prop {
        &self.prop
    }
}

crate::impl_content!(SeaBush, prop, SeaBush::VT, unlockable);
crate::impl_block!(SeaBush, SeaBush::BVT);

impl SeaBush {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.SeaBush", ..Prop::VT };
    pub const BVT: BlockVt = BlockVt {
        draw_base: Self::draw_base_vt,
 ..Prop::BVT };

    /// The fields and the constructor body of `SeaBush(String name)`.
    pub fn new_part(name: &str) -> SeaBush {
        let this = SeaBush {
            prop: Prop::new_part(name),
            bot_region: RefCell::new(Default::default()),
            center_region: RefCell::new(Default::default()),
            lobes_min: Cell::new(7),
            lobes_max: Cell::new(7),
            bot_angle: Cell::new(60.0),
            origin: Cell::new(0.1),
            scl_min: Cell::new(30.0),
            scl_max: Cell::new(50.0),
            mag_min: Cell::new(5.0),
            mag_max: Cell::new(15.0),
            time_range: Cell::new(40.0),
            spread: Cell::new(0.0),
        };
        this.variants.set(0);
        this.obstructs_light.set(false);
        this
    }

    /// `SeaBush(String name)`
    pub fn new(name: &str) -> &'static SeaBush {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

#[allow(unused_variables)]
impl SeaBush {
    thread_local! {
        static RAND: std::cell::RefCell<arc_core::math::rand::Rand> = std::cell::RefCell::new(arc_core::math::rand::Rand::new());
    }

    fn draw_base_vt(this: &dyn crate::world::block::BlockT, tile: &std::rc::Rc<crate::world::tile::Tile>) {
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::math::mathf::Mathf;
        use arc_core::util::time::Time;
        let b = this.block();
        use arc_core::math::angles::Angles;
        let s = (this as &dyn crate::ctype::content::ContentT).find_class::<SeaBush>().expect("SeaBush");
        Draw::z(s.layer.get());
        let region = b.region.borrow().clone();
        let bot = s.bot_region.borrow().clone();
        Self::RAND.with(|rand| {
            let mut rand = rand.borrow_mut();
            rand.set_seed(tile.pos() as i64);
            let offset = rand.random(180.0);
            let lobes = rand.random_int_range(s.lobes_min.get(), s.lobes_max.get());
            for i in 0..lobes {
                let ba = i as f32 / lobes as f32 * 360.0 + offset + rand.range(s.spread.get());
                let angle = ba + Mathf::sin_scl(Time::get().time + rand.random_range(0.0, s.time_range.get()), rand.random_range(s.scl_min.get(), s.scl_max.get()), rand.random_range(s.mag_min.get(), s.mag_max.get()));
                let (w, h) = (region.width as f32 * region.scl(), region.height as f32 * region.scl());
                let reg = if Angles::angle_dist(ba, 225.0) <= s.bot_angle.get() { &bot } else { &region };
                let origin = s.origin.get();
                Draw::rect_origin(reg, tile.worldx() - Angles::trnsx(angle, origin) + w * 0.5, tile.worldy() - Angles::trnsy(angle, origin), w, h, origin * 4.0, h / 2.0, angle);
            }
        });

        let center = s.center_region.borrow();
        if center.found() {
            Draw::rect_region(&center, tile.worldx(), tile.worldy());
        }
    }

}
