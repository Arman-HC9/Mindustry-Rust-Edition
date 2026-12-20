// port of: Mindustry-160.8/core/src/mindustry/editor/EditorTile.java

//! Port notes: `EditorTile extends Tile`; `Tile` is a concrete struct here, so the overridden methods check `Tile::editor`
//! and call into this module (`EditorTile::new` creates such a tile; the `super` calls are the `*_base` methods of `Tile`).

use std::rc::Rc;

use crate::content::blocks::Blocks;
use crate::core::world::World;
use crate::editor::draw_operation::DrawOperation;
use crate::entities::comp::building_comp::BuildingComp;
use crate::game::team::Team;
use crate::gen_::{Buildingc, TileOp};
use crate::graphics::cache_layer::CacheLayer;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::environment::floor::Floor;
use crate::world::modules::item_module::ItemModule;
use crate::world::modules::liquid_module::LiquidModule;
use crate::world::modules::power_module::PowerModule;
use crate::world::tile::Tile;

/// `EditorTile`
pub struct EditorTile;

impl EditorTile {
    /// `EditorTile(int x, int y, int floor, int overlay, int wall)`
    #[allow(clippy::new_ret_no_self)]
    pub fn new(x: i32, y: i32, floor: i32, overlay: i32, wall: i32) -> Rc<Tile> {
        Tile::new_editor(x, y, floor, overlay, wall)
    }

