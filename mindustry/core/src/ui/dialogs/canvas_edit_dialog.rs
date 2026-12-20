// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/CanvasEditDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::graphics::texture::Texture;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::bresenham2::Bresenham2;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{ElementExt, FnElement};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::time::Time;

use crate::gen_::{Buildingc, Icon, Tex};
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::blocks::logic::canvas_block::{CanvasBlock, CanvasBuild};

const REFRESH_TIME: f32 = 60.0 * 2.0;

/// The state shared by the dialog, its canvas element and its buttons.
struct State {
    cur_color: Cell<i32>,
    fill: Cell<bool>,
    modified: Cell<bool>,
    grid: Cell<bool>,
    time: Cell<f32>,
    canvas: Rc<dyn Buildingc>,
    block: &'static CanvasBlock,
    size: i32,
    pix: RefCell<Pixmap>,
    texture: Rc<Texture>,
}

impl State {
    /// `draw(int x, int y)`
    fn draw(&self, x: i32, y: i32) {
        let mut pix = self.pix.borrow_mut();
        if pix.in_(x, y) && pix.get(x, y) != self.cur_color.get() {
            pix.set(x, y, self.cur_color.get());
            Pixmaps::draw_pixel(&self.texture, x, y, self.cur_color.get());
            self.modified.set(true);
        }
    }

    /// `save()`
    fn save(&self) {
        if self.modified.get() && self.canvas.is_valid() {
            let bytes = CanvasBuild::of(&*self.canvas).pack_pixmap(&self.pix.borrow());
            self.canvas.configure(Some(crate::io::type_io::JObj::Bytes(bytes)));
            self.modified.set(false);
        }
    }

    /// `findClosest(int color)`
    fn find_closest(&self, mut color: i32) -> i32 {
        let palette = self.block.palette.borrow();
        // blend the new color over the bg color for more accurate selection
        if Color::ai(color) < 255 {
            color = Pixmap::blend(palette[0], color);
        }
        let c1 = Color::from_rgba8888(color);
        let mut nearest_dst = 100.0;
        let mut nearest = 0;
        for (i, p) in palette.iter().enumerate() {
            if *p == color {
                return color;
            }
            let dst = c1.dst(&Color::from_rgba8888(*p));
            if dst < nearest_dst {
                nearest = i;
                nearest_dst = dst;
            }
        }
        palette[nearest]
    }

    /// `exportTo(Fi file)`
    fn export_to(&self, file: &Fi) -> Result<(), String> {
        file.write_png(&self.pix.borrow());
        Ok(())
    }

    /// `importFrom(Fi file)`
    fn import_from(&self, file: &Fi) -> Result<(), String> {
        let mut source = Pixmap::new_file(file);
        let size = self.pix.borrow().width;
        if source.width > size || source.height > size {
            let ratio = source.width.max(source.height) as f32 / size as f32;
            let mut dest = Pixmap::new(size, size);
            dest.draw_full(
                &source,
                0,
                0,
                source.width,
                source.height,
                (size - (source.width as f32 / ratio) as i32) / 2,
                (size - (source.height as f32 / ratio) as i32) / 2,
                (source.width as f32 / ratio) as i32,
                (source.height as f32 / ratio) as i32,
            );
            source.dispose();
            source = dest;
        } else if source.width < size || source.height < size {
            self.pix.borrow_mut().fill(self.block.palette.borrow()[0]);
            let mut dest = Pixmap::new(size, size);
            dest.draw_at(&source, (size - source.width) / 2, (size - source.height) / 2);
            source.dispose();
            source = dest;
        }
        let mut pix = self.pix.borrow_mut();
        let (size_x, size_y) = (source.width.min(pix.width), source.height.min(pix.height));
        for x in 0..size_x {
            for y in 0..size_y {
                let c = source.get_raw(x, y);
                pix.set_raw(x, y, self.find_closest(c));
            }
        }

        self.texture.draw(&pix);
        self.modified.set(true);
        Ok(())
    }
}

/// `CanvasEditDialog`
pub struct CanvasEditDialog {
    pub dialog: Rc<BaseDialog>,
}

