//! Oracle for AssetsProcess (golden: oracle/golden/AssetsGen.txt, extracted from the Java-generated Sounds, Musics,
//! Tex, Iconc and Icon by tools/javagen-assets.py): same names, sound ids, asset paths, glyph codes and order.
use std::path::PathBuf;

use mindustry_macros::annotations::base_processor::{BaseProcessor, ProcessingEnv};
use mindustry_macros::annotations::impl_::assets_process::AssetsProcess;

const GOLDEN: &str = include_str!("../../../oracle/golden/AssetsGen.txt");

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Mindustry-160.8")
}

#[test]
fn assets_match_java() {
    let model = AssetsProcess::model(&root(), |e| panic!("{e}")).unwrap();
    let mut out = Vec::new();
    for s in &model.sounds {
        out.push(format!("sound {} {} {}", s.name, s.id, s.path));
    }
    for s in &model.musics {
        out.push(format!("music {} {}", s.name, s.path));
    }
    for (a, b) in &model.tex {
        out.push(format!("tex {a} {b}"));
    }
    for (n, c) in &model.iconc {
        out.push(format!("iconc {n} {c}"));
    }
    for (n, c) in &model.glyphs {
        out.push(format!("glyph {n} {c}"));
    }
    out.push(format!("all {}", model.all.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",")));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {}", i + 1);
    }
    assert_eq!(out.len(), golden.len());
}

/// The generated modules parse (`write` parses them) and are written with `mod.rs`.
#[test]
fn assets_generate() {
    let out = std::env::temp_dir().join(format!("mindustry-macros-assets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let env = ProcessingEnv::new(root(), out.clone(), Vec::new());
    AssetsProcess.process(&env).unwrap();
    env.write_mod().unwrap();
    assert!(env.errors().is_empty(), "{:?}", env.errors());
    let m = std::fs::read_to_string(out.join("mod.rs")).unwrap();
    for t in ["Sounds", "Musics", "Iconc", "Tex"] {
        assert!(m.contains(&format!("::{t};")), "{m}");
    }
    let sounds = std::fs::read_to_string(out.join("sounds.rs")).unwrap();
    assert!(sounds.contains("pub fn shootMissile()"));
    let _ = std::fs::remove_dir_all(&out);
}
