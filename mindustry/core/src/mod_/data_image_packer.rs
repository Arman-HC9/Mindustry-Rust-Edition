// port of: Mindustry-160.8/core/src/mindustry/mod/DataImagePacker.java

//! Port notes: Java sizes and decodes the images on `Vars.mainExecutor` and queues server textures on a single-thread executor;
//! the port does both on the calling thread, in the same order (the result is the same: the packing order of Java's worker threads
//! is not deterministic anyway). Server textures must be added from the main thread.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::g2d::pixmap_packer::PixmapPacker;
use arc_core::graphics::g2d::texture_atlas::TextureAtlas;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::math::mathf::Mathf;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::log::Log;
use arc_core::util::time::Time;

use crate::game::event_type::TextureStreamEvent;
use crate::graphics::drawf::Drawf;
use crate::mod_::data::data_asset::DataAssetRef;
use crate::mod_::data::image_asset::ImageAsset;
use crate::mod_::data_patcher::DataPatcher;
use crate::vars::Vars;

/// Manages data patch images.
pub struct DataImagePacker {
    patch_atlas: RefCell<Option<TextureAtlas>>,
    /// Textures added at runtime via addTexture(), keyed by their unprefixed name. Tracked separately from patchAtlas so they can be added/removed individually.
    server_images: RefCell<ObjectMap<String, Rc<Texture>>>,
}

impl Default for DataImagePacker {
    fn default() -> Self {
        Self::new()
    }
}

impl DataImagePacker {
    /// `regionPrefix`
    pub const regionPrefix: &'static str = "dp-";
    /// Prefix for images pushed dynamically by the server via `addTexture(String, byte[])`, as opposed to map/mod data patches.
    /// `serverRegionPrefix`
    pub const serverRegionPrefix: &'static str = "net-";

    pub fn new() -> DataImagePacker {
        DataImagePacker { patch_atlas: RefCell::new(None), server_images: RefCell::new(ObjectMap::new()) }
    }

