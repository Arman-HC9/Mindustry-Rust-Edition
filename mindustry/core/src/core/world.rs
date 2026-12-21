// port of: Mindustry-160.8/core/src/mindustry/core/World.java

// PORT-INCOMPLETE: loadMap's checks of the graphical client (ui), the WorldLoadEvent listener's
// checkAllowUpdate over Groups.build. `Raycaster` (Geometry.Raycaster) is a closure, as in arc's Geometry.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::vec2::Vec2;
use arc_core::util::noise::noise::Noise;
use crate::ctype::content::ContentExt;
use crate::maps::generators::world_generator::WorldGenerator;
use crate::type_::sector::Sector;
use crate::world::world_params::WorldParams;

use arc_core::events::Events;
use arc_core::math::geom::geometry::d4;
use arc_core::math::geom::position::Position;
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;

use crate::content::blocks::Blocks;
use crate::game::event_type::{TileChangeEvent, TileFloorChangeEvent, WorldLoadBeginEvent, WorldLoadEndEvent, WorldLoadEvent};
use crate::gen_::{Buildingc, Groups};
use crate::vars::Vars;
use crate::world::blocks::environment::floor::Floor;
use crate::world::tile::Tile;
use crate::world::tiles::Tiles;

/// `World`
pub struct World {
    pub tiles: RefCell<Rc<Tiles>>,
    /// The number of times tiles have changed in this session. Used for blocks that need to poll world state, but not
    /// frequently.
    pub tile_changes: Cell<i32>,
    pub floor_changes: Cell<i32>,
    generating: Cell<bool>,
    invalid_map: Cell<bool>,
    custom_map_loaders: RefCell<Vec<(Rc<crate::maps::map::Map>, Rc<dyn Fn()>)>>,
}

fn int_rect_contains(x: i32, y: i32, w: i32, h: i32, px: i32, py: i32) -> bool {
    // Rect.contains(float...) with int arguments
    Rect::contains_point_static(x as f32, y as f32, w as f32, h as f32, px as f32, py as f32)
}

impl World {
    /// `World()`: registers its event listeners; the instance is `Vars.world`.
    pub fn new() -> World {
        Events::on(|_: &TileChangeEvent| {
            let w = Vars::world();
            w.tile_changes.set(w.tile_changes.get().wrapping_add(1));
        });
        Events::on(|_: &TileFloorChangeEvent| {
            let w = Vars::world();
            w.floor_changes.set(w.floor_changes.get().wrapping_add(1));
        });
        Events::on(|_: &WorldLoadEvent| {
            let w = Vars::world();
            w.tile_changes.set(-1);
            w.floor_changes.set(-1);

            // make each building check if it can update in the given map area
            for build in Groups::build().iter() {
                build.check_allow_update();
            }
        });
        World {
            tiles: RefCell::new(Rc::new(Tiles::new(0, 0))),
            tile_changes: Cell::new(1),
            floor_changes: Cell::new(1),
            generating: Cell::new(false),
            invalid_map: Cell::new(false),
            custom_map_loaders: RefCell::new(Vec::new()),
        }
    }

    /// `context` (the default `World.Context`, stateless)
    pub fn context(&self) -> Rc<dyn crate::world::world_context::WorldContext> {
        Rc::new(Context::new())
    }

    /// `tiles`
    pub fn tiles(&self) -> Rc<Tiles> {
        self.tiles.borrow().clone()
    }

    /// `isInvalidMap()`
    /// Adds a custom handler function for loading a custom map - usually a generated one.
    /// `addMapLoader(Map map, Runnable loader)`
    pub fn add_map_loader(&self, map: Rc<crate::maps::map::Map>, loader: Rc<dyn Fn()>) {
        let mut loaders = self.custom_map_loaders.borrow_mut();
        loaders.retain(|(m, _)| !Rc::ptr_eq(m, &map));
        loaders.push((map, loader));
    }

    /// `isInvalidMap()`
    pub fn is_invalid_map(&self) -> bool {
        self.invalid_map.get()
    }

