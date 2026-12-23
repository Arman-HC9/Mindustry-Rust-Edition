//! A text description of the scene graph (no Java equivalent): one line per element with its place, its size and every visible property.
//! The screens of the port are compared with those of the original game with it: `oracle/uicheck/UiTour.java` writes the same lines for the Java
//! scene, `tools/ui-compare.sh` runs both. Also the recorder of the actions that leave the game (links, clipboard, exit) during such a tour.

use std::fmt::Write;
use std::rc::Rc;
use std::sync::Mutex;

use crate::graphics::color::Color;
use crate::graphics::g2d::font::Font;
use crate::scene::element::{Element, ElementExt, ElementRef};
use crate::scene::event::touchable::Touchable;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::ui::button::Button;
use crate::scene::ui::check_box::CheckBox;
use crate::scene::ui::dialog::Dialog;
use crate::scene::ui::image::Image;
use crate::scene::ui::image_button::ImageButton;
use crate::scene::ui::label::Label;
use crate::scene::ui::layout::cell::CellData;
use crate::scene::ui::layout::collapser::Collapser;
use crate::scene::ui::layout::table::Table;
use crate::scene::ui::progress_bar::ProgressBar;
use crate::scene::ui::scroll_pane::ScrollPane;
use crate::scene::ui::text_button::TextButton;
use crate::scene::ui::text_field::TextField;
use crate::scene::ui::tooltip::Tooltip;
use crate::util::align::Align;

struct Recorder {
    events: Vec<String>,
    clipboard: Option<String>,
    chosen_file: Option<String>,
}

static RECORDER: Mutex<Option<Recorder>> = Mutex::new(None);

/// Starts the recording: links, folders, file choosers, the clipboard and `exit` no longer reach the system.
pub fn start_recording() {
    *RECORDER.lock().unwrap() = Some(Recorder { events: Vec::new(), clipboard: None, chosen_file: None });
}

/// Ends the recording (the next `exit` is real).
pub fn stop_recording() {
    *RECORDER.lock().unwrap() = None;
}

/// Records an action; `true` when a tour is running: the caller must not do the real action.
pub fn record(event: impl FnOnce() -> String) -> bool {
    match RECORDER.lock().unwrap().as_mut() {
        Some(r) => {
            r.events.push(event());
            true
        }
        None => false,
    }
}

/// The actions recorded since the last call.
pub fn take_events() -> Vec<String> {
    RECORDER.lock().unwrap().as_mut().map(|r| std::mem::take(&mut r.events)).unwrap_or_default()
}

/// The clipboard of the tour (`None` when no tour is running).
pub fn clipboard() -> Option<Option<String>> {
    RECORDER.lock().unwrap().as_ref().map(|r| r.clipboard.clone())
}

pub fn set_clipboard(text: Option<String>) {
    if let Some(r) = RECORDER.lock().unwrap().as_mut() {
        r.clipboard = text;
    }
}

/// The file that the next file chooser of the tour returns.
pub fn set_chosen_file(path: Option<String>) {
    if let Some(r) = RECORDER.lock().unwrap().as_mut() {
        r.chosen_file = path;
    }
}

pub fn take_chosen_file() -> Option<String> {
    RECORDER.lock().unwrap().as_mut().and_then(|r| r.chosen_file.take())
}

