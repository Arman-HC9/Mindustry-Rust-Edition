// port of: Mindustry-160.8/core/src/mindustry/game/Schematics.java

//! Port notes: `overwrite`/`saveChanges` replace the shared `Rc<Schematic>` instead of mutating it; the loadouts are kept in insertion
//! order instead of Java's identity-hash order. `write` mutates the schematic's tags like Java (`labels`, `contentMap`). The JSON tags are written with
//! arc's JsonWriter in the `minimal` output of `JsonIO.json`, iterating the same `IntMap`/`ObjectIntMap` as Java.

use std::io::{Read, Write};

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::math::geom::point2::Point2;
use arc_core::rt::jio::{DataInput, DataInputStream, DataOutput, DataOutputStream};
use arc_core::rt::zip::{DeflaterOutputStream, InflaterInputStream};
use arc_core::struct_::int_map::IntMap;
use arc_core::struct_::object_int_map::ObjectIntMap;
use arc_core::struct_::ordered_set::OrderedSet;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::serialization::base64_coder::Base64Coder;
use arc_core::util::serialization::base_json_writer::{BaseJsonWriter, JsonPrimitive};
use arc_core::util::serialization::json_reader::JsonReader;
use arc_core::util::serialization::json_writer::JsonWriter;

use arc_core::math::mathf::Mathf;

use crate::content::blocks::Blocks;
use crate::ctype::content::{ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::game::schematic::{Schematic, Stile};
use crate::io::save_file_reader::SaveFileReader;
use crate::io::type_io::{JObj, TypeIO};
use crate::entities::units::build_plan::BuildPlan;
use crate::game::team::Team;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::{CoreBlock, CoreBuild};
use crate::world::block::BlockT;

const HEADER: &[u8] = b"msch";
const VERSION: i32 = 1;
const LIMIT_SCHEMATIC_SIZE: bool = true;

fn is<T: 'static>(b: &'static dyn BlockT) -> bool {
    (b as &dyn ContentT).find_class::<T>().is_some()
}

fn io_err(msg: &str) -> std::io::Error {
    std::io::Error::other(msg.to_string())
}