    /// `solid(int x, int y)`
    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_none_or(|t| t.solid())
    }

    /// `passable(int x, int y)`
    pub fn passable(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_some_and(|t| t.passable())
    }

    /// `wallSolid(int x, int y)`
    pub fn wall_solid(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_none_or(|t| t.block().solid.get())
    }

    /// `wallSolidFull(int x, int y)`
    pub fn wall_solid_full(&self, x: i32, y: i32) -> bool {
        self.tile(x, y).is_none_or(|t| t.block().solid.get() && t.block().fills_tile.get())
    }

    /// `isAccessible(int x, int y)`
    pub fn is_accessible(&self, x: i32, y: i32) -> bool {
        !self.wall_solid(x, y - 1) || !self.wall_solid(x, y + 1) || !self.wall_solid(x - 1, y) || !self.wall_solid(x + 1, y)
    }

    /// `width()`
    pub fn width(&self) -> i32 {
        self.tiles.borrow().width
    }

    /// `height()`
    pub fn height(&self) -> i32 {
        self.tiles.borrow().height
    }

    /// `unitWidth()`
    pub fn unit_width(&self) -> i32 {
        self.width() * Vars::tilesize
    }

    /// `unitHeight()`
    pub fn unit_height(&self) -> i32 {
        self.height() * Vars::tilesize
    }

    /// `floor(int x, int y)`
    pub fn floor(&self, x: i32, y: i32) -> &'static Floor {
        match self.tile(x, y) {
            None => Floor::of_block(Blocks::air()),
            Some(t) => t.floor(),
        }
    }

    /// `floorWorld(float x, float y)`
    pub fn floor_world(&self, x: f32, y: f32) -> &'static Floor {
        match self.tile_world(x, y) {
            None => Floor::of_block(Blocks::air()),
            Some(t) => t.floor(),
        }
    }

    /// `tile(int pos)`
    pub fn tile_pos(&self, pos: i32) -> Option<Rc<Tile>> {
        self.tile(arc_core::math::geom::point2::Point2::x_of(pos) as i32, arc_core::math::geom::point2::Point2::y_of(pos) as i32)
    }

    /// `tile(int x, int y)`
    pub fn tile(&self, x: i32, y: i32) -> Option<Rc<Tile>> {
        self.tiles.borrow().get(x, y)
    }

    /// `tileBuilding(int x, int y)`
    pub fn tile_building(&self, x: i32, y: i32) -> Option<Rc<Tile>> {
        let tile = self.tiles.borrow().get(x, y)?;
        if let Some(b) = tile.build() {
            return Some(b.tile());
        }
        Some(tile)
    }

    /// `build(int x, int y)`
    pub fn build(&self, x: i32, y: i32) -> Option<Rc<dyn Buildingc>> {
        self.tile(x, y)?.build()
    }

    /// `build(int pos)`
    pub fn build_pos(&self, pos: i32) -> Option<Rc<dyn Buildingc>> {
        self.tile_pos(pos)?.build()
    }

    /// `rawTile(int x, int y)`
    pub fn raw_tile(&self, x: i32, y: i32) -> Rc<Tile> {
        self.tiles.borrow().getn(x, y)
    }

    /// `tileWorld(float x, float y)`
    pub fn tile_world(&self, x: f32, y: f32) -> Option<Rc<Tile>> {
        let ts = Vars::tilesize as f32;
        self.tile(arc_core::rt::java::math_round_f(x / ts), arc_core::rt::java::math_round_f(y / ts))
    }

    /// `buildWorld(float x, float y)`
    pub fn build_world(&self, x: f32, y: f32) -> Option<Rc<dyn Buildingc>> {
        let ts = Vars::tilesize as f32;
        self.build(arc_core::rt::java::math_round_f(x / ts), arc_core::rt::java::math_round_f(y / ts))
    }

    /// `buildWorld(Position pos)`
    pub fn build_world_pos(&self, pos: &dyn Position) -> Option<Rc<dyn Buildingc>> {
        self.build_world(pos.get_x(), pos.get_y())
    }

    /// `packArray(int x, int y)`
    pub fn pack_array(&self, x: i32, y: i32) -> i32 {
        x + y * self.width()
    }

    /// `clearBuildings()`
    pub fn clear_buildings(&self) {
        for tile in self.tiles().iter() {
            if let Some(b) = tile.build() {
                b.remove();
            }
        }
    }

    /// Resizes the tile array to the specified size and returns the resulting tile array.
    /// Only use for loading saves!
    pub fn resize(&self, width: i32, height: i32) -> Rc<Tiles> {
        self.clear_buildings();

        let t = self.tiles();
        if t.width != width || t.height != height {
            *self.tiles.borrow_mut() = Rc::new(Tiles::new(width, height));
        }

        self.tiles()
    }

    /// Call to signify the beginning of map loading.
    /// TileEvents will not be fired until endMapLoad().
    pub fn begin_map_load(&self) {
        self.generating.set(true);
        Events::fire(&WorldLoadBeginEvent);
    }

    /// Call to signify the end of map loading. Updates tile proximities and sets up physics for the world.
    /// A WorldLoadEvent will be fire.
    pub fn end_map_load(&self) {
        Events::fire(&WorldLoadEndEvent);

        let tiles = self.tiles();
        for tile in tiles.iter() {
            // remove legacy blocks; they need to stop existing
            if tile.block().remove_self_if_legacy(&tile) {
                continue;
            }

            if let Some(b) = tile.build() {
                b.update_proximity();
            }
        }

        self.add_darkness(&tiles);

        let fb = Vars::finalWorldBounds;
        let ts = Vars::tilesize as f32;
        Groups::resize(-fb, -fb, tiles.width as f32 * ts + fb * 2.0, tiles.height as f32 * ts + fb * 2.0);

        self.generating.set(false);
        Events::fire(&WorldLoadEvent);
    }

    /// `getQuadBounds(Rect in)`
    pub fn get_quad_bounds<'a>(&self, in_: &'a mut Rect) -> &'a mut Rect {
        let fb = Vars::finalWorldBounds;
        let ts = Vars::tilesize as f32;
        in_.set(-fb, -fb, self.width() as f32 * ts + fb * 2.0, self.height() as f32 * ts + fb * 2.0)
    }

    /// `setGenerating(boolean gen)`
    pub fn set_generating(&self, gen_: bool) {
        self.generating.set(gen_);
    }

    /// `isGenerating()`
    pub fn is_generating(&self) -> bool {
        self.generating.get()
    }

    /// `loadGenerator(int width, int height, Cons<Tiles> generator)`
    pub fn load_generator(&self, width: i32, height: i32, generator: impl FnOnce(&Rc<Tiles>)) {
        self.begin_map_load();

        let tiles = self.resize(width, height);
        generator(&tiles);

        self.end_map_load();
    }

    /// `filterContext(Map map)`
    pub fn filter_context(&self, map: Rc<crate::maps::map::Map>) -> Rc<dyn crate::world::world_context::WorldContext> {
        Rc::new(FilterContext { base: Context::new(), map })
    }

    /// `makeSectorContext(Sector sector)`
    pub fn make_sector_context(&self, sector: Rc<Sector>) -> Rc<dyn crate::world::world_context::WorldContext> {
        Rc::new(Context::new_sector(sector))
    }

    /// `loadSector(Sector sector)`
    pub fn load_sector(&self, sector: &Rc<Sector>) {
        self.load_sector_params(sector, &WorldParams::new());
    }

    /// `loadSector(Sector sector, WorldParams params)`
    pub fn load_sector_params(&self, sector: &Rc<Sector>, params: &WorldParams) {
        self.set_sector_rules(sector, params.save_info);

        let size = sector.get_size();
        self.load_generator(size, size, |tiles| {
            if let Some(preset) = sector.preset.get() {
                preset.generator().generate(tiles, params);
                let rules_fn = preset.rules.borrow().clone();
                rules_fn(&mut Vars::state().rules); // apply extra rules
            } else if let Some(generator) = sector.planet.generator.get() {
                generator.generate_sector_tiles(tiles, sector, params);
            } else {
                panic!("RuntimeException: Sector {} on planet {} has no generator or preset defined. Provide a planet generator or preset map.", sector.id, sector.planet.name);
            }
            // just in case
            Vars::state().rules.sector = Some(sector.clone()).into();
        });

        if params.save_info && Vars::state().rules.waves {
            sector.info.borrow_mut().waves = Vars::state().rules.waves;
        }

        // postgenerate for bases
        if sector.preset.get().is_none() {
            if let Some(generator) = sector.planet.generator.get() {
                generator.post_generate(&self.tiles());
            }
        }

        // reset rules
        self.set_sector_rules(sector, params.save_info);

        if let Some(core) = Vars::state().rules.default_team.core() {
            sector.info.borrow_mut().spawn_position = core.pos();
        }
    }

    /// `setSectorRules(Sector sector, boolean saveInfo)`
    fn set_sector_rules(&self, sector: &Rc<Sector>, save_info: bool) {
        let name = match sector.preset.get() {
            None => format!("{}; Sector {}", sector.planet.localized_name.borrow(), sector.id),
            Some(p) => p.localized_name.borrow().clone(),
        };
        let mut tags = arc_core::struct_::string_map::StringMap::new();
        tags.put("name".to_string(), name);
        {
            let state = Vars::state();
            state.map = Some(crate::maps::map::Map::new_tags(tags));
            state.rules.sector = Some(sector.clone()).into();

            sector.planet.generator.get().expect("generator").add_weather(sector, &mut state.rules);
        }

        let mut content: Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT> = Vec::new();
        let mut add = |c: &'static dyn crate::ctype::unlockable_content::UnlockableT| {
            if !content.iter().any(|o| std::ptr::addr_eq(*o as *const _, c as *const _)) {
                content.push(c);
            }
        };

        // resources can be outside area
        let border = Vars::state().rules.limit_map_area;
        Vars::state().rules.limit_map_area = false;

        for tile in self.tiles().iter() {
            if self.get_darkness(tile.x.get() as i32, tile.y.get() as i32) >= 3.0 {
                continue;
            }

            let liquid = tile.floor().liquid_drop.get();
            if let Some(i) = tile.floor().item_drop.get() {
                if !tile.block().is_static() {
                    add(i);
                }
            }
            if let Some(i) = tile.overlay().item_drop.get() {
                if !tile.block().is_static() {
                    add(i);
                }
            }
            if let Some(i) = tile.wall_drop() {
                add(i);
            }
            if let Some(l) = liquid {
                if !tile.block().is_static() {
                    add(l.as_unlockable().expect("unlockable"));
                }
            }
        }
        Vars::state().rules.limit_map_area = border;

        {
            let state = Vars::state();
            state.rules.cloud_color = sector.planet.land_cloud_color.get();
            state.rules.env = sector.planet.default_env.get();
            state.rules.planet = Some(sector.planet);
            sector.planet.apply_rules_custom(&mut state.rules, !save_info);
        }
        content.sort_by(|a, b| (ContentExt::get_content_type(*a) as i32).cmp(&(ContentExt::get_content_type(*b) as i32)).then(a.content().id.get().cmp(&b.content().id.get())));
        sector.info.borrow_mut().resources = content;

        if save_info {
            sector.save_info();
        }
    }

    /// `loadMap(Map map)`
    pub fn load_map(&self, map: &Rc<crate::maps::map::Map>) -> Result<(), crate::maps::map_exception::MapException> {
        self.load_map_checked(map, &crate::game::rules::Rules::default())
    }

    /// `loadMap(Map map, Rules checkRules)`
    pub fn load_map_checked(&self, map: &Rc<crate::maps::map::Map>, check_rules: &crate::game::rules::Rules) -> Result<(), crate::maps::map_exception::MapException> {
        // load using custom loader if possible
        let custom = self.custom_map_loaders.borrow().iter().find(|(m, _)| Rc::ptr_eq(m, map)).map(|(_, l)| l.clone());
        if let Some(loader) = custom {
            loader();
            return Ok(());
        }

        if let Err(e) = crate::io::save_io::SaveIO::load_context(&map.file, self.filter_context(map.clone())) {
            arc_core::util::log::Log::err("@", &[&e]);
            if !Vars::headless() {
                Vars::ui().show_error_message("@map.invalid");
                post_menu();
                self.invalid_map.set(true);
            }
            self.generating.set(false);
            return Ok(());
        }

        Vars::state().map = Some(map.clone());

        self.invalid_map.set(false);

        if !Vars::headless() {
            use arc_core::rt::message_format::FmtArg;
            let state = Vars::state();
            if state.teams.cores(check_rules.default_team).is_empty() && !check_rules.pvp {
                self.invalid_map.set(true);
                Vars::ui().show_error_message(&arc_core::core::Core::bundle().format("map.nospawn", &[FmtArg::Str(check_rules.default_team.colored_name())]));
            } else if check_rules.pvp {
                //pvp maps need two cores to be valid
                if state.teams.get_active().iter().filter(|t| t.has_core()).count() < 2 {
                    self.invalid_map.set(true);
                    Vars::ui().show_error_message("@map.nospawn.pvp");
                }
            } else if check_rules.attack_mode {
                //attack maps need two cores to be valid
                self.invalid_map.set(state.rules.wave_team.data().no_cores());
                if self.invalid_map.get() {
                    Vars::ui().show_error_message(&arc_core::core::Core::bundle().format("map.nospawn.attack", &[FmtArg::Str(check_rules.wave_team.colored_name())]));
                }
            }
        } else {
            self.invalid_map.set(!Vars::state().teams.get_active().iter().any(|t| t.has_core()));

            if self.invalid_map.get() {
                return Err(crate::maps::map_exception::MapException { map: map.clone(), message: "Map has no cores!".to_string() });
            }
        }

        if self.invalid_map.get() {
            post_menu();
        }
        Ok(())
    }

    /// whether the coordinates are inside the map's defined limit rect.
    pub fn is_in_map_area(&self, x: i32, y: i32) -> bool {
        let r = &Vars::state().rules;
        self.tiles.borrow().in_(x, y) && (!r.limit_map_area || int_rect_contains(r.limit_x, r.limit_y, r.limit_width, r.limit_height, x, y))
    }

    /// `addDarkness(Tiles tiles)`
    pub fn add_darkness(&self, tiles: &Tiles) {
        let n = (tiles.width * tiles.height) as usize;
        let mut dark = vec![0i8; n];
        let mut write_buffer = vec![0i8; n];

        let dark_iterations = Vars::darkRadius as i8;

        for (i, d) in dark.iter_mut().enumerate() {
            let tile = tiles.geti(i as i32).expect("NullPointerException");
            if tile.is_darkened() {
                *d = dark_iterations;
            }
        }

        for _ in 0..dark_iterations {
            for tile in tiles.iter() {
                let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
                let idx = (ty * tiles.width + tx) as usize;
                let mut min = false;
                for point in d4 {
                    let (new_x, new_y) = (tx + point.x, ty + point.y);
                    let nidx = new_y.wrapping_mul(tiles.width).wrapping_add(new_x);
                    if tiles.in_(new_x, new_y) && dark[nidx as usize] < dark[idx] {
                        min = true;
                        break;
                    }
                }
                write_buffer[idx] = 0.max(dark[idx] as i32 - Mathf::num(min)) as i8;
            }

            dark.copy_from_slice(&write_buffer);
        }

        for tile in tiles.iter() {
            let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
            let idx = (ty * tiles.width + tx) as usize;

            if tile.is_darkened() {
                tile.data.set(dark[idx]);
            }

            if dark[idx] as i32 == Vars::darkRadius {
                let mut full = true;
                for p in d4 {
                    let (px, py) = (p.x + tx, p.y + ty);
                    let nidx = py.wrapping_mul(tiles.width).wrapping_add(px);
                    if tiles.in_(px, py) && !(tile.is_darkened() && dark[nidx as usize] == 4) {
                        full = false;
                        break;
                    }
                }

                if full {
                    tile.data.set((Vars::darkRadius + 1) as i8);
                }
            }
        }
    }

    /// `getWallDarkness(Tile tile)`
    pub fn get_wall_darkness(&self, tile: &Rc<Tile>) -> i8 {
        if tile.is_darkened() {
            let r = Vars::darkRadius;
            let (tx, ty) = (tile.x.get() as i32, tile.y.get() as i32);
            let mut min_dst = r + 1;
            for cx in tx - r..=tx + r {
                for cy in ty - r..=ty + r {
                    if self.tiles.borrow().in_(cx, cy) && !self.raw_tile(cx, cy).is_darkened() {
                        min_dst = min_dst.min((cx - tx).abs() + (cy - ty).abs());
                    }
                }
            }

            return (min_dst - 1).max(0) as i8;
        }
        0
    }

    /// `checkMapArea(int x, int y, int w, int h)`
    pub fn check_map_area(&self, x: i32, y: i32, w: i32, h: i32) {
        let present: Vec<Rc<crate::game::teams::TeamData>> = Vars::state().teams.present.borrow().clone();
        for team in present {
            let buildings = team.buildings.borrow().clone();
            for build in buildings {
                // reset map-area-based disabled blocks that were not in the previous map area
                let t = build.tile();
                if !build.enabled() && build.block().auto_reset_enabled.get() && !arc_core::math::geom::rect::Rect::contains_point_static(x as f32, y as f32, w as f32, h as f32, t.x.get() as f32, t.y.get() as f32) {
                    build.set_enabled(true);
                }

                // if the map area contracts, disable the block
                build.check_allow_update();
            }
        }
    }

    /// `getDarkness(int x, int y)`
    pub fn get_darkness(&self, x: i32, y: i32) -> f32 {
        let mut dark = 0.0f32;
        let rules = &Vars::state().rules;

        if rules.border_darkness {
            let edge_blend = 2;
            let (w, h) = (self.width(), self.height());
            let edge_dst = if !rules.limit_map_area {
                x.min(y.min((-(x - (w - 1))).min(-(y - (h - 1)))))
            } else {
                (x - rules.limit_x).min((y - rules.limit_y).min(
                    (-(x - (rules.limit_x + rules.limit_width - 1))).min(-(y - (rules.limit_y + rules.limit_height - 1))),
                ))
            };

            if edge_dst <= edge_blend {
                dark = arc_core::math::mathf::java_fmax((edge_blend - edge_dst) as f32 * (4.0 / edge_blend as f32), dark);
            }
        }

        let state = Vars::state();
        if let Some(sector) = state.get_sector().filter(|s| s.preset.get().is_none()) {
            let circle_blend = 5;
            // quantized angle
            let offset = sector.rect.rotation + 90.0;
            let tiles = self.tiles();
            let angle = arc_core::math::angles::Angles::angle(x as f32, y as f32, (tiles.width / 2) as f32, (tiles.height / 2) as f32) + offset;
            // polygon sides, depends on sector
            let sides = sector.tile.corners.len() as i32;
            let step = 360.0 / sides as f32;
            // prev and next angles of poly
            let prev = Mathf::round_step(angle, step);
            let next = prev + step;
            // raw line length to be translated
            let length = sector.get_size() as f32 / 2.0;
            let (mut v1, mut v2, mut v3) = (Vec2::default(), Vec2::default(), Vec2::default());
            v1.trns(prev, length);
            v2.trns(next, length);
            v3.set_xy((x - tiles.width / 2) as f32, (y - tiles.height / 2) as f32).rotate(offset);
            let mut raw_dst = Intersector::distance_line_point_v(&v1, &v2, &v3) / arc_core::math::mathf::sqrt3 - 1.0;

            // noise
            raw_dst += Noise::noise(x as f32, y as f32, 11.0, 7.0) + Noise::noise(x as f32, y as f32, 22.0, 15.0);

            let circle_dst = (raw_dst - (length - circle_blend as f32)) as i32;
            if circle_dst > 0 {
                dark = arc_core::math::mathf::java_fmax(circle_dst as f32, dark);
            }
        }

        if let Some(tile) = self.tile(x, y) {
            if tile.is_darkened() {
                dark = arc_core::math::mathf::java_fmax(dark, tile.data.get() as f32);
            }
        }

        dark
    }

    /// `conv(float coord)`
    pub fn conv(coord: f32) -> f32 {
        coord / Vars::tilesize as f32
    }

    /// `unconv(float coord)`
    pub fn unconv(coord: f32) -> f32 {
        coord * Vars::tilesize as f32
    }

    /// `toTile(float coord)`
    pub fn to_tile(coord: f32) -> i32 {
        arc_core::rt::java::math_round_f(coord / Vars::tilesize as f32)
    }

    /// `raycastEachWorld(float x0, float y0, float x1, float y1, Raycaster cons)`
    pub fn raycast_each_world(x0: f32, y0: f32, x1: f32, y1: f32, cons: impl FnMut(i32, i32) -> bool) {
        Self::raycast_each(Self::to_tile(x0), Self::to_tile(y0), Self::to_tile(x1), Self::to_tile(y1), cons);
    }

    /// `raycastEach(int x1, int y1, int x2, int y2, Raycaster cons)`
    pub fn raycast_each(x1: i32, y1: i32, x2: i32, y2: i32, mut cons: impl FnMut(i32, i32) -> bool) {
        let mut x = x1;
        let dx = x2.wrapping_sub(x).wrapping_abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = y2.wrapping_sub(y).wrapping_abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx.wrapping_sub(dy);

        loop {
            if cons(x, y) {
                break;
            }
            if x == x2 && y == y2 {
                break;
            }

            let e2 = err.wrapping_mul(2);
            if e2 > dy.wrapping_neg() {
                err = err.wrapping_sub(dy);
                x = x.wrapping_add(sx);
            }

            if e2 < dx {
                err = err.wrapping_add(dx);
                y = y.wrapping_add(sy);
            }
        }
    }

    /// `raycastEachNoDiagonalWorld(float x0, float y0, float x1, float y1, Raycaster cons)`
    pub fn raycast_each_no_diagonal_world(x0: f32, y0: f32, x1: f32, y1: f32, cons: impl FnMut(i32, i32) -> bool) {
        Self::raycast_each_no_diagonal(Self::to_tile(x0), Self::to_tile(y0), Self::to_tile(x1), Self::to_tile(y1), cons);
    }

    /// `raycastEachNoDiagonal(int startX, int startY, int endX, int endY, Raycaster cons)`
    pub fn raycast_each_no_diagonal(mut start_x: i32, mut start_y: i32, end_x: i32, end_y: i32, mut cons: impl FnMut(i32, i32) -> bool) {
        let x_dist = end_x.wrapping_sub(start_x).wrapping_abs();
        let y_dist = end_y.wrapping_sub(start_y).wrapping_abs().wrapping_neg();
        let x_step = if start_x < end_x { 1 } else { -1 };
        let y_step = if start_y < end_y { 1 } else { -1 };
        let mut error = x_dist.wrapping_add(y_dist);

        loop {
            if cons(start_x, start_y) || (start_x == end_x && start_y == end_y) {
                break;
            }

            if error.wrapping_mul(2).wrapping_sub(y_dist) > x_dist.wrapping_sub(error.wrapping_mul(2)) {
                error = error.wrapping_add(y_dist);
                start_x = start_x.wrapping_add(x_step);
            } else {
                error = error.wrapping_add(x_dist);
                start_y = start_y.wrapping_add(y_step);
            }
        }
    }

    /// `raycast(int x1, int y1, int x2, int y2, Raycaster cons)`
    pub fn raycast(x1: i32, y1: i32, x2: i32, y2: i32, mut cons: impl FnMut(i32, i32) -> bool) -> bool {
        let mut x = x1;
        let dx = x2.wrapping_sub(x).wrapping_abs();
        let sx = if x < x2 { 1 } else { -1 };
        let mut y = y1;
        let dy = y2.wrapping_sub(y).wrapping_abs();
        let sy = if y < y2 { 1 } else { -1 };
        let mut err = dx.wrapping_sub(dy);

        loop {
            if cons(x, y) {
                return true;
            }
            if x == x2 && y == y2 {
                return false;
            }

            let e2 = err.wrapping_mul(2);
            if e2 > dy.wrapping_neg() {
                err = err.wrapping_sub(dy);
                x = x.wrapping_add(sx);
            }

            if e2 < dx {
                err = err.wrapping_add(dx);
                y = y.wrapping_add(sy);
            }
        }
    }
}

