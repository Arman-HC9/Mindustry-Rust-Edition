// port of: Arc-160.8/extensions/tiled/src/arc/maps/loaders/TmxMapLoader.java

//! synchronous loader for TMX maps created with the Tiled tool
//!
//! Port notes: extends `BaseTmxMapLoader` by embedding it (`base`). The map being loaded asynchronously is kept until
//! `loadSync` hands it over.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::assets::asset_descriptor::{AssetDescriptor, AssetDescriptorRef, AssetRef, AssetType};
use arc_core::assets::asset_loader_parameters::{AssetLoaderParameters, AssetParams, ParamsRef};
use arc_core::assets::asset_manager::AssetManager;
use arc_core::assets::loaders::asset_loader::AssetLoader;
use arc_core::assets::loaders::asynchronous_asset_loader::AsynchronousAssetLoader;
use arc_core::assets::loaders::file_handle_resolver::{internal_resolver, FileHandleResolver};
use arc_core::assets::loaders::texture_loader::TextureParameter;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::texture::Texture;
use arc_core::rt::throwable::try_catch;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::struct_::seq::Seq;

use crate::maps::loaders::base_tmx_map_loader::{self as base, BaseTmxMapLoader};
use crate::maps::loaders::image_resolver::{AssetManagerImageResolver, DirectImageResolver, ImageResolver};
use crate::maps::loaders::xml_reader::XmlRef;
use crate::maps::map_properties::MapValue;
use crate::maps::map_tile::MapTile;
use crate::maps::tile_set::TileSet;
use crate::maps::tiled_map::TiledMap;

pub struct TmxMapLoader {
    pub base: BaseTmxMapLoader,
    /// The map loaded by `loadAsync`.
    map: Option<TiledMap>,
}

impl Default for TmxMapLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl TmxMapLoader {
    pub fn new() -> Self {
        Self::with_resolver(internal_resolver())
    }

    /// Creates loader
    pub fn with_resolver(resolver: FileHandleResolver) -> Self {
        TmxMapLoader { base: BaseTmxMapLoader::new(resolver), map: None }
    }

    /// Loads the `TiledMap` from the given file. The file is resolved via the `FileHandleResolver` set in the
    /// constructor of this class. By default it will resolve to an internal file. The map will be loaded for a y-up
    /// coordinate system.
    /// @param fileName the filename
    /// @return the TiledMap (`load(String fileName)`)
    pub fn load(&mut self, file_name: &str) -> TiledMap {
        self.load_params(file_name, &Parameters::default())
    }

    /// Loads the `TiledMap` from the given file. The file is resolved via the `FileHandleResolver` set in the
    /// constructor of this class. By default it will resolve to an internal file.
    /// @param fileName the filename
    /// @param parameters specifies whether to use y-up, generate mip maps etc.
    /// @return the TiledMap (`load(String fileName, TmxMapLoader.Parameters parameters)`)
    pub fn load_params(&mut self, file_name: &str, parameters: &Parameters) -> TiledMap {
        let p = &parameters.base;
        self.base.convert_object_to_tile_space = p.convert_object_to_tile_space;
        self.base.flip_y = p.flip_y;
        let tmx_file = (self.base.resolver)(file_name);
        let root = self.base.xml.parse_file(&tmx_file).unwrap_or_else(|| panic!("NullPointerException: no root element"));
        self.base.root = Some(root.clone());

        let mut textures: ObjectMap<String, Rc<Texture>> = ObjectMap::new();

        let mut texture_files = self.load_tilesets(&root, &tmx_file);
        texture_files.extend(self.load_images(&root, &tmx_file));

        for texture_file in &texture_files {
            let texture = Texture::new_file_mipmaps(texture_file, p.generate_mip_maps);
            texture.set_filter_min_mag(p.texture_min_filter, p.texture_mag_filter);
            textures.put(texture_file.path(), Rc::new(texture));
        }

        let owned: Vec<Rc<Texture>> = textures.values().cloned().collect();
        let image_resolver = DirectImageResolver::new(textures);
        let mut map = self.load_tilemap(&root, &tmx_file, &image_resolver);
        map.set_owned_resources(owned);
        map
    }