    /// Packs a new set of images. If images are already packed, disposes of the old ones.
    pub fn pack(&self, images: &[DataAssetRef]) {
        if self.patch_atlas.borrow().is_some() {
            self.unload();
        }
        if images.is_empty() {
            return;
        }

        Time::mark();

        struct Img {
            path: String,
            name: String,
            generated: bool,
            cache: Option<arc_core::files::fi::Fi>,
        }
        let imgs: Vec<Img> = images
            .iter()
            .map(|a| {
                let b = a.borrow();
                Img {
                    path: b.base().path.clone(),
                    name: b.base().name.clone(),
                    generated: b.as_any().downcast_ref::<ImageAsset>().is_some_and(|i| i.is_generated()),
                    cache: b.base().get_cache_file(),
                }
            })
            .collect();

        let mut total_sum_area: i64 = 0;
        let mut max_size = 0;
        for image in &imgs {
            // read the PNG header only
            let Some(file) = &image.cache else { continue };
            let bytes = file.read_bytes();
            if bytes.len() < 24 || bytes[..8] != [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] || bytes[12..16] != *b"IHDR" {
                continue; // not a PNG, or no header
            }
            let width = i32::from_be_bytes(bytes[16..20].try_into().unwrap());
            let height = i32::from_be_bytes(bytes[20..24].try_into().unwrap());
            if width <= 0 || height <= 0 {
                continue; // negative size
            }
            total_sum_area = total_sum_area.wrapping_add(width.wrapping_mul(height) as i64);
            max_size = max_size.max(width.max(height));
        }

        let target_power = Mathf::next_power_of_two((Mathf::sqrt(total_sum_area as i32 as f32) * 1.35) as i32);
        let target_size = target_power.max(max_size).clamp(128, 4096.min(Vars::max_texture_size()));

        let mut packer = PixmapPacker::new(target_size, target_size, 2, true);

        // env regions are packed onto a special reserved region
        let any_env = imgs.iter().any(|p| p.path.contains("blocks/environment/"));
        let env_reserve_region: TextureRegion = Core::atlas().find("data-patch-reserved-env");
        let mut env_packer = if any_env { Some(PixmapPacker::new(env_reserve_region.width, env_reserve_region.height, 2, true)) } else { None };

        let mut to_pack: Vec<&Img> = Vec::new();
        let mut pending: Vec<&Img> = Vec::new();
        let mut generated_names: Vec<&str> = Vec::new();

        // this makes sure that generated images are prioritized
        for image in &imgs {
            if image.generated {
                generated_names.push(&image.name);
                to_pack.push(image);
            } else {
                pending.push(image);
            }
        }
        for image in pending {
            if !generated_names.contains(&image.name.as_str()) {
                to_pack.push(image);
            }
        }

        let mut failed_env = false;
        for image in to_pack {
            let Some(cache_file) = &image.cache else { continue }; // logged elsewhere
            let r = arc_core::rt::throwable::try_catch(|| {
                let mut pixmap = Pixmap::new_file(cache_file);
                Pixmaps::antialias(&mut pixmap);
                Drawf::check_bleed(&mut pixmap);
                // don't add the double dp prefix, only add it if it's not already present
                let name = format!("{}{}", if image.generated && image.name.contains("-dp-") { "" } else { Self::regionPrefix }, image.name);

                if any_env && image.path.contains("blocks/environment/") {
                    if !failed_env {
                        env_packer.as_mut().unwrap().pack_named(Some(&name), &pixmap);
                    }
                } else {
                    packer.pack_named(Some(&name), &pixmap);
                }

                pixmap.dispose();
            });
            if let Err(e) = r {
                let msg = e.get_message().unwrap_or("null").to_string();
                if msg.contains("one page") {
                    failed_env = true;
                } else {
                    Log::err("Invalid patch image: @ (@)", &[&image.path, &msg]);
                }
            }
        }

        if let (Some(ep), true) = (&env_packer, failed_env) {
            Log::warn("[Patch Atlas] Unable to fit all environment images into a @x@ page. Reduce the size or number of images.", &[&ep.get_page_width(), &ep.get_page_height()]);
        }

        let filter = if Core::settings().get_bool_or("linear", !Vars::mobile()) { TextureFilter::linear } else { TextureFilter::nearest };
        let patch_atlas = packer.generate_texture_atlas(filter, filter, false);

        if let Some(ep) = &mut env_packer {
            if ep.get_pages().size() > 0 {
                // directly update existing atlas page's reserved region
                let page = ep.get_pages().first();
                if let Some(tex) = &env_reserve_region.texture {
                    tex.draw_at(page.get_pixmap(), env_reserve_region.get_x(), env_reserve_region.get_y());

                    // manually add rects to the patch atlas with texture and offsets based on env atlas
                    for name in page.added_rects.iter() {
                        let rect = page.rects.get(name).unwrap();
                        let mut data = arc_core::graphics::g2d::texture_atlas::AtlasRegion { name: name.clone(), ..Default::default() };
                        if rect.splits.is_some() {
                            data.splits = rect.splits;
                            data.pads = rect.pads;
                        }
                        data.offset_x.set(rect.offset_x as f32);
                        data.offset_y.set((rect.original_height as f32 - rect.height - rect.offset_y as f32) as i32 as f32);
                        let mut region = arc_core::graphics::g2d::texture_atlas::AtlasRegion::new_texture(
                            tex,
                            rect.x as i32 + env_reserve_region.get_x(),
                            rect.y as i32 + env_reserve_region.get_y(),
                            rect.width as i32,
                            rect.height as i32,
                            data,
                        );
                        if let Some(a) = region.atlas.as_mut().and_then(Rc::get_mut) {
                            a.original_width = rect.original_width;
                            a.original_height = rect.original_height;
                        }
                        patch_atlas.put_region(name, region);
                    }
                }
            }
        }

        Self::print_stats(&packer, env_packer.as_ref());

        packer.force_dispose();
        // textures are never updated, so force disposal
        if let Some(ep) = &mut env_packer {
            ep.force_dispose();
        }

        let atlas = Core::atlas();
        for t in patch_atlas.get_textures().iter() {
            atlas.add_texture_ref(t);
        }
        for (name, region) in patch_atlas.get_region_map().entries() {
            atlas.put_region_map(name, region.clone());
        }
        // getRegions is intentionally not modified, it's a hassle to manage, O(n) to unapply, and not used anywhere important. there's no point.
        *self.patch_atlas.borrow_mut() = Some(patch_atlas);

        Log::debug("[Patch Atlas] Time to pack: @ms", &[&Time::elapsed()]);
    }