/// `Core.app.post(() -> state.set(State.menu))`
pub fn post_menu() {
    arc_core::rt::main_post::post(|| Vars::state().set(crate::core::game_state::State::menu));
}

/// `World.FilterContext`: loads a map and applies its generation filters at the end.
pub struct FilterContext {
    pub base: Context,
    pub map: Rc<crate::maps::map::Map>,
}

impl FilterContext {
    /// `applyFilters()`
    pub fn apply_filters(&self) {
        let filters = self.map.filters();

        if !filters.is_empty() {
            // input for filter queries
            let mut input = crate::maps::filters::generate_filter::GenerateInput::new();
            let tiles = Vars::world().tiles();

            for filter in filters {
                filter.randomize();
                let t = tiles.clone();
                input.begin(tiles.width, tiles.height, Rc::new(move |x, y| t.getn(x, y)));
                filter.apply(&tiles, &mut input);
            }
        }
    }
}

impl crate::world::world_context::WorldContext for FilterContext {
    fn tile(&self, index: i32) -> Rc<Tile> {
        self.base.tile(index)
    }

    fn resize(&self, width: i32, height: i32) {
        self.base.resize(width, height);
    }

    fn create(&self, x: i32, y: i32, floor_id: i32, overlay_id: i32, wall_id: i32) -> Rc<Tile> {
        self.base.create(x, y, floor_id, overlay_id, wall_id)
    }