    pub fn load_tilemap(&mut self, root: &XmlRef, tmx_file: &Fi, image_resolver: &dyn ImageResolver) -> TiledMap {
        let mut map = TiledMap::new();

        let r = root.borrow();
        let map_orientation = r.get_attribute_or("orientation", None);
        let map_width = r.get_int_attribute_or("width", 0);
        let map_height = r.get_int_attribute_or("height", 0);
        let tile_width = r.get_int_attribute_or("tilewidth", 0);
        let tile_height = r.get_int_attribute_or("tileheight", 0);
        let hex_side_length = r.get_int_attribute_or("hexsidelength", 0);
        let stagger_axis = r.get_attribute_or("staggeraxis", None);
        let stagger_index = r.get_attribute_or("staggerindex", None);
        let map_background_color = r.get_attribute_or("backgroundcolor", None);

        let map_properties = &mut map.properties;
        if let Some(o) = &map_orientation {
            map_properties.put("orientation", MapValue::Str(o.clone()));
        }
        map_properties.put("width", MapValue::Int(map_width));
        map_properties.put("height", MapValue::Int(map_height));
        map_properties.put("tilewidth", MapValue::Int(tile_width));
        map_properties.put("tileheight", MapValue::Int(tile_height));
        map_properties.put("hexsidelength", MapValue::Int(hex_side_length));
        if let Some(s) = stagger_axis {
            map_properties.put("staggeraxis", MapValue::Str(s));
        }
        if let Some(s) = stagger_index {
            map_properties.put("staggerindex", MapValue::Str(s));
        }
        if let Some(c) = map_background_color {
            map_properties.put("backgroundcolor", MapValue::Str(c));
        }
        self.base.map_tile_width = tile_width;
        self.base.map_tile_height = tile_height;
        self.base.map_width_in_pixels = map_width.wrapping_mul(tile_width);
        self.base.map_height_in_pixels = map_height.wrapping_mul(tile_height);

        if map_orientation.as_deref() == Some("staggered") && map_height > 1 {
            self.base.map_width_in_pixels += tile_width / 2;
            self.base.map_height_in_pixels = self.base.map_height_in_pixels / 2 + tile_height / 2;
        }

        let properties = r.get_child_by_name("properties");
        let tilesets = r.get_children_by_name("tileset");
        drop(r);
        if let Some(properties) = properties {
            BaseTmxMapLoader::load_properties(&mut map.properties, Some(&properties));
        }
        for element in &tilesets {
            self.load_tile_set(&mut map, element, tmx_file, image_resolver);
            root.borrow_mut().remove_child(element);
        }
        let count = root.borrow().get_child_count();
        for i in 0..count {
            let element = root.borrow().get_child(i);
            let mut layers = std::mem::take(&mut map.layers);
            self.base.load_layer(&mut map, &mut layers, &element, tmx_file, image_resolver);
            map.layers = layers;
        }
        map
    }

    /// Loads the tilesets
    /// @param root the root XML element
    /// @return a list of filenames for images containing tiles
    pub fn load_tilesets(&mut self, root: &XmlRef, tmx_file: &Fi) -> Vec<Fi> {
        let mut images = Vec::new();
        let tilesets = root.borrow().get_children_by_name("tileset");
        for tileset in tilesets {
            let source = tileset.borrow().get_attribute_or("source", None);
            let (tileset, base_file) = match source {
                Some(source) => {
                    let tsx_file = BaseTmxMapLoader::get_relative_file_handle(tmx_file, &source);
                    let parsed = self.base.xml.parse_file(&tsx_file).unwrap_or_else(|| panic!("NullPointerException"));
                    (parsed, tsx_file)
                }
                None => (tileset, tmx_file.clone()),
            };
            let t = tileset.borrow();
            if let Some(image_element) = t.get_child_by_name("image") {
                let image_source = image_element.borrow().get_attribute("source");
                images.push(BaseTmxMapLoader::get_relative_file_handle(&base_file, &image_source));
            } else {
                for tile in t.get_children_by_name("tile") {
                    let image = tile.borrow().get_child_by_name("image").unwrap_or_else(|| panic!("NullPointerException"));
                    let image_source = image.borrow().get_attribute("source");
                    images.push(BaseTmxMapLoader::get_relative_file_handle(&base_file, &image_source));
                }
            }
        }
        images
    }

