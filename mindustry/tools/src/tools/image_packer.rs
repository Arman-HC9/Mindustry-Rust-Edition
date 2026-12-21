// port of: Mindustry-160.8/tools/src/mindustry/tools/ImagePacker.java

//! `ImagePacker`: generates the derived sprites (outlines, team colors, unit/block icons, wrecks...) into `sprites_out`
//! with the headless game as the source of truth (which regions every content wants), and updates `icons.properties`.
//!
//! Port notes: the Java `Core.atlas` is a `TextureAtlas` subclass that lazily loads PNGs; the Rust atlas is a plain
//! `TextureAtlas` filled with one region per PNG (the pixmaps stay in `CACHE`, loaded on first use of `get`); a name that is not
//! a sprite finds the atlas' `error` region, which is "not found" (the Java `GenRegion.invalid`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::texture_atlas::{AtlasRegion, TextureAtlas};
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::rt::jio::{DataInput, DataInputStream, DataOutput, DataOutputStream};
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;
use mindustry::ctype::content::ContentExt;
use mindustry::ctype::content_type::ContentType;
use mindustry::ctype::unlockable_content::UnlockableExt;
use mindustry::ctype::unlockable_content::UnlockableContent;
use mindustry::logic::global_vars::GlobalVars;
use mindustry::vars::Vars;

use crate::tools::generators;
use crate::tools::headless_setup;

/// `PackIndex`
pub struct PackIndex {
    pub pixmap: Option<Pixmap>,
    pub file: Fi,
}

thread_local! {
    /// `cache`
    static CACHE: RefCell<HashMap<String, PackIndex>> = RefCell::new(HashMap::new());
}

/// The folder of the generated sprites (what Gradle runs the tool in: `sprites_out/generated`).
const SPRITES_OUT: &str = "../../../assets-raw/sprites_out";

