// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ColorPicker.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::scene::element::{ElementExt, FnElement};
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::slider::Slider;
use arc_core::scene::ui::text_field::TextField;

use crate::gen_::{Icon, Tex};
use crate::ui::dialogs::base_dialog::BaseDialog;

thread_local! {
    static HUE_TEX: RefCell<Option<Rc<Texture>>> = const { RefCell::new(None) };
}

struct State {
    cons: RefCell<Rc<dyn Fn(Color)>>,
    current: Cell<Color>,
    h: Cell<f32>,
    s: Cell<f32>,
    v: Cell<f32>,
    a: Cell<f32>,
    hex_field: RefCell<Option<Rc<TextField>>>,
    h_slider: RefCell<Option<Rc<Slider>>>,
    s_slider: RefCell<Option<Rc<Slider>>>,
    v_slider: RefCell<Option<Rc<Slider>>>,
    a_slider: RefCell<Option<Rc<Slider>>>,
}

/// `ColorPicker`
pub struct ColorPicker {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl Default for ColorPicker {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorPicker {
    /// `new ColorPicker()`
    pub fn new() -> ColorPicker {
        let dialog = BaseDialog::new("@pickcolor");
        let s = Rc::new(State {
            cons: RefCell::new(Rc::new(|_| {})),
            current: Cell::new(Color::default()),
            h: Cell::new(0.0),
            s: Cell::new(0.0),
            v: Cell::new(0.0),
            a: Cell::new(0.0),
            hex_field: RefCell::new(None),
            h_slider: RefCell::new(None),
            s_slider: RefCell::new(None),
            v_slider: RefCell::new(None),
            a_slider: RefCell::new(None),
        });
        ColorPicker { dialog, s }
    }

    /// `show(Color color, Cons<Color> consumer)`
    pub fn show(&self, color: Color, consumer: Rc<dyn Fn(Color)>) {
        self.show_alpha(color, true, consumer);
    }

