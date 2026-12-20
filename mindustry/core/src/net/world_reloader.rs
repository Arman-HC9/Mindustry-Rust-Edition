// port of: Mindustry-160.8/core/src/mindustry/net/WorldReloader.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::gen_::call::Call;
use crate::gen_::{Groups, Playerc};
use crate::vars::Vars;

/// Handles player state for sending to every connected player
/// `WorldReloader`
#[derive(Default)]
pub struct WorldReloader {
    players: RefCell<Vec<Rc<dyn Playerc>>>,
    was_server: Cell<bool>,
    began: Cell<bool>,
}

impl WorldReloader {
    /// `WorldReloader()`
    pub fn new() -> WorldReloader {
        WorldReloader::default()
    }

    /// Begins reloading the world. Sends world begin packets to each user and stores player state.
    /// If the current client is not a server, this resets state and disconnects.
    /// `begin()`
    pub fn begin(&self) {
        // don't begin twice
        if self.began.get() {
            return;
        }

        self.was_server.set(Vars::net().server());
        if self.was_server.get() {
            self.players.borrow_mut().clear();

            for p in Groups::player().iter().collect::<Vec<_>>() {
                if p.is_local() {
                    continue;
                }

                self.players.borrow_mut().push(p.clone());
                p.clear_unit();
            }

            Vars::logic().reset();

            Call::world_data_begin();
        } else {
            if Vars::net().client() {
                Vars::net().reset();
            }
            Vars::logic().reset();
        }

        self.began.set(true);
    }

    /// Ends reloading the world. Sends world data to each player.
    /// If the current client was not a server, does nothing.
    /// `end()`
    pub fn end(&self) {
        if self.was_server.get() {
            let players = self.players.borrow().clone();
            for p in &players {
                if p.con().is_none() {
                    continue;
                }

                let was_admin = p.admin();
                p.reset();
                p.set_admin(was_admin);
                if Vars::state().rules.pvp {
                    if let Some(team) = Vars::net_server().assign_team_in(p, &players) {
                        p.set_player_team(team);
                    }
                }
                Vars::net_server().send_world_and_assets(p);
            }
        }
    }
}