/// `main(String[] args)`
pub fn main() {
    Vars::set_headless(true);

    fix_subdirectory("blocks/environment/character-overlay");
    fix_subdirectory("blocks/environment/rune-overlay");

    let level = Log::level();
    Log::set_level(arc_core::util::log::LogLevel::none);
    headless_setup::setup_content_only();
    Log::set_level(level);

    Fi::get(SPRITES_OUT).walk(&mut |path| {
        if !path.ext_equals("png") {
            return;
        }
        let name = path.name_without_extension();
        CACHE.with(|c| c.borrow_mut().insert(name, PackIndex { pixmap: None, file: path }));
    });

    // the fake atlas: one region per sprite (size read from the image), the `error` region for anything else
    let atlas = TextureAtlas::new();
    let names: Vec<String> = CACHE.with(|c| c.borrow().keys().cloned().collect());
    for name in names {
        let (w, h) = {
            let pix = CACHE.with(|c| {
                let mut c = c.borrow_mut();
                let index = c.get_mut(&name).unwrap();
                index.pixmap.get_or_insert_with(|| Pixmap::new_file(&index.file)).copy()
            });
            (pix.width, pix.height)
        };
        let mut region = TextureRegion::new();
        region.width = w;
        region.height = h;
        region.u = 0.0;
        region.v = 0.0;
        region.u2 = 1.0;
        region.v2 = 1.0;
        region.atlas = Some(Rc::new(AtlasRegion { name: name.clone(), original_width: w, original_height: h, packed_width: w, packed_height: h, ..AtlasRegion::default() }));
        atlas.put_region(&name, region);
    }
    atlas.set_error_region("error");
    Core::set_atlas(Rc::new(atlas));

    Draw::set_scl(1.0 / Core::atlas().find("scale_marker").width as f32);

    Time::mark();
    Vars::content().load();
    generators::run();
    Log::info("&ly[Generator]&lc Total time to generate: &lg@&lcms", &[&Time::elapsed()]);

    // write icons to icons.properties

    // format:
    // character-ID=contentname:texture-name
    let iconfile = Fi::get("../../../assets/icons/icons.properties");
    let mut map: Vec<(String, String)> = Vec::new();
    for line in iconfile.read_string().lines() {
        if line.trim().is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            map.push((k.trim().to_string(), v.to_string()));
        }
    }

    let mut content2id: HashMap<String, String> = HashMap::new();
    for (key, val) in &map {
        content2id.insert(val.split('|').next().unwrap_or("").to_string(), key.clone());
    }

    let mut cont: Vec<&'static dyn mindustry::ctype::content::ContentT> = Vec::new();
    for t in [ContentType::block, ContentType::item, ContentType::liquid, ContentType::unit, ContentType::status] {
        cont.extend(Vars::content().get_by(t).iter().copied());
    }
    cont.retain(|u| {
        let is_construct = u.find_class::<mindustry::world::blocks::construct_block::ConstructBlock>().is_some();
        let is_air = u.find_class::<mindustry::world::block::Block>().is_some_and(|b| b.is_air());
        let internal = u.find_class::<mindustry::type_::unit_type::UnitType>().is_some_and(|t| t.internal.get());
        !(is_construct || is_air || internal)
    });

    let mut minid = 0xF8FF;
    for (key, _) in &map {
        minid = std::cmp::min(key.parse::<i32>().expect("NumberFormatException") - 1, minid);
    }

    for c in &cont {
        let u = c.find_class::<UnlockableContent>().unwrap();
        if !content2id.contains_key(&u.name) {
            map.push((minid.to_string(), format!("{}|{}", u.name, texname(*c))));
            minid -= 1;
        }
    }

    let mut out = String::new();
    for (key, val) in &map {
        out.push_str(&format!("{key}={val}\n"));
    }
    iconfile.write_string(&out);

    // now, write the IDs to logicids.dat

    // don't write to the file unless I'm packing, because logic IDs rarely change and I don't want merge conflicts from PRs
    if OS::get().username.clone().as_deref() != Some("anuke") {
        return;
    }

    // format: ([content type (byte)] [content count (short)] (repeat [name (string)])) until EOF
    let logicidfile = Fi::get("../../../assets/logicids.dat");

    let mut lookup_cont: Vec<&'static dyn mindustry::ctype::content::ContentT> = Vec::new();
    for t in GlobalVars::writableLookableContent {
        lookup_cont.extend(Vars::content().get_by(t).iter().copied().filter(|c| c.logic_visible()));
    }

    let n = ContentType::values().len();
    let mut registered: Vec<HashMap<String, i32>> = (0..n).map(|_| HashMap::new()).collect();
    let mut id_to_content: Vec<std::collections::BTreeMap<i32, String>> = (0..n).map(|_| Default::default()).collect();

    if logicidfile.exists() {
        let mut input = DataInputStream::new(logicidfile.read_byte_stream());
        for ctype in GlobalVars::writableLookableContent {
            let amount = input.read_short().expect("EOF");
            for i in 0..amount as i32 {
                let name = input.read_utf().expect("EOF");
                if Vars::content().get_by_name(ctype, Some(&name)).is_some() {
                    registered[ctype.ordinal() as usize].insert(name.clone(), i);
                    id_to_content[ctype.ordinal() as usize].insert(i, name);
                }
            }
        }
    }

    // map stuff that hasn't been mapped yet
    for c in &lookup_cont {
        let ctype = c.get_content_type().ordinal() as usize;
        let name = c.find_class::<UnlockableContent>().unwrap().name.clone();
        if !registered[ctype].contains_key(&name) {
            let mut next_id = 0;
            // find next ID - this is O(N) but content counts are so low that I don't really care
            // checking the last ID doesn't work because there might be "holes"
            for other in &lookup_cont {
                if !id_to_content[ctype].contains_key(&(other.find_class::<mindustry::ctype::content::Content>().unwrap().id.get() as i32 + 1)) {
                    next_id = other.find_class::<mindustry::ctype::content::Content>().unwrap().id.get() as i32 + 1;
                    break;
                }
            }

            id_to_content[ctype].insert(next_id, name.clone());
            registered[ctype].insert(name, next_id);
        }
    }

    // write the resulting IDs
    let mut out = DataOutputStream::new(Vec::<u8>::new());
    for t in GlobalVars::writableLookableContent {
        let mut all: Vec<&String> = id_to_content[t.ordinal() as usize].values().collect();
        all.sort_by_key(|u| registered[t.ordinal() as usize][*u]);
        out.write_short(all.len() as i32).unwrap();
        for u in all {
            out.write_utf(u).unwrap();
        }
    }
    let bytes = out.into_inner();
    logicidfile.write_bytes(&bytes);
}