    /// `show(Color color, boolean alpha, Cons<Color> consumer)`
    pub fn show_alpha(&self, color: Color, alpha: bool, consumer: Rc<dyn Fn(Color)>) {
        let s = self.s.clone();
        s.current.set(color);
        *s.cons.borrow_mut() = consumer;
        self.dialog.show();

        let hue_tex = HUE_TEX.with(|t| {
            if t.borrow().is_none() {
                let tex = Pixmaps::hue_texture(128, 1);
                tex.set_filter(TextureFilter::linear);
                *t.borrow_mut() = Some(tex);
            }
            t.borrow().clone().unwrap()
        });

        let values = color.to_hsv();
        s.h.set(values[0]);
        s.s.set(values[1]);
        s.v.set(values[2]);
        s.a.set(color.a);

        let dialog = &self.dialog;
        dialog.cont.clear();
        let s1 = s.clone();
        dialog
            .cont
            .pane_cons(move |t| {
                let s = s1.clone();
                t.table_background_cons(Some(Tex::pane()), {
                    let s = s.clone();
                    move |i| {
                        let img = Image::new();
                        img.set_color(&s.current.get());
                        let (iw, s2) = (Rc::downgrade(&img), s.clone());
                        img.update(Rc::new(move || {
                            if let Some(i) = iw.upgrade() {
                                i.set_color(&s2.current.get());
                            }
                        }));
                        i.stack(vec![Image::new_drawable(Some(Tex::alphaBg())) as _, img as _]).size(200.0);
                    }
                })
                .colspan(2)
                .pad_bottom(5.0);

                t.row();

                t.defaults().pad_bottom(6.0).width(370.0).height(44.0);

                let hue = Image::new_region(&TextureRegion::new_texture(&hue_tex));
                let h_slider = Slider::new(0.0, 360.0, 0.0001, false);
                h_slider.set_value(s.h.get());
                {
                    let s = s.clone();
                    h_slider.moved(Rc::new(move |value| {
                        s.h.set(value);
                        Self::update_color(&s);
                    }));
                }
                *s.h_slider.borrow_mut() = Some(h_slider.clone());
                t.stack(vec![hue as _, h_slider as _]).row();

                let quad = |f: fn(&Rc<State>, f32) -> (f32, f32)| {
                    let s = s.clone();
                    FnElement::new(move |this| {
                        let b = this.base();
                        let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
                        let (first, second) = f(&s, this.parent_alpha());
                        Fill::quad_c(x, y, first, x + width, y, second, x + width, y + height, second, x, y + height, first);
                    })
                };

                let s_slider = Slider::new(0.0, 1.0, 0.0001, false);
                s_slider.set_value(s.s.get());
                {
                    let s = s.clone();
                    s_slider.moved(Rc::new(move |value| {
                        s.s.set(value);
                        Self::update_color(&s);
                    }));
                }
                *s.s_slider.borrow_mut() = Some(s_slider.clone());
                t.stack(vec![
                    quad(|s, pa| {
                        let mut c = s.current.get();
                        c.set_saturation(0.0);
                        c.set_a(pa);
                        let first = c.to_float_bits();
                        let mut c = s.current.get();
                        c.set_saturation(1.0);
                        c.set_a(pa);
                        (first, c.to_float_bits())
                    }) as _,
                    s_slider as _,
                ])
                .row();

                let v_slider = Slider::new(0.0, 1.0, 0.0001, false);
                v_slider.set_value(s.v.get());
                {
                    let s = s.clone();
                    v_slider.moved(Rc::new(move |value| {
                        s.v.set(value);
                        Self::update_color(&s);
                    }));
                }
                *s.v_slider.borrow_mut() = Some(v_slider.clone());
                t.stack(vec![
                    quad(|s, pa| {
                        let mut c = s.current.get();
                        c.set_value(0.0);
                        c.set_a(pa);
                        let first = c.to_float_bits();
                        let mut c2 = Color::default();
                        c2.from_hsv(s.h.get(), s.s.get(), 1.0);
                        c2.set_a(pa);
                        (first, c2.to_float_bits())
                    }) as _,
                    v_slider as _,
                ])
                .row();

                if alpha {
                    let a_slider = Slider::new(0.0, 1.0, 0.0001, false);
                    a_slider.set_value(s.a.get());
                    {
                        let s = s.clone();
                        a_slider.moved(Rc::new(move |value| {
                            s.a.set(value);
                            Self::update_color(&s);
                        }));
                    }
                    *s.a_slider.borrow_mut() = Some(a_slider.clone());
                    t.stack(vec![
                        Image::new_drawable(Some(Tex::alphaBgLine())) as _,
                        quad(|s, pa| {
                            let mut c = s.current.get();
                            c.set_a(0.0);
                            let first = c.to_float_bits();
                            let mut c = s.current.get();
                            c.set_a(pa);
                            (first, c.to_float_bits())
                        }) as _,
                        a_slider as _,
                    ])
                    .row();
                }

                let s2 = s.clone();
                let hex = t
                    .field(
                        Some(&s.current.get().to_string()),
                        Some(Rc::new(move |value: String| {
                            let s = s2.clone();
                            let parsed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Color::value_of(&value)));
                            if let Ok(c) = parsed {
                                s.current.set(c);
                                let values = c.to_hsv();
                                s.h.set(values[0]);
                                s.s.set(values[1]);
                                s.v.set(values[2]);
                                s.a.set(c.a);

                                if let Some(sl) = s.h_slider.borrow().as_ref() {
                                    sl.set_value(s.h.get());
                                }
                                if let Some(sl) = s.s_slider.borrow().as_ref() {
                                    sl.set_value(s.s.get());
                                }
                                if let Some(sl) = s.v_slider.borrow().as_ref() {
                                    sl.set_value(s.v.get());
                                }
                                if let Some(sl) = s.a_slider.borrow().as_ref() {
                                    sl.set_value(s.a.get());
                                }

                                Self::update_color_field(&s, false);
                            }
                        })),
                    )
                    .size_wh(130.0, 40.0)
                    .valid(Rc::new(|text: &str| {
                        // garbage performance but who cares this runs only every key type anyway
                        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Color::value_of(text))).is_ok()
                    }))
                    .get();
                *s.hex_field.borrow_mut() = Some(hex);
            })
            .grow();

        dialog.buttons.clear();
        dialog.add_close_button();
        let (s3, dw) = (s.clone(), Rc::downgrade(&self.dialog));
        dialog.buttons.button_image(
            "@ok",
            Icon::ok(),
            Rc::new(move || {
                let cons = s3.cons.borrow().clone();
                cons(s3.current.get());
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }),
        );
    }

    fn update_color(s: &Rc<State>) {
        Self::update_color_field(s, true);
    }

    fn update_color_field(s: &Rc<State>, update_field: bool) {
        let mut c = s.current.get();
        c.from_hsv(s.h.get(), s.s.get(), s.v.get());
        c.a = s.a.get();
        s.current.set(c);

        if let Some(hex) = s.hex_field.borrow().as_ref() {
            if update_field {
                let mut val = c.to_string();
                if c.a >= 0.9999 {
                    val = val[..6].to_string();
                }
                hex.set_text(Some(&val));
            }
        }
    }
}
