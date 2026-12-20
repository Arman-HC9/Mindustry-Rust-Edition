// port of: Mindustry-160.8/core/src/mindustry/mod/DataManager.java

// PORT-INCOMPLETE: `regenerateContentSprites` (needs `UnlockableContent.createIcons(MultiPacker)`, i.e. the sprite generation of `mindustry.tools`).

use std::cell::RefCell;
use std::rc::Rc;

use crate::mod_::data::data_asset::{DataAssetRef, DataAssetT};
use crate::mod_::data::data_asset_type::DataAssetType;

/// `DataManager`
pub struct DataManager {
    patcher: crate::mod_::data_patcher::DataPatcher,
    packer: crate::mod_::data_image_packer::DataImagePacker,
    sound_loader: RefCell<crate::mod_::data_audio_loader::DataAudioLoader>,
    bundle_loader: RefCell<crate::mod_::data_bundle_loader::DataBundleLoader>,
    assets: RefCell<Vec<Vec<DataAssetRef>>>,
    ordered_assets: RefCell<Vec<DataAssetRef>>,
    ordered_external_assets: RefCell<Vec<DataAssetRef>>,
}

impl Default for DataManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DataManager {
    /// `DataManager()`
    pub fn new() -> DataManager {
        DataManager {
            patcher: crate::mod_::data_patcher::DataPatcher::new(),
            packer: crate::mod_::data_image_packer::DataImagePacker::new(),
            sound_loader: RefCell::new(crate::mod_::data_audio_loader::DataAudioLoader::new()),
            bundle_loader: RefCell::new(crate::mod_::data_bundle_loader::DataBundleLoader::new()),
            assets: RefCell::new(vec![Vec::new(); DataAssetType::all().len()]),
            ordered_assets: RefCell::new(Vec::new()),
            ordered_external_assets: RefCell::new(Vec::new()),
        }
    }

    /// `load(Seq<DataAsset> newAssets)`
    pub fn load(&self, new_assets: Vec<DataAssetRef>) {
        self.unload(); // if already loaded

        if new_assets.is_empty() {
            return;
        }

        for asset in new_assets {
            let t = asset.borrow().get_type().ordinal() as usize;
            self.assets.borrow_mut()[t].push(asset);
        }

        self.sound_loader.borrow_mut().load(&self.get_sounds(), &self.get_music());
        if !crate::vars::Vars::headless() {
            self.bundle_loader.borrow_mut().load(&self.get_bundles());
            self.packer.pack(&self.get_images());
        }
        self.patcher.apply(&self.get_patches(), &self.get_content());

        self.rebuild_ordered_assets();
    }

    /// `unload()`
    pub fn unload(&self) {
        self.patcher.unapply();
        if !crate::vars::Vars::headless() {
            self.bundle_loader.borrow_mut().unload();
            self.packer.unload();
        }
        self.sound_loader.borrow_mut().unload();
        for list in self.assets.borrow_mut().iter_mut() {
            list.clear();
        }
        self.ordered_assets.borrow_mut().clear();
        self.ordered_external_assets.borrow_mut().clear();
    }

    /// `regenerateContentSprites(boolean forcePack)`: without `createIcons` (see the header) only the packing/icon reload part runs.
    pub fn regenerate_content_sprites(&self, force_pack: bool) {
        let all_content = self.patcher.get_added_content();

        // TODO: what to do when headless (server?)
        if all_content.is_empty() {
            if force_pack {
                self.reload_images();
            }
            return;
        }

        if !crate::vars::Vars::headless() && force_pack {
            self.reload_images();

            for cont in all_content {
                if cont.as_unlockable().is_none() || cont.content().minfo.borrow().asset.is_none() {
                    continue;
                }
                use crate::ctype::content::ContentExt;
                let r = arc_core::rt::throwable::try_catch(|| {
                    cont.load_icon();
                    cont.load();
                });
                if let Err(e) = r {
                    arc_core::util::log::Log::err("Failed to load icons for @: @", &[&cont.to_string_(), &e.get_message().unwrap_or("null")]);
                }
            }
        }
    }

    /// `getAssets(type).add(asset)`
    pub fn add_asset(&self, type_: DataAssetType, asset: DataAssetRef) {
        self.assets.borrow_mut()[type_.ordinal() as usize].push(asset);
    }

    /// `getAssets(type).remove(asset)` (by identity)
    pub fn remove_asset(&self, type_: DataAssetType, asset: &DataAssetRef) {
        self.assets.borrow_mut()[type_.ordinal() as usize].retain(|a| !Rc::ptr_eq(a, asset));
    }