impl CanvasEditDialog {
    /// `new CanvasEditDialog(CanvasBuild canvas)`
    pub fn new(canvas: &Rc<dyn Buildingc>) -> Rc<CanvasEditDialog> {
        use arc_core::scene::element::ElementExt as _;
        let dialog = BaseDialog::new("");
        dialog.title_table.remove();
        let block = (canvas.block() as &dyn crate::ctype::content::ContentT).find_class::<CanvasBlock>().expect("ClassCastException: not a CanvasBlock");
        let size = block.canvas_size.get();
        let mut pix = Pixmap::new(size, size);
        block.make_pixmap(&CanvasBuild::of(&**canvas).data.borrow(), &mut pix);
        let texture = Rc::new(Texture::new_pixmap(&pix));
        let s = Rc::new(State {
            cur_color: Cell::new(block.palette.borrow()[0]),
            fill: Cell::new(false),
            modified: Cell::new(false),
            grid: Cell::new(true),
            time: Cell::new(0.0),
            canvas: canvas.clone(),
            block,
            size,
            pix: RefCell::new(pix),
            texture,
        });

        dialog.add_close_button_width(160.0);

        {
            let s = s.clone();
            dialog.buttons.button_image("@import", Icon::image(), Rc::new(move || {
                let s = s.clone();
                FileChooser::open(&["png", "jpeg"]).submit(Rc::new(move |file| {
                    if let Err(e) = s.import_from(&file) {
                        Vars::ui().show_exception("@editor.errorload", &e, "");
                    }
                }));
            }));
        }

        {
            let s = s.clone();
            dialog.buttons.button_image("@export", Icon::export(), Rc::new(move || {
                let s = s.clone();
                FileChooser::export("canvas", "png", Rc::new(move |file| s.export_to(file)));
            }));
        }

        {
            let s = s.clone();
            dialog.hidden(Rc::new(move || {
                s.save();

                s.texture.dispose();
                s.pix.borrow_mut().dispose();
            }));
        }

        {
            let dw = Rc::downgrade(&dialog);
            dialog.resized(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }));
        }

        // update at an interval so that people can see what is being drawn
        {
            let (s, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog.update(Rc::new(move || {
                if !s.canvas.is_valid() {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                }

                s.time.set(s.time.get() + Time::get().delta);

                if s.time.get() >= REFRESH_TIME {
                    s.save();
                    s.time.set(0.0);
                }
            }));
        }

        {
            let s = s.clone();
            dialog.cont.table_background_cons(Some(Tex::pane()), move |body| {
                let view = Self::canvas_element(&s);
                let dim = if Vars::mobile() && !Core::graphics().is_portrait() {
                    290.0f32.min(Core::graphics().get_height() as f32 / Scl::scl(1.0) - 75.0 / Scl::scl(1.0))
                } else {
                    480.0
                };
                body.add(view).size(dim);
            })
            .colspan(3);
        }

        dialog.cont.row();

        {
            let s = s.clone();
            dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
                let s2 = s.clone();
                t.button_icon_style_size(Some(Icon::grid()), Styles::clear_none_togglei(), 0.0, Rc::new(move || s2.grid.set(!s2.grid.get()))).checked(s.grid.get()).size(44.0);
            });
        }

        {
            let s = s.clone();
            dialog.cont.table_background_cons(Some(Tex::button()), move |p| {
                let palette = s.block.palette.borrow().clone();
                for (i, color) in palette.iter().copied().enumerate() {
                    if i % 8 == 0 {
                        p.row();
                    }

                    let s2 = s.clone();
                    let s3 = s.clone();
                    let button = p
                        .button_icon_style_size(Some(Tex::whiteui()), Styles::square_togglei(), 30.0, Rc::new(move || s2.cur_color.set(color)))
                        .size(44.0)
                        .checked_by(move |_| s3.cur_color.get() == color)
                        .get();
                    let mut style = (*button.get_style()).clone();
                    style.image_up_color = Some(Color::from_rgba8888(color));
                    button.set_style(Rc::new(style));
                }
            });
        }

        {
            let s = s.clone();
            dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
                let s2 = s.clone();
                t.button_icon_style_size(Some(Icon::fill()), Styles::clear_none_togglei(), 0.0, Rc::new(move || s2.fill.set(!s2.fill.get()))).size(44.0);
            });
        }

        dialog.buttons.defaults().size_wh(150.0, 64.0);

        Rc::new(CanvasEditDialog { dialog })
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// The anonymous `Element` of the constructor: the drawing area.
    fn canvas_element(s: &Rc<State>) -> Rc<FnElement> {
        let s2 = s.clone();
        let view = FnElement::new(move |this| {
            let s = &s2;
            let (x, y, width, height) = (this.base().x.get(), this.base().y.get(), this.get_width(), this.get_height());
            let size = s.size;
            let region = TextureRegion::new_texture(&s.texture);
            Draw::alpha(this.base().parent_alpha.get());
            Draw::rect_wh(&region, x + width / 2.0, y + height / 2.0, width, height);

            // draw grid
            if s.grid.get() {
                let xspace = width / size as f32;
                let yspace = height / size as f32;
                let sw = 1.0;

                let minspace = 10.0f32;

                let jumpx = (minspace.max(xspace) / xspace) as i32;
                let jumpy = (minspace.max(yspace) / yspace) as i32;

                let mut gx = 0;
                while gx <= size {
                    Fill::crect((x + xspace * gx as f32 - sw) as i32 as f32, y - sw, 2.0, height + if gx == size { 1.0 } else { 0.0 });
                    gx += jumpx;
                }

                let mut gy = 0;
                while gy <= size {
                    Fill::crect(x - sw, (y + gy as f32 * yspace - sw) as i32 as f32, width, 2.0);
                    gy += jumpy;
                }
            }

            if !Vars::mobile() {
                let mut sv: Vec2 = Core::input().mouse();
                this.screen_to_local_coordinates(&mut sv);
                if sv.x >= 0.0 && sv.y >= 0.0 && sv.x < width && sv.y < height {
                    let sx = Mathf::round_step(sv.x, width / size as f32);
                    let sy = Mathf::round_step(sv.y, height / size as f32);

                    Lines::stroke(Scl::scl(6.0));
                    Draw::color_c(&Pal::accent);
                    Lines::rect_space(sx + x, sy + y, width / size as f32, height / size as f32, Lines::get_stroke() - 1.0);

                    Draw::reset();
                }
            }
        });
        view.set_touchable(arc_core::scene::event::touchable::Touchable::enabled);
        view.add_listener(Rc::new(Listener { s: s.clone(), view: Rc::downgrade(&view), last_x: Cell::new(0), last_y: Cell::new(0) }));
        view
    }
}

