// port of: Arc-160.8/arc-core/src/arc/scene/ui/Image.java

//! Displays a `Drawable`, scaled various way within the widgets bounds. The preferred size is the min size of the drawable.
//! Only when using a `TextureRegionDrawable` will the actor's scale, rotation, and origin be used when drawing.
//! @author Nathan Sweet

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::core::Core;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::graphics::g2d::nine_patch::NinePatch;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::graphics::texture::Texture;
use crate::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};
use crate::scene::style::drawable::DrawableRef;
use crate::scene::style::nine_patch_drawable::NinePatchDrawable;
use crate::scene::style::texture_region_drawable::TextureRegionDrawable;
use crate::util::align::Align;
use crate::util::scaling::Scaling;

pub struct Image {
    pub element: BaseElement,
    image_x: Cell<f32>,
    image_y: Cell<f32>,
    image_width: Cell<f32>,
    image_height: Cell<f32>,
    scaling: Cell<Scaling>,
    pub(crate) align: Cell<i32>,
    drawable: RefCell<Option<DrawableRef>>,
}

fn same_drawable(a: &Option<DrawableRef>, b: &Option<DrawableRef>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b)),
        (None, None) => true,
        _ => false,
    }
}

impl Image {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.Image",
        layout: Self::layout,
        draw: Self::draw,
        get_min_width: Self::get_min_width,
        get_min_height: Self::get_min_height,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        ..BaseElement::VT
    };

    /// The fields of a new `Image` (the constructor body is [`Image::init`]).
    pub fn new_part() -> Image {
        Image {
            element: BaseElement::new(),
            image_x: Cell::new(0.0),
            image_y: Cell::new(0.0),
            image_width: Cell::new(0.0),
            image_height: Cell::new(0.0),
            scaling: Cell::new(Scaling::stretch),
            align: Cell::new(0),
            drawable: RefCell::new(None),
        }
    }

    /// The body of the constructor `Image(Drawable drawable, Scaling scaling, int align)`.
    pub fn init(this: &dyn Element, drawable: Option<DrawableRef>, scaling: Scaling, align: i32) {
        let s = Self::i(this);
        s.set_drawable(drawable);
        s.scaling.set(scaling);
        s.align.set(align);
        this.set_size(this.get_pref_width(), this.get_pref_height());
    }

    /// `new Image()`: the `whiteui` (or `white`) region of `Core.atlas`.
    pub fn new() -> Rc<Image> {
        let atlas = Core::atlas();
        let region = if atlas.has("whiteui") { atlas.find("whiteui") } else { atlas.find("white") };
        Self::new_region(&region)
    }

    /// `new Image(Drawable name, Color color)`
    pub fn new_drawable_color(drawable: Option<DrawableRef>, color: &Color) -> Rc<Image> {
        let image = Self::new_drawable(drawable);
        image.set_color(color);
        image
    }

    /// `new Image(NinePatch patch)`
    pub fn new_patch(patch: NinePatch) -> Rc<Image> {
        Self::new_full(Some(Rc::new(NinePatchDrawable::new_patch(patch))), Scaling::stretch, Align::center)
    }

    /// `new Image(TextureRegion region)`
    pub fn new_region(region: &TextureRegion) -> Rc<Image> {
        Self::new_full(Some(Rc::new(TextureRegionDrawable::new_region(region))), Scaling::stretch, Align::center)
    }

    /// `new Image(Texture texture)`
    pub fn new_texture(texture: &Rc<Texture>) -> Rc<Image> {
        Self::new_drawable(Some(Rc::new(TextureRegionDrawable::new_region(&TextureRegion::new_texture(texture)))))
    }

    /// `new Image(Drawable drawable)`
    pub fn new_drawable(drawable: Option<DrawableRef>) -> Rc<Image> {
        Self::new_full(drawable, Scaling::stretch, Align::center)
    }

    /// `new Image(Drawable drawable, Scaling scaling)`
    pub fn new_scaling(drawable: Option<DrawableRef>, scaling: Scaling) -> Rc<Image> {
        Self::new_full(drawable, scaling, Align::center)
    }

    /// `new Image(Drawable drawable, Scaling scaling, int align)`
    pub fn new_full(drawable: Option<DrawableRef>, scaling: Scaling, align: i32) -> Rc<Image> {
        let image = new_element(Self::new_part());
        Self::init(&*image, drawable, scaling, align);
        image
    }

    fn i(this: &dyn Element) -> &Image {
        this.find_class::<Image>().unwrap()
    }

    pub fn layout(this: &dyn Element) {
        let s = Self::i(this);
        let Some(drawable) = s.drawable.borrow().clone() else { return };

        let region_width = drawable.get_min_width();
        let region_height = drawable.get_min_height();
        let width = this.get_width();
        let height = this.get_height();

        let size = s.scaling.get().apply(region_width, region_height, width, height);
        s.image_width.set(size.x);
        s.image_height.set(size.y);

        let align = s.align.get();
        if (align & Align::left) != 0 {
            s.image_x.set(0.0);
        } else if (align & Align::right) != 0 {
            s.image_x.set((width - s.image_width.get()) as i32 as f32);
        } else {
            s.image_x.set((width / 2.0 - s.image_width.get() / 2.0) as i32 as f32);
        }

        if (align & Align::top) != 0 {
            s.image_y.set((height - s.image_height.get()) as i32 as f32);
        } else if (align & Align::bottom) != 0 {
            s.image_y.set(0.0);
        } else {
            s.image_y.set((height / 2.0 - s.image_height.get() / 2.0) as i32 as f32);
        }
    }

    pub fn draw(this: &dyn Element) {
        this.validate();
        let s = Self::i(this);
        let b = this.base();

        let x = b.x.get();
        let y = b.y.get();
        let scale_x = b.scale_x.get();
        let scale_y = b.scale_y.get();
        let color = b.color.get();
        Draw::color_c(&color);
        Draw::alpha(b.parent_alpha.get() * color.a);

        let drawable = s.drawable.borrow().clone();
        let (ix, iy, iw, ih) = (s.image_x.get(), s.image_y.get(), s.image_width.get(), s.image_height.get());
        if let Some(d) = &drawable {
            if d.as_transform().is_some() {
                let rotation = this.get_rotation();
                if scale_x != 1.0 || scale_y != 1.0 || rotation != 0.0 {
                    d.draw_transformed(x + ix, y + iy, b.origin_x.get() - ix, b.origin_y.get() - iy, iw, ih, scale_x, scale_y, rotation);
                    return;
                }
            }
            d.draw(x + ix, y + iy, iw * scale_x, ih * scale_y);
        }
    }

    /// `getRegion()`: the region of the `TextureRegionDrawable`.
    pub fn get_region(&self) -> TextureRegion {
        let d = self.drawable.borrow().clone().unwrap_or_else(|| panic!("NullPointerException: drawable is null"));
        d.as_texture_region_drawable().unwrap_or_else(|| panic!("ClassCastException: drawable is not a TextureRegionDrawable")).region()
    }

    pub fn get_drawable(&self) -> Option<DrawableRef> {
        self.drawable.borrow().clone()
    }

    /// `setDrawable(TextureRegion region)`
    pub fn set_drawable_region(&self, region: &TextureRegion) {
        self.set_drawable(Some(Rc::new(TextureRegionDrawable::new_region(region))));
    }

    /// @param drawable May be null.
    pub fn set_drawable(&self, drawable: Option<DrawableRef>) {
        if same_drawable(&self.drawable.borrow(), &drawable) {
            return;
        }
        let this = self.self_ref();
        match &drawable {
            Some(d) => {
                if this.get_pref_width() != d.get_min_width() || this.get_pref_height() != d.get_min_height() {
                    this.invalidate_hierarchy();
                }
            }
            None => this.invalidate_hierarchy(),
        }
        *self.drawable.borrow_mut() = drawable;
    }

    /// The protected `scaling` field (read by subclasses such as `BorderImage`).
    pub fn get_scaling(&self) -> Scaling {
        self.scaling.get()
    }

    pub fn set_scaling(&self, scaling: Scaling) -> &Self {
        self.scaling.set(scaling);
        self.self_ref().invalidate();
        self
    }

    pub fn set_align(&self, align: i32) {
        self.align.set(align);
        self.self_ref().invalidate();
    }

    pub fn get_min_width(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn get_min_height(_this: &dyn Element) -> f32 {
        0.0
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        Self::i(this).drawable.borrow().as_ref().map_or(0.0, |d| d.get_min_width())
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        Self::i(this).drawable.borrow().as_ref().map_or(0.0, |d| d.get_min_height())
    }

    pub fn get_image_x(&self) -> f32 {
        self.image_x.get()
    }

    pub fn get_image_y(&self) -> f32 {
        self.image_y.get()
    }

    pub fn get_image_width(&self) -> f32 {
        self.image_width.get()
    }

    pub fn get_image_height(&self) -> f32 {
        self.image_height.get()
    }
}

crate::impl_element!(Image, element, Image::VT);
