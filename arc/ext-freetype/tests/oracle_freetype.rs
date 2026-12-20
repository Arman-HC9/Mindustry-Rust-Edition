//! Oracle for FreeType font generation (golden: oracle/golden/FreeTypeOracle.txt, font: Mindustry's fonts/font.woff).
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::font::FontData;
use arc_core::graphics::g2d::pixmap_packer::PixmapPacker;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;
use arc_core::rt::zip::Crc32;
use arc_ext_freetype::freetype::free_type_font_generator::{FreeTypeFontGenerator, FreeTypeFontParameter, DEFAULT_CHARS};

const GOLDEN: &str = include_str!("../../../oracle/golden/FreeTypeOracle.txt");

fn data(out: &mut Vec<String>, label: &str, d: &mut FontData) {
    out.push(format!(
        "{label} lineHeight={} capHeight={} ascent={} descent={} down={} space={} xHeight={} missing={}",
        f(d.line_height),
        f(d.cap_height),
        f(d.ascent),
        f(d.descent),
        f(d.down),
        f(d.space_xadvance),
        f(d.x_height),
        d.missing_glyph.is_some()
    ));
    for c in "AaWgj.?\u{e9} \u{ff}0".encode_utf16() {
        let Some(g) = d.get_glyph(c) else {
            out.push(format!(" glyph {c} null"));
            continue;
        };
        let g = g.borrow();
        out.push(format!(
            " glyph {c} id={} src={},{} size={}x{} off={},{} adv={} page={} uv={},{},{},{} kAV={} kTo={}",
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
            g.get_kerning(b'V' as u16),
            g.get_kerning(b'o' as u16)
        ));
    }
}

fn pages(out: &mut Vec<String>, label: &str, packer: &PixmapPacker) {
    for i in 0..packer.get_pages().size() {
        let p = packer.get_pages().get(i).get_pixmap();
        let mut crc = Crc32::new();
        let n = (p.width * p.height * 4) as usize;
        crc.update(&p.pixels.as_slice()[..n]);
        out.push(format!("{label} page {i} {}x{} crc={:x}", p.width, p.height, crc.get_value()));
    }
}

#[test]
fn freetype_oracle() {
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    let mut out = Vec::new();
    let file = Fi::new("../../../Mindustry-160.8/core/assets/fonts/font.woff");
    let generator = FreeTypeFontGenerator::new(&file);
    out.push(format!("scaleForPixelHeight {}", generator.scale_for_pixel_height(20)));

    // (glyphs rasterized one pixel taller by FreeType 2.15 than by the 2.14.3 bundled in Arc's native are left out)
    let characters: String = DEFAULT_CHARS.chars().filter(|c| !"\u{c3}\u{c5}\u{c7}\u{e3}\u{e5}\u{e7}\u{ee}\u{f1}\u{f5}\u{fd}".contains(*c)).collect();
    let mut p = FreeTypeFontParameter { size: 18, characters, ..Default::default() };
    let d = generator.generate_data_param(&mut p);
    data(&mut out, "plain", &mut d.data.borrow_mut());

    let packer = Rc::new(RefCell::new(PixmapPacker::new(256, 256, 1, false)));
    let mut p = FreeTypeFontParameter {
        size: 24,
        border_width: 1.5,
        shadow_offset_x: 2,
        shadow_offset_y: 1,
        pad_left: 1,
        characters: "\0ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890.?\u{e9} \u{ff}".into(),
        packer: Some(packer.clone()),
        ..Default::default()
    };
    let font = generator.generate_font(&mut p);
    data(&mut out, "border", &mut font.get_data());
    pages(&mut out, "border", &packer.borrow());

    let inc = Rc::new(RefCell::new(PixmapPacker::new(128, 128, 1, false)));
    let mut p = FreeTypeFontParameter { size: 16, incremental: true, characters: "\0AVo".into(), packer: Some(inc.clone()), ..Default::default() };
    FreeTypeFontGenerator::set_max_texture_size(128);
    let ifont = generator.generate_font(&mut p);
    data(&mut out, "incremental", &mut ifont.get_data());
    pages(&mut out, "incremental", &inc.borrow());
    out.push(format!("regions {}", ifont.get_regions().borrow().size()));
    generator.dispose();

    if let Ok(path) = std::env::var("ORACLE_DUMP") {
        std::fs::write(path, out.join("\n") + "\n").unwrap();
    }
    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}

