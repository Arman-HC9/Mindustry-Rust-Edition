// port of: Mindustry-160.8/core/src/mindustry/entities/Fires.java

use std::rc::Rc;

use arc_core::events::Events;
use arc_core::util::time::Time;

use crate::content::fx::Fx;
use crate::game::event_type::Trigger;
use crate::gen_::*;
use crate::vars::Vars;
use crate::world::meta::env::Env;
use crate::world::tile::Tile;

const BASE_LIFETIME: f32 = 1000.0;

/// `Fires`
pub struct Fires;

impl Fires {
    /// Start a fire on the tile. If there already is a fire there, refreshes its lifetime.
    /// `create(Tile tile)`
    pub fn create(tile: Option<&Rc<Tile>>) {
        // not clientside.
        let Some(tile) = tile else { return };
        if Vars::net().client() || !Vars::state().rules.fire || !Vars::state().rules.has_env(Env::oxygen) {
            return;
        }

        match Self::get(Some(tile)) {
            None => {
                let fire = Fire::create();
                fire.set_tile(Some(tile.clone()));
                fire.set_lifetime(BASE_LIFETIME);
                fire.set(tile.worldx(), tile.worldy());
                fire.add();
                Self::set(tile, Some(fire));
                Events::fire_enum(Trigger::fireCreate);
            }
            Some(fire) => {
                fire.set_lifetime(BASE_LIFETIME);
                fire.set_time(0.0);
            }
        }
    }

    /// `get(Tile tile)`
    pub fn get(tile: Option<&Rc<Tile>>) -> Option<Rc<dyn Firec>> {
        tile.and_then(|t| Vars::world().tiles().get_fire(t.array()))
    }

    /// `get(int x, int y)`
    pub fn get_xy(x: i32, y: i32) -> Option<Rc<dyn Firec>> {
        let world = Vars::world();
        // `Structs.inBounds`
        if x >= 0 && y >= 0 && x < world.width() && y < world.height() {
            world.tiles().get_fire(world.pack_array(x, y))
        } else {
            None
        }
    }

    /// `set(Tile tile, Fire fire)` (private)
    fn set(tile: &Rc<Tile>, fire: Option<Rc<Fire>>) {
        Vars::world().tiles().set_fire(tile.array(), fire.map(|f| f as Rc<dyn Firec>));
    }

    /// `has(int x, int y)`
    pub fn has(x: i32, y: i32) -> bool {
        let world = Vars::world();
        if !(x >= 0 && y >= 0 && x < world.width() && y < world.height()) {
            return false;
        }

        match Self::get_xy(x, y) {
            Some(fire) => {
                fire.is_added()
                    && arc_core::math::scaled::Scaled::fin(&*fire) < 1.0
                    && fire.tile().is_some_and(|t| t.x.get() as i32 == x && t.y.get() as i32 == y)
            }
            None => false,
        }
    }

    /// Attempts to extinguish a fire by shortening its life. If there is no fire here, does nothing.
    /// `extinguish(Tile tile, float intensity)`
    pub fn extinguish(tile: Option<&Rc<Tile>>, intensity: f32) {
        if let Some(tile) = tile {
            if let Some(fire) = Self::get(Some(tile)) {
                fire.set_time(fire.time() + intensity * Time::get().delta);
                Fx::steam().at_pos(&*fire);
                if fire.time() >= fire.lifetime() {
                    Events::fire_enum(Trigger::fireExtinguish);
                }
            }
        }
    }

    /// `remove(Tile tile)`
    pub fn remove(tile: Option<&Rc<Tile>>) {
        if let Some(tile) = tile {
            Vars::world().tiles().set_fire(tile.array(), None);
        }
    }

    /// `register(Fire fire)`
    pub fn register(fire: &Rc<dyn Firec>) {
        if let Some(tile) = fire.tile() {
            Vars::world().tiles().set_fire(tile.array(), Some(fire.clone()));
        }
    }
}
