// port of: Mindustry-160.8/core/src/mindustry/maps/filters/GenerateFilter.java

//! Port notes: filters are shared and mutated by their option closures, so they are `Rc<dyn GenerateFilterT>` with
//! `Cell` fields. The methods overridden by subclasses are trait methods with the Java defaults; `copy()` is
//! `Object.clone()` (every class derives `Clone`).

use std::any::Any;
use std::cell::Cell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::mathf::Mathf;
use arc_core::util::noise::ridged::Ridged;
use arc_core::util::noise::simplex::Simplex;
use arc_core::util::pack::Pack;

use crate::content::blocks::Blocks;
use crate::gen_::PackTile;
use crate::maps::filters::filter_option::FilterOption;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::environment::ore_block::OreBlock;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;

/// `PackTileStruct`: read by the struct generator (`gen_::PackTile`).
#[cfg(any())]
#[struct_]
struct PackTileStruct {
    block: i16,
    floor: i16,
    overlay: i16,
}

/// The fields of `GenerateFilter`.
#[derive(Clone, Default)]
pub struct GenerateFilterBase {
    pub seed: Cell<i32>,
}

/// A `GenerateFilter` of any class.
pub trait GenerateFilterT: Any {
    fn filter(&self) -> &GenerateFilterBase;

    fn as_any(&self) -> &dyn Any;

    /// `copy()`
    fn copy(&self) -> Rc<dyn GenerateFilterT>;

    /// The public fields of the class, in declaration order, but `seed` (see [`FilterField`]).
    fn json_fields(&self) -> Vec<(&'static str, FilterField)> {
        Vec::new()
    }

    /// Sets the public field `name` from its JSON value; false for a field the class does not have.
    fn set_json_field(&self, _name: &str, _value: &arc_core::util::serialization::json_value::JsonValue) -> bool {
        false
    }

    /// The Java class name (`getSimpleName()`).
    fn class_name(&self) -> &'static str;

    /// @return a new array of options for configuring this filter
    /// `options()`
    fn options(self: Rc<Self>) -> Vec<FilterOption>;

    /// apply the actual filter on the input
    /// `apply(GenerateInput in)`
    fn apply_input(&self, _in: &mut GenerateInput) {}

    /// `apply(Tiles tiles, GenerateInput in)`
    fn apply(&self, tiles: &Tiles, input: &mut GenerateInput) {
        apply_base(self, tiles, input);
    }

    /// `draw(Image image)`: editor preview overlay
    fn draw(&self, _image: &dyn arc_core::scene::element::Element) {}

    /// `icon()`
    fn icon(&self) -> u16 {
        0
    }

    /// @return whether this filter needs a read/write buffer (e.g. not a 1:1 tile mapping).
    /// `isBuffered()`
    fn is_buffered(&self) -> bool {
        false
    }

    /// @return whether this filter can *only* be used while generating the map, e.g. is not undoable.
    /// `isPost()`
    fn is_post(&self) -> bool {
        false
    }
}

/// `b instanceof T`
pub fn is<T: 'static>(b: &'static dyn BlockT) -> bool {
    (b as &dyn crate::ctype::content::ContentT).find_class::<T>().is_some()
}

/// The body of `GenerateFilter.apply(Tiles tiles, GenerateInput in)` (the `super` of the classes overriding it).
pub fn apply_base<F: GenerateFilterT + ?Sized>(this: &F, tiles: &Tiles, input: &mut GenerateInput) {
    let air = Blocks::air();
    let ore_check = |floor: &'static dyn BlockT, overlay: &'static dyn BlockT| -> &'static dyn BlockT {
        let f = Floor::of_block(floor);
        if !f.has_surface() && Floor::of_block(overlay).needs_surface.get() && is::<OreBlock>(overlay) { air } else { overlay }
    };

    if this.is_buffered() {
        // buffer of tiles used, each tile packed into a long struct
        let n = (tiles.width * tiles.height) as usize;
        let mut buffer = vec![0i64; n];

        for (i, b) in buffer.iter_mut().enumerate() {
            input.set_tile(&tiles.geti(i as i32).unwrap());
            this.apply_input(input);

            *b = PackTile::get(input.block.id.get(), input.floor.id.get(), input.overlay.id.get());
        }

        // write to buffer
        for (i, &b) in buffer.iter().enumerate() {
            let tile = tiles.geti(i as i32).unwrap();

            let content = Vars::content();
            let block = content.block(PackTile::block(b) as i32);
            let floorb = content.block(PackTile::floor(b) as i32);
            let overlay = content.block(PackTile::overlay(b) as i32);

            if is::<Floor>(floorb) {
                tile.set_floor(floorb);
                tile.set_overlay(ore_check(floorb, overlay));
            }

            if !tile.block().synthetic() && !block.synthetic() {
                tile.set_block(block);
            }
        }
    } else {
        for tile in tiles.iter() {
            input.set_tile(&tile);
            this.apply_input(input);

            if is::<Floor>(input.floor) {
                tile.set_floor(input.floor);
                tile.set_overlay(ore_check(input.floor, input.overlay));
            }

            if !tile.block().synthetic() && !input.block.synthetic() {
                tile.set_block(input.block);
            }
            tile.set_packed_data(input.packed_data);
        }
    }
}

