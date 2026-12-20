// port of: Arc-160.8/extensions/tiled/src/arc/maps/TiledMap.java

//! Represents a tiled map, adds the concept of tiles and tilesets.

use std::any::Any;
use std::rc::Rc;

use arc_core::assets::asset_descriptor::Asset;
use arc_core::graphics::texture::Texture;

use crate::maps::map_layer::MapLayerRef;
use crate::maps::map_properties::MapProperties;
use crate::maps::tile_sets::TileSets;

#[derive(Default)]
pub struct TiledMap {
    pub layers: Vec<MapLayerRef>,
    pub properties: MapProperties,
    pub tilesets: TileSets,
    /// `Seq<? extends Disposable>`: the textures the map owns.
    owned_resources: Option<Vec<Rc<Texture>>>,
}

impl TiledMap {
    pub fn new() -> Self {
        Self::default()
    }

    /// Used by loaders to set resources when loading the map directly, without `AssetManager`. To be disposed in
    /// `#dispose()`.
    pub fn set_owned_resources(&mut self, resources: Vec<Rc<Texture>>) {
        self.owned_resources = Some(resources);
    }

    /// @return the first layer with this name, or null if none is found.
    pub fn get_layer(&self, name: &str) -> Option<MapLayerRef> {
        self.layers.iter().find(|l| l.base().name.borrow().as_deref() == Some(name)).cloned()
    }

    pub fn dispose(&self) {
        if let Some(resources) = &self.owned_resources {
            for resource in resources {
                resource.dispose();
            }
        }
    }
}

impl Asset for TiledMap {
    const NAME: &'static str = "arc.maps.TiledMap";
    const SIMPLE_NAME: &'static str = "TiledMap";

    fn dispose_fn() -> Option<fn(&dyn Any)> {
        Some(|a| a.downcast_ref::<TiledMap>().unwrap().dispose())
    }
}
