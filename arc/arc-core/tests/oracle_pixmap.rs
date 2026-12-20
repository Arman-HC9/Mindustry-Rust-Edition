//! Oracle for arc.graphics.Pixmap / Pixmaps (golden: oracle/golden/PixmapOracle.txt).
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::pixmap_region::PixmapRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;

fn hex(p: &Pixmap) -> String {
    (0..p.width * p.height * 4).map(|i| format!("{:02x}", p.pixels.get_at(i) as u8)).collect()
}

fn pattern(w: i32, h: i32, seed: i32) -> Pixmap {
    let mut p = Pixmap::new(w, h);
    let mut s = seed;
    for y in 0..h {
        for x in 0..w {
            s = s.wrapping_mul(1103515245).wrapping_add(12345);
            let a = ((s as u32) >> 16) & 3;
            let alpha = if a == 0 { 0 } else if a == 1 { 255 } else { (((s as u32) >> 8) & 0xff) as i32 };
            p.set_raw(x, y, (s & 0xffffff00u32 as i32) | alpha);
        }
    }
    p
}

#[test]
fn pixmap_matches_java() {
    let mut out: Vec<String> = Vec::new();
    out.push(format!(
        "blend {} {} {} {}",
        Pixmap::blend(0x80402080u32 as i32, 0x10203040),
        Pixmap::blend(0xff0000ffu32 as i32, 0x00ff0080),
        Pixmap::blend(0x12345600, 5),
        Pixmap::blend(7, 0x12345600)
    ));
    let a = pattern(9, 7, 1);
    let b = pattern(5, 6, 2);
    out.push(format!("pattern {}", hex(&a)));
    let mut c = a.copy();
    c.draw_at_blend(&b, 2, 3, true);
    out.push(format!("drawblend {}", hex(&c)));
    let mut c = a.copy();
    c.draw_at(&b, -1, 4);
    out.push(format!("drawcopy {}", hex(&c)));
    let mut c = a.copy();
    c.draw_full_f(&b, 0, 0, 5, 6, 1, 1, 7, 4, false);
    out.push(format!("nearest {}", hex(&c)));
    let mut c = a.copy();
    c.draw_full_f(&b, 0, 0, 5, 6, 0, 0, 9, 9, true);
    out.push(format!("bilinear {}", hex(&c)));
    let mut c = a.copy();
    c.draw_full_fb(&b, 1, 1, 4, 5, 0, 0, 3, 2, true, true);
    out.push(format!("bilinearblend {}", hex(&c)));
    let mut c = a.copy();
    c.draw_self(0, 0, 4, 4, 2, 2, 4, 4, false, false);
    out.push(format!("self {}", hex(&c)));
    let mut c = Pixmap::new(9, 9);
    c.draw_line(0, 0, 8, 5, 0xff00ffffu32 as i32);
    c.draw_rect(1, 1, 6, 4, 0x11223344);
    c.draw_circle(4, 4, 3, 0x55667788);
    out.push(format!("lines {}", hex(&c)));
    let mut c = Pixmap::new(9, 9);
    c.fill_rect(-2, 3, 6, 10, 0x01020304);
    c.fill_circle(5, 4, 3, 0x0a0b0c0d);
    out.push(format!("fills {}", hex(&c)));
    out.push(format!("flip {} {} {}", hex(&a.flip_x()), hex(&a.flip_y()), hex(&a.crop(2, 1, 4, 3))));
    out.push(format!(
        "outline {} {} {}",
        hex(&a.outline(0xffffffffu32 as i32, 1)),
        hex(&Pixmaps::outline(&a, &Color::red)),
        hex(&Pixmaps::outline_region_padded(&PixmapRegion::new_area(&a, 1, 1, 6, 5), &Color::blue, 2, 1))
    ));
    out.push(format!(
        "scale {} {} {} {} {}",
        hex(&Pixmaps::scale_xy(&b, 1.7, 0.6)),
        hex(&Pixmaps::scale_to(&b, 7, 3, true)),
        hex(&Pixmaps::resize_bg(&b, 7, 9, 0x01010101)),
        hex(&Pixmaps::zoom(&a, 2)),
        hex(&Pixmaps::rotate(&b, 90.0))
    ));
    let mut c = a.copy();
    Pixmaps::bleed(&mut c);
    out.push(format!("bleed1 {}", hex(&c)));
    let mut c = a.copy();
    Pixmaps::bleed_iter(&mut c, 3);
    out.push(format!("bleedn {}", hex(&c)));
    let mut c = a.copy();
    Pixmaps::antialias(&mut c);
    out.push(format!("antialias {}", hex(&c)));
    out.push(format!("median {}", hex(&Pixmaps::median(&a, 2, 0.5))));
    out.push(format!("blendregion {}", hex(&Pixmaps::blend(&PixmapRegion::new_area(&a, 0, 0, 5, 6), &PixmapRegion::new(&b), 0.3))));
    out.push(format!("hue {}", hex(&Pixmaps::hue_pixmap(7, 1))));
    let mut c = a.copy();
    Pixmaps::flip(&mut c);
    out.push(format!("flipbuf {}", hex(&c)));

    let golden = include_str!("../../../oracle/golden/PixmapOracle.txt");
    for (i, (g, o)) in golden.lines().zip(out.iter()).enumerate() {
        assert_eq!(g, o, "line {i}");
    }
    assert_eq!(golden.lines().count(), out.len());
}
