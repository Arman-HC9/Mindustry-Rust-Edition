//! Oracle for FLabel: token parsing, char progression, events, effects (golden: oracle/golden/FLabelOracle.txt).
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::application::{AppPoster, Application, ApplicationType};
use arc_core::application_listener::ListenerRef;
use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::font::{Font, FontData};
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::mock::mock_input::MockInput;
use arc_core::scene::element::ElementExt;
use arc_core::scene::scene::Scene;
use arc_core::scene::ui::label::LabelStyle;
use arc_core::struct_::seq::Seq;
use arc_ext_flabel::flabel::f_label::FLabel;
use arc_ext_flabel::flabel::f_listener::FListener;

const GOLDEN: &str = include_str!("../../../oracle/golden/FLabelOracle.txt");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static LINE: RefCell<String> = const { RefCell::new(String::new()) };
}

fn p(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
}

/// `System.out.println()` after `print`s.
fn newline() {
    let line = LINE.with(|l| std::mem::take(&mut *l.borrow_mut()));
    p(line);
}

#[derive(Default)]
struct DesktopApp {
    listeners: Seq<ListenerRef>,
}

impl Application for DesktopApp {
    fn get_listeners(&mut self) -> &mut Seq<ListenerRef> {
        &mut self.listeners
    }

    fn get_type(&self) -> ApplicationType {
        ApplicationType::desktop
    }

    fn get_clipboard_text(&mut self) -> Option<String> {
        None
    }

    fn set_clipboard_text(&mut self, _text: &str) {}

    fn post(&mut self, runnable: Box<dyn FnOnce() + Send>) {
        runnable();
    }

    fn poster(&self) -> AppPoster {
        std::sync::Arc::new(|runnable| runnable())
    }

    fn exit(&mut self) {}
}

#[derive(Default)]
struct NullBatch {
    base: BatchBase,
}

impl Batch for NullBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, _: &Rc<Texture>, _: &[f32], _: i32, _: i32) {}

    fn draw_region(&self, _: &TextureRegion, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}

    fn flush(&self) {}
}

struct Listener;

impl FListener for Listener {
    fn event(&self, event: &str) {
        p(format!("event {event}"));
    }

    fn end(&self) {
        p("end".into());
    }

    fn on_char(&self, ch: u16) {
        LINE.with(|l| l.borrow_mut().push_str(&String::from_utf16_lossy(&[ch])));
    }
}

fn state(name: &str, l: &FLabel) {
    let mut b = format!("{name} ended={} text='{}' glyphs:", l.has_ended(), l.get_text());
    let layout = l.get_glyph_layout();
    for run in layout.runs.iter() {
        b.push_str(" |");
        for g in run.glyphs.iter() {
            let gl = g.borrow();
            b.push_str(&format!(" {}{},{}", String::from_utf16_lossy(&[gl.id as u16]), gl.xoffset, gl.yoffset));
            if let Some(c) = l.glyph_color(g) {
                b.push_str(&format!("#{c}"));
            }
        }
    }
    drop(layout);
    p(b);
}

fn step(l: &Rc<FLabel>, delta: f32) {
    l.act(delta);
    l.draw();
    newline();
}

#[test]
fn oracle_flabel() {
    Core::set_app(Box::new(DesktopApp::default()));
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    Core::set_input(Box::new(MockInput::new()));
    Core::set_batch(Rc::new(NullBatch::default()));
    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(128, 64)));

    let dir = std::env::temp_dir().join(format!("oracle-flabel-{}", std::process::id())).join("oracle/data");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("test.fnt"), include_str!("../../../oracle/data/test.fnt")).unwrap();
    std::env::set_current_dir(dir.parent().unwrap().parent().unwrap()).unwrap();
    let data = FontData::new_file(&Fi::new("oracle/data/test.fnt"), false).into_ref();
    let font = Font::new_data_regions(
        data,
        Some(Seq::with([TextureRegion::new_texture_xywh(&tex, 0, 0, 64, 64), TextureRegion::new_texture_xywh(&tex, 64, 0, 64, 64)])),
        true,
    );
    let scene = Scene::new();
    Core::set_scene(scene.clone());
    scene.add_style(Rc::new(LabelStyle::new_font(Some(font), Some(Color::white))));

    let l = FLabel::new("Ab{wave}aBl{/wave} x{wait=0.5}i-{event=go}AB{speed=2}lla[#ff0000]M[]b{fade}ax{/fade}{rainbow}bi{/rainbow} {jump}AB{/jump}{gradient=00ff00;0000ff}lA{/gradient}");
    l.set_typing_listener(Some(Rc::new(Listener)));
    l.set_size(400.0, 40.0);
    p(format!("original '{}'", l.get_original_text()));
    for i in 0..30 {
        step(&l, 0.05);
        state(&format!("step {i}"), &l);
    }
    p(format!("original after '{}'", l.get_original_text()));
    l.skip_to_the_end();
    step(&l, 0.05);
    state("skipped", &l);

    l.set_variable("$name", "BAB");
    l.restart_text("x{v$NAME}x{wind}AbAb{/wind}{ease}ABl{/ease}{blink=ff0000;00ff00}ii{/blink}");
    p(format!("restarted '{}'", l.get_text()));
    for i in 0..12 {
        step(&l, 0.1);
        state(&format!("r{i}"), &l);
    }

    let out = OUT.with(|o| o.borrow().clone());
    if let Ok(path) = std::env::var("ORACLE_DUMP") {
        std::fs::write(path, out.join("\n") + "\n").unwrap();
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}
