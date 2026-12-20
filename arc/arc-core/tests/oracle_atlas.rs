//! Oracle for TextureAtlas.TextureAtlasData (the binary .aatls pack format) (golden: oracle/golden/AtlasOracle.txt).
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::texture_atlas::TextureAtlasData;
use arc_core::rt::throwable::try_catch;

const GOLDEN: &str = include_str!("../../../oracle/golden/AtlasOracle.txt");

fn opt(a: &Option<[i32; 4]>) -> String {
    match a {
        None => "null".into(),
        Some(v) => format!("[{}, {}, {}, {}]", v[0], v[1], v[2], v[3]),
    }
}

#[test]
fn oracle_atlas() {
    let lines: Vec<&str> = GOLDEN.lines().collect();
    let hex = lines[0];
    let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect();
    let path = std::env::temp_dir().join(format!("oracle-atlas-{}.aatls", std::process::id()));
    std::fs::write(&path, &bytes).unwrap();

    let mut out = vec![hex.to_string()];
    for flip in [false, true] {
        let d = TextureAtlasData::new(&Fi::new(path.to_str().unwrap()), &Fi::new("imgdir"), flip);
        for p in d.get_pages().iter() {
            out.push(format!(
                "page {} {}x{} mip={} {} {} {} {}",
                p.texture_file.path(),
                p.width,
                p.height,
                p.use_mip_maps,
                p.min_filter,
                p.mag_filter,
                p.u_wrap,
                p.v_wrap
            ));
        }
        for r in d.get_regions().iter() {
            out.push(format!(
                "region {} page={} {},{} {}x{} off={},{} orig={}x{} flip={} splits={} pads={}",
                r.name,
                r.page,
                r.left,
                r.top,
                r.width,
                r.height,
                arc_core::rt::java::float_to_string(r.offset_x),
                arc_core::rt::java::float_to_string(r.offset_y),
                r.original_width,
                r.original_height,
                r.flip,
                opt(&r.splits),
                opt(&r.pads)
            ));
        }
    }
    match try_catch(|| TextureAtlasData::new(&Fi::new("does-not-exist.aatls"), &Fi::new("."), false)) {
        Ok(_) => out.push("no error".into()),
        Err(e) => out.push(format!("ERR {}", e.get_message().unwrap_or("null"))),
    }
    let _ = std::fs::remove_file(&path);

    for (i, (a, b)) in out.iter().zip(&lines).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), lines.len());
}