    /// Loads the images in image layers
    /// @param root the root XML element
    /// @return a list of filenames for images inside image layers
    pub fn load_images(&self, root: &XmlRef, tmx_file: &Fi) -> Vec<Fi> {
        let mut images: Vec<Fi> = Vec::new();

        for image_layer in root.borrow().get_children_by_name("imagelayer") {
            let image = image_layer.borrow().get_child_by_name("image").unwrap_or_else(|| panic!("NullPointerException"));
            let source = image.borrow().get_attribute_or("source", None);

            if let Some(source) = source {
                let handle = BaseTmxMapLoader::get_relative_file_handle(tmx_file, &source);

                // images.contains(handle, false): Fi.equals (same path and type)
                if !images.contains(&handle) {
                    images.push(handle);
                }
            }
        }

        images
    }

    /// Loads the specified tileset data, adding it to the collection of the specified map, given the XML element, the
    /// tmxFile and an `ImageResolver` used to retrieve the tileset Textures.
    ///
    /// Default tileset's property keys that are loaded by default are:
    ///
    /// - *firstgid*, (int, defaults to 1) the first valid global id used for tile numbering
    /// - *imagesource*, (String, defaults to empty string) the tileset source image filename
    /// - *imagewidth*, (int, defaults to 0) the tileset source image width
    /// - *imageheight*, (int, defaults to 0) the tileset source image height
    /// - *tilewidth*, (int, defaults to 0) the tile width
    /// - *tileheight*, (int, defaults to 0) the tile height
    /// - *margin*, (int, defaults to 0) the tileset margin
    /// - *spacing*, (int, defaults to 0) the tileset spacing
    ///
    /// The values are extracted from the specified Tmx file, if a value can't be found then the default is used.
    /// @param map the Map whose tilesets collection will be populated
    /// @param element the XML element identifying the tileset to load
    /// @param tmxFile the Filehandle of the tmx file
    /// @param imageResolver the `ImageResolver`
    #[allow(unused_assignments)]
    pub fn load_tile_set(&mut self, map: &mut TiledMap, element: &XmlRef, tmx_file: &Fi, image_resolver: &dyn ImageResolver) {
        if element.borrow().get_name() != "tileset" {
            return;
        }
        let mut element = element.clone();
        let e = element.borrow();
        let mut name = e.get_or("name", None);
        let firstgid = e.get_int_attribute_or("firstgid", 1);
        let mut tilewidth = e.get_int_attribute_or("tilewidth", 0);
        let mut tileheight = e.get_int_attribute_or("tileheight", 0);
        let mut spacing = e.get_int_attribute_or("spacing", 0);
        let mut margin = e.get_int_attribute_or("margin", 0);
        let source = e.get_attribute_or("source", None);
        drop(e);

        let mut offset_x = 0;
        let mut offset_y = 0;

        let mut image_source = String::new();
        let mut image_width = 0;
        let mut image_height = 0;

        let mut image: Option<Fi> = None;
        if let Some(source) = &source {
            let tsx = BaseTmxMapLoader::get_relative_file_handle(tmx_file, source);
            let parsed = try_catch(|| self.base.xml.parse_file(&tsx)).ok().flatten();
            let Some(parsed) = parsed else { panic!("ArcRuntimeException: Error parsing external tileset.") };
            element = parsed;
            let e = element.borrow();
            name = e.get_or("name", None);
            tilewidth = e.get_int_attribute_or("tilewidth", 0);
            tileheight = e.get_int_attribute_or("tileheight", 0);
            spacing = e.get_int_attribute_or("spacing", 0);
            margin = e.get_int_attribute_or("margin", 0);
            if let Some(offset) = e.get_child_by_name("tileoffset") {
                offset_x = offset.borrow().get_int_attribute_or("x", 0);
                offset_y = offset.borrow().get_int_attribute_or("y", 0);
            }
            if let Some(image_element) = e.get_child_by_name("image") {
                let ie = image_element.borrow();
                image_source = ie.get_attribute("source");
                image_width = ie.get_int_attribute_or("width", 0);
                image_height = ie.get_int_attribute_or("height", 0);
                image = Some(BaseTmxMapLoader::get_relative_file_handle(&tsx, &image_source));
            }
        } else {
            let e = element.borrow();
            if let Some(offset) = e.get_child_by_name("tileoffset") {
                offset_x = offset.borrow().get_int_attribute_or("x", 0);
                offset_y = offset.borrow().get_int_attribute_or("y", 0);
            }
            if let Some(image_element) = e.get_child_by_name("image") {
                let ie = image_element.borrow();
                image_source = ie.get_attribute("source");
                image_width = ie.get_int_attribute_or("width", 0);
                image_height = ie.get_int_attribute_or("height", 0);
                image = Some(BaseTmxMapLoader::get_relative_file_handle(tmx_file, &image_source));
            }
        }

        let flip_y = self.base.flip_y;
        let mut tileset = TileSet::new();
        tileset.name = name;
        tileset.get_properties().put("firstgid", MapValue::Int(firstgid));
        if let Some(image) = &image {
            let texture = image_resolver.get_image(&image.path());

            let props = tileset.get_properties();
            props.put("imagesource", MapValue::Str(image_source.clone()));
            props.put("imagewidth", MapValue::Int(image_width));
            props.put("imageheight", MapValue::Int(image_height));
            props.put("tilewidth", MapValue::Int(tilewidth));
            props.put("tileheight", MapValue::Int(tileheight));
            props.put("margin", MapValue::Int(margin));
            props.put("spacing", MapValue::Int(spacing));

            let stop_width = texture.width - tilewidth;
            let stop_height = texture.height - tileheight;

            let mut id = firstgid;

            let mut y = margin;
            while y <= stop_height {
                let mut x = margin;
                while x <= stop_width {
                    let tile_region = TextureRegion::new_region_xywh(&texture, x, y, tilewidth, tileheight);
                    let mut tile = MapTile::new(tile_region);
                    tile.id = id;
                    tile.offset_x = offset_x as f32;
                    tile.offset_y = (if flip_y { -offset_y } else { offset_y }) as f32;
                    tileset.put(id, Rc::new(RefCell::new(tile)));
                    id += 1;
                    x += tilewidth + spacing;
                }
                y += tileheight + spacing;
            }
        } else {
            let tile_elements = element.borrow().get_children_by_name("tile");
            for tile_element in tile_elements {
                let te = tile_element.borrow();
                if let Some(image_element) = te.get_child_by_name("image") {
                    let ie = image_element.borrow();
                    image_source = ie.get_attribute("source");
                    image_width = ie.get_int_attribute_or("width", 0);
                    image_height = ie.get_int_attribute_or("height", 0);

                    image = Some(match &source {
                        Some(source) => BaseTmxMapLoader::get_relative_file_handle(&BaseTmxMapLoader::get_relative_file_handle(tmx_file, source), &image_source),
                        None => BaseTmxMapLoader::get_relative_file_handle(tmx_file, &image_source),
                    });
                }
                let texture = image_resolver.get_image(&image.as_ref().unwrap_or_else(|| panic!("NullPointerException")).path());
                let mut tile = MapTile::new(texture);
                tile.id = firstgid + te.get_int_attribute("id");
                tile.offset_x = offset_x as f32;
                tile.offset_y = (if flip_y { -offset_y } else { offset_y }) as f32;
                let id = tile.id;
                tileset.put(id, Rc::new(RefCell::new(tile)));
            }
        }
        let tile_elements = element.borrow().get_children_by_name("tile");
        for tile_element in tile_elements {
            let localtid = tile_element.borrow().get_int_attribute_or("id", 0);
            if let Some(tile) = tileset.get(firstgid + localtid) {
                let te = tile_element.borrow();
                if let Some(objectgroup_element) = te.get_child_by_name("objectgroup") {
                    for object_element in objectgroup_element.borrow().get_children_by_name("object") {
                        self.base.load_object_tile(map, &tile, &object_element);
                    }
                }
                if let Some(terrain) = te.get_attribute_or("terrain", None) {
                    tile.borrow_mut().get_properties().put("terrain", MapValue::Str(terrain));
                }
                if let Some(probability) = te.get_attribute_or("probability", None) {
                    tile.borrow_mut().get_properties().put("probability", MapValue::Str(probability));
                }
                if let Some(properties) = te.get_child_by_name("properties") {
                    BaseTmxMapLoader::load_properties(tile.borrow_mut().get_properties(), Some(&properties));
                }
            }
        }

        if let Some(properties) = element.borrow().get_child_by_name("properties") {
            BaseTmxMapLoader::load_properties(tileset.get_properties(), Some(&properties));
        }
        map.tilesets.add_tile_set(tileset);
    }

