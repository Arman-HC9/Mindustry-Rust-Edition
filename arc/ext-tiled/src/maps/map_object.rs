// port of: Arc-160.8/extensions/tiled/src/arc/maps/MapObject.java

//! Generic Map entity with basic attributes like name, opacity, color.
//!
//! Port notes: the subclasses embed this struct and implement [`MapObjectT`]; objects are shared as [`MapObjectRef`]
//! (`instanceof` = `as_any().downcast_ref`).

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::graphics::color::Color;

use crate::maps::map_properties::MapProperties;

/// A shared map object of any class.
pub type MapObjectRef = Rc<RefCell<dyn MapObjectT>>;

/// The class hierarchy of `MapObject`.
pub trait MapObjectT: Any {
    fn base(&self) -> &MapObject;
    fn base_mut(&mut self) -> &mut MapObject;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Implements `MapObjectT` for a struct whose `MapObject` is reached through `$($path).+`.
#[macro_export]
macro_rules! impl_map_object {
    ($ty:ty, $($path:ident).+) => {
        impl $crate::maps::map_object::MapObjectT for $ty {
            fn base(&self) -> &$crate::maps::map_object::MapObject {
                &self.$($path).+
            }

            fn base_mut(&mut self) -> &mut $crate::maps::map_object::MapObject {
                &mut self.$($path).+
            }

            fn as_any(&self) -> &dyn std::any::Any {
                self
            }

            fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
                self
            }
        }
    };
}

#[derive(Clone)]
pub struct MapObject {
    /// `null` after the loader sets a missing name
    pub name: Option<String>,
    pub opacity: f32,
    pub visible: bool,
    pub properties: MapProperties,
    pub color: Color,
}

impl Default for MapObject {
    fn default() -> Self {
        MapObject { name: Some(String::new()), opacity: 1.0, visible: true, properties: MapProperties::new(), color: Color::white }
    }
}

impl MapObject {
    pub fn new() -> Self {
        Self::default()
    }
}

impl MapObjectT for MapObject {
    fn base(&self) -> &MapObject {
        self
    }

    fn base_mut(&mut self) -> &mut MapObject {
        self
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
