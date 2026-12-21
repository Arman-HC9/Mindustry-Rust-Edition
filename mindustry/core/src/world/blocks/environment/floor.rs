// port of: Mindustry-160.8/core/src/mindustry/world/blocks/environment/Floor.java

// PORT-INCOMPLETE: createIcons (MultiPacker: the sprite pipeline of mindustry.tools produces the edge sprites), getDisplayIcon/getDisplayName.

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use arc_core::audio::sound::Sound;
use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::content::fx::Fx;
use crate::content::status_effects::StatusEffects;
use crate::ctype::content::{leak, ContentVt};
use crate::entities::effect_class::EffectT;
use crate::gen_::Sounds;
use crate::vars::Vars;
use crate::type_::liquid::LiquidT;
use crate::type_::status_effect::StatusEffect;
use crate::content::blocks::Blocks;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::tile::Tile;
use crate::world::blocks::tile_bitmask::TileBitmask;
use arc_core::core::Core;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::math::geom::geometry::Geometry;
use arc_core::math::geom::point2::Point2;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::bits::Bits;
use arc_core::util::log::Log;
use crate::graphics::cache_layer::CacheLayerT;
use std::rc::Rc;

/// `Floor`
pub struct Floor {
    pub block: Block,
    /// edge fallback, used mainly for ores
    pub edge: RefCell<String>,
    /// Multiplies unit velocity by this when walked on.
    pub speed_multiplier: Cell<f32>,
    /// Multiplies unit drag by this when walked on.
    pub drag_multiplier: Cell<f32>,
    /// Damage taken per tick on this tile.
    pub damage_taken: Cell<f32>,
    /// How many ticks it takes to drown on this. 0 to disable.
    pub drown_time: Cell<f32>,
    /// Volume of sound made when walking.
    pub walk_sound_volume: Cell<f32>,
    /// Volume of sound made when walking.
    pub walk_sound_pitch_min: Cell<f32>,
    /// Volume of sound made when walking.
    pub walk_sound_pitch_max: Cell<f32>,
    /// Intensity of applied status effect.
    pub status_duration: Cell<f32>,
    /// liquids that drop from this block, used for pumps.
    pub liquid_drop: Cell<Option<&'static dyn LiquidT>>,
    /// Multiplier for pumped liquids, used for deep water.
    pub liquid_multiplier: Cell<f32>,
    /// whether this block is liquid.
    pub is_liquid: Cell<bool>,
    /// for liquid floors, this is the opacity of the overlay drawn on top.
    pub overlay_alpha: Cell<f32>,
    /// whether this floor supports an overlay floor
    pub supports_overlay: Cell<bool>,
    /// if false, this floor can't be used as an overlay (liquid underlay), even if the floor it's placed on supports it
    pub supports_being_overlaid: Cell<bool>,
    /// shallow water flag used for generation
    pub shallow: Cell<bool>,
    /// Whether this ore generates in maps by default.
    pub ore_default: Cell<bool>,
    /// Ore generation params.
    pub ore_scale: Cell<f32>,
    /// Ore generation params.
    pub ore_threshold: Cell<f32>,
    /// Whether units can draw shadows over this.
    pub can_shadow: Cell<bool>,
    /// If true, this floor ignores the obstructsLight flag of overlays.
    pub force_draw_light: Cell<bool>,
    /// Whether this overlay needs a surface to be on. False for floating blocks, like spawns.
    pub needs_surface: Cell<bool>,
    /// If true, cores can be placed on this floor.
    pub allow_core_placement: Cell<bool>,
    /// If true, this ore is allowed on walls.
    pub wall_ore: Cell<bool>,
    /// Actual ID used for blend groups. Internal.
    pub blend_id: Cell<i32>,
    /// If >0, this floor is drawn as parts of a large texture.
    pub tiling_variants: Cell<i32>,
    /// If true, this floor uses autotiling; variants are not supported. See https://github.com/GglLfr/tile-gen
    pub autotile: Cell<bool>,
    /// If >1, the middle region of the autotile has random variants.
    pub autotile_mid_variants: Cell<i32>,
    /// Variants of the main autotile sprite.
    pub autotile_variants: Cell<i32>,
    /// If true (default), this floor will draw edges of other floors on itself.
    pub draw_edge_in: Cell<bool>,
    /// If true (default), this floor will draw its edges onto other floors.
    pub draw_edge_out: Cell<bool>,
    pub tiling_size: Cell<i32>,
    pub edge_region: RefCell<TextureRegion>,
    /// Effect displayed when walking on this floor.
    pub walk_effect: Cell<&'static dyn EffectT>,
    /// Sound made when walking.
    pub walk_sound: RefCell<Arc<Sound>>,
    /// Effect displayed when drowning on this floor.
    pub drown_update_effect: Cell<&'static dyn EffectT>,
    /// Status effect applied when walking on (null when created before `StatusEffects.load()`, like Java).
    pub status: Cell<Option<&'static StatusEffect>>,
    /// Group of blocks that this block does not draw edges on (`None` is the Java initializer `this`).
    pub blend_group: Cell<Option<&'static dyn BlockT>>,
    /// The default wall of this floor (`Blocks.air`, null while air itself is built, like Java).
    pub wall: Cell<Option<&'static dyn BlockT>>,
    /// Decoration block. Usually a rock.
    pub decoration: Cell<Option<&'static dyn BlockT>>,
    pub tiling_regions: RefCell<Vec<Vec<Vec<TextureRegion>>>>,
    pub autotile_regions: RefCell<Vec<TextureRegion>>,
    pub autotile_mid_regions: RefCell<Vec<TextureRegion>>,
    pub autotile_variant_regions: RefCell<Vec<Vec<TextureRegion>>>,
    pub edges: RefCell<Option<Vec<Vec<TextureRegion>>>>,
    pub blenders: RefCell<Vec<&'static Floor>>,
    pub blended: RefCell<Bits>,
    pub dirs: RefCell<[i32; 8]>,
    /// The methods of `Floor` that its subclasses override.
    pub fvt: Cell<&'static FloorVt>,
}

