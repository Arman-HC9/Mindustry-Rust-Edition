// port of: Arc-160.8/extensions/tiled/src/arc/maps/loaders/BaseTmxMapLoader.java

//! The shared part of the TMX loaders: layers, objects, properties and tile data.
//!
//! Port notes: the abstract generic Java class is a struct embedded by `TmxMapLoader` (its methods are not overridden).
//! `getTileIds` decompresses with flate2 (`GZIPInputStream` reads concatenated members: `MultiGzDecoder`).

use std::cell::RefCell;
use std::io::Read;
use std::rc::Rc;

use arc_core::assets::asset_loader_parameters::AssetLoaderParameters;
use arc_core::assets::loaders::file_handle_resolver::FileHandleResolver;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::texture::TextureFilter;
use arc_core::math::geom::polygon::Polygon;
use arc_core::math::geom::polyline::Polyline;
use arc_core::rt::java::{parse_boolean, parse_float, parse_int, parse_long};
use arc_core::rt::jregex;
use arc_core::util::serialization::base64_coder::Base64Coder;

use crate::maps::image_layer::ImageLayer;
use crate::maps::loaders::image_resolver::ImageResolver;
use crate::maps::loaders::xml_reader::{XmlReader, XmlRef};
use crate::maps::map_group_layer::MapGroupLayer;
use crate::maps::map_layer::{MapLayer, MapLayerExt, MapLayerRef, MapLayerT};
use crate::maps::map_object::MapObjectRef;
use crate::maps::map_properties::{MapProperties, MapValue};
use crate::maps::map_tile::MapTileRef;
use crate::maps::objects::ellipse_map_object::EllipseMapObject;
use crate::maps::objects::polygon_map_object::PolygonMapObject;
use crate::maps::objects::polyline_map_object::PolylineMapObject;
use crate::maps::objects::rectangle_map_object::RectangleMapObject;
use crate::maps::objects::tile_map_object::TileMapObject;
use crate::maps::tile_layer::{Cell, TileLayer};
use crate::maps::tiled_map::TiledMap;

pub const FLAG_FLIP_HORIZONTALLY: i32 = 0x80000000u32 as i32;
pub const FLAG_FLIP_VERTICALLY: i32 = 0x40000000;
pub const FLAG_FLIP_DIAGONALLY: i32 = 0x20000000;
pub const MASK_CLEAR: i32 = 0xE0000000u32 as i32;

pub struct BaseTmxMapLoader {
    pub resolver: FileHandleResolver,
    pub xml: XmlReader,
    pub root: Option<XmlRef>,
    pub convert_object_to_tile_space: bool,
    pub flip_y: bool,
    pub map_tile_width: i32,
    pub map_tile_height: i32,
    pub map_width_in_pixels: i32,
    pub map_height_in_pixels: i32,
    pub map: Option<Rc<TiledMap>>,
}

fn parse_i(s: &str) -> i32 {
    parse_int(s, 10).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{s}\""))
}

fn parse_f(s: &str) -> f32 {
    parse_float(s).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{s}\""))
}

impl BaseTmxMapLoader {
    pub fn new(resolver: FileHandleResolver) -> Self {
        BaseTmxMapLoader {
            resolver,
            xml: XmlReader::new(),
            root: None,
            convert_object_to_tile_space: false,
            flip_y: true,
            map_tile_width: 0,
            map_tile_height: 0,
            map_width_in_pixels: 0,
            map_height_in_pixels: 0,
            map: None,
        }
    }

