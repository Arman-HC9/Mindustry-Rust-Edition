// port of: Mindustry-160.8/core/src/mindustry/ui/BorderImage.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementVt};
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;

use crate::gen_::Tex;
use crate::graphics::pal::Pal;

/// `BorderImage`
pub struct BorderImage {
    pub image: Image,
    pub thickness: Cell<f32>,
    pub pad: Cell<f32>,
    pub border_color: Cell<Color>,
    pub force_nearest: Cell<bool>,
    pub draw_alpha: Cell<bool>,
    pub alpha_color: RefCell<Color>,
}

impl BorderImage {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.BorderImage", draw: Self::draw, ..Image::VT };

    pub(crate) fn new_part() -> BorderImage {
        BorderImage {
            image: Image::new_part(),
            thickness: Cell::new(4.0),
            pad: Cell::new(0.0),
            border_color: Cell::new(Pal::gray),
            force_nearest: Cell::new(false),
            draw_alpha: Cell::new(false),
            alpha_color: RefCell::new(Color::gray),
        }
    }

    fn with_drawable(drawable: Option<DrawableRef>) -> Rc<BorderImage> {
        let b = new_element(Self::new_part());
        Image::init(&*b, drawable, Scaling::stretch, Align::center);
        b
    }

    /// `new BorderImage()`
    pub fn new() -> Rc<BorderImage> {
        Self::with_drawable(None)
    }

    /// `new BorderImage(Texture texture)`
    pub fn new_texture(texture: &Rc<Texture>) -> Rc<BorderImage> {
        let mut region = TextureRegion::default();
        region.set_texture(texture);
        Self::new_region_thick(&region, 4.0)
    }

    /// `new BorderImage(Texture texture, float thick)`
    pub fn new_texture_thick(texture: &Rc<Texture>, thick: f32) -> Rc<BorderImage> {
        let b = Self::new_texture(texture);
        b.thickness.set(thick);
        b
    }

    /// `new BorderImage(TextureRegion region, float thick)`
    pub fn new_region_thick(region: &TextureRegion, thick: f32) -> Rc<BorderImage> {
        let b = Self::with_drawable(Some(Rc::new(TextureRegionDrawable::new_region(region))));
        b.thickness.set(thick);
        b
    }

    /// `new BorderImage(Drawable region)`
    pub fn new_drawable(region: DrawableRef) -> Rc<BorderImage> {
        Self::with_drawable(Some(region))
    }

    /// `border(Color color)`
    pub fn border(&self, color: &Color) -> &Self {
        self.border_color.set(*color);
        self
    }

    pub(crate) fn draw(this: &dyn Element) {
        let s = this.find_class::<BorderImage>().expect("BorderImage");
        let img = &s.image;
        let b = this.base();
        let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
        let (mut prev_min, mut prev_mag) = (TextureFilter::linear, TextureFilter::linear);

        let region_texture = || img.get_drawable().and_then(|d| d.as_texture_region_drawable().and_then(|t| t.get_region()).and_then(|r| r.texture));
        if s.force_nearest.get() {
            if let Some(tex) = region_texture() {
                prev_min = tex.get_min_filter();
                prev_mag = tex.get_mag_filter();
                tex.set_filter_min_mag(TextureFilter::nearest, TextureFilter::nearest);
            }
        }
        if s.draw_alpha.get() {
            Draw::color_ca(&s.alpha_color.borrow(), b.parent_alpha.get());
            let v = img.get_scaling().apply(img.get_image_width(), img.get_image_height(), width, height);
            let (vx, vy) = (v.x / width, v.y / height);
            let alpha_bg = Tex::alphaBg();
            let region = alpha_bg.as_texture_region_drawable().and_then(|t| t.get_region()).expect("NullPointerException: region");
            let mut tr1 = TextureRegion::default();
            tr1.set_texture(region.texture.as_ref().expect("NullPointerException: texture"));
            tr1.set_uv(region.u, region.v, Mathf::lerp(region.u, region.u2, vx), Mathf::lerp(region.v, region.v2, vy));
            let (sx, sy) = (b.scale_x.get(), b.scale_y.get());
            Draw::rect_wh(&tr1, x + img.get_image_x() + img.get_image_width() * sx / 2.0, y + img.get_image_y() + img.get_image_height() * sy / 2.0, img.get_image_width() * sx, img.get_image_height() * sy);
        }

        Image::draw(this);

        Draw::color_c(&s.border_color.get());
        Draw::alpha(b.parent_alpha.get());
        Lines::stroke(Scl::scl(s.thickness.get()));
        let pad = s.pad.get();
        let (sx, sy) = (b.scale_x.get(), b.scale_y.get());
        Lines::rect(x + img.get_image_x() - pad, y + img.get_image_y() - pad, img.get_image_width() * sx + pad * 2.0, img.get_image_height() * sy + pad * 2.0);
        Draw::reset();

        if s.force_nearest.get() {
            if let Some(tex) = region_texture() {
                tex.set_filter_min_mag(prev_min, prev_mag);
            }
        }
    }
}

arc_core::impl_element!(BorderImage, image, BorderImage::VT);

impl std::ops::Deref for BorderImage {
    type Target = Image;

    fn deref(&self) -> &Image {
        &self.image
    }
}