    /// `setFloor(Floor type)`
    pub fn set_floor(this: &Rc<Tile>, type_: &'static dyn BlockT) {
        if Self::skip() {
            this.set_floor_base(type_);
            return;
        }

        let type_floor = Floor::of_block(type_);
        if (type_ as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::overlay_floor::OverlayFloor>().is_some() {
            // don't place on liquids
            if this.floor().has_surface() || !type_floor.needs_surface.get() {
                this.set_overlay(type_);
            }
            return;
        }

        if crate::ctype::content::same(this.floor.get(), type_) {
            return;
        }

        Self::op(this, DrawOperation::opFloor, this.floor().id.get());

        Vars::world().floor_changes.set(Vars::world().floor_changes.get().wrapping_add(1));

        this.floor.set(type_);
        type_floor.floor_changed(this);
    }

    /// `setBlock(Block type, Team team, int rotation, Prov<Building> entityprov)`
    pub fn set_block(this: &Rc<Tile>, type_: &'static dyn BlockT, team: &'static Team, rotation: i32, entityprov: &dyn Fn() -> Rc<dyn Buildingc>) {
        let prev = this.block();
        let prev_center = match this.build() {
            None => this.clone(),
            Some(b) => b.tile(),
        };

        if Self::skip() {
            this.set_block_prov_base(type_, team, rotation, entityprov);
            return;
        }

        if crate::ctype::content::same(this.block(), type_) && this.build().is_none_or(|b| b.rotation() == rotation) {
            return;
        }

        if !this.is_center() {
            let cen = this.build().expect("NullPointerException: build").tile();
            let b = this.build().unwrap();
            Self::op(&cen, DrawOperation::opRotation, b.rotation() as i8 as i16);
            Self::op(&cen, DrawOperation::opTeam, b.team().id as i8 as i16);
            Self::op(&cen, DrawOperation::opBlock, this.block().id.get());
            Self::update_static(this);
        } else {
            if let Some(b) = this.build() {
                Self::op(this, DrawOperation::opRotation, b.rotation() as i8 as i16);
                Self::op(this, DrawOperation::opTeam, b.team().id as i8 as i16);
            }
            Self::op(this, DrawOperation::opBlock, this.block().id.get());
        }

        this.set_block_prov_base(type_, team, rotation, entityprov);

        let editor = Vars::editor();
        if Self::requires_block_update(type_) || Self::requires_block_update(prev) {
            if prev.size.get() > 1 {
                prev_center.get_linked_tiles_as(prev, |tile| editor.renderer.update_block_tile(&tile));
            }
            this.get_linked_tiles(|tile| editor.renderer.update_block_tile(&tile));
        } else {
            Vars::renderer().blocks.update_shadow_tile(this);
        }

        if let Some(b) = this.build() {
            b.set_was_visible(true);
        }

        let w = Vars::world();
        w.tile_changes.set(w.tile_changes.get().wrapping_add(1));

        type_.block_changed(this);
    }

    /// `setTeam(Team team)`
    pub fn set_team(this: &Rc<Tile>, team: &'static Team) {
        if Self::skip() {
            this.set_team_base(team);
            return;
        }

        if this.get_team_id() == team.id || !this.synthetic() {
            return;
        }
        Self::op(this, DrawOperation::opTeam, this.get_team_id() as i8 as i16);
        this.set_team_base(team);

        this.get_linked_tiles(|t| Vars::editor().renderer.update_block(t.xi(), t.yi()));
    }

    /// `setOverlay(Block overlay)`
    pub fn set_overlay(this: &Rc<Tile>, overlay: &'static dyn BlockT) {
        if Self::skip() {
            this.set_overlay_base(overlay);
            return;
        }

        let of = Floor::of_block(overlay);
        let is_ore = (overlay as &dyn crate::ctype::content::ContentT).find_class::<crate::world::blocks::environment::ore_block::OreBlock>().is_some();
        let floor = this.floor();
        if !floor.has_surface() && of.needs_surface.get() && (is_ore || !floor.supports_overlay.get() || !of.supports_being_overlaid.get()) {
            return;
        }
        if crate::ctype::content::same(this.overlay.get(), overlay) {
            return;
        }
        Self::op(this, DrawOperation::opOverlay, this.overlay.get().id.get());
        this.set_overlay_base(overlay);

        Vars::world().floor_changes.set(Vars::world().floor_changes.get().wrapping_add(1));

        of.floor_changed(this);
    }

    /// `recache()`
    pub fn recache(this: &Rc<Tile>) {
        if Self::skip() {
            this.recache_base();
        }
    }

    /// `changeBuild(Team team, Prov<Building> entityprov, int rotation)`
    pub fn change_build(this: &Rc<Tile>, team: &'static Team, entityprov: &dyn Fn() -> Rc<dyn Buildingc>, rotation: i32) {
        if Self::skip() {
            this.change_build_base(team, entityprov, rotation);
            return;
        }

        this.set_build(None);

        let block = this.block();

        if block.has_building() {
            let b = entityprov().init(this.clone(), team, false, rotation);
            if block.has_items.get() {
                b.set_items(Some(ItemModule::new()));
            }
            if block.has_liquids.get() {
                b.set_liquids(Some(LiquidModule::new()));
            }
            if block.has_power.get() {
                b.set_power(Some(PowerModule::new()));
            }
            this.set_build(Some(b));
        }
    }

    /// `isDarkened()`
    pub fn is_darkened(this: &Rc<Tile>) -> bool {
        Self::skip() && this.block().is_darkened(this)
    }

    fn requires_block_update(block: &'static dyn BlockT) -> bool {
        !crate::ctype::content::same(block, Blocks::air()) && block.cache_layer.get().is_some_and(|l| CacheLayer::same(l, CacheLayer::normal()))
    }

    /// `updateStatic()`
    pub fn update_static(this: &Rc<Tile>) {
        if !Vars::headless() {
            Vars::editor().renderer.update_static(this.xi(), this.yi());
        }
    }

    /// `skip()`
    fn skip() -> bool {
        Vars::state().is_game() || Vars::editor().is_loading() || Vars::world().is_generating()
    }

    /// `op(int type, short value)`
    fn op(this: &Rc<Tile>, type_: i8, value: i16) {
        Vars::editor().add_tile_op(TileOp::get(this.xi(), this.yi(), type_ as i32, value as i32));
    }
}

#[allow(dead_code)]
fn _unused(_: &World, _: &BuildingComp) {}
