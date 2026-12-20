// port of: Mindustry-160.8/core/src/mindustry/entities/comp/LaunchCoreComp.java

use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::math::interp;
use arc_core::math::mathf::Mathf;
use arc_core::util::interval::Interval;
use mindustry_attrs::*;

use crate::content::fx::Fx;
use crate::gen_::*;
use crate::graphics::drawf::Drawf;
use crate::graphics::layer::Layer;
use crate::graphics::pal::Pal;
use crate::world::block::BlockT;

#[entity_def(LaunchCorec; serialize = false)]
#[implements(Drawc, Timedc)]
#[component]
pub struct LaunchCoreComp {
    #[transient]
    #[init(Interval::new())]
    in_: Interval,
    block: Option<&'static dyn BlockT>,
}

impl LaunchCoreComp {
    /// `draw()`
    pub fn draw<E: LaunchCorec + ?Sized>(this: &E) {
        let Some(block) = this.block() else { return };
        let alpha = this.fout_interp(&interp::pow5Out);
        let mut scale = (1.0 - alpha) * 1.4 + 1.0;
        let (cx, cy) = (Self::cx(this), Self::cy(this));
        let rotation = this.fin() * (140.0 + Mathf::random_seed_range_sym(this.id() as i64, 50.0));

        Draw::z(Layer::effect + 0.001);

        Draw::color_c(&Pal::engine);

        let rad = 0.2 + this.fslope();
        let rscl = (block.size.get() - 1) as f32 * 0.85;

        let mut c2 = Pal::engine;
        c2.a = alpha;
        let mut c1 = Pal::engine;
        c1.a = 0.0;
        Fill::light(cx, cy, 10, 25.0 * (rad + scale - 1.0) * rscl, &c2, &c1);

        Draw::alpha(alpha);
        for i in 0..4 {
            Drawf::tri(cx, cy, 6.0 * rscl, 40.0 * (rad + scale - 1.0) * rscl, i as f32 * 90.0 + rotation);
        }

        Draw::color();

        Draw::z(Layer::weather - 1.0);

        let Some(region) = block.full_icon.borrow().clone() else { return };
        scale *= region.scale;
        let (rw, rh) = (region.width as f32 * scale, region.height as f32 * scale);

        Draw::alpha(alpha);
        Draw::rect_rot_wh(&region, cx, cy, rw, rh, rotation - 45.0);

        let mut v = arc_core::math::geom::vec2::Vec2::default();
        v.trns(225.0, this.fin_interp(&interp::pow3In) * 250.0);

        Draw::z(Layer::flyingUnit + 1.0);
        Draw::color_rgba(0.0, 0.0, 0.0, 0.22 * alpha);
        Draw::rect_rot_wh(&region, cx + v.x, cy + v.y, rw, rh, rotation - 45.0);

        Draw::reset();
    }

    /// `cx()`
    fn cx<E: LaunchCorec + ?Sized>(this: &E) -> f32 {
        this.x() + this.fin_interp(&interp::pow2In) * (12.0 + Mathf::random_seed_range_sym(this.id() as i64 + 3, 4.0))
    }

    /// `cy()`
    fn cy<E: LaunchCorec + ?Sized>(this: &E) -> f32 {
        this.y() + this.fin_interp(&interp::pow5In) * (100.0 + Mathf::random_seed_range_sym(this.id() as i64 + 2, 30.0))
    }

    /// `update()`
    pub fn update<E: LaunchCorec + ?Sized>(this: &E) {
        let r = 4.0;
        let fin = this.fin();
        if this.in_().get(3.0 - fin * 2.0) {
            Fx::rocket_smoke_large().at_rot(Self::cx(this) + Mathf::range(r), Self::cy(this) + Mathf::range(r), fin);
        }
    }
}