    /// `getAssets(type).set(assets)`
    pub fn set_assets(&self, type_: DataAssetType, assets: Vec<DataAssetRef>) {
        self.assets.borrow_mut()[type_.ordinal() as usize] = assets;
    }

    /// `getAssets(type).sort()`
    pub fn sort_assets(&self, type_: DataAssetType) {
        self.assets.borrow_mut()[type_.ordinal() as usize].sort_by(|a, b| a.borrow().compare_to(&*b.borrow()).cmp(&0));
    }

    /// `reloadImages()`
    pub fn reload_images(&self) {
        self.packer.unload();
        self.packer.pack(&self.get_images());

        self.rebuild_ordered_assets();
    }

    /// `reloadImages(Seq<ImageAsset> images)`
    pub fn reload_images_with(&self, images: Vec<DataAssetRef>) {
        self.assets.borrow_mut()[DataAssetType::image.ordinal() as usize] = images;

        self.reload_images();
    }

    /// Adds/replaces a single image pushed by the server at runtime, independent of map/mod data patches.
    /// `addTexture(String name, byte[] pngData)`
    pub fn add_texture(&self, name: &str, png_data: &[u8]) {
        if !crate::vars::Vars::headless() {
            self.packer.add_texture(name, png_data);
        }
    }

    /// Removes a texture previously added with `addTexture`.
    /// `removeTexture(String name)`
    pub fn remove_texture(&self, name: &str) {
        if !crate::vars::Vars::headless() {
            self.packer.remove_texture_queued(name);
        }
    }

    /// `reloadContent(boolean reloadArrays)`
    pub fn reload_content(&self, reload_arrays: bool) {
        self.patcher.apply_reload(&self.get_patches(), &self.get_content(), reload_arrays);

        self.rebuild_ordered_assets();
    }

    /// `reloadPatches(Seq<PatchAsset> patches)`
    pub fn reload_patches(&self, patches: Vec<DataAssetRef>) {
        self.assets.borrow_mut()[DataAssetType::patch.ordinal() as usize] = patches.clone();

        self.patcher.unapply();
        self.patcher.apply(&patches, &self.get_content());

        self.rebuild_ordered_assets();
    }

    /// `isPatched(Object content)`
    pub fn is_patched(&self, content: &dyn crate::ctype::content::ContentT) -> bool {
        self.patcher.is_patched(content)
    }

    /// `rebuildOrderedAssets()`
    fn rebuild_ordered_assets(&self) {
        let mut ordered = self.ordered_assets.borrow_mut();
        let mut external = self.ordered_external_assets.borrow_mut();
        ordered.clear();
        external.clear();
        for t in DataAssetType::all() {
            let seq = &self.assets.borrow()[t.ordinal() as usize];
            ordered.extend(seq.iter().cloned());
            if !t.embedded() {
                external.extend(seq.iter().cloned());
            }
        }
    }

    /// @return broken assets with no cache file
    /// `getMissingAssets()`
    pub fn get_missing_assets(&self) -> Vec<DataAssetRef> {
        self.ordered_external_assets.borrow().iter().filter(|d| !d.borrow().base().is_cached()).cloned().collect()
    }

    /// `getAllAssets()`
    pub fn get_all_assets(&self) -> Vec<DataAssetRef> {
        self.ordered_assets.borrow().clone()
    }

    /// `hasAssetPath(DataAssetType type, String path)`
    pub fn has_asset_path(&self, type_: DataAssetType, path: &str) -> bool {
        self.get_assets(type_).iter().any(|a| a.borrow().base().path == path)
    }

    /// `hasAssetName(DataAssetType type, String name)`
    pub fn has_asset_name(&self, type_: DataAssetType, name: &str) -> bool {
        self.get_assets(type_).iter().any(|a| a.borrow().base().name == name)
    }

    /// `hasAssetNameOrPath(DataAssetType type, String name, String path)`
    pub fn has_asset_name_or_path(&self, type_: DataAssetType, name: &str, path: &str) -> bool {
        self.get_assets(type_).iter().any(|a| a.borrow().base().name == name || a.borrow().base().path == path)
    }

    /// @return whether any assets like audio/images (external to saves) are loaded, requiring separate network transmission.
    /// `hasExternalAssets()`
    pub fn has_external_assets(&self) -> bool {
        !self.ordered_external_assets.borrow().is_empty()
    }

    /// @return all assets that can be external to a save (for network sync)
    /// `getAllExternalAssets()`
    pub fn get_all_external_assets(&self) -> Vec<DataAssetRef> {
        self.ordered_external_assets.borrow().clone()
    }

