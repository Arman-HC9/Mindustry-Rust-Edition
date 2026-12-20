// port of: Mindustry-160.8/core/src/mindustry/editor/MapView.java

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::scissor_stack::ScissorStack;
use arc_core::input::gesture_detector::{GestureDetector, GestureListener};
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::bresenham2::Bresenham2;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, BaseElement, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::util::time::Time;

use crate::editor::editor_tool::EditorTool;
use crate::editor::map_editor::MapEditor;
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::ui::grid_image::GridImage;
use crate::vars::Vars;

/// `MapView`
pub struct MapView {
    pub element: BaseElement,
    tool: Cell<EditorTool>,
    offsetx: Cell<f32>,
    offsety: Cell<f32>,
    zoom: Cell<f32>,
    grid: Cell<bool>,
    image: Rc<GridImage>,
    brush_polygons: Vec<Vec<Vec2>>,

    drawing: Cell<bool>,
    lastx: Cell<i32>,
    lasty: Cell<i32>,
    startx: Cell<i32>,
    starty: Cell<i32>,
    mousex: Cell<f32>,
    mousey: Cell<f32>,
    last_tool: Cell<Option<EditorTool>>,
}

impl MapView {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.editor.MapView", draw: Self::draw_view, act: Self::act_view, ..BaseElement::VT };

    /// `new MapView()`
    pub fn new() -> Rc<MapView> {
        let brush_polygons = MapEditor::brushSizes
            .iter()
            .map(|&size| {
                let m = size % 1.0;
                Geometry::pixel_circle_with(size, move |index, x, y| Mathf::dst(x as f32, y as f32, index - m, index - m) <= size - 0.5)
            })
            .collect();

        let this = new_element(MapView {
            element: BaseElement::new(),
            tool: Cell::new(EditorTool::zoom),
            offsetx: Cell::new(0.0),
            offsety: Cell::new(0.0),
            zoom: Cell::new(1.0),
            grid: Cell::new(false),
            image: GridImage::new(0, 0),
            brush_polygons,
            drawing: Cell::new(false),
            lastx: Cell::new(0),
            lasty: Cell::new(0),
            startx: Cell::new(0),
            starty: Cell::new(0),
            mousex: Cell::new(0.0),
            mousey: Cell::new(0.0),
            last_tool: Cell::new(None),
        });

        let weak = Rc::downgrade(&this);
        let gestures: Rc<RefCell<dyn GestureListener>> = Rc::new(RefCell::new(Gestures { view: weak.clone() }));
        let detector = Rc::new(RefCell::new(GestureDetector::new_square(20.0, 0.5, 2.0, 0.15, gestures)));
        Core::input().base().input_multiplexer.borrow_mut().add_processor_at(0, detector);
        this.set_touchable(Touchable::enabled);

        this.add_listener(Rc::new(Listener { view: weak, first_touch: Cell::new(Point2::default()) }));

        this
    }

    /// `getTool()`
    pub fn get_tool(&self) -> EditorTool {
        self.tool.get()
    }

    /// `setTool(EditorTool tool)`
    pub fn set_tool(&self, tool: EditorTool) {
        self.tool.set(tool);
    }

    /// `isGrid()`
    pub fn is_grid(&self) -> bool {
        self.grid.get()
    }

    /// `setGrid(boolean grid)`
    pub fn set_grid(&self, grid: bool) {
        self.grid.set(grid);
    }

    /// `center()`
    pub fn center(&self) {
        self.offsetx.set(0.0);
        self.offsety.set(0.0);
    }

    fn act_view(this: &dyn Element, delta: f32) {
        BaseElement::act(this, delta);
        let s = this.find_class::<MapView>().expect("MapView");
        let scene = Core::scene();

        if scene.get_keyboard_focus().is_none() || (!scene.has_field() && !Core::input().key_down(KeyCode::controlLeft)) {
            let ax = Core::input().axis_bind(&Binding::move_x());
            let ay = Core::input().axis_bind(&Binding::move_y());
            s.offsetx.set(s.offsetx.get() - ax * 15.0 * Time::get().delta / s.zoom.get());
            s.offsety.set(s.offsety.get() - ay * 15.0 * Time::get().delta / s.zoom.get());
        }

        if Core::input().key_tap(KeyCode::shiftLeft) || Core::input().key_tap(KeyCode::altLeft) {
            s.last_tool.set(Some(s.tool.get()));
            s.tool.set(EditorTool::pick);
        }

        if (Core::input().key_release(KeyCode::shiftLeft) || Core::input().key_release(KeyCode::altLeft)) && s.last_tool.get().is_some() {
            s.tool.set(s.last_tool.get().unwrap());
            s.last_tool.set(None);
        }

        if !scene.get_scroll_focus().is_some_and(|f| arc_core::scene::element::same(&*f, this)) {
            return;
        }

        if !Vars::ui().console_shown() {
            s.zoom.set(s.zoom.get() + Core::input().axis_bind(&Binding::zoom()) / 10.0 * s.zoom.get());
        }
        s.clamp_zoom();
    }

