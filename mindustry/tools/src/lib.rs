//! Rust port of Mindustry's build tools (`Mindustry-160.8/tools`): the sprite generation, map fixer, icon converter and schema/script
//! generators. The binary `mindustry-tools <tool> [args]` runs them (the Java ones are Gradle tasks with a `main`).

// @generated-mods-begin
pub mod tools;
// @generated-mods-end

/// `mindustry-tools <tool> [args]`: the `main` of each tool (the Java ones are Gradle tasks).
pub fn run(args: Vec<String>) {
    match args.first().map(|s| s.as_str()) {
        Some("map-fixer") => tools::map_fixer::main(),
        Some("image-packer") => tools::image_packer::main(),
        Some("load-save") => tools::load_save::main(&args[1..]),
        Some("dump-save") => tools::dump_save::main(&args[1..]),
        Some("dump-content") => tools::dump_content::main(&args[1..]),
        Some("run-save") => tools::run_save::main(&args[1..]),
        Some("pack") => tools::pack::main(&args[1..]),
        Some("icon-converter") => tools::icon_converter::IconConverter::main(),
        other => {
            eprintln!("usage: mindustry-tools <map-fixer|icon-converter|...> (got {other:?})");
            std::process::exit(2);
        }
    }
}
