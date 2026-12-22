// port of: Mindustry-160.8/core/src/mindustry/ui/Bar.java

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::func::floatp::Floatp;
use arc_core::func::prov::Prov;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::graphics::g2d::scissor_stack::ScissorStack;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, BaseElement, Element, ElementExt, ElementVt};
use arc_core::scene::ui::layout::scl::Scl;

use crate::gen_::Tex;
use crate::ui::fonts::Fonts;

/// `Bar`
pub struct Bar {
    pub element: BaseElement,
    fraction: RefCell<Option<Floatp>>,
    name: RefCell<String>,
    value: Cell<f32>,
    last_value: Cell<f32>,
    blink: Cell<f32>,
    outline_radius: Cell<f32>,
    blink_color: Cell<Color>,
    outline_color: Cell<Color>,
}

impl Bar {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.Bar", draw: Self::draw, ..BaseElement::VT };

    /// The state of the bar, for the comparison of the screens with the original game (`ui_tour`, no Java equivalent).
    pub(crate) fn describe(&self) -> String {
        use arc_core::rt::scene_dump::{color, num, num3, quoted};
        let (name, colors) = (quoted(&self.name.borrow()), (color(&self.blink_color.get()), color(&self.outline_color.get())));
        format!("{name},{},{},{},{},{}", num3(self.value.get()), num3(self.blink.get()), colors.0, colors.1, num(self.outline_radius.get()))
    }

    fn new_part() -> Bar {
        Bar {
            element: BaseElement::new(),
            fraction: RefCell::new(None),
            name: RefCell::new(String::new()),
            value: Cell::new(0.0),
            last_value: Cell::new(0.0),
            blink: Cell::new(0.0),
            outline_radius: Cell::new(0.0),
            blink_color: Cell::new(Color::default()),
            outline_color: Cell::new(Color::default()),
        }
    }

    /// `new Bar(String name, Color color, Floatp fraction)`
    pub fn new(name: &str, color: &Color, fraction: Floatp) -> Rc<Bar> {
        let b = new_element(Self::new_part());
        let v = fraction();
        *b.fraction.borrow_mut() = Some(fraction);
        *b.name.borrow_mut() = Core::bundle().get_or(name, name);
        b.blink_color.set(*color);
        b.last_value.set(v);
        b.value.set(v);
        b.set_color(color);
        b
    }

    /// `new Bar(Prov<CharSequence> name, Prov<Color> color, Floatp fraction)`
    pub fn new_prov(name: Prov<String>, color: Prov<Color>, fraction: Floatp) -> Rc<Bar> {
        let b = new_element(Self::new_part());
        let v = Mathf::clamp01(fraction());
        *b.fraction.borrow_mut() = Some(fraction);
        b.last_value.set(v);
        b.value.set(v);
        let weak: Weak<Bar> = Rc::downgrade(&b);
        b.update(Rc::new(move || {
            if let Some(bar) = weak.upgrade() {
                *bar.name.borrow_mut() = name();
                let c = color();
                bar.blink_color.set(c);
                bar.set_color(&c);
            }
        }));
        b
    }

    /// `new Bar()`
    pub fn new_empty() -> Rc<Bar> {
        new_element(Self::new_part())
    }

    /// `reset(float value)`
    pub fn reset(&self, value: f32) {
        self.value.set(value);
        self.last_value.set(value);
        self.blink.set(value);
    }

    /// `set(Prov<String> name, Floatp fraction, Color color)`
    pub fn set(self: &Rc<Self>, name: Prov<String>, fraction: Floatp, color: &Color) {
        self.last_value.set(fraction());
        *self.fraction.borrow_mut() = Some(fraction);
        self.blink_color.set(*color);
        self.set_color(color);
        let weak: Weak<Bar> = Rc::downgrade(self);
        self.update(Rc::new(move || {
            if let Some(bar) = weak.upgrade() {
                *bar.name.borrow_mut() = name();
            }
        }));
    }

    /// `snap()`
    pub fn snap(&self) {
        let v = self.fraction.borrow().as_ref().map_or(0.0, |f| f());
        self.last_value.set(v);
        self.value.set(v);
    }

    /// `outline(Color color, float stroke)`
    pub fn outline(&self, color: &Color, stroke: f32) -> &Self {
        self.outline_color.set(*color);
        self.outline_radius.set(Scl::scl(stroke));
        self
    }

    /// `flash()`
    pub fn flash(&self) {
        self.blink.set(1.0);
    }

    /// `blink(Color color)`
    pub fn blink(&self, color: &Color) -> &Self {
        self.blink_color.set(*color);
        self
    }

    fn draw(this: &dyn Element) {
        let s = this.find_class::<Bar>().expect("Bar");
        let Some(fraction) = s.fraction.borrow().clone() else { return };
        let b = this.base();
        let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());

        let mut computed = Mathf::clamp01(fraction());

        if s.last_value.get() > computed {
            s.blink.set(1.0);
            s.last_value.set(computed);
        }

        if s.last_value.get().is_nan() {
            s.last_value.set(0.0);
        }
        if s.last_value.get().is_infinite() {
            s.last_value.set(1.0);
        }
        if s.value.get().is_nan() {
            s.value.set(0.0);
        }
        if s.value.get().is_infinite() {
            s.value.set(1.0);
        }
        if computed.is_nan() {
            computed = 0.0;
        }
        if computed.is_infinite() {
            computed = 1.0;
        }

        s.blink.set(Mathf::lerp_delta(s.blink.get(), 0.0, 0.2));
        s.value.set(Mathf::lerp_delta(s.value.get(), computed, 0.15));

        let bar = Tex::bar();

        let outline_radius = s.outline_radius.get();
        if outline_radius > 0.0 {
            Draw::color_c(&s.outline_color.get());
            bar.draw(x - outline_radius, y - outline_radius, width + outline_radius * 2.0, height + outline_radius * 2.0);
        }

        Draw::colorl(0.1);
        Draw::alpha(b.parent_alpha.get());
        bar.draw(x, y, width, height);
        Draw::color_lerp(&b.color.get(), &s.blink_color.get(), s.blink.get());
        Draw::alpha(b.parent_alpha.get());

        let top = Tex::barTop();
        let top_width = width * s.value.get();
        let bar_top_width = Core::atlas().find("bar-top").width as f32;

        if top_width > bar_top_width {
            top.draw(x, y, top_width, height);
        } else {
            let mut scissor = Rect::default();
            scissor.set(x, y, top_width, height);
            if ScissorStack::push(&mut scissor) {
                top.draw(x, y, bar_top_width, height);
                ScissorStack::pop();
            }
        }

        Draw::color();

        let font = Fonts::outline();
        let name = s.name.borrow().clone();
        let mut lay = GlyphLayout::new();
        lay.set_text(&font, &name);

        font.set_color_rgba(1.0, 1.0, 1.0, 1.0);
        let mut cache = font.get_cache();
        cache.clear();
        cache.add_text(&name, x + width / 2.0 - lay.width / 2.0, y + height / 2.0 + lay.height / 2.0 + 1.0);
        cache.draw_alpha(b.parent_alpha.get());
    }
}

arc_core::impl_element!(Bar, element, Bar::VT);
