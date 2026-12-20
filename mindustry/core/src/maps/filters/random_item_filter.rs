// port of: Mindustry-160.8/core/src/mindustry/maps/filters/RandomItemFilter.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::mathf::Mathf;

use crate::maps::filters::filter_option::FilterOption;
use crate::maps::filters::generate_filter::*;
use crate::type_::item_stack::ItemStack;
use crate::world::blocks::storage::core_block::CoreBlock;
use crate::world::blocks::storage::storage_block::StorageBlock;
use crate::world::tiles::Tiles;

/// `RandomItemFilter`
#[derive(Clone)]
pub struct RandomItemFilter {
    pub base: GenerateFilterBase,
    pub drops: RefCell<Vec<ItemStack>>,
    pub chance: Cell<f32>,
}

impl Default for RandomItemFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl RandomItemFilter {
    /// `RandomItemFilter()`
    pub fn new() -> RandomItemFilter {
        RandomItemFilter { base: GenerateFilterBase::default(), drops: RefCell::new(Vec::new()), chance: Cell::new(0.3) }
    }
}

impl GenerateFilterT for RandomItemFilter {
    crate::generate_filter_base!(RandomItemFilter);

    fn options(self: Rc<Self>) -> Vec<FilterOption> {
        Vec::new()
    }

    fn apply(&self, tiles: &Tiles, _input: &mut GenerateInput) {
        for tile in tiles.iter() {
            let block = tile.block();
            if is::<StorageBlock>(block) && !is::<CoreBlock>(block) {
                for stack in self.drops.borrow().iter() {
                    if Mathf::chance(self.chance.get() as f64) {
                        let build = tile.build().unwrap_or_else(|| panic!("NullPointerException: tile.build"));
                        let mut items = build.items();
                        let items = items.as_mut().unwrap_or_else(|| panic!("NullPointerException: items"));
                        items.add(stack.item, Mathf::random_int(stack.amount).min(block.item_capacity.get()));
                    }
                }
            }
        }
    }

    fn is_post(&self) -> bool {
        true
    }
}