/// The methods of `Floor` overridden by its subclasses (`drawBase` is in the block table).
pub struct FloorVt {
    /// `drawMain(Tile tile)`
    pub draw_main: fn(&Floor, &Rc<Tile>),
    /// `checkAutotileSame(Tile tile, Tile other)`
    pub check_autotile_same: fn(&Floor, &Rc<Tile>, Option<&Rc<Tile>>) -> bool,
    /// `drawOverlay(Tile tile)`
    pub draw_overlay: fn(&Floor, &Rc<Tile>),
    /// `updateRender(Tile tile)`
    pub update_render: fn(&Floor, &Rc<Tile>) -> bool,
    /// `renderUpdate(UpdateRenderState tile)`
    pub render_update: fn(&Floor, &UpdateRenderState),
}

/// `Floor.UpdateRenderState`
pub struct UpdateRenderState {
    pub tile: Rc<Tile>,
    pub floor: &'static Floor,
    pub data: Cell<f32>,
}

impl UpdateRenderState {
    /// `UpdateRenderState(Tile tile, Floor floor)`
    pub fn new(tile: Rc<Tile>, floor: &'static Floor) -> UpdateRenderState {
        UpdateRenderState { tile, floor, data: Cell::new(0.0) }
    }
}

impl std::ops::Deref for Floor {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(Floor, block, Floor::VT, unlockable);
crate::impl_block!(Floor, Floor::BVT);

impl Floor {
    /// `createIcons(MultiPacker packer)`: the edge sprite of floors that draw their edges onto others.
    fn create_icons_floor(this: &dyn crate::ctype::content::ContentT, packer: &mut crate::graphics::multi_packer::MultiPacker) {
        use crate::graphics::multi_packer::PageType;
        (Block::VT.create_icons)(this, packer);

        let f = Floor::of(this);
        if !crate::ctype::content::same(f.blend_group(), this) {
            return;
        }

        let atlas = Core::atlas();
        if atlas.has(&format!("{}-edge", f.name)) {
            return;
        }

        let image = packer.get_region(&f.block.icons()[0]);
        let edge = packer.get_region(&atlas.find_def(&format!("{}-edge-stencil", f.name), "edge-stencil"));
        let mut result = arc_core::graphics::pixmap::Pixmap::new(edge.width, edge.height);

        for x in 0..edge.width {
            for y in 0..edge.height {
                result.set(x, y, arc_core::graphics::color::Color::muli(edge.get(x, y), image.get(x % image.width, y % image.height)));
            }
        }

        packer.add_pixmap(PageType::environment, &format!("{}-edge", f.name), &result);
        result.dispose();
    }

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.environment.Floor", create_icons: Self::create_icons_floor, load: Self::load_floor, init: Self::init_floor, ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        is_floor: |_| true,
        icons: |this| {
            let atlas = arc_core::core::Core::atlas();
            let name = &this.block().name;
            vec![atlas.find(&if atlas.has(name) { name.clone() } else { format!("{name}1") })]
        },
        draw_base: |this, tile| Floor::of(this).draw_base(tile),
        draw_non_layer: |this, tile, layer| Floor::of(this).draw_non_layer(tile, layer),
        get_display_icon: |this, tile| match Floor::of(this).liquid_drop.get() {
            None => (Block::BVT.get_display_icon)(this, tile),
            Some(l) => l.ui_icon.borrow().clone(),
        },
        get_display_name: |this, tile| match Floor::of(this).liquid_drop.get() {
            None => (Block::BVT.get_display_name)(this, tile),
            Some(l) => l.localized_name.borrow().clone(),
        },
        ..Block::BVT
    };
    pub const FVT: FloorVt = FloorVt {
        draw_main: Floor::draw_main_floor,
        check_autotile_same: Floor::check_autotile_same_floor,
        draw_overlay: Floor::draw_overlay_floor,
        update_render: |_, _| false,
        render_update: |_, _| {},
    };

