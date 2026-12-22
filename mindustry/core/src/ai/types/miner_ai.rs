// port of: Mindustry-160.8/core/src/mindustry/ai/types/MinerAI.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::ai::item_unit_stance::ItemUnitStance;
use crate::ai::types::command_ai::CommandAI;
use crate::ai::unit_stance::UnitStance;
use crate::entities::units::ai_controller::{AIController, AIControllerT, AIControllerVt};
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::tile::Tile;

/// `MinerAI`
pub struct MinerAI {
    pub base: AIController,
    pub mining: Cell<bool>,
    pub target_item: Cell<Option<&'static Item>>,
    pub ore: RefCell<Option<Rc<Tile>>>,
}

crate::impl_ai_controller!(MinerAI, base, MinerAI::VT);

impl Default for MinerAI {
    fn default() -> Self {
        Self::new_part()
    }
}

impl MinerAI {
    pub const VT: AIControllerVt = AIControllerVt {
        stance_changed: Self::stance_changed,
        update_movement: Self::update_movement,
        ..AIController::VT
    };

    pub fn new_part() -> Self {
        Self {
            base: AIController::new_part(),
            mining: Cell::new(true),
            target_item: Cell::new(None),
            ore: RefCell::new(None),
        }
    }

    /// `new MinerAI()`
    pub fn new() -> Rc<Self> {
        Rc::new(Self::new_part())
    }

    /// `stanceChanged()`
    pub fn stance_changed(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        if let Some(ti) = s.target_item.get() {
            if let Some(ctrl) = unit.controller_opt() {
                if let Some(ai) = (*ctrl).controller_any().downcast_ref::<CommandAI>() {
                    let item_stance = ItemUnitStance::get_by_item(Some(ti));
                    if !ai.has_stance_self(Some(UnitStance::mine_auto())) && !ai.has_stance_self(item_stance.map(|v| &**v)) {
                        s.mining.set(false);
                        s.target_item.set(None);
                    }
                }
            }
        }
    }

    /// `updateMovement()`
    pub fn update_movement(this: &dyn AIControllerT) {
        let s = this.find_class::<Self>().unwrap();
        let unit = s.base.unit();
        let Some(core) = unit.closest_core() else { return };
        if !unit.can_mine() {
            return;
        }

        let mt = unit.mine_tile();
        if !unit.valid_mine(mt.as_ref()) {
            unit.set_mine_tile(None);
        }

        let ty = unit.type_();

        if s.mining.get() {
            if s.base.timer.borrow_mut().get_id(AIController::timerTarget2, 60.0 * 4.0) || s.target_item.get().is_none() {
                let idx = Vars::indexer();
                let ctrl = unit.controller_opt();
                let ai = ctrl.as_ref().and_then(|c| (**c).controller_any().downcast_ref::<CommandAI>());
                let use_stances = ai.is_some_and(|a| !a.has_stance_self(Some(UnitStance::mine_auto())));
                // `Seq.min(Boolf, Floatf)`: the last of the minimal items (`val <= min`)
                let candidates: Vec<&'static Item> = if use_stances { Vars::content().items() } else { ty.mine_items.borrow().clone() };
                let mut best: Option<&'static Item> = None;
                let mut min = f32::MAX;
                for item in candidates {
                    let ok = ((ty.mine_floor.get() && idx.has_ore(item)) || (ty.mine_walls.get() && idx.has_wall_ore(item)))
                        && unit.can_mine_item(Some(item))
                        && (!use_stances || ai.unwrap().has_stance_self(ItemUnitStance::get_by_item(Some(item)).map(|v| &**v)));
                    if !ok {
                        continue;
                    }
                    let val = core.items().as_ref().map_or(0, |m| m.get(item)) as f32;
                    if val <= min {
                        best = Some(item);
                        min = val;
                    }
                }
                s.target_item.set(best);
            }

            if let Some(ti) = s.target_item.get() {
                if core.accept_stack(ti, 1, Some(&*unit)) == 0 {
                    unit.clear_item();
                    unit.set_mine_tile(None);
                    return;
                }
            }

            if unit.stack().amount >= ty.item_capacity.get() || s.target_item.get().is_some_and(|ti| !unit.accepts_item(ti)) {
                s.mining.set(false);
            } else {
                if s.base.timer.borrow_mut().get_id(AIController::timerTarget3, 60.0) && s.target_item.get().is_some() {
                    let ti = s.target_item.get().unwrap();
                    let idx = Vars::indexer();
                    let mut found = None;
                    if ty.mine_floor.get() {
                        found = idx.find_closest_ore(core.x(), core.y(), ti);
                    }
                    if found.is_none() && ty.mine_walls.get() {
                        found = idx.find_closest_wall_ore(core.x(), core.y(), ti);
                    }
                    *s.ore.borrow_mut() = found;
                }

                let __tmp = s.ore.borrow().clone();
                if let Some(ore) = __tmp {
                    AIController::move_to_smooth(this, Some(&*ore), ty.mine_range.get() / 2.0, 20.0);
                    if unit.within_pos(&*ore, ty.mine_range.get()) && unit.valid_mine(Some(&ore)) {
                        unit.set_mine_tile(Some(ore));
                    }
                }
            }
        } else {
            unit.set_mine_tile(None);
            if unit.stack().amount == 0 {
                s.mining.set(true);
                return;
            }
            if unit.within_pos(core.as_posc().unwrap(), ty.range.get()) {
                let amount = unit.stack().amount;
                if core.accept_stack(unit.item(), amount, Some(&*unit)) > 0 {
                    crate::gen_::call::Call::transfer_item_to(Some(unit.clone()), Some(unit.item()), amount, unit.x(), unit.y(), Some(core.clone()));
                }

                unit.clear_item();
                s.mining.set(true);
            }
            AIController::circle(this, Some(core.as_posc().unwrap()), ty.range.get() / 1.8);
        }

        if !ty.flying.get() {
            let floor = unit.floor_on();
            unit.update_boosting(ty.boost_when_mining.get() || floor.is_duct.get() || floor.damage_taken.get() > 0.0 || floor.is_deep());
        }
    }
}
