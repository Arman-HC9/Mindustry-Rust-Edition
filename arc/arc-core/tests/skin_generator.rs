// port of: Arc-160.8/arc-core/test/SkinGenerator.java
//! Generates the `Tex` and `Icon` UI classes of a game from its raw sprites (`destination.dir` environment variable points
//! to the game root). Without that variable it does nothing, like the Java `main`.
use arc_core::files::fi::Fi;
use arc_core::files_class::FileType;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;

pub fn main() {
    let Some(destination) = OS::env("destination.dir") else { return };

    let path = Fi::get(&destination);
    let src = path.child("core").child("src").list()[0].clone();
    let dest = src.child("ui");
    let ui = path.child("core").child("assets-raw").child("sprites").child("ui");
    let icons = path.child("core").child("assets-raw").child("sprites").child("icons");
    let pack = format!("{}.ui", src.name());

    {
        let regions = ui
            .find_all_by(|f| f.ext_equals("png") && !f.name().ends_with(".9.png"))
            .map(|f| Strings::kebab_to_camel(&f.name_without_extension()));
        let patches = ui
            .find_all_by(|f| f.ext_equals("png") && f.name().ends_with(".9.png"))
            .map(|f| Strings::kebab_to_camel(&f.name().replace(".9.png", "")));

        let mut loading = String::new();
        for fi in ui.find_all_by(|f| f.ext_equals("png")).iter() {
            let name = fi.name_without_extension().replace(".9", "");
            loading.push_str(&format!("        {} = Core.atlas.getDrawable(\"{name}\");\n", Strings::kebab_to_camel(&name)));
        }

        let mut template = Fi::with_type("textemplate", FileType::internal).read_string();
        template = template
            .replace("%package%", &pack)
            .replace("%patches%", &patches.to_string_sep(", "))
            .replace("%regions%", &regions.to_string_sep(", "))
            .replace("%load%", &loading);

        dest.child("Tex.java").write_string(&template);
        Log::info("Done with base textures.", &[]);
    }

    {
        let iconfs = icons
            .find_all_by(|f| f.ext_equals("png") && f.name().starts_with("icon-"))
            .map(|f| Strings::kebab_to_camel(&f.name_without_extension().replace("icon-", "")));

        let mut loading = String::new();
        for fi in icons.find_all_by(|f| f.ext_equals("png")).iter() {
            let name = fi.name_without_extension();
            loading.push_str(&format!("        {} = Core.atlas.getDrawable(\"{name}\");\n", Strings::kebab_to_camel(&name.replace("icon-", ""))));
        }

        let mut template = Fi::with_type("icontemplate", FileType::internal).read_string();
        template = template.replace("%package%", &pack).replace("%regions%", &iconfs.to_string_sep(", ")).replace("%load%", &loading);

        dest.child("Icon.java").write_string(&template);
        Log::info("Done with base icons.", &[]);
    }
}

/// `main` without `destination.dir` is a no-op.
#[test]
fn skin_generator_without_destination() {
    if OS::env("destination.dir").is_none() {
        main();
    }
}
