//! Oracle for arc.graphics.PixmapIO (PngReader/PngWriter) and PNG decoding of `Pixmap(byte[])`
//! (golden: oracle/golden/PixmapIOOracle.txt).
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmap_io::PixmapIO;
use arc_core::rt::zip::Crc32;

fn crc(p: &Pixmap) -> i64 {
    let mut c = Crc32::new();
    c.update(&p.pixels.as_slice()[..(p.width * p.height * 4) as usize]);
    c.get_value()
}

#[test]
fn pixmap_io_matches_java() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Mindustry-160.8/core/assets/");
    let mut out = Vec::new();
    for f in ["sprites/caustics.png", "cursors/ibeam.png", "sprites/error.png", "sprites/logo.png"] {
        let bytes = std::fs::read(format!("{root}{f}")).unwrap();
        let a = PixmapIO::read_png_bytes(&bytes);
        let b = Pixmap::new_encoded(&bytes);
        out.push(format!("{f} {}x{} {} {} {:x}", a.width, a.height, crc(&a), crc(&b), a.get(a.width / 2, a.height / 2)));
        let c = PixmapIO::read_png_bytes(&PixmapIO::write_png_bytes(&a).unwrap());
        out.push(format!("roundtrip {}", crc(&c)));
    }
    let golden = include_str!("../../../oracle/golden/PixmapIOOracle.txt");
    assert_eq!(golden.lines().collect::<Vec<_>>(), out);
}
