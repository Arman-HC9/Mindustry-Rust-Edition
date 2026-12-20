//! Keeps the generated snapshots of tests/gen current: structs.rs (StructProcess on tests/fixtures/structs.rs, used by
//! oracle_struct.rs) and the arc-only AssetsProcess modules (compiled by assets_compile.rs).
use std::path::PathBuf;

use mindustry_macros::annotations::base_processor::{BaseProcessor, ProcessingEnv, SourceUnit};
use mindustry_macros::annotations::impl_::struct_process::StructProcess;

fn generate() -> String {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests");
    let text = std::fs::read_to_string(dir.join("fixtures/structs.rs")).unwrap();
    let unit = SourceUnit::parse(dir.join("fixtures/structs.rs"), vec!["fixtures".into()], &text).unwrap();
    let out = std::env::temp_dir().join(format!("mindustry-macros-structs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let env = ProcessingEnv::new(PathBuf::new(), out.clone(), vec![unit]);
    StructProcess.process(&env).unwrap();
    assert!(env.errors().is_empty(), "{:?}", env.errors());
    let mut files: Vec<PathBuf> = std::fs::read_dir(&out).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let mut all = String::new();
    for f in files {
        all.push_str(&std::fs::read_to_string(&f).unwrap());
        all.push('\n');
    }
    let _ = std::fs::remove_dir_all(&out);
    all
}

#[test]
fn snapshot_is_current() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/gen/structs.rs");
    let generated = generate();
    let current = std::fs::read_to_string(&path).unwrap_or_default();
    if generated != current {
        std::fs::write(&path, &generated).unwrap();
        panic!("tests/gen/structs.rs was out of date and has been regenerated: run the tests again");
    }
}

/// The arc-only modules of AssetsProcess (Sounds, Musics, Tex, Iconc), compiled by tests/assets_compile.rs.
#[test]
fn asset_snapshots_are_current() {
    use mindustry_macros::annotations::impl_::assets_process::AssetsProcess;
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let out = std::env::temp_dir().join(format!("mindustry-macros-assets-snap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let env = ProcessingEnv::new(dir.join("../../../Mindustry-160.8"), out.clone(), Vec::new());
    AssetsProcess.process(&env).unwrap();
    let mut stale = Vec::new();
    for name in ["sounds", "musics", "tex", "iconc"] {
        let generated = std::fs::read_to_string(out.join(format!("{name}.rs"))).unwrap();
        let path = dir.join(format!("tests/gen/{name}.rs"));
        if std::fs::read_to_string(&path).unwrap_or_default() != generated {
            std::fs::write(&path, generated).unwrap();
            stale.push(name);
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(stale.is_empty(), "regenerated tests/gen/{stale:?}: run the tests again");
}
