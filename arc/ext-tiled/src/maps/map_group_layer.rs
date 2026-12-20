// port of: Arc-160.8/extensions/tiled/src/arc/maps/MapGroupLayer.java

//! Map layer containing a set of MapLayers, objects and properties

use std::any::Any;
use std::cell::RefCell;

use crate::maps::map_layer::{MapLayer, MapLayerRef, MapLayerT};

#[derive(Default)]
pub struct MapGroupLayer {
    pub base: MapLayer,
    pub layers: RefCell<Vec<MapLayerRef>>,
}

impl MapGroupLayer {
    pub fn new() -> Self {
        Self::default()
    }
}

impl MapLayerT for MapGroupLayer {
    fn base(&self) -> &MapLayer {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn invalidate_render_offset(&self) {
        // super.invalidateRenderOffset()
        MapLayerT::invalidate_render_offset(&self.base);
        let layers: Vec<MapLayerRef> = self.layers.borrow().clone();
        for child in layers {
            child.invalidate_render_offset();
        }
    }
}
