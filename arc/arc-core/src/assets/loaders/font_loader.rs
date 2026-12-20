// port of: Arc-160.8/arc-core/src/arc/assets/loaders/FontLoader.java

//! `AssetLoader` for `Font` instances. Loads the font description file (.fnt) asynchronously, loads the
//! `Texture` containing the glyphs as a dependency. The `FontParameter` allows you to set things like texture filters
//! or whether to flip the glyphs vertically.
//! @author mzechner
//!
//! Port notes: fonts are `Rc<Font>`; the asset is the `Font` itself (`get_typed::<Font>` gives the `Rc<Font>`).

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use super::asset_loader::AssetLoader;
use super::asynchronous_asset_loader::AsynchronousAssetLoader;
use super::file_handle_resolver::FileHandleResolver;
use super::texture_loader::TextureParameter;
use crate::assets::asset_descriptor::{Asset, AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use crate::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use crate::assets::asset_manager::AssetManager;
use crate::files::fi::Fi;
use crate::graphics::g2d::font::{Font, FontData};
use crate::graphics::g2d::texture_atlas::TextureAtlas;
use crate::graphics::g2d::texture_region::TextureRegion;
use crate::graphics::texture::{Texture, TextureFilter};
use crate::struct_::seq::Seq;

impl Asset for Font {
    const NAME: &'static str = "arc.graphics.g2d.Font";
    const SIMPLE_NAME: &'static str = "Font";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<Font>().unwrap().dispose())
    }
}

/// Parameter to be passed to `AssetManager#load(String, Class, AssetLoaderParameters)` if additional configuration is
/// necessary for the `Font`.
/// @author mzechner
pub struct FontParameter {
    pub base: AssetLoaderParameters,
    /// Flips the font vertically if `true`. Defaults to `false`.
    pub flip: bool,
    /// Generates mipmaps for the font if `true`. Defaults to `false`.
    pub gen_mip_maps: bool,
    /// The `TextureFilter` to use when scaling down the `Font`. Defaults to `TextureFilter#nearest`.
    pub min_filter: TextureFilter,
    /// The `TextureFilter` to use when scaling up the `Font`. Defaults to `TextureFilter#nearest`.
    pub mag_filter: TextureFilter,
    /// optional `FontData` to be used instead of loading the `Texture` directly.
    pub font_data: Option<Rc<RefCell<FontData>>>,
    /// The name of the `TextureAtlas` to load the `Font` itself from. Optional; if `null`, will look for a separate
    /// image
    pub atlas_name: Option<String>,
}

impl Default for FontParameter {
    fn default() -> Self {
        FontParameter {
            base: AssetLoaderParameters::new(),
            flip: false,
            gen_mip_maps: false,
            min_filter: TextureFilter::nearest,
            mag_filter: TextureFilter::nearest,
            font_data: None,
            atlas_name: None,
        }
    }
}

impl AssetParams for FontParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct FontLoader {
    resolver: FileHandleResolver,
    data: Option<Rc<RefCell<FontData>>>,
}

impl FontLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        FontLoader { resolver, data: None }
    }

    fn param(parameter: Option<&ParamsRef>) -> Option<&FontParameter> {
        parameter.and_then(|p| p.as_any().downcast_ref::<FontParameter>())
    }
}

impl AssetLoader for FontLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        let parameter = Self::param(parameter);
        let mut deps = Seq::new();
        if let Some(font_data) = parameter.and_then(|p| p.font_data.clone()) {
            self.data = Some(font_data);
            return Some(deps);
        }

        let data = FontData::new_file(file, parameter.is_some_and(|p| p.flip)).into_ref();
        if let Some(atlas_name) = parameter.and_then(|p| p.atlas_name.clone()) {
            deps.add(AssetDescriptor::new(&atlas_name, AssetType::of::<TextureAtlas>()).into_ref());
        } else {
            let paths: Vec<String> = data.borrow().get_image_paths().unwrap_or_default().to_vec();
            for path in &paths {
                let resolved = self.resolve(path);
                let mut texture_params = TextureParameter::new();

                if let Some(p) = parameter {
                    texture_params.gen_mip_maps = p.gen_mip_maps;
                    texture_params.min_filter = p.min_filter;
                    texture_params.mag_filter = p.mag_filter;
                }

                let descriptor = AssetDescriptor::from_file_params(resolved, AssetType::of::<Texture>(), Some(Rc::new(texture_params) as ParamsRef));
                deps.add(descriptor.into_ref());
            }
        }
        self.data = Some(data);

        Some(deps)
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for FontLoader {
    fn load_async(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) {}

    fn load_sync(&mut self, manager: &mut AssetManager, _file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let data = self.data.clone().unwrap_or_else(|| panic!("NullPointerException: no font data"));
        if let Some(atlas_name) = Self::param(parameter).and_then(|p| p.atlas_name.clone()) {
            let atlas = manager.get_typed::<TextureAtlas>(&atlas_name);
            let name = file.sibling(data.borrow().get_image_path(0)).name_without_extension();
            let region = atlas.find_opt(&name).unwrap_or_else(|| panic!("ArcRuntimeException: Could not find font region {name} in atlas {atlas_name}"));
            Font::new_file_region(file, Some(region))
        } else {
            let paths: Vec<String> = data.borrow().get_image_paths().unwrap_or_default().to_vec();
            let mut regs = Seq::with_capacity(paths.len() as i32);
            for path in &paths {
                regs.add(TextureRegion::new_texture(&manager.get_typed::<Texture>(path)));
            }
            Font::new_data_regions(data, Some(regs), true)
        }
    }
}