/// `fixSubdirectory(String dir)`
fn fix_subdirectory(dir: &str) {
    let folder = Fi::get(&format!("{SPRITES_OUT}/{dir}"));
    let parent = folder.parent();
    folder.walk(&mut |fi| {
        fi.move_to(&parent.child(&fi.name()));
    });
    folder.delete();
}

/// `texname(UnlockableContent c)`
fn texname(c: &dyn mindustry::ctype::content::ContentT) -> String {
    format!("{}-{}-ui", c.get_content_type().name(), c.find_class::<UnlockableContent>().unwrap().name)
}

/// `generate(String name, Runnable run)`
pub fn generate(name: &str, run: impl FnOnce()) {
    Time::mark();
    run();
    Log::info("&ly[Generator]&lc Time to generate &lm@&lc: &lg@&lcms", &[&name, &Time::elapsed()]);
}

/// `get(String name)`
pub fn get(name: &str) -> Pixmap {
    get_region(&Core::atlas().find(name))
}

/// `has(String name)`
pub fn has(name: &str) -> bool {
    Core::atlas().has(name)
}

/// `get(TextureRegion region)`
pub fn get_region(region: &TextureRegion) -> Pixmap {
    validate(region);

    let name = region.as_atlas().name.clone();
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let index = c.get_mut(&name).unwrap();
        index.pixmap.get_or_insert_with(|| Pixmap::new_file(&index.file)).copy()
    })
}

/// `save(Pixmap pix, String path)`
pub fn save(pix: &Pixmap, path: &str) {
    Fi::get(&format!("{path}.png")).write_png(pix);
}

/// `drawCenter(Pixmap pix, Pixmap other)`
pub fn draw_center(pix: &mut Pixmap, other: &Pixmap) {
    pix.draw_at_blend(other, pix.width / 2 - other.width / 2, pix.height / 2 - other.height / 2, true);
}

/// `saveScaled(Pixmap pix, String name, int size)`
pub fn save_scaled(pix: &Pixmap, name: &str, size: i32) {
    let mut scaled = Pixmap::new(size, size);
    // TODO bad linear scaling
    scaled.draw_full_fb(pix, 0, 0, pix.width, pix.height, 0, 0, size, size, true, true);
    save(&scaled, name);
}

/// `drawScaledFit(Pixmap base, Pixmap image)`
pub fn draw_scaled_fit(base: &mut Pixmap, image: &Pixmap) {
    let size = Scaling::fit.apply(image.width as f32, image.height as f32, base.width as f32, base.height as f32);
    let (wx, wy) = (size.x as i32, size.y as i32);
    // TODO bad linear scaling
    base.draw_full_fb(image, 0, 0, image.width, image.height, base.width / 2 - wx / 2, base.height / 2 - wy / 2, wx, wy, true, true);
}

/// `delete(String name)`: deletes the sprite file of a region.
pub fn delete(name: &str) {
    path_of(&Core::atlas().find(name)).delete();
}

/// `replace(String name, Pixmap image)`
pub fn replace(name: &str, image: &Pixmap) {
    replace_path(name, name, image);
}

/// `replace(String path, String name, Pixmap image)`
pub fn replace_path(path: &str, name: &str, image: &Pixmap) {
    Fi::get(&format!("{path}.png")).write_png(image);
    path_of(&Core::atlas().find(name)).delete();
}

/// `replace(TextureRegion region, Pixmap image)`
pub fn replace_region(region: &TextureRegion, image: &Pixmap) {
    replace(&region.as_atlas().name, image);
}

/// `err(String message, Object... args)`
pub fn err(message: &str) -> ! {
    panic!("IllegalArgumentException: {message}");
}

/// `validate(TextureRegion region)`
pub fn validate(region: &TextureRegion) {
    if !region.found() {
        err(&format!("Region does not exist: {}", region.as_atlas().name));
    }
}

/// `GenRegion.path`: the sprite file of a region.
pub fn path_of(region: &TextureRegion) -> Fi {
    let name = region.as_atlas().name.clone();
    CACHE.with(|c| c.borrow().get(&name).map(|i| i.file.clone())).unwrap_or_else(|| Fi::get(&format!("{SPRITES_OUT}/{name}.png")))
}
