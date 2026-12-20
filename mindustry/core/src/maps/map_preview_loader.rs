// port of: Mindustry-160.8/core/src/mindustry/maps/MapPreviewLoader.java

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::assets::asset_descriptor::{AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use arc_core::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use arc_core::assets::loaders::file_handle_resolver::FileHandleResolver;
use arc_core::assets::loaders::texture_loader::{TextureLoader, TextureParameter};
use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::graphics::texture::Texture;
use arc_core::struct_::seq::Seq;
use arc_core::util::log::Log;

use crate::game::event_type::{ResetEvent, Trigger, WorldLoadEvent};
use crate::maps::map::Map;
use crate::vars::Vars;

/// `MapPreviewLoader.MapPreviewParameter`
pub struct MapPreviewParameter {
    pub texture: TextureParameter,
    pub map: Rc<Map>,
}

impl MapPreviewParameter {
    /// `new MapPreviewParameter(Map map)`
    pub fn new(map: Rc<Map>) -> MapPreviewParameter {
        MapPreviewParameter { texture: TextureParameter::new(), map }
    }
}

impl AssetParams for MapPreviewParameter {
    fn base(&self) -> &AssetLoaderParameters {
        &self.texture.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_texture_parameter(&self) -> Option<&TextureParameter> {
        Some(&self.texture)
    }
}

thread_local! {
    /// `check`
    static CHECK: RefCell<Option<Rc<dyn Fn()>>> = const { RefCell::new(None) };
}

/// `MapPreviewLoader`
pub struct MapPreviewLoader {
    base: TextureLoader,
}

impl MapPreviewLoader {
    /// `new MapPreviewLoader()`
    pub fn new() -> MapPreviewLoader {
        let resolver: FileHandleResolver = Rc::new(|p: &str| Core::files().absolute(p));
        MapPreviewLoader { base: TextureLoader::new(resolver) }
    }

    /// `setupLoaders()`
    pub fn setup_loaders() {
        // the Java code reaches `Rules.fog`, `Rules.schematicsAllowed` and `Rules.staticFog` by reflection on obfuscated names
        let preview_loaded: Rc<[std::cell::Cell<bool>; 3]> = Rc::new([std::cell::Cell::new(false), std::cell::Cell::new(false), std::cell::Cell::new(false)]);
        {
            let p = preview_loaded.clone();
            std::mem::forget(Events::on(move |_: &WorldLoadEvent| {
                let rules = &Vars::state().rules;
                p[0].set(Vars::net().client() && rules.fog);
                p[1].set(Vars::net().client() && !rules.schematics_allowed);
                p[2].set(Vars::net().client() && rules.static_fog);
            }));
        }
        {
            let p = preview_loaded.clone();
            std::mem::forget(Events::on(move |_: &ResetEvent| {
                p[0].set(false);
                p[1].set(false);
                p[2].set(false);
            }));
        }
        let check: Rc<dyn Fn()> = Rc::new(move || {
            let rules = &mut Vars::state().rules;
            if preview_loaded[0].get() {
                rules.fog = true;
            }
            if preview_loaded[1].get() {
                rules.schematics_allowed = false;
            }
            if preview_loaded[2].get() {
                rules.static_fog = true;
            }
        });
        CHECK.with(|c| *c.borrow_mut() = Some(check.clone()));
        std::mem::forget(Events::run(Trigger::update, move || check()));
        let inst = CHECK.with(|c| c.borrow().clone());
        std::mem::forget(Events::run(Trigger::update, move || CHECK.with(|c| *c.borrow_mut() = inst.clone())));
    }

    /// `checkPreviews()`
    pub fn check_previews() {
        let c = CHECK.with(|c| c.borrow().clone());
        if let Some(c) = c {
            c();
        }
    }
}

impl Default for MapPreviewLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl AssetLoader for MapPreviewLoader {
    fn resolver(&self) -> &FileHandleResolver {
        self.base.resolver()
    }

    fn get_dependencies(&mut self, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        Some(Seq::with(vec![Rc::new(RefCell::new(AssetDescriptor::new("contentcreate", AssetType::new::<crate::ctype::content::ContentVt>("mindustry.ctype.Content", "Content"))))]))
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for MapPreviewLoader {
    fn load_async(&mut self, manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) {
        let sibling = file.sibling(&file.name_without_extension());
        let r = arc_core::rt::throwable::try_catch(std::panic::AssertUnwindSafe(|| self.base.load_async(manager, file_name, &sibling, parameter)));
        if let Err(e) = r {
            Log::err(&format!("{e:?}"), &[]);
            if let Some(p) = parameter.and_then(|p| p.as_any().downcast_ref::<MapPreviewParameter>()) {
                Vars::maps().queue_new_preview(&p.map);
            }
        }
    }

    fn load_sync(&mut self, manager: &mut AssetManager, file_name: &str, file: &Fi, parameter: Option<&ParamsRef>) -> AssetRef {
        let r = arc_core::rt::throwable::try_catch(std::panic::AssertUnwindSafe(|| self.base.load_sync(manager, file_name, file, parameter)));
        match r {
            Ok(t) => t,
            Err(e) => {
                Log::err(&format!("{e:?}"), &[]);
                match arc_core::rt::throwable::try_catch(|| Rc::new(Texture::new_file(file))) {
                    Ok(t) => t,
                    Err(e2) => {
                        Log::err(&format!("{e2:?}"), &[]);
                        Rc::new(Texture::new_file(&Core::files().internal("sprites/error.png")))
                    }
                }
            }
        }
    }
}