    fn params(parameter: Option<&ParamsRef>) -> Option<&Parameters> {
        parameter.and_then(|p| p.as_any().downcast_ref::<Parameters>())
    }
}

impl AssetLoader for TmxMapLoader {
    fn resolver(&self) -> &FileHandleResolver {
        &self.base.resolver
    }

    fn get_dependencies(&mut self, _file_name: &str, tmx_file: &Fi, parameter: Option<&ParamsRef>) -> Option<Seq<AssetDescriptorRef>> {
        let mut dependencies = Seq::new();
        let root = self.base.xml.parse_file(tmx_file).unwrap_or_else(|| panic!("NullPointerException"));
        self.base.root = Some(root.clone());
        let parameter = Self::params(parameter);
        let generate_mip_maps = parameter.is_some_and(|p| p.base.generate_mip_maps);
        let mut tex_params = TextureParameter { gen_mip_maps: generate_mip_maps, ..Default::default() };
        if let Some(p) = parameter {
            tex_params.min_filter = p.base.texture_min_filter;
            tex_params.mag_filter = p.base.texture_mag_filter;
        }
        let tex_params: ParamsRef = Rc::new(tex_params);

        for image in self.load_tilesets(&root, tmx_file) {
            dependencies.add(AssetDescriptor::with_params(&image.path(), AssetType::of::<Texture>(), Some(tex_params.clone())).into_ref());
        }

        for image in self.load_images(&root, tmx_file) {
            dependencies.add(AssetDescriptor::with_params(&image.path(), AssetType::of::<Texture>(), Some(tex_params.clone())).into_ref());
        }

        Some(dependencies)
    }

