// no Java equivalent: the Gradle `pack` task of `Mindustry-160.8/tools/build.gradle`

//! `mindustry-tools pack [output dir]`: regenerates the sprite atlas. Copies `assets-raw/sprites` into `assets-raw/sprites_out`, runs the
//! `ImagePacker` in `sprites_out/generated`, moves `ui/icons` into `ui`, antialiases every sprite, and packs the 4096 atlas (and the 2048
//! fallback one) with the texture packer into `<output>/sprites` (default `resources/sprites`).

use std::path::{Path, PathBuf};

use arc_core::files::fi::Fi;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::util::log::Log;
use arc_ext_packer::packer::texture_packer::TexturePacker;

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let p = e.path();
        if p.is_dir() {
            walk(&p, out);
        } else {
            out.push(p);
        }
    }
}

/// The root of the repository (where `assets-raw/` is).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().expect("repository root")
}

/// `pack`
pub fn main(args: &[String]) {
    let root = root();
    let sprites_out = root.join("assets-raw/sprites_out");
    let gen_folder = sprites_out.join("generated");
    let output = args.first().map(PathBuf::from).unwrap_or_else(|| root.join("resources/sprites"));

    // cleanup old sprites
    let _ = std::fs::remove_dir_all(&sprites_out);

    // copy in new sprites
    copy_dir(&root.join("assets-raw/sprites"), &sprites_out).expect("copy sprites");

    // run generation task; generate all needed sprites
    std::fs::create_dir_all(&gen_folder).unwrap();
    std::env::set_current_dir(&gen_folder).unwrap();
    crate::tools::image_packer::main();
    std::env::set_current_dir(&root).unwrap();

    let icons = sprites_out.join("ui/icons");
    if icons.exists() {
        copy_dir(&icons, &sprites_out.join("ui")).unwrap();
        std::fs::remove_dir_all(&icons).unwrap();
    }

    // antialias everything except UI elements
    let start = std::time::Instant::now();
    let mut files = Vec::new();
    walk(&sprites_out, &mut files);
    for file in files {
        let s = file.to_string_lossy().replace('\\', "/");
        if file.extension().and_then(|e| e.to_str()) != Some("png") {
            continue;
        }
        if s.contains(".9.png") || s.contains("aaaa") {
            continue;
        }
        let fi = Fi::new(&s);
        let mut result = Pixmap::new_file(&fi);
        Pixmaps::antialias(&mut result);
        fi.write_png(&result);
        result.dispose();
    }
    Log::info("Time taken for AA: @ seconds", &[&(start.elapsed().as_millis() as f32 / 1000.0)]);

    Log::info("Packing normal 4096 sprites...", &[]);
    // pack normal sprites
    TexturePacker::process(&sprites_out.to_string_lossy(), &output.to_string_lossy(), "sprites.aatls");

    // the generator writes `block_colors` next to the Java atlas (`core/assets/sprites`): it belongs to the output folder here
    let colors = root.join("assets/sprites/block_colors.png");
    if colors.exists() {
        std::fs::create_dir_all(&output).unwrap();
        std::fs::copy(&colors, output.join("block_colors.png")).unwrap();
        std::fs::remove_file(&colors).unwrap();
    }

    Log::info("Packing fallback 2048 sprites...", &[]);
    // replace config file contents
    let mut all = Vec::new();
    walk(&sprites_out, &mut all);
    for f in all {
        if f.extension().and_then(|e| e.to_str()) == Some("json") {
            let text = std::fs::read_to_string(&f).unwrap();
            std::fs::write(&f, text.replace("4096", "2048")).unwrap();
        }
    }
    TexturePacker::process(&sprites_out.to_string_lossy(), &output.join("fallback").to_string_lossy(), "sprites.aatls");
}
