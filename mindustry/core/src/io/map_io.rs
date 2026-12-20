// port of: Mindustry-160.8/core/src/mindustry/io/MapIO.java

//! Port notes: Java's `CounterInputStream` is not needed (`read_region` reads each chunk whole); the anonymous `CachedTile` of
//! `generatePreview` overrides `setBlock`: `CachedTile::new_with_set_block` (the override is a closure).

use std::cell::{Cell, RefCell};
use std::io::{self, Read};
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::rt::jio::{DataInput, DataInputStream};
use arc_core::rt::zip::InflaterInputStream;
use arc_core::struct_::string_map::StringMap;

use crate::content::blocks::Blocks;
use crate::core::version::Version;
use crate::ctype::content_type::ContentType;
use crate::game::team::Team;
use crate::io::save_file_reader::SaveFileReader;
use crate::io::save_io::SaveIO;
use crate::io::save_options::SaveOptions;
use crate::io::save_read_state::SaveReadState;
use crate::maps::map::Map;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::cached_tile::CachedTile;
use crate::world::color_mapper::ColorMapper;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;
use crate::world::world_context::WorldContext;

const PNG_HEADER: [i32; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Reads and writes map files.
pub struct MapIO;

impl MapIO {
    /// `isImage(Fi file)`
    pub fn is_image(file: &Fi) -> bool {
        let mut stream = file.read();
        for i1 in PNG_HEADER {
            let mut b = [0u8; 1];
            if !matches!(stream.read(&mut b), Ok(1)) || b[0] as i32 != i1 {
                return false;
            }
        }
        true
    }

    /// `createMap(Fi file, boolean custom)`
    pub fn create_map(file: &Fi, custom: bool) -> io::Result<Rc<Map>> {
        let mut stream = DataInputStream::new(InflaterInputStream::new(file.read()));
        SaveIO::read_header(&mut stream)?;
        let version = stream.read_int()?;
        let ver = SaveIO::get_save_writer_version(version)
            .ok_or_else(|| io::Error::other(format!("Unknown save version: {version}. Are you trying to load a save from a newer version?")))?;
        let mut tags = StringMap::new();
        ver.read_region("meta", &mut stream, &mut |in_| {
            let m = ver.read_string_map(in_)?;
            tags.put_all(&m.map);
            Ok(())
        })?;
        Ok(Map::new_build(file.clone(), tags.get_int("width"), tags.get_int("height"), tags, custom, version, Version::get().build))
    }

    /// `writeMap(Fi file, Map map)`
    pub fn write_map(file: &Fi, map: &Map) -> io::Result<()> {
        Self::write_map_embed(file, map, true)
    }

    /// @param embed if true, assets will be embedded in the map - this is needed for external export.
    /// `writeMap(Fi file, Map map, boolean embed)`
    pub fn write_map_embed(file: &Fi, map: &Map, embed: bool) -> io::Result<()> {
        let options = SaveOptions { extra_tags: Some(map.tags.borrow().clone()), embed_assets: embed };
        arc_core::rt::throwable::try_catch(|| SaveIO::write_file(file, &options))
            .map_err(|e| io::Error::other(e.get_message().unwrap_or("").to_string()))
    }

    /// `loadMap(Map map)`
    pub fn load_map(map: &Map) -> Result<(), crate::io::save_io::SaveException> {
        SaveIO::load(&map.file)
    }

    /// `loadMap(Map map, WorldContext cons)`
    pub fn load_map_context(map: &Map, cons: Rc<dyn WorldContext>) -> Result<(), crate::io::save_io::SaveException> {
        SaveIO::load_context(&map.file, cons)
    }

    /// `generatePreview(Map map)`
    pub fn generate_preview(map: &Rc<Map>) -> io::Result<Pixmap> {
        map.spawns.set(0);
        map.teams.borrow_mut().clear();

        let result = (|| -> io::Result<Pixmap> {
            let mut stream = DataInputStream::new(InflaterInputStream::new(map.file.read()));
            SaveIO::read_header(&mut stream)?;
            let version = stream.read_int()?;
            let ver = SaveIO::get_save_writer_version(version)
                .ok_or_else(|| io::Error::other(format!("Unknown save version: {version}. Are you trying to load a save from a newer version?")))?;
            ver.read_region("meta", &mut stream, &mut |in_| ver.read_string_map(in_).map(|_| ()))?;

            let (width, height) = (map.width.get(), map.height.get());
            let floors = Rc::new(RefCell::new(Pixmap::new(width, height)));
            let walls = Rc::new(RefCell::new(Pixmap::new(width, height)));
            let black = 255;
            let shade = Color::rgba8888_f(0.0, 0.0, 0.0, 0.5);

            let len = (width * height) as usize;
            let floor_ids = Rc::new(RefCell::new(vec![0i16; len]));
            let overlays = Rc::new(RefCell::new(vec![false; len]));

            let (w2, f2) = (walls.clone(), floors.clone());
            let tile = CachedTile::new_with_set_block(Some(Rc::new(move |this: &Rc<Tile>, type_: &'static dyn BlockT| {
                // do not super.setBlock as that affects the current world
                this.block.set(type_);
                this.set_build(Some(type_.new_building().init(this.clone(), this.team(), false, 0)));
                let c = Self::color_for(type_, Blocks::air(), Blocks::air(), this.team());
                if c != black {
                    let (x, y) = (this.x.get() as i32, this.y.get() as i32);
                    let h = f2.borrow().height;
                    w2.borrow_mut().set_raw(x, h - 1 - y, c);
                    f2.borrow_mut().set(x, h - 1 - y + 1, shade);
                }
            })));

            // version 12 has content patches here, version 11 has them after the content header
            if ver.version() >= 12 {
                ver.skip_chunk(&mut stream)?;
            }
            ver.read_region("content", &mut stream, &mut |in_| Self::read_preview_content_header(in_))?;
            if ver.version() == 11 {
                ver.skip_chunk(&mut stream)?;
            }

            let context = Rc::new(PreviewContext {
                tile: tile.clone(),
                floors: floors.clone(),
                walls: walls.clone(),
                floor_ids: floor_ids.clone(),
                overlays: overlays.clone(),
                map: map.clone(),
                width,
            });
            let mut state = SaveReadState::new(context);
            state.preview = true;
            ver.read_region("preview_map", &mut stream, &mut |in_| ver.read_map(in_, &mut state))?;

            // the tile and the context keep references to the pixmaps: take them out
            let mut out = std::mem::replace(&mut *floors.borrow_mut(), Pixmap::new(1, 1));
            let walls = std::mem::replace(&mut *walls.borrow_mut(), Pixmap::new(1, 1));
            out.draw_blend(&walls, true);
            Ok(out)
        })();
        Vars::content().set_temporary_mapper(None);
        result
    }

    /// `readPreviewContentHeader(DataInput stream)`
    fn read_preview_content_header(stream: &mut dyn DataInput) -> io::Result<()> {
        // reads content header while refusing to fire patch loaded event
        let mapped = stream.read_unsigned_byte()?;

        let mut map: crate::core::content_loader::TemporaryMapper = vec![Vec::new(); ContentType::all.len()];

        for _ in 0..mapped {
            let type_ = ContentType::all[stream.read_byte()? as usize];
            let total = stream.read_short()?;
            let mut list = Vec::with_capacity(total as usize);

            for _ in 0..total {
                let name = stream.read_utf()?;
                // fallback only for blocks
                let lookup = if type_ == ContentType::block { SaveFileReader::fallback(&name).to_string() } else { name };
                list.push(Vars::content().get_by_name(type_, Some(&lookup)));
            }
            map[type_.ordinal() as usize] = list;
        }

        Vars::content().set_temporary_mapper(Some(map));
        Ok(())
    }

    /// `generatePreview(Tiles tiles)`
    pub fn generate_preview_tiles(tiles: &Tiles) -> Pixmap {
        let mut pixmap = Pixmap::new(tiles.width, tiles.height);
        for x in 0..pixmap.width {
            for y in 0..pixmap.height {
                let tile = tiles.getn(x, y);
                let mut color = 0;
                if !tile.block().synthetic() && !std::ptr::addr_eq(tile.block(), Blocks::air()) {
                    color = tile.block().minimap_color(&tile);
                } else if std::ptr::addr_eq(tile.overlay(), Blocks::air()) && std::ptr::addr_eq(tile.block(), Blocks::air()) {
                    color = tile.floor().minimap_color(&tile);
                }
                if color == 0 {
                    color = Self::color_for(tile.block(), tile.floor(), tile.overlay(), tile.team());
                }
                pixmap.set(x, pixmap.height - 1 - y, color);
            }
        }
        pixmap
    }

    /// `colorFor(Block wall, Block floor, Block overlay, Team team)`
    pub fn color_for(wall: &dyn BlockT, floor: &dyn BlockT, overlay: &dyn BlockT, team: &'static Team) -> i32 {
        if wall.synthetic() {
            return team.color.get().rgba();
        }
        let ov = overlay.block();
        let overlay_floor = (overlay as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::overlay_floor::OverlayFloor>();
        if Floor::of(overlay).wall_ore.get() {
            ov.map_color.get().rgba()
        } else if wall.block().solid.get() {
            wall.block().map_color.get().rgba()
        } else if !ov.use_color.get() {
            floor.block().map_color.get().rgba()
        } else if overlay_floor.is_none() {
            Pixmap::blend((ov.map_color.get().rgba() & !0xff) | 128, floor.block().map_color.get().rgba())
        } else {
            ov.map_color.get().rgba()
        }
    }

    /// `writeImage(Tiles tiles)`
    pub fn write_image(tiles: &Tiles) -> Pixmap {
        let mut pix = Pixmap::new(tiles.width, tiles.height);
        for tile in tiles.iter() {
            // while synthetic blocks are possible, most of their data is lost, so in order to avoid questions like
            // "why is there air under my drill" and "why are all my conveyors facing right", they are disabled
            let color = if tile.block().has_color.get() && !tile.block().has_building() {
                tile.block().map_color.get().rgba()
            } else {
                tile.floor().map_color.get().rgba()
            };
            pix.set(tile.x.get() as i32, tiles.height - 1 - tile.y.get() as i32, color);
        }
        pix
    }

    /// `readImage(Pixmap pixmap, Tiles tiles)`
    pub fn read_image(pixmap: &Pixmap, tiles: &Tiles) {
        for tile in tiles.iter() {
            let color = pixmap.get(tile.x.get() as i32, pixmap.height - 1 - tile.y.get() as i32);
            let block = ColorMapper::get(color);

            // ignore buildings; reading images is only intended for environment tiles
            if block.has_building() {
                continue;
            }

            if block.is_overlay() {
                tile.set_overlay(block);
            } else if block.is_floor() {
                tile.set_floor(block);
            } else if block.is_multiblock() {
                tile.set_block_team(block, Team::derelict());
            } else {
                tile.set_block(block);
            }
        }

        for tile in tiles.iter() {
            // default to stone floor
            if std::ptr::addr_eq(tile.floor(), Blocks::air()) {
                tile.set_floor(Blocks::stone());
            }
        }
    }
}

/// The anonymous `WorldContext` of `MapIO.generatePreview`.
struct PreviewContext {
    tile: Rc<Tile>,
    floors: Rc<RefCell<Pixmap>>,
    walls: Rc<RefCell<Pixmap>>,
    floor_ids: Rc<RefCell<Vec<i16>>>,
    overlays: Rc<RefCell<Vec<bool>>>,
    map: Rc<Map>,
    width: i32,
}

impl WorldContext for PreviewContext {
    fn resize(&self, _width: i32, _height: i32) {}

    fn is_generating(&self) -> bool {
        false
    }

    fn begin(&self) {
        Vars::world().set_generating(true);
    }

    fn end(&self) {
        Vars::world().set_generating(false);
    }

    fn on_read_building(&self) {
        // read team colors
        if let Some(build) = self.tile.build() {
            let c = build.team().color.get().rgba();
            let size = self.tile.block().block().size.get();
            let offsetx = -(size - 1) / 2;
            let offsety = -(size - 1) / 2;
            let (tx, ty) = (self.tile.x.get() as i32, self.tile.y.get() as i32);
            for dx in 0..size {
                for dy in 0..size {
                    let (drawx, drawy) = (tx + dx + offsetx, ty + dy + offsety);
                    let h = self.floors.borrow().height;
                    self.walls.borrow_mut().set(drawx, h - 1 - drawy, c);
                }
            }

            if (build.block() as &dyn crate::ctype::content::ContentT).find_class::<CoreBlock>().is_some() {
                self.map.teams.borrow_mut().add(build.team().id);
            }
        }
    }

    fn tile(&self, index: i32) -> Rc<Tile> {
        self.tile.x.set((index % self.map.width.get()) as i16);
        self.tile.y.set((index / self.map.width.get()) as i16);
        self.tile.clone()
    }

    fn create(&self, x: i32, y: i32, floor_id: i32, overlay_id: i32, _wall_id: i32) -> Rc<Tile> {
        let content = Vars::content();
        let h = self.floors.borrow().height;
        let floor = content.block(floor_id);
        let overlay = content.block(overlay_id);
        self.floors.borrow_mut().set(x, h - 1 - y, MapIO::color_for(Blocks::air(), floor, overlay, Team::derelict()));

        if std::ptr::addr_eq(overlay, Blocks::spawn()) {
            self.map.spawns.set(self.map.spawns.get() + 1);
        }
        self.floor_ids.borrow_mut()[(x + y * self.width) as usize] = floor_id as i16;
        self.overlays.borrow_mut()[(x + y * self.width) as usize] = overlay_id != 0;
        self.tile.clone()
    }

    fn on_read_tile_data(&self) {
        let tile = &self.tile;
        let block = tile.block();
        let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
        let floor = Vars::content().block(self.floor_ids.borrow()[(tx + ty * self.width) as usize] as i32);
        let h = self.walls.borrow().height;

        if !block.synthetic() && !std::ptr::addr_eq(block, Blocks::air()) {
            let color = block.minimap_color(tile);
            if color != 0 {
                self.walls.borrow_mut().set(tx, h - 1 - ty, color);
            }
        } else if !self.overlays.borrow()[tile.array() as usize] && std::ptr::addr_eq(block, Blocks::air()) {
            let color = floor.minimap_color(tile);
            if color != 0 {
                self.floors.borrow_mut().set(tx, h - 1 - ty, color);
            }
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &Cell<i32>) {}
