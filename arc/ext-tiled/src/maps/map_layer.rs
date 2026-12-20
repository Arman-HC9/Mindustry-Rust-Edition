// port of: Arc-160.8/extensions/tiled/src/arc/maps/MapLayer.java

//! Map layer containing a set of objects and properties
//!
//! Port notes: layers are shared [`MapLayerRef`] (`Rc<dyn MapLayerT>`, the parent link is a `Weak`), so the fields of
//! [`MapLayer`] use interior mutability. `invalidateRenderOffset` is overridden by `MapGroupLayer`: it is a trait method.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::maps::map_object::MapObjectRef;
use crate::maps::map_properties::MapProperties;

/// A shared layer of any class.
pub type MapLayerRef = Rc<dyn MapLayerT>;

/// The class hierarchy of `MapLayer`.
pub trait MapLayerT: Any {
    fn base(&self) -> &MapLayer;
    fn as_any(&self) -> &dyn Any;

    /// Sets render offset re-calculation flag
    fn invalidate_render_offset(&self) {
        self.base().render_offset_dirty.set(true);
    }
}

pub struct MapLayer {
    pub name: RefCell<Option<String>>,
    pub opacity: Cell<f32>,
    pub visible: Cell<bool>,
    offset_x: Cell<f32>,
    offset_y: Cell<f32>,
    render_offset_x: Cell<f32>,
    render_offset_y: Cell<f32>,
    render_offset_dirty: Cell<bool>,
    parent: RefCell<Option<Weak<dyn MapLayerT>>>,
    pub objects: RefCell<Vec<MapObjectRef>>,
    pub properties: RefCell<MapProperties>,
}

impl Default for MapLayer {
    fn default() -> Self {
        MapLayer {
            name: RefCell::new(Some(String::new())),
            opacity: Cell::new(1.0),
            visible: Cell::new(true),
            offset_x: Cell::new(0.0),
            offset_y: Cell::new(0.0),
            render_offset_x: Cell::new(0.0),
            render_offset_y: Cell::new(0.0),
            render_offset_dirty: Cell::new(true),
            parent: RefCell::new(None),
            objects: RefCell::new(Vec::new()),
            properties: RefCell::new(MapProperties::new()),
        }
    }
}

impl MapLayerT for MapLayer {
    fn base(&self) -> &MapLayer {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl MapLayer {
    pub fn new() -> Self {
        Self::default()
    }
}

/// The non-virtual methods of `MapLayer`, for every layer class.
pub trait MapLayerExt: MapLayerT {
    /// @return layer's x offset
    fn get_offset_x(&self) -> f32 {
        self.base().offset_x.get()
    }

    /// @param offsetX new x offset for the layer
    fn set_offset_x(&self, offset_x: f32) {
        self.base().offset_x.set(offset_x);
        self.invalidate_render_offset();
    }

    /// @return layer's y offset
    fn get_offset_y(&self) -> f32 {
        self.base().offset_y.get()
    }

    /// @param offsetY new y offset for the layer
    fn set_offset_y(&self, offset_y: f32) {
        self.base().offset_y.set(offset_y);
        self.invalidate_render_offset();
    }

    /// @return the layer's x render offset, this takes into consideration all parent layers' offsets
    fn get_render_offset_x(&self) -> f32 {
        if self.base().render_offset_dirty.get() {
            self.calculate_render_offsets();
        }
        self.base().render_offset_x.get()
    }

    /// @return the layer's y render offset, this takes into consideration all parent layers' offsets
    fn get_render_offset_y(&self) -> f32 {
        if self.base().render_offset_dirty.get() {
            self.calculate_render_offsets();
        }
        self.base().render_offset_y.get()
    }

    /// @return the layer's parent `MapLayer`, or null if the layer does not have a parent
    fn get_parent(&self) -> Option<MapLayerRef> {
        self.base().parent.borrow().as_ref().and_then(|p| p.upgrade())
    }

    /// @param parent the layer's new parent {@MapLayer}, internal use only
    fn set_parent(&self, parent: Option<&MapLayerRef>) {
        if let Some(p) = parent {
            if std::ptr::eq(p.base(), self.base()) {
                panic!("ArcRuntimeException: Can't set self as the parent");
            }
        }
        *self.base().parent.borrow_mut() = parent.map(Rc::downgrade);
    }

    fn calculate_render_offsets(&self) {
        let b = self.base();
        if let Some(parent) = self.get_parent() {
            parent.calculate_render_offsets();
            b.render_offset_x.set(parent.get_render_offset_x() + b.offset_x.get());
            b.render_offset_y.set(parent.get_render_offset_y() + b.offset_y.get());
        } else {
            b.render_offset_x.set(b.offset_x.get());
            b.render_offset_y.set(b.offset_y.get());
        }
        b.render_offset_dirty.set(false);
    }
}

impl<T: MapLayerT + ?Sized> MapLayerExt for T {}