    fn clamp_zoom(&self) {
        self.zoom.set(Mathf::clamp(self.zoom.get(), 0.2, 20.0));
    }

    /// `project(float x, float y)`
    pub fn project(&self, x: f32, y: f32) -> Point2 {
        let editor = Vars::editor();
        let ratio = 1.0 / (editor.width() as f32 / editor.height() as f32);
        let (width, height) = (self.get_width(), self.get_height());
        let size = width.min(height);
        let zoom = self.zoom.get();
        let sclwidth = size * zoom;
        let sclheight = size * zoom * ratio;
        let x = (x - width / 2.0 + sclwidth / 2.0 - self.offsetx.get() * zoom) / sclwidth * editor.width() as f32;
        let y = (y - height / 2.0 + sclheight / 2.0 - self.offsety.get() * zoom) / sclheight * editor.height() as f32;

        let mut p = Point2::default();
        if editor.draw_block.get().size.get() % 2 == 0 && self.tool.get() != EditorTool::eraser {
            p.set((x - 0.5) as i32, (y - 0.5) as i32);
        } else {
            p.set(x as i32, y as i32);
        }
        p
    }

    fn unproject(&self, x: i32, y: i32) -> Vec2 {
        let editor = Vars::editor();
        let ratio = 1.0 / (editor.width() as f32 / editor.height() as f32);
        let (width, height) = (self.get_width(), self.get_height());
        let size = width.min(height);
        let zoom = self.zoom.get();
        let sclwidth = size * zoom;
        let sclheight = size * zoom * ratio;
        let px = (x as f32 / editor.width() as f32) * sclwidth + self.offsetx.get() * zoom - sclwidth / 2.0 + width / 2.0;
        let py = (y as f32 / editor.height() as f32) * sclheight + self.offsety.get() * zoom - sclheight / 2.0 + height / 2.0;
        Vec2::new(px, py)
    }