/// `Schematics` (the .msch format)
pub struct Schematics {
    all: std::cell::RefCell<Vec<std::rc::Rc<Schematic>>>,
    /// `loadouts` (insertion order instead of Java's identity-hash order)
    loadouts: std::cell::RefCell<Vec<(&'static dyn BlockT, Vec<std::rc::Rc<Schematic>>)>>,
    default_loadouts: std::cell::RefCell<Vec<(&'static dyn BlockT, std::rc::Rc<Schematic>)>>,
    /// `previews`: the frame buffer of each schematic (identity of the shared schematic), in insertion order
    previews: std::cell::RefCell<Vec<(std::rc::Rc<Schematic>, arc_core::graphics::gl::frame_buffer::FrameBuffer)>>,
    errored: std::cell::RefCell<Vec<std::rc::Rc<Schematic>>>,
    shadow_buffer: std::cell::RefCell<Option<arc_core::graphics::gl::frame_buffer::FrameBuffer>>,
}

impl Schematics {
    /// `new Schematics()`
    pub fn new() -> Schematics {
        Schematics { all: Default::default(), loadouts: Default::default(), default_loadouts: Default::default(), previews: Default::default(), errored: Default::default(), shadow_buffer: Default::default() }
    }

    /// `load()`: load all schematics in the folder immediately.
    pub fn load(&self) {
        self.all.borrow_mut().clear();

        self.load_loadouts();

        let mut files = Vec::new();
        Vars::schematic_directory().walk(&mut |file| files.push(file));
        for file in files {
            if file.ext_equals(Vars::schematicExtension) {
                self.load_file(&file, None);
            }
        }

        // (`platform.getWorkshopContent`: Steam, deferred)

        // mod-specific schematics, cannot be removed
        if let Some(mods) = Vars::mods_opt() {
            mods.list_files("schematics", |mod_, file| {
                self.load_file(file, Some(mod_.clone()));
            });
        }

        self.sort_all();
    }

    fn sort_all(&self) {
        // Seq.sort() is a stable merge sort on `Comparable`
        self.all.borrow_mut().sort_by(|a, b| a.compare_to(b).cmp(&0));
    }

    fn load_loadouts(&self) {
        use crate::content::loadouts::Loadouts;
        for s in [Loadouts::basic_shard(), Loadouts::basic_foundation(), Loadouts::basic_nucleus(), Loadouts::basic_bastion()] {
            self.check_loadout(&s, false);
        }
    }

    /// `overwrite(Schematic target, Schematic newSchematic)`: the target is replaced in the list by the new schematic (Java
    /// mutates the target in place; schematics are shared immutably here).
    pub fn overwrite(&self, target: &std::rc::Rc<Schematic>, mut new_schematic: Schematic) -> std::rc::Rc<Schematic> {
        self.dispose_preview(target);
        new_schematic.labels = target.labels.clone();
        new_schematic.tags.put_all(&target.tags);
        new_schematic.file = target.file.clone();

        for (_, list) in self.loadouts.borrow_mut().iter_mut() {
            list.retain(|x| !std::rc::Rc::ptr_eq(x, target));
        }
        let file = new_schematic.file.clone();
        if let Some(file) = &file {
            if let Err(e) = Self::write_file(&mut new_schematic, file) {
                arc_core::util::log::Log::err("Failed to overwrite schematic '@' (@)", &[&new_schematic.name(), &file.path()]);
                arc_core::util::log::Log::err("@", &[&e]);
                if let Some(ui) = Vars::ui_opt() {
                    ui.show_exception("", e);
                }
            }
        }
        let new_rc = std::rc::Rc::new(new_schematic);
        for s in self.all.borrow_mut().iter_mut() {
            if std::rc::Rc::ptr_eq(s, target) {
                *s = new_rc.clone();
            }
        }
        self.check_loadout(&new_rc, true);
        new_rc
    }

    /// `loadFile(Fi file)`, then `s.mod = mod`
    fn load_file(&self, file: &Fi, mod_: Option<std::rc::Rc<crate::mod_::mods::LoadedMod>>) -> Option<std::rc::Rc<Schematic>> {
        if file.extension() != Vars::schematicExtension {
            return None;
        }

        match Self::read_file(file) {
            Ok(mut s) => {
                // external file from workshop
                if let Some(f) = &s.file {
                    if f.parent() != Vars::schematic_directory() {
                        s.tags.put("steamid".to_string(), f.parent().name());
                    }
                }
                s.mod_ = mod_;
                let s = std::rc::Rc::new(s);
                self.all.borrow_mut().push(s.clone());
                self.check_loadout(&s, true);
                Some(s)
            }
            Err(e) => {
                arc_core::util::log::Log::err("Failed to read schematic from file '@'", &[&file.path()]);
                arc_core::util::log::Log::err_throwable(&e.into());
                None
            }
        }
    }

    /// `Schematic.save()` after a change of the labels/tags: Java mutates the shared schematic, here the change is applied to a
    /// copy that replaces the target in the list (and its file is rewritten). Returns the new shared schematic.
    pub fn modify(&self, target: &std::rc::Rc<Schematic>, change: impl FnOnce(&mut Schematic)) -> std::rc::Rc<Schematic> {
        let mut copy = target.copy_data();
        change(&mut copy);
        self.dispose_preview(target);
        if let Some(file) = copy.file.clone() {
            if let Err(e) = Self::write_file(&mut copy, &file) {
                if let Some(ui) = Vars::ui_opt() {
                    ui.show_exception("", e);
                }
            }
        }
        let new_rc = std::rc::Rc::new(copy);
        for x in self.all.borrow_mut().iter_mut() {
            if std::rc::Rc::ptr_eq(x, target) {
                *x = new_rc.clone();
            }
        }
        for (_, list) in self.loadouts.borrow_mut().iter_mut() {
            for x in list.iter_mut() {
                if std::rc::Rc::ptr_eq(x, target) {
                    *x = new_rc.clone();
                }
            }
        }
        self.sort_all();
        new_rc
    }

    fn dispose_preview(&self, s: &std::rc::Rc<Schematic>) {
        let mut previews = self.previews.borrow_mut();
        if let Some(i) = previews.iter().position(|(k, _)| std::rc::Rc::ptr_eq(k, s)) {
            let (_, mut buffer) = previews.remove(i);
            buffer.dispose();
        }
    }

    /// `savePreview(Schematic schematic, Fi file)`
    pub fn save_preview(&self, schematic: &std::rc::Rc<Schematic>, file: &Fi) {
        use arc_core::graphics::pixmap::Pixmap;
        self.get_buffer(schematic);
        arc_core::graphics::g2d::draw::Draw::flush();
        let mut previews = self.previews.borrow_mut();
        if let Some((_, buffer)) = previews.iter_mut().find(|(k, _)| std::rc::Rc::ptr_eq(k, schematic)) {
            buffer.begin();
            let (w, h) = (buffer.get_width(), buffer.get_height());
            let pixels = arc_core::util::screen_utils::ScreenUtils::get_frame_buffer_pixels_area(0, 0, w, h, false);
            let pm = Pixmap::new(w, h);
            pm.pixels.as_mut_slice().copy_from_slice(&pixels);
            file.write_png(&pm);
            buffer.end();
        }
    }

    /// `getPreview(Schematic schematic)`
    pub fn get_preview(&self, schematic: &std::rc::Rc<Schematic>) -> std::rc::Rc<arc_core::graphics::texture::Texture> {
        let error_texture = || Core::assets().get_typed::<arc_core::graphics::texture::Texture>("sprites/error.png");
        if self.errored.borrow().iter().any(|e| std::rc::Rc::ptr_eq(e, schematic)) {
            return error_texture();
        }

        match arc_core::rt::throwable::try_catch(|| self.get_buffer(schematic)) {
            Ok(t) => t,
            Err(e) => {
                arc_core::util::log::Log::err(&format!("Failed to get preview for schematic '{}' ({:?})", schematic.name(), schematic.file.as_ref().map(|f| f.path())), &[]);
                arc_core::util::log::Log::err_throwable(&e);
                self.errored.borrow_mut().push(schematic.clone());
                error_texture()
            }
        }
    }

    /// `hasPreview(Schematic schematic)`
    pub fn has_preview(&self, schematic: &std::rc::Rc<Schematic>) -> bool {
        self.previews.borrow().iter().any(|(k, _)| std::rc::Rc::ptr_eq(k, schematic))
    }

    /// `getBuffer(Schematic schematic)`: the texture of the frame buffer holding the preview (made on first use).
    pub fn get_buffer(&self, schematic: &std::rc::Rc<Schematic>) -> std::rc::Rc<arc_core::graphics::texture::Texture> {
        use arc_core::graphics::color::Color;
        use arc_core::graphics::g2d::draw::Draw;
        use arc_core::graphics::g2d::fill::Fill;
        use arc_core::graphics::g2d::texture_region::TextureRegion;
        use arc_core::graphics::gl::frame_buffer::FrameBuffer;
        use arc_core::math::mat::Mat;

        const PADDING: i32 = 2;
        const RESOLUTION: i32 = 32;
        const MAX_PREVIEWS_MOBILE: usize = 32;

        // dispose unneeded previews to prevent memory outage errors.
        if Vars::mobile() && self.previews.borrow().len() > MAX_PREVIEWS_MOBILE {
            let mut previews = self.previews.borrow_mut();
            let extra = previews.len() - MAX_PREVIEWS_MOBILE;
            for (_, mut b) in previews.drain(..extra) {
                b.dispose();
            }
        }

        if !self.has_preview(schematic) {
            Draw::blend_reset();
            Draw::reset();
            let (m1, m2) = (Draw::proj(), Draw::trans());
            let mut buffer = FrameBuffer::new_size((schematic.width + PADDING) * RESOLUTION, (schematic.height + PADDING) * RESOLUTION);

            if self.shadow_buffer.borrow().is_none() {
                let size = Vars::max_schematic_size() + PADDING + 8;
                *self.shadow_buffer.borrow_mut() = Some(FrameBuffer::new_size(size, size));
            }
            let mut shadow_ref = self.shadow_buffer.borrow_mut();
            let shadow = shadow_ref.as_mut().unwrap();

            shadow.begin_clear(&Color::clear);

            Draw::trans_set(Mat::new().idt());
            Draw::proj_ortho(0.0, 0.0, shadow.get_width() as f32, shadow.get_height() as f32);

            Draw::color();
            for t in schematic.tiles.iter() {
                let size = t.block.size.get();
                let offsetx = -(size - 1) / 2;
                let offsety = -(size - 1) / 2;
                for dx in 0..size {
                    for dy in 0..size {
                        let wx = t.x as i32 + dx + offsetx;
                        let wy = t.y as i32 + dy + offsety;
                        Fill::square(PADDING as f32 / 2.0 + wx as f32 + 0.5, PADDING as f32 / 2.0 + wy as f32 + 0.5, 0.5);
                    }
                }
            }

            shadow.end();

            buffer.begin_clear(&Color::clear);

            Draw::proj_ortho(0.0, buffer.get_height() as f32, buffer.get_width() as f32, -(buffer.get_height() as f32));

            let tr1 = TextureRegion::new_texture_xywh(shadow.get_texture(), 0, 0, schematic.width + PADDING, schematic.height + PADDING);
            Draw::color_rgba(0.0, 0.0, 0.0, 1.0);
            Draw::rect_wh(&tr1, buffer.get_width() as f32 / 2.0, buffer.get_height() as f32 / 2.0, buffer.get_width() as f32, -(buffer.get_height() as f32));
            Draw::color();

            let plans: Vec<std::rc::Rc<BuildPlan>> = schematic
                .tiles
                .iter()
                .map(|t| {
                    let p = BuildPlan::new(t.x as i32, t.y as i32, t.rotation as i32, Some(t.block));
                    *p.config.borrow_mut() = t.config.clone();
                    p.preview.set(true);
                    std::rc::Rc::new(p)
                })
                .collect();

            Draw::flush();
            // scale each plan to fit schematic
            let ts = Vars::tilesize as f32;
            Draw::trans_set(Mat::new().idt().scale(RESOLUTION as f32 / ts, RESOLUTION as f32 / ts).translate(ts * 1.5, ts * 1.5));

            let each_plans = crate::input::input_handler::QueryEachable::new(None, vec![std::rc::Rc::new(std::cell::RefCell::new(plans.clone()))]);

            // draw plans
            for req in &plans {
                req.anim_scale.set(1.0);
                req.world_context.set(false);
                req.block.get().expect("block").draw_plan_region(req, &each_plans);
            }

            for req in &plans {
                req.block.get().expect("block").draw_plan_config_top(req, &each_plans);
            }

            // reset state
            if let Some(e) = Vars::empty_tile() {
                e.x.set(0);
                e.y.set(0);
            }

            Draw::flush();
            Draw::trans_set(Mat::new().idt());

            buffer.end();

            Draw::proj_set(&m1);
            Draw::trans_set(&m2);

            self.previews.borrow_mut().push((schematic.clone(), buffer));
        }

        self.previews.borrow().iter().find(|(k, _)| std::rc::Rc::ptr_eq(k, schematic)).map(|(_, b)| b.get_texture().clone()).expect("preview")
    }

    /// `all()`
    pub fn all(&self) -> Vec<std::rc::Rc<Schematic>> {
        self.all.borrow().clone()
    }

    /// `saveChanges(Schematic s)`: writes the schematic and returns the (possibly re-tagged) shared copy.
    pub fn save_changes(&self, s: &std::rc::Rc<Schematic>) -> std::rc::Rc<Schematic> {
        let mut out = s.clone();
        if let Some(file) = &s.file {
            let mut copy = s.copy_data();
            match Self::write_file(&mut copy, file) {
                Ok(()) => {
                    let copy = std::rc::Rc::new(copy);
                    for x in self.all.borrow_mut().iter_mut() {
                        if std::rc::Rc::ptr_eq(x, s) {
                            *x = copy.clone();
                        }
                    }
                    out = copy;
                }
                Err(e) => {
                    if let Some(ui) = Vars::ui_opt() {
                        ui.show_exception("", e);
                    }
                }
            }
        }
        self.sort_all();
        out
    }

    /// `toPlans(Schematic schem, int x, int y)`: build plans centered on the provided x,y coordinates.
    pub fn to_plans(&self, schem: &Schematic, x: i32, y: i32) -> Vec<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>> {
        self.to_plans_check_hidden(schem, x, y, true)
    }

    /// `toPlans(Schematic schem, int x, int y, boolean checkHidden)`
    pub fn to_plans_check_hidden(&self, schem: &Schematic, x: i32, y: i32, check_hidden: bool) -> Vec<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>> {
        use crate::ctype::unlockable_content::UnlockableExt;
        let mut plans: Vec<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>> = schem
            .tiles
            .iter()
            .map(|t| std::rc::Rc::new(crate::entities::units::build_plan::BuildPlan::new_config(t.x as i32 + x - schem.width / 2, t.y as i32 + y - schem.height / 2, t.rotation as i32, Some(t.block), t.config.clone())))
            .filter(|s| {
                let b = s.block();
                !((check_hidden && !b.is_visible() && !is::<CoreBlock>(b)) || !b.unlocked_now())
            })
            .collect();
        plans.sort_by_key(|s| -s.block().schematic_priority.get());
        plans
    }

    /// `getLoadouts(CoreBlock block)`: all the valid loadouts for a specific core type.
    pub fn get_loadouts(&self, block: &'static dyn BlockT) -> Vec<std::rc::Rc<Schematic>> {
        self.loadouts.borrow().iter().find(|(b, _)| std::ptr::addr_eq(*b as *const dyn BlockT, block as *const dyn BlockT)).map(|(_, l)| l.clone()).unwrap_or_default()
    }

    /// `loadouts.each` / iteration over the entries: (core block, its schematics)
    pub fn loadouts_entries(&self) -> Vec<(&'static dyn BlockT, Vec<std::rc::Rc<Schematic>>)> {
        self.loadouts.borrow().clone()
    }

    /// `getDefaultLoadout(CoreBlock block)`
    pub fn get_default_loadout(&self, block: &'static dyn BlockT) -> Option<std::rc::Rc<Schematic>> {
        self.default_loadouts.borrow().iter().find(|(b, _)| std::ptr::addr_eq(*b as *const dyn BlockT, block as *const dyn BlockT)).map(|(_, s)| s.clone())
    }

    /// `isDefaultLoadout(Schematic schem)`
    pub fn is_default_loadout(&self, schem: &std::rc::Rc<Schematic>) -> bool {
        self.default_loadouts.borrow().iter().any(|(_, s)| std::rc::Rc::ptr_eq(s, schem))
    }

    /// `checkLoadout(Schematic s, boolean customSchem)`: checks a schematic for deployment validity and adds it to the cache.
    fn check_loadout(&self, s: &std::rc::Rc<Schematic>, custom_schem: bool) {
        use crate::ctype::unlockable_content::UnlockableExt;
        let Some(core) = s.tiles.iter().find(|t| is::<CoreBlock>(t.block)) else { return };
        let cores = s.tiles.iter().filter(|t| is::<CoreBlock>(t.block)).count();
        let max_size = Self::get_max_launch_size(core.block);

        // make sure a core exists, and that the schematic is small enough.
        if custom_schem
            && (s.width > max_size
                || s.height > max_size
                || s.tiles.iter().any(|t| std::ptr::eq(t.block.build_visibility.get(), crate::world::meta::build_visibility::BuildVisibility::sandboxOnly()) || !t.block.unlocked())
                || cores > 1)
        {
            return;
        }

        // place in the cache
        let block = core.block;
        {
            let mut loadouts = self.loadouts.borrow_mut();
            match loadouts.iter_mut().find(|(b, _)| std::ptr::addr_eq(*b as *const dyn BlockT, block as *const dyn BlockT)) {
                Some((_, l)) => l.push(s.clone()),
                None => loadouts.push((block, vec![s.clone()])),
            }
        }

        // save non-custom loadout
        if !custom_schem {
            let mut d = self.default_loadouts.borrow_mut();
            match d.iter_mut().find(|(b, _)| std::ptr::addr_eq(*b as *const dyn BlockT, block as *const dyn BlockT)) {
                Some((_, x)) => *x = s.clone(),
                None => d.push((block, s.clone())),
            }
        }
    }

    /// `getMaxLaunchSize(Block block)`
    pub fn get_max_launch_size(block: &'static dyn BlockT) -> i32 {
        block.size.get() + Vars::maxLoadoutSchematicPad * 2
    }

    /// `findFile(String schematicName)`
    fn find_file(&self, schematic_name: &str) -> Fi {
        let name = if schematic_name.is_empty() { "empty" } else { schematic_name };
        let mut index = 0;
        loop {
            let result = Vars::schematic_directory().child(&format!("{}{}.{}", name, if index == 0 { String::new() } else { format!("_{}", index) }, Vars::schematicExtension));
            index += 1;
            if !result.exists() {
                return result;
            }
        }
    }

    /// `add(Schematic schematic)`: adds a schematic to the list, also copying it into the files.
    pub fn add(&self, mut schematic: Schematic) -> std::rc::Rc<Schematic> {
        let file = self.find_file(&arc_core::util::strings::Strings::sanitize_filename(&schematic.name()));
        match Self::write_file(&mut schematic, &file) {
            Ok(()) => schematic.file = Some(file),
            Err(e) => {
                arc_core::util::log::Log::err("@", &[&e]);
                if let Some(ui) = Vars::ui_opt() {
                    ui.show_exception("", e);
                }
            }
        }
        let s = std::rc::Rc::new(schematic);
        self.all.borrow_mut().push(s.clone());
        self.check_loadout(&s, true);
        self.sort_all();
        s
    }

    /// `remove(Schematic s)`
    pub fn remove(&self, s: &std::rc::Rc<Schematic>) {
        self.dispose_preview(s);
        self.all.borrow_mut().retain(|x| !std::rc::Rc::ptr_eq(x, s));
        for (_, seq) in self.loadouts.borrow_mut().iter_mut() {
            seq.retain(|x| !std::rc::Rc::ptr_eq(x, s));
        }
        if let Some(f) = &s.file {
            f.delete();
        }
        self.sort_all();
    }

    /// `create(int x, int y, int x2, int y2)`: creates a schematic from a world selection.
    pub fn create(&self, x: i32, y: i32, x2: i32, y2: i32) -> Schematic {
        let team = if Vars::headless() { None } else { Some(Vars::player().team()) };
        let result = crate::input::placement::Placement::normalize_area(x, y, x2, y2, 0, false, Vars::max_schematic_size());
        let (mut x, mut y, mut x2, mut y2) = (result.x, result.y, result.x2, result.y2);

        let (ox, oy, ox2, oy2) = (x, y, x2, y2);

        let real_block = |b: &std::rc::Rc<dyn crate::gen_::Buildingc>| -> &'static dyn BlockT {
            match (b.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::construct_block::ConstructBlock>() {
                Some(_) => crate::world::blocks::construct_block::ConstructBuild::of(&**b).current.get(),
                None => b.block(),
            }
        };

        let (mut minx, mut miny, mut maxx, mut maxy) = (x2, y2, x, y);
        let mut found = false;
        for cx in x..=x2 {
            for cy in y..=y2 {
                let linked = Vars::world().build(cx, cy);
                if let Some(linked) = &linked {
                    if !linked.is_discovered(team) || !linked.was_visible() {
                        continue;
                    }
                    let rb = real_block(linked);
                    if rb.is_visible() || is::<CoreBlock>(rb) {
                        let top = rb.size.get() / 2;
                        let bot = if rb.size.get() % 2 == 1 { -rb.size.get() / 2 } else { -(rb.size.get() - 1) / 2 };
                        minx = (linked.tile_x() + bot).min(minx);
                        miny = (linked.tile_y() + bot).min(miny);
                        maxx = (linked.tile_x() + top).max(maxx);
                        maxy = (linked.tile_y() + top).max(maxy);
                        found = true;
                    }
                }
            }
        }

        if found {
            x = minx;
            y = miny;
            x2 = maxx;
            y2 = maxy;
        } else {
            return Schematic::new(Vec::new(), StringMap::new(), 1, 1);
        }

        let (width, height) = (x2 - x + 1, y2 - y + 1);
        let (offset_x, offset_y) = (-x, -y);
        let mut counted = std::collections::HashSet::new();
        let mut tiles = Vec::new();
        for cx in ox..=ox2 {
            for cy in oy..=oy2 {
                let Some(tile) = Vars::world().build(cx, cy) else { continue };
                if !tile.is_discovered(team) || !tile.was_visible() {
                    continue;
                }
                let rb = real_block(&tile);
                if !counted.contains(&tile.pos()) && (rb.is_visible() || is::<CoreBlock>(rb)) {
                    let config = if (tile.block() as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::construct_block::ConstructBlock>().is_some() {
                        crate::world::blocks::construct_block::ConstructBuild::of(&*tile).last_config.borrow().clone()
                    } else {
                        tile.config()
                    };
                    tiles.push(Stile::new(rb, tile.tile_x() + offset_x, tile.tile_y() + offset_y, config, tile.rotation() as i8));
                    counted.insert(tile.pos());
                }
            }
        }

        Schematic::new(tiles, StringMap::new(), width, height)
    }

    /// `writeBase64(Schematic schematic)`: converts a schematic to base64. Note that the result of this will always start with 'bXNjaAB'.
    pub fn write_base64(&self, schematic: &mut Schematic) -> String {
        let mut out: Vec<u8> = Vec::with_capacity(1024);
        Self::write(schematic, &mut out).expect("IOException");
        Base64Coder::encode(&out)
    }

    /// Places the last launch loadout at the coordinates and fills it with the launch resources.
    pub fn place_launch_loadout(x: i32, y: i32) {
        let state = Vars::state();
        Self::place_loadout_team(&Vars::universe().get_last_loadout(), x, y, state.rules.default_team);
        let tile = Vars::world().tile(x, y).unwrap();
        let build = tile.build().unwrap_or_else(|| panic!("RuntimeException: No core at loadout coordinates!"));
        build.items().as_ref().expect("NullPointerException: items").add_seq(&Vars::universe().get_launch_resources());
    }

    /// `placeLoadout(Schematic schem, int x, int y)`
    pub fn place_loadout(schem: &Schematic, x: i32, y: i32) {
        Self::place_loadout_team(schem, x, y, Vars::state().rules.default_team);
    }

    /// `placeLoadout(Schematic schem, int x, int y, Team team)`
    pub fn place_loadout_team(schem: &Schematic, x: i32, y: i32, team: &'static Team) {
        Self::place_loadout_check(schem, x, y, team, true);
    }

    /// `placeLoadout(Schematic schem, int x, int y, Team team, boolean check)`
    pub fn place_loadout_check(schem: &Schematic, x: i32, y: i32, team: &'static Team, check: bool) {
        let core_tile = schem
            .tiles
            .iter()
            .find(|s| (s.block as &dyn ContentT).find_class::<CoreBlock>().is_some())
            .unwrap_or_else(|| panic!("IllegalArgumentException: Loadout schematic has no core tile!"));
        let ox = x - core_tile.x as i32;
        let oy = y - core_tile.y as i32;
        let mut sorted = schem.tiles.clone();
        // `sort(s -> -s.block.schematicPriority)`: stable
        sorted.sort_by_key(|a| -a.block.block().schematic_priority.get());
        let world = Vars::world();
        for st in sorted.iter() {
            let tile = match world.tile(st.x as i32 + ox, st.y as i32 + oy) {
                Some(t) => t,
                None => continue,
            };

            // check for blocks that are in the way.
            if check && (st.block as &dyn ContentT).find_class::<CoreBlock>().is_none() {
                let mut seq = arc_core::struct_::seq::Seq::new();
                tile.get_linked_tiles_as_seq(st.block, &mut seq);
                // remove env blocks, or not?
                for t in seq.iter() {
                    if !crate::ctype::content::same(t.block(), Blocks::air()) {
                        t.remove();
                    }
                }
            }

            tile.set_block_rot(st.block, team, st.rotation as i32);

            let config = st.config.clone();
            if let Some(build) = tile.build() {
                crate::entities::comp::building_comp::BuildingComp::configure_any(&*build, config);
            }

            if let Some(build) = tile.build() {
                if build.find_class::<CoreBuild>().is_some() {
                    Vars::state().teams.register_core(build);
                }
            }
        }
    }

    /// `place(Schematic schem, int x, int y, Team team)`
    pub fn place(schem: &Schematic, x: i32, y: i32, team: &'static Team) {
        Self::place_overwrite(schem, x, y, team, true);
    }

    /// `place(Schematic schem, int x, int y, Team team, boolean overwrite)`
    pub fn place_overwrite(schem: &Schematic, x: i32, y: i32, team: &'static Team, overwrite: bool) {
        let ox = x - schem.width / 2;
        let oy = y - schem.height / 2;
        let world = Vars::world();
        for st in schem.tiles.iter() {
            let tile = match world.tile(st.x as i32 + ox, st.y as i32 + oy) {
                Some(t) => t,
                None => continue,
            };
            if !overwrite && !crate::world::build_::Build::valid_place(st.block, team, tile.x.get() as i32, tile.y.get() as i32, st.rotation as i32) {
                continue;
            }

            tile.set_block_rot(st.block, team, st.rotation as i32);

            let config = st.config.clone();
            if let Some(build) = tile.build() {
                crate::entities::comp::building_comp::BuildingComp::configure_any(&*build, config);
            }
        }
    }

    /// `rotate(Schematic input, int times)`: the result is a new schematic (Java reuses two temporary ones).
    pub fn rotate(input: &Schematic, times: i32) -> Schematic {
        if times == 0 {
            return input.copy_data();
        }

        let sign = times > 0;
        let mut out = input.copy_data();
        for _ in 0..times.abs() {
            out = Self::rotated(&out, sign);
        }
        out
    }

    fn rotated(input: &Schematic, counter: bool) -> Schematic {
        let direction = Mathf::sign(if counter { 1.0 } else { -1.0 });
        let mut schem = input.copy_data();
        schem.width = input.width;
        schem.height = input.height;

        let ox = schem.width / 2;
        let oy = schem.height / 2;

        for req in schem.tiles.iter_mut() {
            req.config = BuildPlan::point_config_of(Some(req.block), req.config.clone(), &mut |p| {
                let mut cx = p.x;
                let mut cy = p.y;
                let lx = cx;

                if direction >= 0 {
                    cx = -cy;
                    cy = lx;
                } else {
                    cx = cy;
                    cy = -lx;
                }
                p.set(cx, cy);
            });

            // rotate actual plan, centered on its multiblock position
            let offset = req.block.block().offset.get();
            let mut wx = (req.x as i32 - ox) as f32 * Vars::tilesize as f32 + offset;
            let mut wy = (req.y as i32 - oy) as f32 * Vars::tilesize as f32 + offset;
            let x = wx;
            if direction >= 0 {
                wx = -wy;
                wy = x;
            } else {
                wx = wy;
                wy = -x;
            }
            req.x = (crate::core::world::World::to_tile(wx - offset) + ox) as i16;
            req.y = (crate::core::world::World::to_tile(wy - offset) + oy) as i16;
            req.rotation = Mathf::mod_int(req.rotation as i32 + direction, 4) as i8;
        }

        // assign flipped values, since it's rotated
        schem.width = input.height;
        schem.height = input.width;

        schem
    }

    /// `isSchematic(Fi file)`
    pub fn is_schematic(file: &Fi) -> bool {
        let mut input = file.read();
        for &b in HEADER {
            let mut one = [0u8; 1];
            match input.read(&mut one) {
                Ok(1) if one[0] == b => {}
                _ => return false,
            }
        }
        true
    }

    /// Loads a schematic from base64. May throw an exception.
    /// `readBase64(String schematic)`
    pub fn read_base64(schematic: &str) -> Schematic {
        let bytes = Base64Coder::decode(schematic.trim());
        Self::read(&mut &bytes[..]).unwrap_or_else(|e| panic!("RuntimeException: {e}"))
    }

    /// `read(Fi file)`
    pub fn read_file(file: &Fi) -> std::io::Result<Schematic> {
        let mut s = Self::read(&mut file.read())?;
        if !s.tags.contains_key(&"name".to_string()) {
            s.tags.put("name".into(), file.name_without_extension());
        }
        s.file = Some(file.clone());
        Ok(s)
    }

    /// `read(InputStream input)`
    pub fn read(input: &mut dyn Read) -> std::io::Result<Schematic> {
        let mut one = [0u8; 1];
        for &b in HEADER {
            if input.read(&mut one)? != 1 || one[0] != b {
                return Err(io_err("Not a schematic file (missing header)."));
            }
        }

        // `input.read()`: -1 at the end of the stream
        let ver = if input.read(&mut one)? == 1 { one[0] as i32 } else { -1 };

        if ver > VERSION {
            return Err(io_err(&format!("Unknown version: {ver} (are you trying to load a schematic from a newer version of the game?)")));
        }

        let mut stream = DataInputStream::new(InflaterInputStream::new(input));
        let width = stream.read_short()?;
        let height = stream.read_short()?;

        if LIMIT_SCHEMATIC_SIZE && (width > 128 || height > 128) {
            return Err(io_err("Invalid schematic: Too large (max possible size is 128x128)"));
        }

        let mut map = StringMap::new();
        let tags = stream.read_unsigned_byte()?;
        for _ in 0..tags {
            let k = stream.read_utf()?;
            let v = stream.read_utf()?;
            map.put(k, v);
        }

        // set up content mapping if found; this should not fail
        let mut content_map: Option<IntMap<IntMap<&'static dyn ContentT>>> = None;
        if let Some(json) = map.get(&"contentMap".to_string()) {
            let root = JsonReader::new().parse(json);
            let mut cm = IntMap::new();
            for entry in root.iter() {
                let key: i32 = entry.name().unwrap_or_default().parse().unwrap_or_else(|e| panic!("NumberFormatException: {e}"));
                let mut inner = IntMap::new();
                for ce in entry.iter() {
                    let t = ContentType::all[key as usize];
                    if let Some(c) = Vars::content().get_by_name(t, ce.name().as_deref()) {
                        inner.put(ce.as_int(), c);
                    }
                }
                cm.put(key, inner);
            }
            content_map = Some(cm);
        }
        let mapper = content_map.as_ref().map(|cm| move |type_: ContentType, id: i32| cm.get(type_.ordinal()).and_then(|inner| inner.get(id).copied()));

        // try to read the categories, but skip if it fails
        let labels: Option<Vec<String>> = arc_core::rt::throwable::try_catch(|| {
            let json = map.get(&"labels".to_string()).cloned().unwrap_or_else(|| "[]".into());
            let v = JsonReader::new().parse(&json);
            v.iter().map(|s| s.as_string().unwrap_or_default()).collect::<Vec<String>>()
        })
        .ok();

        let mut blocks: IntMap<&'static dyn BlockT> = IntMap::new();
        let length = stream.read_unsigned_byte()?;
        for i in 0..length {
            let name = stream.read_utf()?;
            let block = Vars::content().block_by_name(SaveFileReader::fallback(&name));
            let block: &'static dyn BlockT = match block {
                Some(b) if !is::<crate::world::blocks::legacy::legacy_block::LegacyBlock>(b) => b,
                _ => Blocks::air(),
            };
            blocks.put(i, block);
        }

        let total = stream.read_int()?;

        if LIMIT_SCHEMATIC_SIZE && total > 128 * 128 {
            return Err(io_err("Invalid schematic: Too many blocks."));
        }

        let mut tiles = Vec::with_capacity(total.max(0) as usize);
        for _ in 0..total {
            let index = stream.read_byte()? as i32;
            let block = *blocks.get(index).unwrap_or_else(|| panic!("NullPointerException: block {index}"));
            let position = stream.read_int()?;
            let config = if ver == 0 {
                let value = stream.read_int()?;
                Self::map_config(block, value, position)
            } else {
                let mut read = Reads::new(&mut stream);
                match &mapper {
                    Some(m) => TypeIO::read_object_mapper(&mut read, false, Some(m)),
                    None => TypeIO::read_object_mapper(&mut read, false, None),
                }
            };
            let rotation = stream.read_byte()?;
            if !std::ptr::addr_eq(block as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
                tiles.push(Stile::new(block, Point2::x_of(position) as i32, Point2::y_of(position) as i32, config, rotation));
            }
        }

        let mut out = Schematic::new(tiles, map, width as i32, height as i32);
        if let Some(labels) = labels {
            out.labels.extend(labels);
        }
        Ok(out)
    }

    /// `write(Schematic schematic, Fi file)`
    pub fn write_file(schematic: &mut Schematic, file: &Fi) -> std::io::Result<()> {
        let mut out = file.write_append(false);
        Self::write(schematic, &mut out)
    }

    /// `write(Schematic schematic, OutputStream output)`
    pub fn write(schematic: &mut Schematic, output: &mut dyn Write) -> std::io::Result<()> {
        output.write_all(HEADER)?;
        output.write_all(&[VERSION as u8])?;

        let mut deflater = DeflaterOutputStream::new(output);
        {
            let mut stream = DataOutputStream::new(&mut deflater);

            stream.write_short(schematic.width)?;
            stream.write_short(schematic.height)?;

            schematic.tags.put("labels".into(), Self::labels_json(&schematic.labels));

            // write a map for content name -> id to make sure remapping doesn't occur
            let mut content_map: IntMap<ObjectIntMap<String>> = IntMap::new();
            for tile in &schematic.tiles {
                let mappable = match &tile.config {
                    Some(JObj::Content(c)) if c.as_mappable().is_some() => Some(*c),
                    Some(JObj::UnitCommand(c)) => Some(*c as &'static dyn ContentT),
                    _ => None,
                };
                if let Some(c) = mappable {
                    let name = crate::ctype::mappable_content::mappable(c).name.clone();
                    content_map.get_or_insert_with(c.get_content_type().ordinal(), ObjectIntMap::new).put(name, c.id.get() as i32);
                }
            }

            schematic.tags.put("contentMap".into(), Self::content_map_json(&content_map));

            stream.write_byte(schematic.tags.size())?;
            for (k, v) in schematic.tags.entries() {
                stream.write_utf(k)?;
                stream.write_utf(v)?;
            }

            let mut blocks: OrderedSet<BlockKey> = OrderedSet::new();
            for t in &schematic.tiles {
                blocks.add(BlockKey(t.block));
            }

            // create dictionary
            stream.write_byte(blocks.size())?;
            for b in blocks.ordered_items().iter() {
                stream.write_utf(&b.0.name)?;
            }

            stream.write_int(schematic.tiles.len() as i32)?;
            // write each tile
            for tile in &schematic.tiles {
                let index = blocks.ordered_items().iter().position(|b| std::ptr::addr_eq(b.0 as *const dyn BlockT, tile.block as *const dyn BlockT)).map_or(-1, |i| i as i32);
                stream.write_byte(index)?;
                stream.write_int(Point2::pack(tile.x as i32, tile.y as i32))?;
                {
                    let mut write = Writes::new(&mut stream);
                    TypeIO::write_object(&mut write, tile.config.as_ref());
                }
                stream.write_byte(tile.rotation as i32)?;
            }
        }
        deflater.finish()?;
        Ok(())
    }

    /// `JsonIO.write(labels.toArray(String.class))`
    fn labels_json(labels: &[String]) -> String {
        let mut w = JsonWriter::new(Vec::<u8>::new());
        w.set_output_type(arc_core::util::serialization::json_writer::OutputType::minimal);
        w.array().unwrap();
        for l in labels {
            w.value(JsonPrimitive::Str(l.clone())).unwrap();
        }
        w.pop().unwrap();
        String::from_utf8(w.into_inner()).unwrap()
    }

    /// `JsonIO.write(contentMap)`: an `IntMap<ObjectIntMap<String>>`
    fn content_map_json(map: &IntMap<ObjectIntMap<String>>) -> String {
        let mut w = JsonWriter::new(Vec::<u8>::new());
        w.set_output_type(arc_core::util::serialization::json_writer::OutputType::minimal);
        w.object().unwrap();
        for (key, inner) in map.entries() {
            w.name(&key.to_string()).unwrap();
            w.object().unwrap();
            for e in inner.entries() {
                w.name(&e.key).unwrap();
                w.value(JsonPrimitive::Int(e.value)).unwrap();
            }
            w.pop().unwrap();
        }
        w.pop().unwrap();
        String::from_utf8(w.into_inner()).unwrap()
    }

    /// Maps legacy int configs to new config objects.
    /// `mapConfig(Block block, int value, int position)`
    fn map_config(block: &'static dyn BlockT, value: i32, position: i32) -> Option<JObj> {
        use crate::world::blocks::distribution::item_bridge::ItemBridge;
        use crate::world::blocks::distribution::mass_driver::MassDriver;
        use crate::world::blocks::distribution::sorter::Sorter;
        use crate::world::blocks::power::light_block::LightBlock;
        use crate::world::blocks::sandbox::item_source::ItemSource;
        use crate::world::blocks::sandbox::liquid_source::LiquidSource;
        use crate::world::blocks::storage::unloader::Unloader;

        let content = Vars::content();
        if is::<Sorter>(block) || is::<Unloader>(block) || is::<ItemSource>(block) {
            return content.get_by_id(ContentType::item, value).map(JObj::Content);
        }
        if is::<LiquidSource>(block) {
            return content.get_by_id(ContentType::liquid, value).map(JObj::Content);
        }
        if is::<MassDriver>(block) || is::<ItemBridge>(block) {
            let mut p = Point2::unpack(value);
            p.sub_xy(Point2::x_of(position) as i32, Point2::y_of(position) as i32);
            return Some(JObj::Point2(p));
        }
        if is::<LightBlock>(block) {
            return Some(JObj::Int(value));
        }

        None
    }
}

/// A block as an `OrderedSet` key (identity hash, like `Block` in Java: the content id is used for the hash).
#[derive(Clone, Copy)]
struct BlockKey(&'static dyn BlockT);

impl PartialEq for BlockKey {
    fn eq(&self, o: &Self) -> bool {
        std::ptr::addr_eq(self.0 as *const dyn BlockT, o.0 as *const dyn BlockT)
    }
}

impl arc_core::rt::java::JavaHash for BlockKey {
    fn java_hash(&self) -> i32 {
        // Block uses Object.hashCode (identity); only the ordered items of the set are observable
        self.0.id.get() as i32
    }
}
