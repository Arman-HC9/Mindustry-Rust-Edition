//! Oracle for Font / FontData (.fnt parsing, glyph regions), GlyphLayout (wrap, align, truncate, markup) and FontCache
//! (golden: oracle/golden/FontOracle.txt, font: oracle/data/test.fnt).
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::batch::{Batch, BatchBase};
use arc_core::graphics::g2d::font::{Font, FontData, GlyphRef};
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::graphics::g2d::texture_atlas::AtlasRegion;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::Texture;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;
use arc_core::struct_::seq::Seq;
use arc_core::util::align::Align;

const GOLDEN: &str = include_str!("../../../oracle/golden/FontOracle.txt");

thread_local! {
    static OUT: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn emit(s: String) {
    OUT.with(|o| o.borrow_mut().push(s));
}

#[derive(Default)]
struct RecBatch {
    base: BatchBase,
}

impl Batch for RecBatch {
    fn base(&self) -> &BatchBase {
        &self.base
    }

    fn draw_vertices(&self, texture: &Rc<Texture>, v: &[f32], offset: i32, count: i32) {
        let mut b = format!("V {} {count}:", texture.width());
        for x in &v[offset as usize..(offset + count) as usize] {
            b.push(' ');
            b.push_str(&f(*x));
        }
        emit(b);
    }

    fn draw_region(&self, _: &TextureRegion, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32, _: f32) {}

    fn flush(&self) {}
}

fn glyph(name: &str, g: Option<GlyphRef>) {
    let Some(g) = g else {
        emit(format!("glyph {name} null"));
        return;
    };
    let g = g.borrow();
    emit(format!(
        "glyph {name} id={} src={},{} size={}x{} off={},{} adv={} page={} uv={},{},{},{} fixed={} k(B)={} k(A)={} k(b)={}",
        g.id,
        g.src_x,
        g.src_y,
        g.width,
        g.height,
        g.xoffset,
        g.yoffset,
        g.xadvance,
        g.page,
        f(g.u),
        f(g.v),
        f(g.u2),
        f(g.v2),
        g.fixed_width,
        g.get_kerning(b'B' as u16),
        g.get_kerning(b'A' as u16),
        g.get_kerning(b'b' as u16)
    ));
}

fn layout(label: &str, l: &GlyphLayout) {
    emit(format!("layout {label} {} {} runs={}", f(l.width), f(l.height), l.runs.size()));
    for run in l.runs.iter() {
        let mut b = format!("  run {run} adv:");
        for i in 0..run.x_advances.size {
            b.push(' ');
            b.push_str(&f(run.x_advances.get(i)));
        }
        emit(b);
    }
}

fn metrics(d: &FontData) {
    emit(format!(
        "metrics lh={} cap={} asc={} desc={} down={} xh={} space={}",
        f(d.line_height),
        f(d.cap_height),
        f(d.ascent),
        f(d.descent),
        f(d.down),
        f(d.x_height),
        f(d.space_xadvance)
    ));
}

fn u(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

#[test]
fn oracle_font() {
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    Core::set_batch(Rc::new(RecBatch::default()));

    // the font file is read from the same relative path as the Java oracle (run from mindustry-rs/)
    let dir = std::env::temp_dir().join(format!("oracle-font-{}", std::process::id())).join("oracle/data");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("test.fnt"), include_str!("../../../oracle/data/test.fnt")).unwrap();
    std::env::set_current_dir(dir.parent().unwrap().parent().unwrap()).unwrap();

    let data = FontData::new_file(&Fi::new("oracle/data/test.fnt"), false);
    emit(format!("pad {} {} {} {}", f(data.pad_top), f(data.pad_right), f(data.pad_bottom), f(data.pad_left)));
    metrics(&data);
    emit(format!("images {}", data.image_paths.as_ref().unwrap().join(" ")));
    glyph("missing", data.missing_glyph.clone());

    let tex = Rc::new(Texture::new_pixmap(&Pixmap::new(128, 64)));
    let page0 = TextureRegion::new_texture_xywh(&tex, 0, 0, 64, 64);
    let mut page1 = AtlasRegion::new_texture(
        &tex,
        64,
        0,
        60,
        60,
        AtlasRegion { offset_x: Cell::new(2.0), offset_y: Cell::new(1.0), ..AtlasRegion::default() },
    );
    Rc::get_mut(page1.atlas.as_mut().unwrap()).unwrap().original_height = 64;
    let data = data.into_ref();
    let font = Font::new_data_regions(data.clone(), Some(Seq::with([page0, page1])), true);
    for c in "ABablxi-[Mz ".chars() {
        let g = data.borrow_mut().get_glyph(c as u16);
        glyph(&c.to_string(), g);
    }
    glyph("missing", data.borrow().missing_glyph.clone());
    emit(format!("wrapIndex {} {}", data.borrow().is_whitespace(b' ' as u16), data.borrow().is_break_char(b'-' as u16)));

    let w = Color::white;
    let mut l = GlyphLayout::new();
    l.set_text(&font, "AB ab\nlix");
    layout("basic", &l);
    l.set_text_wrap(&font, "AB ab li xx AB lil", &w, 30.0, Align::left, true);
    layout("wrap-left", &l);
    l.set_text_wrap(&font, "AB ab li xx AB lil", &w, 30.0, Align::center, true);
    layout("wrap-center", &l);
    l.set_text_wrap(&font, "AB ab li xx AB lil", &w, 30.0, Align::right, true);
    layout("wrap-right", &l);
    l.set_text_units(&font, &u("ABABABAB"), 0, 8, &w, 25.0, Align::left, false, Some(&u("-")));
    layout("truncate", &l);
    l.set_text_units(&font, &u("ABABABAB"), 0, 8, &w, 5.0, Align::left, false, Some(&[]));
    layout("truncate-empty", &l);
    l.set_text_wrap(&font, "AB    ", &w, 12.0, Align::left, true);
    layout("wrap-spaces", &l);
    l.set_text_wrap(&font, "A\n\nB\n", &w, 0.0, Align::left, false);
    layout("blank", &l);
    l.set_text_wrap(&font, "AzB", &w, 0.0, Align::left, false);
    layout("missing", &l);
    data.borrow_mut().markup_enabled = true;
    l.set_text_wrap(&font, "[#ff0000]A[]B[[x[red]a[#12345678]b[]l[unknown]i[#12]", &w, 0.0, Align::left, false);
    layout("markup", &l);
    l.set_text_wrap(&font, "[sky]AB ab[] li [#00ff00]xx AB", &w, 28.0, Align::left, true);
    layout("markup-wrap", &l);
    data.borrow_mut().markup_enabled = false;
    data.borrow_mut().break_chars = Some(vec![b'-' as u16]);
    l.set_text_wrap(&font, "AAA-BBB-AAA", &w, 25.0, Align::left, true);
    layout("break", &l);
    data.borrow_mut().break_chars = None;
    data.borrow_mut().set_scale(1.5);
    l.set_text_wrap(&font, "AB ab li", &w, 40.0, Align::center, true);
    layout("scaled", &l);
    data.borrow_mut().set_scale(1.0);
    metrics(&data.borrow());

    emit("# cache".into());
    font.set_color_rgba(0.5, 0.25, 1.0, 1.0);
    let drawn = font.draw("AB\nab x", 10.3, 20.6);
    layout("drawn", &drawn);
    {
        let mut cache = font.get_cache();
        cache.clear();
        cache.set_text("ABab x", 0.0, 0.0);
        cache.tint(&Color::red);
        cache.translate(1.6, 2.4);
        cache.set_colors_range(&Color::green, 1, 3);
        cache.draw();
        cache.set_alphas(0.5);
        cache.draw_range(1, 4);
        cache.set_use_integer_positions(false);
        cache.set_text("lix", 0.3, 0.7);
        cache.set_rotation(30.0, 1.0, 2.0);
        cache.draw_alpha(0.5);
        emit(format!("cache {} {} {} {}", f(cache.get_x()), f(cache.get_y()), cache.get_vertex_count(0), cache.get_vertex_count(1)));
    }
    font.set_fixed_width_glyphs("ABl");
    glyph("A", data.borrow_mut().get_glyph(b'A' as u16));
    glyph("l", data.borrow_mut().get_glyph(b'l' as u16));
    l.set_text(&font, "lAB l");
    layout("fixed", &l);
    let scaled = font.draw_scaled("AB", 1.0, 2.0, &Color::blue, 2.0, false, Align::center);
    layout("draw-scaled", &scaled);

    let out = OUT.with(|o| o.borrow().clone());
    let lines: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(&lines).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), lines.len());
}