    fn is_generating(&self) -> bool {
        self.base.is_generating()
    }

    fn begin(&self) {
        self.base.begin();
    }

    fn end(&self) {
        self.apply_filters();

        self.base.end();
    }

    fn get_sector(&self) -> Option<Rc<crate::type_::sector::Sector>> {
        self.base.get_sector()
    }

    fn is_map(&self) -> bool {
        true
    }
}

/// `World.Context`: the world context used to load saves (`world.context`).
pub struct Context {
    sector: Option<Rc<crate::type_::sector::Sector>>,
}

impl Context {
    /// `Context()`
    pub fn new() -> Context {
        Context { sector: None }
    }

    /// `Context(Sector sector)`
    pub fn new_sector(sector: Rc<crate::type_::sector::Sector>) -> Context {
        Context { sector: Some(sector) }
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::world::world_context::WorldContext for Context {
    fn tile(&self, index: i32) -> Rc<Tile> {
        Vars::world().tiles().geti(index).expect("NullPointerException: tile")
    }

    fn resize(&self, width: i32, height: i32) {
        Vars::world().resize(width, height);
    }

    fn create(&self, x: i32, y: i32, floor_id: i32, overlay_id: i32, wall_id: i32) -> Rc<Tile> {
        let tile = Tile::new_ids(x, y, floor_id, overlay_id, wall_id);
        Vars::world().tiles().set(x, y, tile.clone());
        tile
    }

    fn is_generating(&self) -> bool {
        Vars::world().is_generating()
    }

    fn begin(&self) {
        Vars::world().begin_map_load();
    }

    fn end(&self) {
        Vars::world().end_map_load();
    }

    fn get_sector(&self) -> Option<Rc<crate::type_::sector::Sector>> {
        self.sector.clone()
    }
}