impl dyn GenerateFilterT {
    /// `seed`
    pub fn seed(&self) -> i32 {
        self.filter().seed.get()
    }

    /// `simpleName()`
    pub fn simple_name(&self) -> String {
        self.class_name().to_lowercase().replace("filter", "")
    }

    /// localized display name
    /// `name()`
    pub fn name(&self) -> String {
        Core::bundle().get(&format!("filter.{}", self.simple_name()))
    }

    /// set the seed to a random number
    /// `randomize()`
    pub fn randomize(&self) {
        self.filter().seed.set(Mathf::random_int(999999999));
    }
}

// utility generation functions; + 10 is added as noise has similar values at 0,0

/// `noise(int seedOffset, GenerateInput in, float scl, float mag)`
pub fn noise_offset(seed: i32, seed_offset: i32, input: &GenerateInput, scl: f32, mag: f32) -> f32 {
    Simplex::noise2d(seed_offset.wrapping_add(seed), 1.0, 0.0, (1.0 / scl) as f64, (input.x + 10) as f64, (input.y + 10) as f64) * mag
}

/// `noise(GenerateInput in, float scl, float mag)`
pub fn noise_in(seed: i32, input: &GenerateInput, scl: f32, mag: f32) -> f32 {
    Simplex::noise2d(seed, 1.0, 0.0, (1.0 / scl) as f64, (input.x + 10) as f64, (input.y + 10) as f64) * mag
}

/// `noise(GenerateInput in, float scl, float mag, float octaves, float persistence)`
pub fn noise_in_octaves(seed: i32, input: &GenerateInput, scl: f32, mag: f32, octaves: f32, persistence: f32) -> f32 {
    Simplex::noise2d(seed, octaves as f64, persistence as f64, (1.0 / scl) as f64, (input.x + 10) as f64, (input.y + 10) as f64) * mag
}

/// `noise(float x, float y, float scl, float mag, float octaves, float persistence)`
pub fn noise_xy(seed: i32, x: f32, y: f32, scl: f32, mag: f32, octaves: f32, persistence: f32) -> f32 {
    Simplex::noise2d(seed, octaves as f64, persistence as f64, (1.0 / scl) as f64, (x + 10.0) as f64, (y + 10.0) as f64) * mag
}

/// `rnoise(float x, float y, float scl, float mag)`
pub fn rnoise(seed: i32, x: f32, y: f32, scl: f32, mag: f32) -> f32 {
    Ridged::noise2d(seed.wrapping_add(1), x as i32 as f64, y as i32 as f64, (1.0 / scl) as f64) * mag
}

/// `rnoise(float x, float y, int octaves, float scl, float falloff, float mag)`
pub fn rnoise_octaves(seed: i32, x: f32, y: f32, octaves: i32, scl: f32, falloff: f32, mag: f32) -> f32 {
    Ridged::noise2d_full(seed.wrapping_add(1), x as i32 as f64, y as i32 as f64, octaves, falloff as f64, (1.0 / scl) as f64) * mag
}

/// `chance(int x, int y)`
pub fn chance(seed: i32, x: i32, y: i32) -> f32 {
    Mathf::random_seed(Pack::long_int(x, y.wrapping_add(seed)))
}

/// `TileProvider`: `Tile get(int x, int y)`
pub type TileProvider = Rc<dyn Fn(i32, i32) -> Rc<Tile>>;

/// an input for generating at a certain coordinate. should only be instantiated once.
pub struct GenerateInput {
    /// input size parameters
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// output parameters
    pub floor: &'static dyn BlockT,
    pub block: &'static dyn BlockT,
    pub overlay: &'static dyn BlockT,
    pub packed_data: i64,
    buffer: Option<TileProvider>,
}

impl Default for GenerateInput {
    fn default() -> Self {
        Self::new()
    }
}

impl GenerateInput {
    /// `GenerateInput()` (the Java fields start null: air here, overwritten by `set` before any use)
    pub fn new() -> GenerateInput {
        let air = Blocks::air();
        GenerateInput { x: 0, y: 0, width: 0, height: 0, floor: air, block: air, overlay: air, packed_data: 0, buffer: None }
    }