    /// `getAudioName(Fi file)`
    pub fn get_audio_name(&self, file: Option<&arc_core::files::fi::Fi>) -> Option<String> {
        file.and_then(|f| self.sound_loader.borrow().get_name(f))
    }

    /// `reloadAudio()`
    pub fn reload_audio(&self) {
        self.sound_loader.borrow_mut().unload();
        self.sound_loader.borrow_mut().load(&self.get_sounds(), &self.get_music());
        self.rebuild_ordered_assets();
    }

    /// `getAssets(DataAssetType type)`
    pub fn get_assets(&self, type_: DataAssetType) -> Vec<DataAssetRef> {
        self.assets.borrow()[type_.ordinal() as usize].clone()
    }

    /// `getImages()`
    pub fn get_images(&self) -> Vec<DataAssetRef> {
        self.get_assets(DataAssetType::image)
    }

    /// `getPatches()`
    pub fn get_patches(&self) -> Vec<DataAssetRef> {
        self.get_assets(DataAssetType::patch)
    }

    /// `getMusic()`
    pub fn get_music(&self) -> Vec<DataAssetRef> {
        self.get_assets(DataAssetType::music)
    }

    /// `getSounds()`
    pub fn get_sounds(&self) -> Vec<DataAssetRef> {
        self.get_assets(DataAssetType::sound)
    }

    /// `getBundles()`
    pub fn get_bundles(&self) -> Vec<DataAssetRef> {
        self.get_assets(DataAssetType::bundle)
    }

    /// `getContent()`
    pub fn get_content(&self) -> Vec<DataAssetRef> {
        self.get_assets(DataAssetType::content)
    }

    /// `clearGeneratedImages()`
    pub fn clear_generated_images(&self) {
        self.assets.borrow_mut()[DataAssetType::image.ordinal() as usize].retain(|a| {
            !a.borrow().as_any().downcast_ref::<crate::mod_::data::image_asset::ImageAsset>().is_some_and(|i| i.is_generated())
        });
    }

    /// A shared reference to a boxed asset.
    pub fn wrap_boxed(asset: Box<dyn DataAssetT>) -> DataAssetRef {
        struct Boxed(Box<dyn DataAssetT>);
        let _ = Boxed;
        // `Rc<RefCell<dyn DataAssetT>>` from a `Box<dyn DataAssetT>`: the box itself implements the trait
        Rc::new(RefCell::new(BoxedAsset(asset)))
    }

    /// A shared reference to an asset (`Rc<RefCell<dyn DataAssetT>>`).
    pub fn wrap(asset: impl DataAssetT + 'static) -> DataAssetRef {
        Rc::new(RefCell::new(asset))
    }
}

/// A boxed asset that forwards the trait (so `Box<dyn DataAssetT>` can be shared).
pub struct BoxedAsset(pub Box<dyn DataAssetT>);

impl DataAssetT for BoxedAsset {
    fn base(&self) -> &crate::mod_::data::data_asset::DataAsset {
        self.0.base()
    }
    fn base_mut(&mut self) -> &mut crate::mod_::data::data_asset::DataAsset {
        self.0.base_mut()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self.0.as_any()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self.0.as_any_mut()
    }
    fn get_type(&self) -> DataAssetType {
        self.0.get_type()
    }
    fn update_data(&mut self, data: &[u8]) {
        self.0.update_data(data)
    }
    fn get_full_path(&self) -> String {
        self.0.get_full_path()
    }
    fn get_data(&self) -> Vec<u8> {
        self.0.get_data()
    }
    fn is_always_embedded(&self) -> bool {
        self.0.is_always_embedded()
    }
    fn read_from_zip(&mut self, path: &str, file: &arc_core::files::fi::Fi) {
        self.0.read_from_zip(path, file)
    }
    fn read_override(&mut self, path: &str, file: &arc_core::files::fi::Fi) -> std::io::Result<()> {
        self.0.read_override(path, file)
    }
    fn read(&mut self, stream: &mut dyn arc_core::rt::jio::DataInput) -> std::io::Result<()> {
        self.0.read(stream)
    }
    fn write(&self, stream: &mut dyn arc_core::rt::jio::DataOutput) -> std::io::Result<()> {
        self.0.write(stream)
    }
    fn to_string_(&self) -> String {
        self.0.to_string_()
    }
    fn class_simple_name(&self) -> &'static str {
        self.0.class_simple_name()
    }
    fn compare_to(&self, asset: &dyn DataAssetT) -> i32 {
        self.0.compare_to(asset)
    }
}