    fn draw_view(this: &dyn Element) {
        let s = this.find_class::<MapView>().expect("MapView");
        let editor = Vars::editor();
        // can cause NaN
        if editor.width() == 0 || editor.height() == 0 {
            return;
        }

        let (width, height) = (this.get_width(), this.get_height());
        let (x, y) = (this.base().x.get(), this.base().y.get());
        let tool = s.tool.get();
        let zoom = s.zoom.get();
        let ratio = 1.0 / (editor.width() as f32 / editor.height() as f32);
        let size = width.min(height);
        let sclwidth = size * zoom;
        let sclheight = size * zoom * ratio;
        let centerx = x + width / 2.0 + s.offsetx.get() * zoom;
        let centery = y + height / 2.0 + s.offsety.get() * zoom;
        let scene = Core::scene();

        s.image.set_image_size(editor.width(), editor.height());

        let mut rect = Rect::new(x + scene.margin_left.get(), y + scene.margin_bottom.get(), width, height);
        if !ScissorStack::push(&mut rect) {
            return;
        }

        Draw::color_c(&Pal::remove);
        Lines::stroke(2.0);
        Lines::rect(centerx - sclwidth / 2.0 - 1.0, centery - sclheight / 2.0 - 1.0, sclwidth + 2.0, sclheight + 2.0);
        editor.renderer.draw(centerx - sclwidth / 2.0 + scene.margin_left.get(), centery - sclheight / 2.0 + scene.margin_bottom.get(), sclwidth, sclheight);
        Draw::reset();

        if s.grid.get() {
            Draw::color_c(&Color::gray);
            s.image.set_bounds(centerx - sclwidth / 2.0, centery - sclheight / 2.0, sclwidth, sclheight);
            s.image.draw();

            Lines::stroke(2.0);
            Draw::color_c(&Pal::bulletYellowBack);
            Lines::line(centerx - sclwidth / 2.0, centery - sclheight / 4.0, centerx + sclwidth / 2.0, centery - sclheight / 4.0);
            Lines::line(centerx - sclwidth / 4.0, centery - sclheight / 2.0, centerx - sclwidth / 4.0, centery + sclheight / 2.0);
            Lines::line(centerx - sclwidth / 2.0, centery + sclheight / 4.0, centerx + sclwidth / 2.0, centery + sclheight / 4.0);
            Lines::line(centerx + sclwidth / 4.0, centery - sclheight / 2.0, centerx + sclwidth / 4.0, centery + sclheight / 2.0);

            Lines::stroke(3.0);
            Draw::color_c(&Pal::accent);
            Lines::line(centerx - sclwidth / 2.0, centery, centerx + sclwidth / 2.0, centery);
            Lines::line(centerx, centery - sclheight / 2.0, centerx, centery + sclheight / 2.0);

            Draw::reset();
        }

        let mut index = 0;
        for (i, b) in MapEditor::brushSizes.iter().enumerate() {
            if editor.brush_size.get() == *b {
                index = i;
                break;
            }
        }

        let scaling = zoom * width.min(height) / editor.width() as f32;

        Draw::color_c(&Pal::accent);
        Lines::stroke(Scl::scl(2.0));

        let draw_block = editor.draw_block.get();
        if (!draw_block.is_multiblock() || tool == EditorTool::eraser) && tool != EditorTool::fill {
            if tool == EditorTool::line && s.drawing.get() {
                let mut v1 = s.unproject(s.startx.get(), s.starty.get());
                v1.add_xy(x, y);
                let mut v2 = s.unproject(s.lastx.get(), s.lasty.get());
                v2.add_xy(x, y);

                Lines::poly_vertices(&s.brush_polygons[index], v1.x, v1.y, scaling);
                Lines::poly_vertices(&s.brush_polygons[index], v2.x, v2.y, scaling);
            }

            if (tool.edit() || (tool == EditorTool::line && !s.drawing.get())) && (!Vars::mobile() || s.drawing.get()) {
                let p = s.project(s.mousex.get(), s.mousey.get());
                let mut v = s.unproject(p.x, p.y);
                v.add_xy(x, y);

                // pencil square outline
                if tool == EditorTool::pencil && tool.mode() == 1 {
                    Lines::square(v.x + scaling / 2.0, v.y + scaling / 2.0, scaling * ((if editor.brush_size.get() == 1.5 { 1.0 } else { editor.brush_size.get() }) + 0.5));
                } else {
                    Lines::poly_vertices(&s.brush_polygons[index], v.x, v.y, scaling);
                }
            }
        } else if (tool.edit() || tool == EditorTool::line) && (!Vars::mobile() || s.drawing.get()) {
            let p = s.project(s.mousex.get(), s.mousey.get());
            let mut v = s.unproject(p.x, p.y);
            v.add_xy(x, y);
            let offset = if draw_block.size.get() % 2 == 0 { scaling / 2.0 } else { 0.0 };
            Lines::square(v.x + scaling / 2.0 + offset, v.y + scaling / 2.0 + offset, scaling * draw_block.size.get() as f32 / 2.0);
        }

        Draw::color_c(&Pal::accent);
        Lines::stroke(Scl::scl(3.0));
        Lines::rect(x, y, width, height);
        Draw::reset();

        ScissorStack::pop();
    }

    /// `active()`
    fn active(&self) -> bool {
        let scene = Core::scene();
        let Some(ui_editor) = Vars::ui().editor.borrow().clone() else { return false };
        let focus_ok = scene.get_keyboard_focus().is_some_and(|f| f.is_descendant_of(&*ui_editor.dialog.dialog.self_ref()));
        focus_ok
            && ui_editor.is_shown()
            && self.tool.get() == EditorTool::zoom
            && scene.get_hover_element().is_some_and(|h| arc_core::scene::element::same(&*h, self.as_dyn()))
    }
}

arc_core::impl_element!(MapView, element, MapView::VT);

/// `new InputListener(){ ... }`
struct Listener {
    view: Weak<MapView>,
    first_touch: Cell<Point2>,
}

