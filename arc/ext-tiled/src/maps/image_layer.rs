// port of: Arc-160.8/extensions/tiled/src/arc/maps/ImageLayer.java

//! A layer drawing a single image.

use std::any::Any;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::maps::map_layer::{MapLayer, MapLayerT};

pub struct ImageLayer {
    pub base: MapLayer,
    pub region: RefCell<Option<TextureRegion>>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,
}

impl ImageLayer {
    pub fn new(region: Option<TextureRegion>, x: f32, y: f32) -> Self {
        ImageLayer { base: MapLayer::new(), region: RefCell::new(region), x: Cell::new(x), y: Cell::new(y) }
    }
}

impl MapLayerT for ImageLayer {
    fn base(&self) -> &MapLayer {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