thread_local! {
    static INPUT: std::cell::RefCell<Vec<Vec<i32>>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A simulated event of the mouse or of the keyboard for the next frame, as SDL sends it (`SdlInput::handle_input`); a key can be `-1 - <ordinal of the KeyCode>`.
pub fn push_input(event: Vec<i32>) {
    INPUT.with(|i| i.borrow_mut().push(event));
}

/// The simulated events since the last call.
pub fn take_inputs() -> Vec<Vec<i32>> {
    INPUT.with(|i| std::mem::take(&mut *i.borrow_mut()))
}

thread_local! {
    static TRACE_RANDOM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Records the place of every number drawn from `Mathf.rand` (debug builds only), to find where the port draws more or fewer of them.
pub fn set_trace_random(on: bool) {
    TRACE_RANDOM.set(on);
}

/// Called by `Rand::next_long`.
#[cfg(debug_assertions)]
pub(crate) fn trace_random(rand: &crate::math::rand::Rand) {
    if !TRACE_RANDOM.get() || !std::ptr::eq(rand, crate::math::mathf::Mathf::rand()) {
        return;
    }
    let trace = std::backtrace::Backtrace::force_capture().to_string();
    let lines: Vec<&str> = trace.lines().map(str::trim).collect();
    let mut frames = Vec::new();
    for w in lines.windows(2) {
        let Some(at) = w[1].strip_prefix("at ") else { continue };
        if ["src/math/", "/rustc/", "/library/", "scene_dump.rs", "backtrace"].iter().any(|s| at.contains(s)) {
            continue;
        }
        let place = at.rsplit('/').next().unwrap_or(at);
        frames.push(format!("{} {}", w[0].split(": ").nth(1).unwrap_or("").rsplit("::").next().unwrap_or(""), place.rsplit_once(':').map_or(place, |p| p.0)));
        if frames.len() == 3 {
            break;
        }
    }
    let frames = frames.join(" < ");
    record(|| format!("random {frames}"));
}

const UNSET: f32 = f32::NEG_INFINITY;

pub fn num(f: f32) -> String {
    if !f.is_finite() {
        return if f.is_nan() { "NaN".into() } else if f > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    // (Math.round: half up)
    let r = (f as f64 * 10.0 + 0.5).floor() as i64;
    format!("{}{}.{}", if r < 0 { "-" } else { "" }, r.abs() / 10, r.abs() % 10)
}

pub fn num3(f: f32) -> String {
    if !f.is_finite() {
        return num(f);
    }
    let r = (f as f64 * 1000.0 + 0.5).floor() as i64;
    format!("{}{}.{:03}", if r < 0 { "-" } else { "" }, r.abs() / 1000, r.abs() % 1000)
}

fn unset(f: f32) -> String {
    if f == UNSET { "-".into() } else { num(f) }
}

pub fn color(c: &Color) -> String {
    let mut s = String::new();
    c.to_string_into(&mut s);
    s
}

fn color_opt(c: &Option<Color>) -> String {
    c.as_ref().map_or("null".into(), color)
}

pub fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r"))
}

/// The simple name of the class of an element, of its superclass for an anonymous class.
pub fn class_name(e: &dyn Element) -> String {
    let name = e.vt().class_name;
    let last = name.rsplit(['.', '$']).next().unwrap_or(name);
    if last.chars().all(|c| c.is_ascii_digit()) {
        return e.super_().map_or("Element".into(), class_name);
    }
    last.to_string()
}

/// Writes elements; the names of the fonts and of the drawables without a name come from the caller.
pub struct SceneDump<'a> {
    pub out: String,
    pub font_name: &'a dyn Fn(&Rc<Font>) -> Option<String>,
    pub drawable_name: &'a dyn Fn(&DrawableRef) -> Option<String>,
    /// the properties of the elements that this crate does not know
    pub extra: &'a dyn Fn(&ElementRef) -> Option<(&'static str, String)>,
}

