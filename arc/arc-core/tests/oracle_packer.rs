//! Oracle for PixmapPacker (Guillotine/Skyline strategies, padding, border duplication, nine-patches, atlas generation)
//! (golden: oracle/golden/PackerOracle.txt).
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::pixmap_packer::{GuillotineStrategy, PackStrategy, PixmapPacker, PixmapPackerRect, SkylineStrategy};
use arc_core::graphics::g2d::pixmap_region::PixmapRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::TextureFilter;
use arc_core::mock::mock_gl20::MockGL20;
use arc_core::mock::mock_graphics::MockGraphics;
use arc_core::rt::java::float_to_string as f;
use arc_core::rt::throwable::try_catch;
use arc_core::struct_::seq::Seq;

const GOLDEN: &str = include_str!("../../../oracle/golden/PackerOracle.txt");

fn pix(w: i32, h: i32, seed: i32) -> Pixmap {
    let mut p = Pixmap::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let v = (seed.wrapping_mul(0x9E3779B1u32 as i32)) ^ (x * 31 + y * 17).wrapping_mul(0x01010101) | 0xff;
            p.set_raw(x, y, v);
        }
    }
    p
}

fn hash(p: &Pixmap) -> i64 {
    let mut h: i64 = 0;
    for y in 0..p.height {
        for x in 0..p.width {
            h = h.wrapping_mul(31).wrapping_add(p.get_raw(x, y) as i64);
        }
    }
    h
}

fn arr(a: &Option<[i32; 4]>) -> String {
    match a {
        None => "null".into(),
        Some(v) => format!("[{}, {}, {}, {}]", v[0], v[1], v[2], v[3]),
    }
}

fn r(p: &PixmapPackerRect) -> String {
    format!(
        "{},{} {}x{} splits={} pads={} orig={}x{}",
        p.x as i32,
        p.y as i32,
        p.width as i32,
        p.height as i32,
        arr(&p.splits),
        arr(&p.pads),
        p.original_width,
        p.original_height
    )
}

fn dump(out: &mut Vec<String>, label: &str, packer: &PixmapPacker) {
    out.push(format!("{label} pages={}", packer.get_pages().size()));
    for (i, page) in packer.get_pages().iter().enumerate() {
        let added: Vec<&str> = page.added_rects.iter().map(String::as_str).collect();
        let mut b = format!("  page {i} hash={} added=[{}]", hash(page.get_pixmap()), added.join(", "));
        for (k, v) in page.get_rects().entries() {
            b.push_str(&format!(" [{k} {}]", r(v)));
        }
        out.push(b);
    }
}

#[test]
fn oracle_packer() {
    Core::set_gl(Box::new(MockGL20));
    Core::set_graphics(Box::new(MockGraphics::new()));
    let mut out = Vec::new();

    for strategy in 0..2 {
        let s: Rc<dyn PackStrategy> = if strategy == 0 { Rc::new(GuillotineStrategy::default()) } else { Rc::new(SkylineStrategy) };
        let mut packer = PixmapPacker::new_strategy(64, 64, 2, strategy == 0, s);
        for i in 0..12 {
            let name = format!("img{i}");
            let rect = packer.pack_named(Some(&name), &pix(5 + (i * 7) % 19, 4 + (i * 5) % 13, i)).unwrap();
            out.push(format!("pack {name} -> {} page={}", r(&rect), packer.get_page_index(&name)));
        }
        out.push(format!("anon {}", r(&packer.pack(&pix(3, 3, 99)).unwrap())));
        out.push(format!("again {}", r(&packer.pack_named(Some("img3"), &pix(5 + 21 % 19, 4 + 15 % 13, 50)).unwrap())));
        let a = packer.pack_size(Some("blank"), 6, 6).unwrap();
        let b = packer.pack_size(Some("blank"), 6, 6).unwrap();
        out.push(format!("reserve {} {}", r(&a), r(&b)));
        match try_catch(|| {
            packer.pack_named(Some("huge"), &pix(80, 10, 1));
        }) {
            Ok(_) => out.push("no error".into()),
            Err(e) => out.push(format!("ERR {}", e.get_message().unwrap_or("null"))),
        }
        dump(&mut out, &format!("strategy{strategy}"), &packer);
        let mut regions = Seq::new();
        for i in 0..6 {
            regions.add(PixmapRegion::new(&pix(3 + (i * 5) % 7, 2 + (i * 3) % 8, i)));
        }
        packer.sort(&mut regions);
        let mut b = "sorted".to_string();
        for reg in regions.iter() {
            b.push_str(&format!(" {}x{}", reg.width, reg.height));
        }
        out.push(b);
        let region = packer.get_region("img2").unwrap();
        out.push(format!(
            "region {},{} {}x{} {} {}",
            region.x,
            region.y,
            region.width,
            region.height,
            if packer.get_rect("nope").is_none() { "null" } else { "?" },
            packer.get_page_index("nope")
        ));
    }

    // nine patch
    let mut patch = Pixmap::new(10, 8);
    patch.fill(0x336699ff);
    for x in 0..10 {
        patch.set_raw(x, 0, 0);
        patch.set_raw(x, 7, 0);
    }
    for y in 0..8 {
        patch.set_raw(0, y, 0);
        patch.set_raw(9, y, 0);
    }
    for (x, y) in [(3, 0), (4, 0), (5, 0), (0, 2), (0, 3), (2, 7), (3, 7), (4, 7), (5, 7), (6, 7)] {
        patch.set_raw(x, y, 0x000000ff);
    }
    let mut packer = PixmapPacker::new(32, 32, 1, false);
    packer.set_transparent_color(&Color::rgbaf(0.1, 0.2, 0.3, 0.4));
    out.push(format!("patch {}", r(&packer.pack_named(Some("button.9"), &patch).unwrap())));
    out.push(format!("plain {}", r(&packer.pack_named(Some("plain"), &pix(4, 4, 7)).unwrap())));
    dump(&mut out, "patches", &packer);
    let atlas = packer.generate_texture_atlas(TextureFilter::nearest, TextureFilter::linear, false);
    for reg in atlas.get_regions().iter() {
        let a = reg.as_atlas();
        out.push(format!(
            "atlas {} {},{} {}x{} off={},{} orig={}x{} splits={} pads={} uv={},{},{},{}",
            a.name,
            reg.get_x(),
            reg.get_y(),
            reg.width,
            reg.height,
            f(a.offset_x.get()),
            f(a.offset_y.get()),
            a.original_width,
            a.original_height,
            arr(&a.splits),
            arr(&a.pads),
            f(reg.u),
            f(reg.v),
            f(reg.u2),
            f(reg.v2)
        ));
    }
    out.push(format!("textures {} added={}", atlas.get_textures().len(), packer.get_pages().first().added_rects.size()));

    let lines: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(&lines).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), lines.len());
}
