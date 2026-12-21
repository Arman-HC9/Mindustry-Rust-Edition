// port of: Mindustry-160.8/core/src/mindustry/entities/comp/MinerComp.java


use std::rc::Rc;

use mindustry_attrs::*;

use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;
use crate::content::blocks::Blocks;
use crate::content::fx::Fx;
use crate::gen_::call::Call;
use crate::input::input_handler::InputHandler;
use crate::gen_::*;
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::tile::Tile;

#[implements(Itemsc, Posc, Teamc, Rotc, Drawc)]
#[component]
pub struct MinerComp {
    #[transient]
    mine_timer: f32,
    #[sync_local]
    mine_tile: Option<Rc<Tile>>,
}

impl MinerComp {
    /// `canMine(Item item)`
    pub fn can_mine_item<E: Unitc + ?Sized>(this: &E, item: Option<&'static Item>) -> bool {
        match item {
            None => false,
            Some(item) => this.type_().mine_tier.get() >= item.hardness.get(),
        }
    }

    /// `offloadImmediately()`
    pub fn offload_immediately<E: Unitc + ?Sized>(this: &E) -> bool {
        this.is_player()
    }

    /// `mining()`
    pub fn mining<E: Unitc + ?Sized>(this: &E) -> bool {
        this.mine_tile().is_some() && !this.actively_building()
    }

    /// `getMineResult(Tile tile)`
    pub fn get_mine_result<E: Unitc + ?Sized>(this: &E, tile: Option<&Rc<Tile>>) -> Option<&'static Item> {
        let tile = tile?;
        let ty = this.type_();
        let result = if ty.mine_floor.get() && std::ptr::addr_eq(tile.block() as *const dyn BlockT, Blocks::air() as *const dyn BlockT) {
            Tile::drop(tile)
        } else if ty.mine_walls.get() {
            tile.wall_drop()
        } else {
            return None;
        };

        if this.can_mine_item(result) { result } else { None }
    }

    /// `validMine(Tile tile, boolean checkDst)`
    pub fn valid_mine_dst<E: Unitc + ?Sized>(this: &E, tile: Option<&Rc<Tile>>, check_dst: bool) -> bool {
        let Some(t) = tile else { return false };

        if check_dst && !this.within_xy(t.worldx(), t.worldy(), this.type_().mine_range.get()) {
            return false;
        }

        this.get_mine_result(tile).is_some()
    }

    /// `validMine(Tile tile)`
    pub fn valid_mine<E: Unitc + ?Sized>(this: &E, tile: Option<&Rc<Tile>>) -> bool {
        this.valid_mine_dst(tile, true)
    }

    /// `canMine()`
    pub fn can_mine<E: Unitc + ?Sized>(this: &E) -> bool {
        this.type_().mine_speed.get() * Vars::state().rules.unit_mine_speed(this.team()) > 0.0 && this.type_().mine_tier.get() >= 0
    }

    /// `update()`
    pub fn update<E: Minerc + Unitc + ?Sized>(this: &E) {
        let Some(mine_tile) = this.mine_tile() else { return };

        let core = this.closest_core();
        let item = this.get_mine_result(Some(&mine_tile));
        let tilesize = Vars::tilesize as f32;
        let me = this.rc_unitc().expect("Unitc");

        if let (Some(core), Some(item)) = (&core, item) {
            if !this.accepts_item(item) && this.within_pos(&**core, Vars::mineTransferRange) && !this.offload_immediately() {
                let amount = this.stack().amount;
                let accepted = core.accept_stack(this.item(), amount, Some(&*me as &dyn Teamc));
                if accepted > 0 {
                    Call::transfer_item_to(
                        Some(me.clone()),
                        Some(this.item()),
                        accepted,
                        mine_tile.worldx() + Mathf::range(tilesize / 2.0),
                        mine_tile.worldy() + Mathf::range(tilesize / 2.0),
                        Some(core.clone()),
                    );
                    this.clear_item();
                }
            }
        }

        if (!Vars::net().client() || this.is_local()) && !this.valid_mine(Some(&mine_tile)) {
            this.set_mine_tile(None);
            this.set_mine_timer(0.0);
        } else if this.mining() && item.is_some() {
            let item = item.unwrap();
            let rate = Time::get().delta * me.type_().mine_speed.get() * Vars::state().rules.unit_mine_speed(this.team());
            this.set_mine_timer(this.mine_timer() + rate);

            if Mathf::chance(0.035 * rate as f64) {
                Fx::unit_mine().at_color(mine_tile.worldx() + Mathf::range(2.0), mine_tile.worldy() + Mathf::range(2.0), item.color.get());
            }

            if this.mine_timer() >= 50.0 + (if me.type_().mine_hardness_scaling.get() { item.hardness.get() as f32 * 15.0 } else { 15.0 }) {
                this.set_mine_timer(0.0);

                if let Some(sector) = Vars::state().rules.sector.0.clone() {
                    if std::ptr::eq(this.team(), Vars::state().rules.default_team) {
                        sector.info.borrow_mut().handle_production(item, 1);
                    }
                }

                let transferred = match &core {
                    Some(core) => this.within_pos(&**core, Vars::mineTransferRange) && core.accept_stack(item, 1, Some(&*me as &dyn Teamc)) == 1 && this.offload_immediately(),
                    None => false,
                };
                if transferred {
                    let core = core.unwrap();
                    // add item to inventory before it is transferred
                    if std::ptr::eq(this.item(), item) && !Vars::net().client() {
                        this.add_item(item);
                    }
                    Call::transfer_item_to(
                        Some(me.clone()),
                        Some(item),
                        1,
                        mine_tile.worldx() + Mathf::range(tilesize / 2.0),
                        mine_tile.worldy() + Mathf::range(tilesize / 2.0),
                        Some(core),
                    );
                } else if this.accepts_item(item) {
                    // this is clientside, since items are synced anyway
                    InputHandler::transfer_item_to_unit(
                        Some(item),
                        mine_tile.worldx() + Mathf::range(tilesize / 2.0),
                        mine_tile.worldy() + Mathf::range(tilesize / 2.0),
                        me.rc_itemsc(),
                    );
                } else {
                    this.set_mine_tile(None);
                    this.set_mine_timer(0.0);
                }
            }

            if !Vars::headless() {
                let ty = this.type_();
                Vars::control().sound.loop_pos(&ty.mine_sound.borrow(), this.as_posc().expect("Posc"), ty.mine_sound_volume.get());
            }
        }
    }
}