    /// `set(int x, int y, Block block, Block floor, Block overlay, long packedData)`
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, x: i32, y: i32, block: &'static dyn BlockT, floor: &'static dyn BlockT, overlay: &'static dyn BlockT, packed_data: i64) {
        self.floor = floor;
        self.block = block;
        self.overlay = overlay;
        self.x = x;
        self.y = y;
        self.packed_data = packed_data;
    }

    /// `set(Tile tile)`
    pub fn set_tile(&mut self, tile: &Tile) {
        self.set(tile.x.get() as i32, tile.y.get() as i32, tile.block.get(), tile.floor.get(), tile.overlay.get(), tile.get_packed_data());
    }

    /// `begin(int width, int height, TileProvider buffer)`
    pub fn begin(&mut self, width: i32, height: i32, buffer: TileProvider) {
        self.buffer = Some(buffer);
        self.width = width;
        self.height = height;
    }

    /// `tile(float x, float y)`
    pub fn tile(&self, x: f32, y: f32) -> Rc<Tile> {
        let buffer = self.buffer.as_ref().unwrap_or_else(|| panic!("NullPointerException: buffer"));
        buffer(Mathf::clamp_int(x as i32, 0, self.width - 1), Mathf::clamp_int(y as i32, 0, self.height - 1))
    }
}

/// Implements the structural methods of [`GenerateFilterT`] (`filter`, `as_any`, `copy`, `class_name`) for a filter
/// class with a `base: GenerateFilterBase` field.
#[macro_export]
macro_rules! generate_filter_base {
    ($ty:ident) => {
        fn filter(&self) -> &$crate::maps::filters::generate_filter::GenerateFilterBase {
            &self.base
        }

        fn as_any(&self) -> &dyn std::any::Any {
            self
        }

        fn copy(&self) -> std::rc::Rc<dyn $crate::maps::filters::generate_filter::GenerateFilterT> {
            std::rc::Rc::new(self.clone())
        }

        fn class_name(&self) -> &'static str {
            stringify!($ty)
        }
    };
}

/// A public field of a filter in its JSON form (Java reflects over the fields of the class; the port lists them by hand:
/// `GenerateFilterT::json_fields`).
#[derive(Clone)]
pub enum FilterField {
    Float(f32),
    Int(i32),
    Bool(bool),
    Block(&'static dyn BlockT),
    /// a nullable `String`
    Str(Option<String>),
}

impl FilterField {
    /// Whether two values of one field are equal (Java `Json` compares a field with the one of a default instance).
    pub fn same_value(&self, other: &FilterField) -> bool {
        match (self, other) {
            (FilterField::Float(a), FilterField::Float(b)) => a == b,
            (FilterField::Int(a), FilterField::Int(b)) => a == b,
            (FilterField::Bool(a), FilterField::Bool(b)) => a == b,
            (FilterField::Str(a), FilterField::Str(b)) => a == b,
            (FilterField::Block(a), FilterField::Block(b)) => std::ptr::addr_eq(*a as *const dyn BlockT, *b as *const dyn BlockT),
            _ => false,
        }
    }
}

/// Implements `GenerateFilterT::json_fields` / `set_json_field` for the listed fields (`"javaName" => rust_field: kind`, declaration order).
#[macro_export]
macro_rules! filter_json_fields {
    ($($name:literal => $field:ident : $kind:ident),* $(,)?) => {
        fn json_fields(&self) -> Vec<(&'static str, $crate::maps::filters::generate_filter::FilterField)> {
            vec![$(($name, $crate::filter_json_fields!(@get self.$field, $kind))),*]
        }

        fn set_json_field(&self, name: &str, value: &arc_core::util::serialization::json_value::JsonValue) -> bool {
            match name {
                $($name => $crate::filter_json_fields!(@set self.$field, $kind, value),)*
                _ => return false,
            }
            true
        }
    };
    (@get $e:expr, f32) => { $crate::maps::filters::generate_filter::FilterField::Float($e.get()) };
    (@get $e:expr, i32) => { $crate::maps::filters::generate_filter::FilterField::Int($e.get()) };
    (@get $e:expr, bool) => { $crate::maps::filters::generate_filter::FilterField::Bool($e.get()) };
    (@get $e:expr, block) => { $crate::maps::filters::generate_filter::FilterField::Block($e.get()) };
    (@get $e:expr, string) => { $crate::maps::filters::generate_filter::FilterField::Str($e.borrow().clone()) };
    (@set $e:expr, string, $v:expr) => { *$e.borrow_mut() = $v.as_string() };
    (@set $e:expr, f32, $v:expr) => { $e.set($v.as_float()) };
    (@set $e:expr, i32, $v:expr) => { $e.set($v.as_int()) };
    (@set $e:expr, bool, $v:expr) => { $e.set($v.as_boolean()) };
    (@set $e:expr, block, $v:expr) => { $e.set($crate::maps::filters::generate_filter::block_from_json($v)) };
}

/// The `Block` serializer of `JsonIO`: the block by name, then through the save fallbacks, else air.
pub fn block_from_json(value: &arc_core::util::serialization::json_value::JsonValue) -> &'static dyn BlockT {
    let name = value.as_string().unwrap_or_default();
    let content = Vars::content();
    let mut block = content.block_by_name(&name);
    if block.is_none() {
        // `SaveVersion.fallback.get(name, "")`
        let fallback = crate::io::save_file_reader::SaveFileReader::fallback(&name);
        if fallback != name {
            block = content.block_by_name(fallback);
        }
    }
    block.unwrap_or_else(Blocks::air)
}