impl SceneDump<'_> {
    fn font(&self, f: &Option<Rc<Font>>) -> String {
        match f {
            None => "null".into(),
            Some(f) => (self.font_name)(f).unwrap_or_else(|| "font".into()),
        }
    }

    /// The name of a drawable and its tint.
    pub fn drawable(&self, d: &Option<DrawableRef>) -> String {
        let Some(d) = d else { return "null".into() };
        if let Some(n) = (self.drawable_name)(d) {
            return n;
        }
        let mut tint = String::new();
        if let Some(t) = d.as_texture_region_drawable() {
            let c = *t.tint.borrow();
            if c.rgba8888() != -1 {
                tint = format!("~{}", color(&c));
            }
        }
        if let Some(p) = d.as_nine_patch_drawable().and_then(|n| n.get_patch()) {
            let c = *p.borrow_mut().get_color();
            if c.rgba8888() != -1 {
                tint = format!("~{}", color(&c));
            }
        }
        if let Some(n) = d.base().get_name() {
            return n + &tint;
        }
        if let Some(t) = d.as_texture_region_drawable() {
            return match t.get_region() {
                None => "region(null)".into(),
                Some(r) => match &r.atlas {
                    Some(a) => format!("{}{tint}", a.name),
                    None => format!("region({}x{}){tint}", r.width, r.height),
                },
            };
        }
        d.class_name().rsplit(['.', '$']).next().unwrap_or("").to_string() + &tint
    }

    fn kv(&mut self, key: &str, value: &str) {
        self.out.push('\t');
        self.out.push_str(key);
        if !value.is_empty() {
            self.out.push('=');
            self.out.push_str(value);
        }
    }

    fn cell(&mut self, c: &CellData) {
        let mut b = format!("{},{}", c.column.get(), c.row.get());
        if c.min_width.get() != UNSET || c.min_height.get() != UNSET {
            let _ = write!(b, " min={},{}", unset(c.min_width.get()), unset(c.min_height.get()));
        }
        if c.max_width.get() != UNSET || c.max_height.get() != UNSET {
            let _ = write!(b, " max={},{}", unset(c.max_width.get()), unset(c.max_height.get()));
        }
        let (pt, pl, pb, pr) = (c.pad_top.get(), c.pad_left.get(), c.pad_bottom.get(), c.pad_right.get());
        if pt != 0.0 || pl != 0.0 || pb != 0.0 || pr != 0.0 {
            let _ = write!(b, " pad={},{},{},{}", num(pt), num(pl), num(pb), num(pr));
        }
        if c.fill_x.get() != 0.0 || c.fill_y.get() != 0.0 {
            let _ = write!(b, " fill={},{}", num(c.fill_x.get()), num(c.fill_y.get()));
        }
        if c.expand_x.get() != 0 || c.expand_y.get() != 0 {
            let _ = write!(b, " expand={},{}", c.expand_x.get(), c.expand_y.get());
        }
        if c.align.get() != 0 && c.align.get() != Align::center {
            let _ = write!(b, " align={}", c.align.get());
        }
        if c.colspan.get() != 1 {
            let _ = write!(b, " colspan={}", c.colspan.get());
        }
        if c.uniform_x.get() || c.uniform_y.get() {
            let _ = write!(b, " uniform={},{}", c.uniform_x.get(), c.uniform_y.get());
        }
        if c.end_row.get() {
            b.push_str(" endRow");
        }
        self.kv("cell", &b);
    }

    /// Writes an element and, if it is visible, its children.
    pub fn element(&mut self, e: &ElementRef, depth: usize, table: Option<&Table>, prefix: &str) {
        let b = e.base();
        self.out.push_str(&" ".repeat(depth));
        self.out.push_str(prefix);
        self.out.push_str(&class_name(&**e));
        self.kv("pos", &format!("{},{}", num(b.x.get()), num(b.y.get())));
        self.kv("size", &format!("{},{}", num(e.get_width()), num(e.get_height())));
        let name = b.name.borrow().clone();
        if let Some(n) = name {
            self.kv("name", &n);
        }
        if b.touchable.get() != Touchable::enabled {
            self.kv("touch", b.touchable.get().name());
        }
        if b.color.get().rgba8888() != -1 {
            self.kv("color", &color(&b.color.get()));
        }
        if b.scale_x.get() != 1.0 || b.scale_y.get() != 1.0 {
            self.kv("scale", &format!("{},{}", num(b.scale_x.get()), num(b.scale_y.get())));
        }
        if b.rotation.get() != 0.0 {
            self.kv("rotation", &num(b.rotation.get()));
        }
        let t = b.translation.get();
        if t.x != 0.0 || t.y != 0.0 {
            self.kv("translation", &format!("{},{}", num(t.x), num(t.y)));
        }
        if b.fill_parent.get() {
            self.kv("fillParent", "");
        }
        if !b.cullable.get() {
            self.kv("notCullable", "");
        }
        if b.visibility.borrow().is_some() {
            self.kv("visibility", "");
        }
        if b.touchablility.borrow().is_some() {
            self.kv("touchability", "");
        }
        if b.update.borrow().is_some() {
            self.kv("update", "");
        }
        let (listeners, captures) = (b.listeners.borrow().size(), b.capture_listeners.borrow().size());
        if listeners != 0 {
            self.kv("listeners", &listeners.to_string());
        }
        if captures != 0 {
            self.kv("captures", &captures.to_string());
        }
        if b.user_object.borrow().is_some() {
            self.kv("userObject", "");
        }

        if let Some(l) = e.find_class::<Label>() {
            self.kv("text", &quoted(&l.get_text()));
            if l.label_align.get() != Align::left || l.line_align.get() != Align::left {
                self.kv("align", &format!("{},{}", l.label_align.get(), l.line_align.get()));
            }
            if l.wrap.get() {
                self.kv("wrap", "");
            }
            let ellipsis = l.ellipsis.borrow().as_ref().map(|s| String::from_utf16_lossy(s));
            if let Some(s) = ellipsis {
                self.kv("ellipsis", &s);
            }
            if l.font_scale_x.get() != 1.0 || l.font_scale_y.get() != 1.0 {
                self.kv("fontScale", &format!("{},{}", num3(l.font_scale_x.get()), num3(l.font_scale_y.get())));
            }
            if let Some(s) = l.get_style() {
                self.kv("font", &self.font(&s.font));
                if let Some(c) = &s.font_color {
                    self.kv("fontColor", &color(c));
                }
                if s.background.is_some() {
                    self.kv("background", &self.drawable(&s.background));
                }
            }
        }
        if let Some(im) = e.find_class::<Image>() {
            self.kv("image", &self.drawable(&im.get_drawable()));
            self.kv("scaling", im.get_scaling().name());
            if im.align.get() != Align::center {
                self.kv("align", &im.align.get().to_string());
            }
        }
        if let Some(t) = e.find_class::<Table>() {
            if e.find_class::<Button>().is_none() && t.get_background().is_some() {
                self.kv("background", &self.drawable(&t.get_background()));
            }
            if t.get_align() != Align::center {
                self.kv("align", &t.get_align().to_string());
            }
            let (mt, ml, mb, mr) = (t.margin_top.get(), t.margin_left.get(), t.margin_bot.get(), t.margin_right.get());
            if mt != UNSET || ml != UNSET || mb != UNSET || mr != UNSET {
                self.kv("margin", &format!("{},{},{},{}", unset(mt), unset(ml), unset(mb), unset(mr)));
            }
            if t.get_clip() {
                self.kv("clip", "");
            }
            if !t.round.get() {
                self.kv("noRound", "");
            }
        }
        if let Some(bt) = e.find_class::<Button>() {
            if bt.is_checked() {
                self.kv("checked", "");
            }
            if bt.is_disabled() {
                self.kv("disabled", "");
            }
            if bt.disabled_provider.borrow().is_some() {
                self.kv("disabledProvider", "");
            }
            let s = bt.get_style();
            let v = [&s.up, &s.down, &s.over, &s.checked, &s.checked_over, &s.disabled].map(|d| self.drawable(d)).join(",");
            self.kv("style", &v);
            let o = [s.pressed_offset_x, s.pressed_offset_y, s.unpressed_offset_x, s.unpressed_offset_y, s.checked_offset_x, s.checked_offset_y];
            if o.iter().any(|f| *f != 0.0) {
                self.kv("offsets", &o.map(num).join(","));
            }
        }
        if let Some(bt) = e.find_class::<TextButton>() {
            let s = bt.get_style();
            let v = [self.font(&s.font), color_opt(&s.font_color), color_opt(&s.down_font_color), color_opt(&s.over_font_color), color_opt(&s.checked_font_color), color_opt(&s.checked_over_font_color), color_opt(&s.disabled_font_color)];
            self.kv("textStyle", &v.join(","));
        }
        if let Some(bt) = e.find_class::<CheckBox>() {
            let s = bt.get_style();
            let v = [&s.checkbox_on, &s.checkbox_off, &s.checkbox_over, &s.checkbox_on_disabled, &s.checkbox_off_disabled, &s.checkbox_on_over].map(|d| self.drawable(d)).join(",");
            self.kv("checkStyle", &v);
        }
        if let Some(bt) = e.find_class::<ImageButton>() {
            let s = bt.get_style();
            let v = [&s.image_up, &s.image_down, &s.image_over, &s.image_checked, &s.image_checked_over, &s.image_disabled].map(|d| self.drawable(d)).join(",");
            self.kv("imageStyle", &v);
            let v = [&s.image_up_color, &s.image_checked_color, &s.image_down_color, &s.image_over_color, &s.image_disabled_color].map(color_opt).join(",");
            self.kv("imageColors", &v);
        }
        if let Some(f) = e.find_class::<TextField>() {
            self.kv("text", &quoted(&f.get_text()));
            if let Some(m) = f.get_message_text() {
                self.kv("message", &quoted(&m));
            }
            if f.max_length.get() != 0 {
                self.kv("maxLength", &f.max_length.get().to_string());
            }
            if f.text_h_align.get() != Align::left {
                self.kv("align", &f.text_h_align.get().to_string());
            }
            if f.is_disabled() {
                self.kv("disabled", "");
            }
            let validator = f.validator.borrow().is_some();
            if validator {
                self.kv("validator", &f.is_valid().to_string());
            }
            if f.filter.borrow().is_some() {
                self.kv("filter", "");
            }
            if f.listener.borrow().is_some() {
                self.kv("typed", "");
            }
            let s = f.get_style();
            let v = [
                self.font(&s.font),
                color_opt(&s.font_color),
                color_opt(&s.focused_font_color),
                color_opt(&s.disabled_font_color),
                self.drawable(&s.background),
                self.drawable(&s.focused_background),
                self.drawable(&s.disabled_background),
                self.drawable(&s.invalid_background),
                self.drawable(&s.cursor),
                self.drawable(&s.selection),
                self.font(&s.message_font),
                color_opt(&s.message_font_color),
            ];
            self.kv("fieldStyle", &v.join(","));
        }
        if let Some(p) = e.find_class::<ProgressBar>() {
            self.kv("range", &[p.get_min_value(), p.get_max_value(), p.get_step_size(), p.get_value()].map(num3).join(","));
            if p.is_disabled() {
                self.kv("disabled", "");
            }
            if p.is_vertical() {
                self.kv("vertical", "");
            }
            let s = p.get_style();
            let v = [&s.background, &s.disabled_background, &s.knob, &s.disabled_knob, &s.knob_before, &s.knob_after].map(|d| self.drawable(d)).join(",");
            self.kv("barStyle", &v);
        }
        if let Some(p) = e.find_class::<ScrollPane>() {
            self.kv("scroll", &[p.get_scroll_x(), p.get_scroll_y(), p.get_max_x(), p.get_max_y()].map(num).join(","));
            self.kv("flags", &p.flags().iter().map(|f| if *f { '1' } else { '0' }).collect::<String>());
            let s = p.get_style();
            let v = [&s.background, &s.corner, &s.h_scroll, &s.h_scroll_knob, &s.v_scroll, &s.v_scroll_knob].map(|d| self.drawable(d)).join(",");
            self.kv("paneStyle", &v);
        }
        if let Some(d) = e.find_class::<Dialog>() {
            let v = [(d.is_movable(), "movable,"), (d.is_modal(), "modal,"), (d.is_resizable(), "resizable,"), (d.is_centered(), "centered,")].iter().filter(|(b, _)| *b).map(|(_, n)| *n).collect::<String>();
            self.kv("dialog", &v);
            let s = d.get_style();
            let v = [self.drawable(&s.background), self.drawable(&s.stage_background), self.font(&s.title_font), color_opt(&s.title_font_color)].join(",");
            self.kv("dialogStyle", &v);
        }
        if let Some(c) = e.find_class::<Collapser>() {
            self.kv("collapser", &format!("{},{},{},{},{}", c.is_collapsed(), c.enforce_min_size.get(), c.auto_animate.get(), c.collapsed_func.borrow().is_some(), num3(c.seconds.get())));
        }
        if let Some((k, v)) = (self.extra)(e) {
            self.kv(k, &v);
        }
        if let Some(t) = table {
            let cell = t.cells.borrow().iter().find(|c| c.element.borrow().as_ref().is_some_and(|o| crate::scene::element::same(&**o, &**e))).cloned();
            if let Some(c) = cell {
                self.cell(&c);
            }
        }
        let visible = b.visible.get();
        if !visible {
            self.kv("hidden", "");
        }
        self.out.push('\n');
        let tips: Vec<ElementRef> = b.listeners.borrow().iter().filter_map(|l| l.as_any().downcast_ref::<Tooltip>().map(|t| t.container.clone() as ElementRef)).collect();
        for t in &tips {
            self.element(t, depth + 1, None, "tooltip:");
        }
        if !visible {
            return;
        }
        let table = e.find_class::<Table>();
        if let Some(t) = table {
            let cells: Vec<Rc<CellData>> = t.cells.borrow().iter().cloned().collect();
            for c in cells {
                if c.element.borrow().is_none() {
                    self.out.push_str(&" ".repeat(depth + 1));
                    self.out.push_str("(empty)");
                    self.cell(&c);
                    self.out.push('\n');
                }
            }
        }
        for c in e.get_children() {
            self.element(&c, depth + 1, table, "");
        }
    }
}