    /// The fields and the constructor body of `Floor(String name, int variants)`.
    pub fn new_part_variants(name: &str, variants: i32) -> Floor {
        let block = Block::new_part(name);
        block.variants.set(variants);
        block.placeable_liquid.set(true);
        block.allow_rectangle_placement.set(true);
        block.instant_build.set(true);
        block.ignore_build_darkness.set(true);
        block.obstructs_light.set(false);
        block.place_effect.set(Fx::rotate_block().this());
        Floor {
            block,
            edge: RefCell::new(String::from("stone")),
            speed_multiplier: Cell::new(1.0),
            drag_multiplier: Cell::new(1.0),
            damage_taken: Cell::new(0.0),
            drown_time: Cell::new(0.0),
            walk_sound_volume: Cell::new(0.1),
            walk_sound_pitch_min: Cell::new(0.8),
            walk_sound_pitch_max: Cell::new(1.2),
            status_duration: Cell::new(60.0),
            liquid_drop: Cell::new(None),
            liquid_multiplier: Cell::new(1.0),
            is_liquid: Cell::new(false),
            overlay_alpha: Cell::new(0.65),
            supports_overlay: Cell::new(false),
            supports_being_overlaid: Cell::new(true),
            shallow: Cell::new(false),
            ore_default: Cell::new(false),
            ore_scale: Cell::new(24.0),
            ore_threshold: Cell::new(0.828),
            can_shadow: Cell::new(true),
            force_draw_light: Cell::new(false),
            needs_surface: Cell::new(true),
            allow_core_placement: Cell::new(false),
            wall_ore: Cell::new(false),
            blend_id: Cell::new(-1),
            tiling_variants: Cell::new(0),
            autotile: Cell::new(false),
            autotile_mid_variants: Cell::new(1),
            autotile_variants: Cell::new(1),
            draw_edge_in: Cell::new(true),
            draw_edge_out: Cell::new(true),
            tiling_size: Cell::new(0),
            edge_region: RefCell::new(Default::default()),
            walk_effect: Cell::new(Fx::none().this()),
            walk_sound: RefCell::new(Sounds::none()),
            drown_update_effect: Cell::new(Fx::bubble().this()),
            status: Cell::new(StatusEffects::none_opt()),
            blend_group: Cell::new(None),
            wall: Cell::new(Blocks::air_opt()),
            decoration: Cell::new(Blocks::air_opt()),
            tiling_regions: RefCell::new(Vec::new()),
            autotile_regions: RefCell::new(Vec::new()),
            autotile_mid_regions: RefCell::new(Vec::new()),
            autotile_variant_regions: RefCell::new(Vec::new()),
            edges: RefCell::new(None),
            blenders: RefCell::new(Vec::new()),
            blended: RefCell::new(Bits::with_bits(256)),
            dirs: RefCell::new([0; 8]),
            fvt: Cell::new(&Floor::FVT),
        }
    }