    /// `unload()`
    pub fn unload(&self) {
        if let Some(patch_atlas) = self.patch_atlas.borrow_mut().take() {
            let atlas = Core::atlas();
            for texture in patch_atlas.get_textures().iter() {
                atlas.remove_texture_ref(texture);
            }
            let names: Vec<String> = patch_atlas.get_regions().iter().filter_map(|r| r.atlas.as_ref().map(|a| a.name.clone())).collect();
            for name in names {
                atlas.remove_region_map(&name);
                atlas.get_drawables().remove(&name);
            }

            patch_atlas.dispose();
        }

        let images: Vec<(String, Rc<Texture>)> = self.server_images.borrow().entries().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (name, texture) in images {
            let atlas = Core::atlas();
            atlas.remove_region_map(&format!("{}{name}", Self::serverRegionPrefix));
            atlas.remove_texture_ref(&texture);
            texture.dispose();
            atlas.get_drawables().remove(&format!("{}{name}", Self::serverRegionPrefix));
        }
        self.server_images.borrow_mut().clear();
    }

    /// Decodes PNG bytes and registers them into the atlas under "netRegionPrefix + name", replacing any existing image with the same name. Main thread only.
    /// `addTexture(String name, byte[] pngData)`
    pub fn add_texture(&self, name: &str, png_data: &[u8]) {
        let mut pixmap = match arc_core::rt::throwable::try_catch(|| Pixmap::new_encoded_named(png_data, name)) {
            Ok(p) => p,
            Err(e) => {
                Log::err("Invalid server-provided image data for '@': @", &[&name, &e.get_message().unwrap_or("null")]);
                return;
            }
        };

        if pixmap.width > DataPatcher::maxImageSize || pixmap.height > DataPatcher::maxImageSize {
            Log::err("Server-provided image '@' exceeds max size of @", &[&name, &DataPatcher::maxImageSize]);
            pixmap.dispose();
            return;
        }

        self.remove_texture(name);

        let texture = Rc::new(Texture::new_pixmap(&pixmap));
        pixmap.dispose();

        let region = arc_core::graphics::g2d::texture_atlas::AtlasRegion::new_texture(
            &texture,
            0,
            0,
            texture.width.get(),
            texture.height.get(),
            arc_core::graphics::g2d::texture_atlas::AtlasRegion { name: format!("{}{name}", Self::serverRegionPrefix), ..Default::default() },
        );

        self.server_images.borrow_mut().put(name.to_string(), texture.clone());
        let atlas = Core::atlas();
        atlas.add_texture_ref(&texture);
        atlas.put_region_map(&format!("{}{name}", Self::serverRegionPrefix), region);

        // fired with the full atlas region name
        Events::fire(&TextureStreamEvent { name: format!("{}{name}", Self::serverRegionPrefix) });
    }

    /// Removes a texture previously added with `addTexture`. Must be called on the main thread.
    fn remove_texture(&self, name: &str) {
        let texture = self.server_images.borrow_mut().remove(&name.to_string());
        if let Some(texture) = texture {
            let atlas = Core::atlas();
            atlas.remove_region_map(&format!("{}{name}", Self::serverRegionPrefix));
            atlas.remove_texture_ref(&texture);
            texture.dispose();
            atlas.get_drawables().remove(&format!("{}{name}", Self::serverRegionPrefix));
        }
    }

    /// Queues a texture for removal (immediate here: everything runs on the main thread).
    /// `removeTextureQueued(String name)`
    pub fn remove_texture_queued(&self, name: &str) {
        self.remove_texture(name);
    }

    /// `printStats(PixmapPacker mainPacker, PixmapPacker envPacker)`
    pub fn print_stats(main_packer: &PixmapPacker, env_packer: Option<&PixmapPacker>) {
        if Log::level() != arc_core::util::log::LogLevel::debug {
            return;
        }
        for (i, packer) in [Some(main_packer), env_packer].into_iter().enumerate() {
            let Some(packer) = packer else { continue };

            let pages = packer.get_pages();
            let total: i32 = pages.iter().map(|p| p.rects.size()).sum();
            Log::debug(
                &format!("[Patch Atlas] {}{}@ page@&lc ({total} sprites)", if i == 0 { "Main: " } else { "Env: " }, if pages.size() > 1 { "&fb&lr" } else { "&lg" }),
                &[&pages.size(), &(if pages.size() > 1 { "s" } else { "" })],
            );
            for (j, page) in pages.iter().enumerate() {
                let mut total_area = 0.0;
                for region in page.rects.values() {
                    total_area += region.rect.area();
                }
                let pm = page.get_pixmap();
                Log::debug("[Patch Atlas] - [@] @x@ (&lk@% used&fr)", &[&j, &pm.width, &pm.height, &((total_area / (pm.width * pm.height) as f32 * 100.0) as i32)]);
            }
        }
    }
}