struct Listener {
    s: Rc<State>,
    view: std::rc::Weak<FnElement>,
    last_x: Cell<i32>,
    last_y: Cell<i32>,
}

impl Listener {
    fn convert_x(&self, ex: f32) -> i32 {
        let w = self.view.upgrade().map_or(1.0, |v| v.get_width());
        (ex / (w / self.s.size as f32)) as i32
    }

    fn convert_y(&self, ey: f32) -> i32 {
        let h = self.view.upgrade().map_or(1.0, |v| v.get_height());
        self.s.pix.borrow().height - 1 - (ey / (h / self.s.size as f32)) as i32
    }
}

impl InputListener for Listener {
    fn touch_down(&self, _event: &InputEvent, ex: f32, ey: f32, _pointer: i32, button: KeyCode) -> bool {
        let s = &self.s;
        let (cx, cy) = (self.convert_x(ex), self.convert_y(ey));

        if button == KeyCode::mouseLeft {
            if s.fill.get() {
                if !s.pix.borrow().in_(cx, cy) {
                    return false;
                }
                let src = s.cur_color.get();
                let dst = s.pix.borrow().get(cx, cy);
                if src != dst {
                    let mut stack: Vec<(i32, i32)> = vec![(cx, cy)];
                    while let Some((x, y)) = stack.pop() {
                        s.draw(x, y);
                        for i in 0..4 {
                            let (nx, ny) = (x + Geometry::d4x(i), y + Geometry::d4y(i));
                            let pix = s.pix.borrow();
                            if nx >= 0 && ny >= 0 && nx < pix.width && ny < pix.height && pix.get_raw(nx, ny) == dst {
                                stack.push((nx, ny));
                            }
                        }
                    }
                }

                return false;
            } else {
                s.draw(cx, cy);
                self.last_x.set(cx);
                self.last_y.set(cy);
            }
        } else if button == KeyCode::mouseMiddle {
            let c = s.pix.borrow().get(cx, cy);
            s.cur_color.set(c);
            return false;
        }
        true
    }

    fn touch_dragged(&self, _event: &InputEvent, ex: f32, ey: f32, _pointer: i32) {
        if self.s.fill.get() {
            return;
        }
        let (cx, cy) = (self.convert_x(ex), self.convert_y(ey));
        Bresenham2::line_each(self.last_x.get(), self.last_y.get(), cx, cy, |x, y| self.s.draw(x, y));
        self.last_x.set(cx);
        self.last_y.set(cy);
    }
}