    pub fn get_tile_ids(element: &XmlRef, width: i32, height: i32) -> Vec<i32> {
        let data = element.borrow().get_child_by_name("data").unwrap_or_else(|| panic!("NullPointerException"));
        let data = data.borrow();
        let Some(encoding) = data.get_attribute_or("encoding", None) else {
            // no 'encoding' attribute means that the encoding is XML
            panic!("ArcRuntimeException: Unsupported encoding (XML) for TMX Layer Data");
        };
        let mut ids = vec![0i32; (width * height).max(0) as usize];
        if encoding == "csv" {
            let array = jregex::split(data.get_text().unwrap_or_else(|| panic!("NullPointerException")), ",");
            for (i, s) in array.iter().enumerate() {
                let t = s.trim_matches(|c: char| c <= ' ');
                ids[i] = parse_long(t, 10).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{t}\"")) as i32;
            }
        } else if encoding == "base64" {
            let compression = data.get_attribute_or("compression", None);
            let bytes = Base64Coder::decode(data.get_text().unwrap_or(""));
            let mut is: Box<dyn Read> = match compression.as_deref() {
                None => Box::new(std::io::Cursor::new(bytes)),
                Some("gzip") => Box::new(std::io::BufReader::new(flate2::read::MultiGzDecoder::new(std::io::Cursor::new(bytes)))),
                Some("zlib") => Box::new(std::io::BufReader::new(flate2::read::ZlibDecoder::new(std::io::Cursor::new(bytes)))),
                Some(c) => panic!("ArcRuntimeException: Unrecognised compression ({c}) for TMX Layer Data"),
            };

            let mut temp = [0u8; 4];
            for y in 0..height {
                for x in 0..width {
                    let mut read = 0;
                    while read < temp.len() {
                        match is.read(&mut temp[read..]) {
                            Ok(0) => break,
                            Ok(n) => read += n,
                            Err(e) => panic!("ArcRuntimeException: Error Reading TMX Layer Data - IOException: {e}"),
                        }
                    }
                    if read != temp.len() {
                        panic!("ArcRuntimeException: Error Reading TMX Layer Data: Premature end of tile data");
                    }
                    ids[(y * width + x) as usize] = Self::unsigned_byte_to_int(temp[0])
                        | Self::unsigned_byte_to_int(temp[1]) << 8
                        | Self::unsigned_byte_to_int(temp[2]) << 16
                        | Self::unsigned_byte_to_int(temp[3]) << 24;
                }
            }
        } else {
            // any other value of 'encoding' is one we're not aware of, probably a feature of a future version of Tiled
            // or another editor
            panic!("ArcRuntimeException: Unrecognised encoding ({encoding}) for TMX Layer Data");
        }
        ids
    }

    pub fn unsigned_byte_to_int(b: u8) -> i32 {
        b as i32
    }

    /// `new StringTokenizer(path, "\\/")`: `..` goes to the parent.
    pub fn get_relative_file_handle(file: &Fi, path: &str) -> Fi {
        let mut result = file.parent();
        for token in path.split(['\\', '/']).filter(|t| !t.is_empty()) {
            if token == ".." {
                result = result.parent();
            } else {
                result = result.child(token);
            }
        }
        result
    }

    pub fn load_tile_group(&mut self, map: &mut TiledMap, parent_layers: &mut Vec<MapLayerRef>, element: &XmlRef, tmx_file: &Fi, image_resolver: &dyn ImageResolver) {
        if element.borrow().get_name() == "group" {
            let group_layer = Rc::new(MapGroupLayer::new());
            self.load_basic_layer_info(&group_layer.base, element);

            if let Some(properties) = element.borrow().get_child_by_name("properties") {
                Self::load_properties(&mut group_layer.base.properties.borrow_mut(), Some(&properties));
            }

            let count = element.borrow().get_child_count();
            for i in 0..count {
                let child = element.borrow().get_child(i);
                let mut layers = std::mem::take(&mut *group_layer.layers.borrow_mut());
                self.load_layer(map, &mut layers, &child, tmx_file, image_resolver);
                *group_layer.layers.borrow_mut() = layers;
            }

            let group_ref: MapLayerRef = group_layer.clone();
            for layer in group_layer.layers.borrow().iter() {
                layer.set_parent(Some(&group_ref));
            }

            parent_layers.push(group_ref);
        }
    }

    pub fn load_layer(&mut self, map: &mut TiledMap, parent_layers: &mut Vec<MapLayerRef>, element: &XmlRef, tmx_file: &Fi, image_resolver: &dyn ImageResolver) {
        let name = element.borrow().get_name().to_string();
        match name.as_str() {
            "group" => self.load_tile_group(map, parent_layers, element, tmx_file, image_resolver),
            "layer" => self.load_tile_layer(map, parent_layers, element),
            "objectgroup" => self.load_object_group(map, parent_layers, element),
            "imagelayer" => self.load_image_layer(map, parent_layers, element, tmx_file, image_resolver),
            _ => {}
        }
    }

    pub fn load_tile_layer(&mut self, map: &mut TiledMap, parent_layers: &mut Vec<MapLayerRef>, element: &XmlRef) {
        if element.borrow().get_name() == "layer" {
            let width = element.borrow().get_int_attribute_or("width", 0);
            let height = element.borrow().get_int_attribute_or("height", 0);
            let tile_width = map.properties.get_int("tilewidth").unwrap_or_else(|| panic!("NullPointerException"));
            let tile_height = map.properties.get_int("tileheight").unwrap_or_else(|| panic!("NullPointerException"));
            let layer = Rc::new(TileLayer::new(width, height, tile_width, tile_height));

            self.load_basic_layer_info(&layer.base, element);

            let ids = Self::get_tile_ids(element, width, height);
            let tilesets = &map.tilesets;
            for y in 0..height {
                for x in 0..width {
                    let id = ids[(y * width + x) as usize];
                    let flip_horizontally = (id & FLAG_FLIP_HORIZONTALLY) != 0;
                    let flip_vertically = (id & FLAG_FLIP_VERTICALLY) != 0;
                    let flip_diagonally = (id & FLAG_FLIP_DIAGONALLY) != 0;

                    if let Some(tile) = tilesets.get_tile(id & !MASK_CLEAR) {
                        let mut cell = Self::create_tile_layer_cell(flip_horizontally, flip_vertically, flip_diagonally);
                        cell.tile = Some(tile);
                        layer.set_cell(x, if self.flip_y { height - 1 - y } else { y }, Some(cell));
                    }
                }
            }

            if let Some(properties) = element.borrow().get_child_by_name("properties") {
                Self::load_properties(&mut layer.base.properties.borrow_mut(), Some(&properties));
            }
            parent_layers.push(layer);
        }
    }

    pub fn load_object_group(&mut self, map: &mut TiledMap, parent_layers: &mut Vec<MapLayerRef>, element: &XmlRef) {
        if element.borrow().get_name() == "objectgroup" {
            let layer = Rc::new(MapLayer::new());
            self.load_basic_layer_info(&*layer, element);
            if let Some(properties) = element.borrow().get_child_by_name("properties") {
                Self::load_properties(&mut layer.properties.borrow_mut(), Some(&properties));
            }

            for object_element in element.borrow().get_children_by_name("object") {
                self.load_object_layer(map, &layer, &object_element);
            }

            parent_layers.push(layer);
        }
    }

    pub fn load_image_layer(&mut self, _map: &mut TiledMap, parent_layers: &mut Vec<MapLayerRef>, element: &XmlRef, tmx_file: &Fi, image_resolver: &dyn ImageResolver) {
        if element.borrow().get_name() == "imagelayer" {
            let e = element.borrow();
            let x = if e.has_attribute("offsetx") {
                parse_i(&e.get_attribute_or("offsetx", Some("0")).unwrap())
            } else {
                parse_i(&e.get_attribute_or("x", Some("0")).unwrap())
            };
            let mut y = if e.has_attribute("offsety") {
                parse_i(&e.get_attribute_or("offsety", Some("0")).unwrap())
            } else {
                parse_i(&e.get_attribute_or("y", Some("0")).unwrap())
            };
            if self.flip_y {
                y = self.map_height_in_pixels - y;
            }

            let mut texture = None;

            if let Some(image) = e.get_child_by_name("image") {
                let source = image.borrow().get_attribute("source");
                let handle = Self::get_relative_file_handle(tmx_file, &source);
                let t = image_resolver.get_image(&handle.path());
                y -= t.height;
                texture = Some(t);
            }
            drop(e);

            let layer = Rc::new(ImageLayer::new(texture, x as f32, y as f32));

            self.load_basic_layer_info(&layer.base, element);

            if let Some(properties) = element.borrow().get_child_by_name("properties") {
                Self::load_properties(&mut layer.base.properties.borrow_mut(), Some(&properties));
            }

            parent_layers.push(layer);
        }
    }

    pub fn load_basic_layer_info(&self, layer: &dyn MapLayerT, element: &XmlRef) {
        let e = element.borrow();
        let name = e.get_attribute_or("name", None);
        let opacity = parse_f(&e.get_attribute_or("opacity", Some("1.0")).unwrap());
        let visible = e.get_int_attribute_or("visible", 1) == 1;
        let offset_x = e.get_float_attribute_or("offsetx", 0.0);
        let offset_y = e.get_float_attribute_or("offsety", 0.0);

        let b = layer.base();
        *b.name.borrow_mut() = name;
        b.opacity.set(opacity);
        b.visible.set(visible);
        layer.set_offset_x(offset_x);
        layer.set_offset_y(offset_y);
    }

    /// `loadObject(TiledMap map, MapLayer layer, Xml element)`
    pub fn load_object_layer(&mut self, map: &mut TiledMap, layer: &MapLayer, element: &XmlRef) {
        let mut objects = std::mem::take(&mut *layer.objects.borrow_mut());
        let h = self.map_height_in_pixels as f32;
        self.load_object(map, &mut objects, element, h);
        *layer.objects.borrow_mut() = objects;
    }

    /// `loadObject(TiledMap map, MapTile tile, Xml element)`
    pub fn load_object_tile(&mut self, map: &mut TiledMap, tile: &MapTileRef, element: &XmlRef) {
        let h = tile.borrow().region.height as f32;
        let mut objects = std::mem::take(tile.borrow_mut().get_objects());
        self.load_object(map, &mut objects, element, h);
        *tile.borrow_mut().get_objects() = objects;
    }

    /// `loadObject(TiledMap map, Seq<MapObject> objects, Xml element, float heightInPixels)`
    pub fn load_object(&mut self, map: &mut TiledMap, objects: &mut Vec<MapObjectRef>, element: &XmlRef, height_in_pixels: f32) {
        let e = element.borrow();
        if e.get_name() != "object" {
            return;
        }
        let mut object: Option<MapObjectRef> = None;
        let mut is_tile = false;

        let scale_x = if self.convert_object_to_tile_space { 1.0 / self.map_tile_width as f32 } else { 1.0 };
        let scale_y = if self.convert_object_to_tile_space { 1.0 / self.map_tile_height as f32 } else { 1.0 };

        let x = e.get_float_attribute_or("x", 0.0) * scale_x;
        let y = (if self.flip_y { height_in_pixels - e.get_float_attribute_or("y", 0.0) } else { e.get_float_attribute_or("y", 0.0) }) * scale_y;

        let width = e.get_float_attribute_or("width", 0.0) * scale_x;
        let height = e.get_float_attribute_or("height", 0.0) * scale_y;
        let flip_sign = if self.flip_y { -1.0 } else { 1.0 };

        let read_points = |child: &XmlRef| -> Vec<f32> {
            let points = jregex::split(&child.borrow().get_attribute("points"), " ");
            let mut vertices = vec![0.0f32; points.len() * 2];
            for (i, p) in points.iter().enumerate() {
                let point = jregex::split(p, ",");
                vertices[i * 2] = parse_f(&point[0]) * scale_x;
                vertices[i * 2 + 1] = parse_f(&point[1]) * scale_y * flip_sign;
            }
            vertices
        };

        if e.get_child_count() > 0 {
            if let Some(child) = e.get_child_by_name("polygon") {
                let mut polygon = Polygon::with_vertices(read_points(&child));
                polygon.set_position(x, y);
                object = Some(Rc::new(RefCell::new(PolygonMapObject::new(polygon))));
            } else if let Some(child) = e.get_child_by_name("polyline") {
                let mut polyline = Polyline::with_vertices(read_points(&child));
                polyline.set_position(x, y);
                object = Some(Rc::new(RefCell::new(PolylineMapObject::new(polyline))));
            } else if e.get_child_by_name("ellipse").is_some() {
                object = Some(Rc::new(RefCell::new(EllipseMapObject::new(x, if self.flip_y { y - height } else { y }, width, height))));
            }
        }
        let object = match object {
            Some(o) => o,
            None => {
                if let Some(gid) = e.get_attribute_or("gid", None) {
                    let id = parse_long(&gid, 10).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{gid}\"")) as i32;
                    let flip_horizontally = (id & FLAG_FLIP_HORIZONTALLY) != 0;
                    let flip_vertically = (id & FLAG_FLIP_VERTICALLY) != 0;

                    let tile = map.tilesets.get_tile(id & !MASK_CLEAR).unwrap_or_else(|| panic!("NullPointerException"));
                    let mut tile_map_object = TileMapObject::new(tile, flip_horizontally, flip_vertically);
                    let (region_w, region_h) = {
                        let r = tile_map_object.texture.texture_region.as_ref().unwrap();
                        (r.width as f32, r.height as f32)
                    };
                    tile_map_object.texture.base.properties.put("gid", MapValue::Int(id));
                    tile_map_object.texture.x = x;
                    let y1 = if self.flip_y { y } else { y - height };
                    tile_map_object.texture.y = y1;
                    let object_width = e.get_float_attribute_or("width", region_w);
                    let object_height = e.get_float_attribute_or("height", region_h);
                    tile_map_object.texture.scale_x = scale_x * (object_width / region_w);
                    tile_map_object.texture.scale_y = scale_y * (object_height / region_h);
                    tile_map_object.texture.rotation = e.get_float_attribute_or("rotation", 0.0);
                    is_tile = true;
                    Rc::new(RefCell::new(tile_map_object)) as MapObjectRef
                } else {
                    Rc::new(RefCell::new(RectangleMapObject::new(x, if self.flip_y { y - height } else { y }, width, height))) as MapObjectRef
                }
            }
        };
        {
            let mut o = object.borrow_mut();
            let base = o.base_mut();
            base.name = e.get_attribute_or("name", None);
            if let Some(rotation) = e.get_attribute_or("rotation", None) {
                base.properties.put("rotation", MapValue::Float(parse_f(&rotation)));
            }
            if let Some(type_) = e.get_attribute_or("type", None) {
                base.properties.put("type", MapValue::Str(type_));
            }
            let id = e.get_int_attribute_or("id", 0);
            if id != 0 {
                base.properties.put("id", MapValue::Int(id));
            }
            base.properties.put("x", MapValue::Float(x));

            if is_tile {
                base.properties.put("y", MapValue::Float(y));
            } else {
                base.properties.put("y", MapValue::Float(if self.flip_y { y - height } else { y }));
            }
            base.properties.put("width", MapValue::Float(width));
            base.properties.put("height", MapValue::Float(height));
            base.visible = e.get_int_attribute_or("visible", 1) == 1;
            if let Some(properties) = e.get_child_by_name("properties") {
                Self::load_properties(&mut base.properties, Some(&properties));
            }
        }
        objects.push(object);
    }

    pub fn load_properties(properties: &mut MapProperties, element: Option<&XmlRef>) {
        let Some(element) = element else { return };
        let e = element.borrow();
        if e.get_name() == "properties" {
            for property in e.get_children_by_name("property") {
                let p = property.borrow();
                let name = p.get_attribute_or("name", None);
                let mut value = p.get_attribute_or("value", None);
                let type_ = p.get_attribute_or("type", None);
                if value.is_none() {
                    value = p.get_text().map(str::to_string);
                }
                let cast_value = Self::cast_property(name.as_deref(), value, type_.as_deref());
                properties.put(name.as_deref().unwrap_or_else(|| panic!("NullPointerException")), cast_value);
            }
        }
    }

    /// `castProperty(String name, String value, String type)`
    fn cast_property(name: Option<&str>, value: Option<String>, type_: Option<&str>) -> MapValue {
        let Some(value) = value else {
            return match type_ {
                None => MapValue::Null,
                Some(_) => panic!("NumberFormatException: Cannot parse null string"),
            };
        };
        match type_ {
            None => MapValue::Str(value),
            Some("int") => MapValue::Int(parse_i(&value)),
            Some("float") => MapValue::Float(parse_f(&value)),
            Some("bool") => MapValue::Bool(parse_boolean(&value)),
            Some("color") => {
                // Tiled uses the format #AARRGGBB
                let opaque_color = &value[3..];
                let alpha = &value[1..3];
                MapValue::Color(Color::value_of(&format!("{opaque_color}{alpha}")))
            }
            Some(t) => panic!(
                "ArcRuntimeException: Wrong type given for property {}, given : {t}, supported : string, bool, int, float, color",
                name.unwrap_or("null")
            ),
        }
    }

    pub fn create_tile_layer_cell(flip_horizontally: bool, flip_vertically: bool, flip_diagonally: bool) -> Cell {
        let mut cell = Cell::default();
        if flip_diagonally {
            if flip_horizontally && flip_vertically {
                cell.flip_horizontally = true;
                cell.rotation = Cell::ROTATE_270;
            } else if flip_horizontally {
                cell.rotation = Cell::ROTATE_270;
            } else if flip_vertically {
                cell.rotation = Cell::ROTATE_90;
            } else {
                cell.flip_vertically = true;
                cell.rotation = Cell::ROTATE_270;
            }
        } else {
            cell.rotation = if flip_vertically { Cell::ROTATE_180 } else { 0 };
            cell.flip_horizontally = flip_horizontally;
            cell.flip_vertically = flip_vertically;
        }
        cell
    }
}

/// `BaseTmxMapLoader.Parameters`
pub struct Parameters {
    pub base: AssetLoaderParameters,
    /// generate mipmaps?
    pub generate_mip_maps: bool,
    /// The TextureFilter to use for minification
    pub texture_min_filter: TextureFilter,
    /// The TextureFilter to use for magnification
    pub texture_mag_filter: TextureFilter,
    /// Whether to convert the objects' pixel position and size to the equivalent in tile space.
    pub convert_object_to_tile_space: bool,
    /// Whether to flip all Y coordinates so that Y positive is down. All Arc renderers require flipped Y coordinates,
    /// and thus flipY set to true. This parameter is included for non-rendering related purposes of TMX files, or
    /// custom renderers.
    pub flip_y: bool,
}

impl Default for Parameters {
    fn default() -> Self {
        Parameters {
            base: AssetLoaderParameters::new(),
            generate_mip_maps: false,
            texture_min_filter: TextureFilter::nearest,
            texture_mag_filter: TextureFilter::nearest,
            convert_object_to_tile_space: false,
            flip_y: true,
        }
    }
}
