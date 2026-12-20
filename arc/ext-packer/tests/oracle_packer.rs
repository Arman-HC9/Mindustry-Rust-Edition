//! Oracle for arc.packer (golden: oracle/golden/TexturePackerOracle.txt): the same generated images and pack.json files, packed
//! with TexturePackerFileProcessor; compares the atlas bytes and the decoded pixels of every page.
use std::fs;
use std::path::Path;

use arc_core::files::fi::Fi;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmap_io::PixmapIO;
use arc_core::rt::jfile::JFile;
use arc_core::rt::zip::Crc32;
use arc_ext_packer::packer::texture_packer::{Settings, TexturePacker};

const GOLDEN: &str = include_str!("../../../oracle/golden/TexturePackerOracle.txt");

fn color(x: i32, y: i32, seed: i32) -> i32 {
    let r = (x * 37 + seed * 11) & 0xff;
    let g = (y * 53 + seed * 7) & 0xff;
    let b = ((x ^ y) * 29 + seed) & 0xff;
    (r << 24) | (g << 16) | (b << 8) | 0xff
}

fn image(w: i32, h: i32, seed: i32, margin: i32) -> Pixmap {
    let mut p = Pixmap::new(w, h);
    for y in margin..h - margin {
        for x in margin..w - margin {
            p.set(x, y, color(x, y, seed));
        }
    }
    p
}

fn write(dir: &Path, name: &str, p: &Pixmap) {
    fs::create_dir_all(dir).unwrap();
    PixmapIO::write_png(&Fi::new(dir.join(name).to_str().unwrap()), p);
}

fn text(dir: &Path, name: &str, text: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(name), text).unwrap();
}

fn patch() -> Pixmap {
    let mut p = Pixmap::new(10, 10);
    for y in 1..9 {
        for x in 1..9 {
            p.set(x, y, color(x, y, 99));
        }
    }
    let black = 0x000000ff;
    for x in 3..=5 {
        p.set(x, 0, black);
    }
    for y in 4..=6 {
        p.set(0, y, black);
    }
    for x in 2..=7 {
        p.set(x, 9, black);
    }
    for y in 2..=6 {
        p.set(9, y, black);
    }
    p
}

fn dump(dir: &Path, prefix: &str, out: &mut Vec<String>) {
    let mut names: Vec<String> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    for name in names {
        let f = dir.join(&name);
        if f.is_dir() {
            dump(&f, &format!("{prefix}{name}/"), out);
        } else if name.ends_with(".png") {
            let p = Pixmap::new_file(&Fi::new(f.to_str().unwrap()));
            let mut crc = Crc32::new();
            crc.update(p.get_pixels().as_slice());
            out.push(format!("{prefix}{name} {}x{} {:x}", p.width, p.height, crc.get_value()));
        } else {
            let bytes = fs::read(&f).unwrap();
            let mut b = format!("{prefix}{name} {}:", bytes.len());
            for x in bytes {
                b.push_str(&format!(" {x:02x}"));
            }
            out.push(b);
        }
    }
}

#[test]
fn packer_matches_java() {
    // Same filesystem as the Java run (java.io.tmpdir): directories are processed in `listFiles()` (readdir) order,
    // which depends on the filesystem (tmpfs lists the newest entry first).
    let root = std::env::temp_dir().join("arc-packer-oracle-rust");
    let _ = fs::remove_dir_all(&root);
    let input = root.join("in");
    let output = root.join("out");

    write(&input, "a.png", &image(10, 7, 1, 0));
    write(&input, "b.png", &image(20, 20, 2, 3));
    write(&input, "c.png", &image(10, 7, 1, 0));
    write(&input, "frame1.png", &image(5, 5, 3, 0));
    write(&input, "frame10.png", &image(5, 5, 4, 0));
    write(&input, "frame2.png", &image(5, 5, 5, 0));
    write(&input, "patch.9.png", &patch());

    let sub = input.join("sub");
    text(&sub, "pack.json", "{stripWhitespaceX: true, stripWhitespaceY: true, maxWidth: 32, maxHeight: 32, duplicatePadding: true, rotation: true, filterMin: linear, wrapY: repeat}");
    write(&sub, "big.png", &image(30, 12, 6, 0));
    write(&sub, "tall.png", &image(6, 25, 7, 0));
    write(&sub, "blank.png", &Pixmap::new(4, 4));
    write(&sub, "pad.png", &image(16, 16, 8, 4));
    write(&sub, "pad2.png", &image(16, 16, 9, 5));

    let slow = input.join("slow");
    text(&slow, "pack.json", "{fast: false, pot: false, multipleOfFour: true, edgePadding: false, paddingX: 1, paddingY: 3, alias: false}");
    write(&slow, "s1.png", &image(9, 3, 10, 0));
    write(&slow, "s2.png", &image(4, 11, 11, 0));
    write(&slow, "s3.png", &image(9, 3, 10, 0));
    write(&slow, "s4.png", &image(13, 6, 12, 0));

    let grid = input.join("grid");
    text(&grid, "pack.json", "{grid: true, maxWidth: 32, maxHeight: 32, stripWhitespaceCenter: true}");
    for i in 0..9 {
        write(&grid, &format!("g{i}.png"), &image(7 + i % 3, 6 + i % 2, 20 + i, if i % 2 == 0 { 0 } else { 2 }));
    }

    let scaled = input.join("scaled");
    text(&scaled, "pack.json", "{scale: [1, 0.5], scaleSuffix: [\"\", \"_half\"], square: true, bleedIterations: 1, ignoredWhitespaceStrings: [keep], stripWhitespaceX: true}");
    write(&scaled, "keep.png", &image(12, 12, 30, 3));
    write(&scaled, "strip.png", &image(12, 12, 31, 3));
    write(&scaled, "edge.9.png", &patch());

    let settings = Settings { silent: true, ..Settings::default() };
    TexturePacker::process_settings(settings, input.to_str().unwrap(), output.to_str().unwrap(), "sprites.aatls");
    let mut out = Vec::new();
    dump(&output, "", &mut out);

    let s = Settings { scale: vec![1.0, 2.0, 0.75], scale_suffix: vec![String::new(); 3], ..Settings::default() };
    out.push(format!(
        "{} {} {}",
        s.get_scaled_pack_file_name("pack", 0),
        s.get_scaled_pack_file_name("pack", 1),
        s.get_scaled_pack_file_name("pack", 2)
    ));
    out.push(TexturePacker::is_modified(input.to_str().unwrap(), output.to_str().unwrap(), "sprites", &Settings::default()).to_string());

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
    let _ = JFile::new("");
}