impl InputListener for Listener {
    fn mouse_moved(&self, _event: &InputEvent, x: f32, y: f32) -> bool {
        if let Some(v) = self.view.upgrade() {
            v.mousex.set(x);
            v.mousey.set(y);
            v.request_scroll();
        }
        false
    }

    fn enter(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _from: Option<&ElementRef>) {
        if let Some(v) = self.view.upgrade() {
            v.request_scroll();
        }
    }

    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, pointer: i32, button: KeyCode) -> bool {
        let Some(v) = self.view.upgrade() else { return false };
        if pointer != 0 {
            return false;
        }

        if !Vars::mobile() && button != KeyCode::mouseLeft && button != KeyCode::mouseMiddle && button != KeyCode::mouseRight {
            return true;
        }

        if button == KeyCode::mouseRight {
            v.last_tool.set(Some(v.tool.get()));
            v.tool.set(EditorTool::eraser);
        }

        if button == KeyCode::mouseMiddle {
            v.last_tool.set(Some(v.tool.get()));
            v.tool.set(EditorTool::zoom);
        }

        v.mousex.set(x);
        v.mousey.set(y);

        let p = v.project(x, y);
        v.lastx.set(p.x);
        v.lasty.set(p.y);
        v.startx.set(p.x);
        v.starty.set(p.y);
        v.tool.get().touched(p.x, p.y);
        self.first_touch.set(p);

        if v.tool.get().edit() {
            if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                e.reset_saved();
            }
        }

        v.drawing.set(true);
        true
    }

    fn touch_up(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, button: KeyCode) {
        let Some(v) = self.view.upgrade() else { return };
        if !Vars::mobile() && button != KeyCode::mouseLeft && button != KeyCode::mouseMiddle && button != KeyCode::mouseRight {
            return;
        }

        v.drawing.set(false);

        let p = v.project(x, y);

        if v.tool.get() == EditorTool::line {
            if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                e.reset_saved();
            }
            v.tool.get().touched_line(v.startx.get(), v.starty.get(), p.x, p.y);
        }

        Vars::editor().flush_op();

        if (button == KeyCode::mouseMiddle || button == KeyCode::mouseRight) && v.last_tool.get().is_some() {
            v.tool.set(v.last_tool.get().unwrap());
            v.last_tool.set(None);
        }
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        let Some(v) = self.view.upgrade() else { return };
        v.mousex.set(x);
        v.mousey.set(y);

        let p = v.project(x, y);

        if v.drawing.get() && v.tool.get().draggable() && !(p.x == v.lastx.get() && p.y == v.lasty.get()) {
            if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                e.reset_saved();
            }
            let tool = v.tool.get();
            Bresenham2::line_each(v.lastx.get(), v.lasty.get(), p.x, p.y, |cx, cy| tool.touched(cx, cy));
        }

        let ft = self.first_touch.get();
        if v.tool.get() == EditorTool::line && v.tool.get().mode() == 1 {
            if (p.x - ft.x).abs() > (p.y - ft.y).abs() {
                v.lastx.set(p.x);
                v.lasty.set(ft.y);
            } else {
                v.lastx.set(ft.x);
                v.lasty.set(p.y);
            }
        } else {
            v.lastx.set(p.x);
            v.lasty.set(p.y);
        }
    }
}

/// `MapView implements GestureListener`
struct Gestures {
    view: Weak<MapView>,
}

impl GestureListener for Gestures {
    fn pan(&mut self, _x: f32, _y: f32, delta_x: f32, delta_y: f32) -> bool {
        let Some(v) = self.view.upgrade() else { return false };
        if !v.active() {
            return false;
        }
        v.offsetx.set(v.offsetx.get() + delta_x / v.zoom.get());
        v.offsety.set(v.offsety.get() + delta_y / v.zoom.get());
        false
    }

    fn zoom(&mut self, initial_distance: f32, distance: f32) -> bool {
        let Some(v) = self.view.upgrade() else { return false };
        if !v.active() {
            return false;
        }
        let nzoom = distance - initial_distance;
        v.zoom.set(v.zoom.get() + nzoom / 10000.0 / Scl::scl(1.0) * v.zoom.get());
        v.clamp_zoom();
        false
    }

    fn pinch(&mut self, _initial_pointer1: &Vec2, _initial_pointer2: &Vec2, _pointer1: &Vec2, _pointer2: &Vec2) -> bool {
        false
    }

    fn pinch_stop(&mut self) {}
}
