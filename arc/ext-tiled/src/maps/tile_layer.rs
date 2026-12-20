// port of: Arc-160.8/extensions/tiled/src/arc/maps/TileLayer.java

//! Layer for a TiledMap.

use std::any::Any;
use std::cell::RefCell;

use crate::maps::map_layer::{MapLayer, MapLayerT};
use crate::maps::map_tile::MapTileRef;

pub struct TileLayer {
    pub base: MapLayer,
    pub width: i32,
    pub height: i32,
    pub tile_width: f32,
    pub tile_height: f32,
    /// `Cell[width][height]`, column-major like the Java array of arrays.
    cells: RefCell<Vec<Option<Cell>>>,
}

impl TileLayer {
    /// Creates TiledMap layer
    /// @param width layer width in tiles
    /// @param height layer height in tiles
    /// @param tileWidth tile width in pixels
    /// @param tileHeight tile height in pixels
    pub fn new(width: i32, height: i32, tile_width: i32, tile_height: i32) -> Self {
        TileLayer {
            base: MapLayer::new(),
            width,
            height,
            tile_width: tile_width as f32,
            tile_height: tile_height as f32,
            cells: RefCell::new(vec![None; (width.max(0) * height.max(0)) as usize]),
        }
    }

    /// @return `Cell` at (x, y)
    pub fn get_cell(&self, x: i32, y: i32) -> Option<Cell> {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return None;
        }
        self.cells.borrow()[(x * self.height + y) as usize].clone()
    }

    /// Sets the `Cell` at the given location.
    pub fn set_cell(&self, x: i32, y: i32, cell: Option<Cell>) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }
        self.cells.borrow_mut()[(x * self.height + y) as usize] = cell;
    }

    pub fn get_tile(&self, x: i32, y: i32) -> Option<MapTileRef> {
        self.get_cell(x, y).and_then(|c| c.tile)
    }
}

impl MapLayerT for TileLayer {
    fn base(&self) -> &MapLayer {
        &self.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// represents a cell in a TiledLayer: TiledMapTile, flip and rotation properties.
#[derive(Clone, Default)]
pub struct Cell {
    pub tile: Option<MapTileRef>,
    pub flip_horizontally: bool,
    pub flip_vertically: bool,
    pub rotation: i32,
}

impl Cell {
    pub const ROTATE_0: i32 = 0;
    pub const ROTATE_90: i32 = 1;
    pub const ROTATE_180: i32 = 2;
    pub const ROTATE_270: i32 = 3;
}