    /// The fields and the constructor body of `Floor(String name)`.
    pub fn new_part(name: &str) -> Floor {
        Self::new_part_variants(name, 3)
    }

    /// `Floor(String name, int variants)`
    pub fn new_variants(name: &str, variants: i32) -> &'static Floor {
        let f = leak(Floor::new_part_variants(name, variants));
        Block::init(f);
        f
    }

    /// The floor of a content object (`(Floor)content`, `asFloor()`).
    pub fn of(this: &dyn crate::ctype::content::ContentT) -> &Floor {
        this.find_class::<Floor>().unwrap_or_else(|| panic!("ClassCastException: not a Floor"))
    }

    /// `blendGroup`
    /// `(Floor)block` of a block reference (`&'static`).
    pub fn of_block(this: &'static dyn BlockT) -> &'static Floor {
        let c: &'static dyn crate::ctype::content::ContentT = this;
        c.find_class::<Floor>().unwrap_or_else(|| panic!("ClassCastException: {} is not a Floor", c.vt().class_name))
    }

    /// `hasSurface()`
    pub fn has_surface(&self) -> bool {
        !self.is_liquid.get() && !self.solid.get()
    }

    /// `isDeep()`
    pub fn is_deep(&self) -> bool {
        self.drown_time.get() > 0.0
    }

    /// `damages()`
    pub fn damages(&self) -> bool {
        self.damage_taken.get() > 0.0 || self.status.get().is_some_and(|s| s.damage.get() > 0.0)
    }

    pub fn blend_group(&self) -> &'static dyn BlockT {
        self.blend_group.get().unwrap_or_else(|| self.block.this())
    }

    /// `Floor(String name)`
    pub fn new(name: &str) -> &'static Floor {
        Self::new_variants(name, 3)
    }

    /// `load()`
    pub fn load_floor(this: &dyn crate::ctype::content::ContentT) {
        Block::load_block(this);
        let f = Floor::of(this);

        if f.autotile.get() {
            f.variants.set(0);
        }

        let tsize = (Vars::tilesize as f32 / Draw::scl()) as i32;
        if f.tiling_variants.get() > 0 && !Vars::headless() {
            let mut regions = Vec::new();
            for i in 0..f.tiling_variants.get() {
                let tile = Core::atlas().find(&format!("{}-tile{}", f.name, i + 1));
                let split = tile.split(tsize, tsize).unwrap_or_default();
                f.tiling_size.set(split.len() as i32);
                regions.push(split);
            }

            for (i, r) in regions.iter().enumerate() {
                if r.len() as i32 != f.tiling_size.get() || r.first().is_none_or(|row| row.len() as i32 != f.tiling_size.get()) {
                    Log::warn("Block: @: In order to prevent crashes, tiling regions must all be valid regions with the same size. Tiling has been disabled. Sprite '@' has a width or height inconsistent with other tiles.", &[&f.name, &format!("{}-tile{}", f.name, i + 1)]);
                    f.tiling_variants.set(0);
                }
            }
            *f.tiling_regions.borrow_mut() = regions;
        }

        if f.variants.get() > 0 {
            *f.variant_regions.borrow_mut() = (0..f.variants.get()).map(|i| Core::atlas().find(&format!("{}{}", f.name, i + 1))).collect();
        } else {
            *f.variant_regions.borrow_mut() = vec![Core::atlas().find(&f.name)];
        }

        if f.autotile.get() {
            *f.autotile_regions.borrow_mut() = TileBitmask::load(&f.name);

            if f.autotile_variants.get() > 1 {
                *f.autotile_variant_regions.borrow_mut() = TileBitmask::load_variants(&f.name, f.autotile_variants.get());
            }

            if f.autotile_mid_variants.get() > 1 {
                *f.autotile_mid_regions.borrow_mut() = (0..f.autotile_mid_variants.get())
                    .map(|i| Core::atlas().find(&if i == 0 { format!("{}-13", f.name) } else { format!("{}-mid-{}", f.name, i + 1) }))
                    .collect();
            }
        }

        if Core::atlas().has(&format!("{}-edge", f.name)) {
            let mut edges = Core::atlas().find(&format!("{}-edge", f.name)).split(tsize, tsize).unwrap_or_default();
            if edges.len() != 3 || edges[0].len() != 3 {
                // edges must be 3x3
                let error = Core::atlas().find("error");
                edges = vec![vec![error.clone(), error.clone(), error.clone()], vec![error.clone(), error.clone(), error.clone()], vec![error.clone(), error.clone(), error]];
            }
            *f.edges.borrow_mut() = Some(edges);
        }

        let first = f.variant_regions.borrow()[0].clone();
        *f.region.borrow_mut() = first;
        *f.edge_region.borrow_mut() = Core::atlas().find("edge");
    }

    /// `init()`
    pub fn init_floor(this: &dyn crate::ctype::content::ContentT) {
        Block::init_block(this);
        let f = Floor::of(this);

        f.blend_id.set(f.blend_group().id.get() as i32);

        if f.wall.get().is_none_or(|w| w.id.get() == 0) {
            let content = Vars::content();
            let mut wall = content.block_by_name(&format!("{}-wall", f.name));
            if wall.is_none() {
                wall = content.block_by_name(&format!("{}-wall", f.name.replace("darksand", "dune")));
            }
            // keep default value if not found...
            f.wall.set(wall.or(Blocks::air_opt()));
        }

        // try to load the default boulder
        if f.decoration.get().is_none() {
            f.decoration.set(Vars::content().block_by_name(&format!("{}-boulder", f.name)));
        }

        if f.is_liquid.get() && std::ptr::addr_eq(f.walk_effect.get() as *const dyn EffectT, Fx::none().this() as *const dyn EffectT) {
            f.walk_effect.set(Fx::ripple().this());
        }

        if f.is_liquid.get() && Arc::ptr_eq(&f.walk_sound.borrow(), &Sounds::none()) {
            *f.walk_sound.borrow_mut() = Sounds::stepWater();
        }
    }

    /// `drawBase(Tile tile)`
    pub fn draw_base(&self, tile: &Rc<Tile>) {
        self.draw_main(tile);

        if self.draw_edge_in.get() {
            self.draw_edges(tile);
        }

        self.draw_overlay(tile);

        if !tile.overlay().is_air() && std::ptr::eq(tile.floor(), self) && self.is_liquid.get() {
            Draw::alpha(1.0 - self.overlay_alpha.get());
            self.draw_main(tile);
            Draw::color();
        }
    }

    /// `drawMain(Tile tile)`
    pub fn draw_main(&self, tile: &Rc<Tile>) {
        (self.fvt.get().draw_main)(self, tile)
    }

    /// `Floor.drawMain(Tile tile)`
    pub fn draw_main_floor(&self, tile: &Rc<Tile>) {
        if self.tiling_variants.get() > 0 {
            let size = self.tiling_size.get();
            let index = Mathf::random_seed_int(Point2::pack(tile.xi() / size, tile.yi() / size) as i64, 0, self.tiling_variants.get() - 1);
            let regions = self.tiling_regions.borrow();
            let regions = &regions[index as usize];
            Draw::rect_region(&regions[(tile.xi() % size) as usize][(size - 1 - tile.yi() % size) as usize], tile.worldx(), tile.worldy());
        } else if self.autotile.get() {
            let mut bits = 0;
            let variant_regions = self.autotile_variant_regions.borrow();
            let regions_ref = self.autotile_regions.borrow();
            let regions: &Vec<TextureRegion> = if self.autotile_variants.get() > 1 {
                &variant_regions[self.variant_max(tile.xi(), tile.yi(), variant_regions.len() as i32) as usize]
            } else {
                &regions_ref
            };

            for i in 0..8 {
                let other = tile.nearby_point(Geometry::d8(i));
                if self.check_autotile_same(tile, other.as_ref()) {
                    bits |= 1 << i;
                }
            }

            let bit = TileBitmask::values[bits as usize];
            let mid = self.autotile_mid_regions.borrow();
            let region = if bit == 13 && self.autotile_mid_variants.get() > 1 {
                &mid[self.variant_max(tile.xi(), tile.yi(), mid.len() as i32) as usize]
            } else {
                &regions[bit as usize]
            };

            Draw::rect_region(region, tile.worldx(), tile.worldy());
        } else {
            let regions = self.variant_regions.borrow();
            Draw::rect_region(&regions[self.variant(tile.xi(), tile.yi()) as usize], tile.worldx(), tile.worldy());
        }

        Draw::alpha(1.0);
    }

    /// `checkAutotileSame(Tile tile, Tile other)`
    pub fn check_autotile_same(&self, tile: &Rc<Tile>, other: Option<&Rc<Tile>>) -> bool {
        (self.fvt.get().check_autotile_same)(self, tile, other)
    }

    /// `Floor.checkAutotileSame(Tile tile, Tile other)`
    pub fn check_autotile_same_floor(&self, tile: &Rc<Tile>, other: Option<&Rc<Tile>>) -> bool {
        other.is_some_and(|other| {
            let f = if std::ptr::eq(self, tile.floor()) { other.floor() } else { other.overlay() };
            crate::ctype::content::same(f.blend_group(), self.blend_group())
        })
    }

    /// `variant(int x, int y)`
    pub fn variant(&self, x: i32, y: i32) -> i32 {
        let n = self.variant_regions.borrow().len() as i32;
        self.variant_max(x, y, n)
    }

    /// `variant(int x, int y, int max)`
    pub fn variant_max(&self, x: i32, y: i32, max: i32) -> i32 {
        Mathf::random_seed_int(Point2::pack(x, y) as i64, 0, 0.max(max - 1))
    }

    /// `drawOverlay(Tile tile)`
    pub fn draw_overlay(&self, tile: &Rc<Tile>) {
        (self.fvt.get().draw_overlay)(self, tile)
    }

    /// `Floor.drawOverlay(Tile tile)`
    pub fn draw_overlay_floor(&self, tile: &Rc<Tile>) {
        let floor = tile.overlay();
        if !floor.is_air() && !std::ptr::eq(floor, self) {
            floor.draw_base(tile);
        }
    }

    /// `updateRender(Tile tile)`: whether this floor should be updated in the render loop, e.g. for effects.
    pub fn update_render(&self, tile: &Rc<Tile>) -> bool {
        (self.fvt.get().update_render)(self, tile)
    }

    /// `renderUpdate(UpdateRenderState tile)`
    pub fn render_update(&self, state: &UpdateRenderState) {
        (self.fvt.get().render_update)(self, state)
    }

    /// `drawNonLayer(Tile tile, CacheLayer layer)`
    pub fn draw_non_layer(&self, tile: &Rc<Tile>, layer: &'static dyn CacheLayerT) {
        *self.dirs.borrow_mut() = [0; 8];
        self.blenders.borrow_mut().clear();
        self.blended.borrow_mut().clear();

        for i in 0..8 {
            let point = Geometry::d8(i as i32);
            let other = tile.nearby_point(point);

            // special case: empty is, well, empty, so never draw emptiness on top, as that would just be an incorrect black texture
            if let Some(other) = other {
                let of = other.floor();
                if of.draw_edge_out.get()
                    && of.cache_layer.get().is_some_and(|l| crate::graphics::cache_layer::CacheLayer::same(l, layer))
                    && of.edges_at(tile.xi(), tile.yi()).is_some()
                    && !self.blended.borrow_mut().get_and_set(of.id.get() as i32)
                {
                    self.blenders.borrow_mut().push(of);
                    self.dirs.borrow_mut()[i] = other.floor_id() as i32;
                }
            }
        }

        self.draw_blended(tile, false);
    }

    /// `drawEdges(Tile tile)`
    pub fn draw_edges(&self, tile: &Rc<Tile>) {
        self.blenders.borrow_mut().clear();
        self.blended.borrow_mut().clear();
        *self.dirs.borrow_mut() = [0; 8];

        let real_cache = tile.floor().cache_layer.get();

        for i in 0..8 {
            let point = Geometry::d8(i as i32);
            let Some(other) = tile.nearby_point(point) else { continue };

            let ob = if std::ptr::eq(self, tile.floor()) || other.overlay().is_air() { other.floor() } else { other.overlay() };

            if ob.draw_edge_out.get()
                && self.do_edge(tile, &other, ob)
                && match (other.floor().cache_layer.get(), real_cache) {
                    (Some(a), Some(b)) => crate::graphics::cache_layer::CacheLayer::same(a, b),
                    (None, None) => true,
                    _ => false,
                }
                && ob.edges_at(tile.xi(), tile.yi()).is_some()
            {
                if !self.blended.borrow_mut().get_and_set(ob.id.get() as i32) {
                    self.blenders.borrow_mut().push(ob);
                }

                self.dirs.borrow_mut()[i] = ob.id.get() as i32;
            }
        }

        self.draw_blended(tile, true);
    }

    /// `drawBlended(Tile tile, boolean checkId)`
    pub fn draw_blended(&self, tile: &Rc<Tile>, check_id: bool) {
        // prioritize the "actual" floor over other floors to fix weird square corners
        let mut blenders = std::mem::take(&mut *self.blenders.borrow_mut());
        blenders.sort_by_key(|a| a.id.get() as i32 + if !std::ptr::eq(tile.floor(), self) && std::ptr::eq(*a, tile.floor()) { 99999 } else { 0 });

        for block in &blenders {
            for i in 0..8 {
                let point = Geometry::d8(i as i32);
                let Some(other) = tile.nearby_point(point) else { continue };

                let ob = if std::ptr::eq(self, tile.floor()) || other.overlay().is_air() { other.floor() } else { other.overlay() };

                if std::ptr::eq(ob, *block) && (!check_id || self.dirs.borrow()[i] == block.id.get() as i32) {
                    let region = block.edge(tile.xi(), tile.yi(), 1 - point.x, 1 - point.y);
                    Draw::rect_region(&region, tile.worldx(), tile.worldy());
                }
            }
        }
        *self.blenders.borrow_mut() = blenders;
    }

    /// `realBlendId(Tile tile)`
    pub fn real_blend_id(&self, tile: &Rc<Tile>) -> i32 {
        if tile.floor().is_liquid.get() && !tile.overlay().is_air() && { let c: &'static dyn crate::ctype::content::ContentT = tile.overlay().this(); c.find_class::<crate::world::blocks::environment::ore_block::OreBlock>().is_none() } {
            return -((tile.overlay().blend_id.get()) | (tile.floor().blend_id.get() << 15));
        }
        self.blend_id.get()
    }

    /// Returns the edge array that should be used to draw at the specified tile position.
    /// `edges(int x, int y)`
    pub fn edges_at(&self, _x: i32, _y: i32) -> Option<std::cell::Ref<'static, Vec<Vec<TextureRegion>>>> {
        let bg = Floor::of_block(self.blend_group());
        std::cell::Ref::filter_map(bg.edges.borrow(), |e| e.as_ref()).ok()
    }

    /// `edge(int x, int y, int rx, int ry)`
    pub fn edge(&self, x: i32, y: i32, rx: i32, ry: i32) -> TextureRegion {
        self.edges_at(x, y).expect("NullPointerException: edges")[rx as usize][(2 - ry) as usize].clone()
    }

    /// `doEdge(Tile tile, Tile otherTile, Floor other)`
    pub fn do_edge(&self, tile: &Rc<Tile>, other_tile: &Rc<Tile>, other: &Floor) -> bool {
        other.real_blend_id(other_tile) > self.real_blend_id(tile) || self.edges_at(tile.xi(), tile.yi()).is_none()
    }
}
