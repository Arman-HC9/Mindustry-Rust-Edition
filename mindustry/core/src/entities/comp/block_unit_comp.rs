// port of: Mindustry-160.8/core/src/mindustry/entities/comp/BlockUnitComp.java


use std::rc::Rc;

use mindustry_attrs::*;

use crate::gen_::*;
use crate::vars::Vars;

#[implements(Unitc)]
#[component]
pub struct BlockUnitComp {
    #[transient]
    #[read_only]
    tile: Option<Rc<dyn Buildingc>>,
    #[transient]
    ammo: f32,
}

impl BlockUnitComp {
    /// `tile(Building tile)`
    pub fn tile_building<E: BlockUnitc + ?Sized>(this: &E, tile: &Rc<dyn Buildingc>) {
        this.set_tile(Some(tile.clone()));

        // sets up block stats
        this.set_max_health(tile.block().health.get() as f32);
        this.set_health(tile.health());
        this.set_hit_size(tile.block().size.get() as f32 * Vars::tilesize as f32 * 0.7);
        this.set_pos(&**tile);
    }

    /// `add()`
    pub fn add<E: BlockUnitc + ?Sized>(this: &E) {
        if this.tile().is_none() {
            panic!("RuntimeException: Do not add BlockUnit entities to the game, they will simply crash. Internal use only.");
        }
    }

    /// `update()`
    pub fn update<E: BlockUnitc + ?Sized>(this: &E) {
        if let Some(tile) = this.tile() {
            this.set_team(tile.team());
        }
    }

    /// `team(Team team)`: the block follows its unit (a unit without block only gets its field assigned, `unit.team = team`).
    #[replace]
    pub fn set_team<E: BlockUnitc + ?Sized>(this: &E, team: &'static crate::game::team::Team) {
        let unit = this.as_any().downcast_ref::<BlockUnitUnit>().expect("ClassCastException: BlockUnitUnit");
        if std::ptr::eq(unit.team.get(), team) {
            return;
        }
        unit.team.set(team);
        if let Some(tile) = this.tile() {
            if !std::ptr::eq(tile.team(), team) {
                tile.change_team(team);
            }
        }
    }

    /// `icon()`
    #[replace]
    pub fn icon<E: BlockUnitc + ?Sized>(this: &E) -> Option<arc_core::graphics::g2d::texture_region::TextureRegion> {
        this.tile().and_then(|t| t.block().ui_icon.borrow().clone())
    }

    /// `ammof()`
    #[replace]
    pub fn ammof<E: BlockUnitc + ?Sized>(this: &E) -> f32 {
        this.ammo()
    }

    /// `killed()`
    pub fn killed<E: BlockUnitc + ?Sized>(this: &E) {
        if let Some(tile) = this.tile() {
            tile.kill();
        }
    }

    /// `damage(float v, boolean b)`
    #[replace]
    pub fn damage_effect<E: BlockUnitc + ?Sized>(this: &E, v: f32, b: bool) {
        if let Some(tile) = this.tile() {
            tile.damage_effect(v, b);
        }
    }

    /// `dead()`
    #[replace]
    pub fn dead<E: BlockUnitc + ?Sized>(this: &E) -> bool {
        this.tile().is_none_or(|t| t.dead())
    }

    /// `isValid()`
    #[replace]
    pub fn is_valid<E: BlockUnitc + ?Sized>(this: &E) -> bool {
        this.tile().is_some_and(|t| t.is_valid())
    }

    /// `isAdded()`
    #[replace]
    pub fn is_added<E: BlockUnitc + ?Sized>(this: &E) -> bool {
        this.tile().is_some_and(|t| t.is_valid())
    }
}