    fn as_async(&mut self) -> Option<&mut dyn AsynchronousAssetLoader> {
        Some(self)
    }
}

impl AsynchronousAssetLoader for TmxMapLoader {
    fn load_async(&mut self, manager: &mut AssetManager, file_name: &str, tmx_file: &Fi, parameter: Option<&ParamsRef>) {
        self.map = None;

        match Self::params(parameter) {
            Some(p) => {
                self.base.convert_object_to_tile_space = p.base.convert_object_to_tile_space;
                self.base.flip_y = p.base.flip_y;
            }
            None => {
                self.base.convert_object_to_tile_space = false;
                self.base.flip_y = true;
            }
        }
        let root = self.base.root.clone().unwrap_or_else(|| panic!("NullPointerException: root is null"));
        let manager: &AssetManager = manager;
        let result = try_catch(|| {
            let resolver = AssetManagerImageResolver::new(manager);
            self.load_tilemap(&root, tmx_file, &resolver)
        });
        match result {
            Ok(map) => self.map = Some(map),
            Err(e) => panic!("ArcRuntimeException: Couldn't load tilemap '{file_name}': {}", e.stack_trace_string()),
        }
    }

    fn load_sync(&mut self, _manager: &mut AssetManager, _file_name: &str, _file: &Fi, _parameter: Option<&ParamsRef>) -> AssetRef {
        Rc::new(self.map.take().unwrap_or_else(|| panic!("NullPointerException: map is null")))
    }
}

/// `TmxMapLoader.Parameters`
#[derive(Default)]
pub struct Parameters {
    pub base: base::Parameters,
}

impl AssetParams for Parameters {
    fn base(&self) -> &AssetLoaderParameters {
        &self.base.base
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
