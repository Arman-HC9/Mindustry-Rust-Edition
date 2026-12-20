// port of: Mindustry-160.8/core/src/mindustry/ai/types/PrebuildAI.java

// PORT-INCOMPLETE: the controller itself (updateMovement, findNextPlan, canBuild, doMining: Build, ConstructBlock,
// CoreBuild items, Call.transferItemTo; the Java source says "don't use this yet, it's not functional!"). Only the
// static `sortPlans` and its priorities are ported (used by BlockIndexer on world load).

use std::collections::VecDeque;

use crate::game::teams::BlockPlan;
use crate::type_::category::Category;

/// `priorities[Category.ordinal()]`
fn priority(category: Category) -> f32 {
    match category {
        Category::production => 11.0,
        Category::distribution => 10.0,
        Category::liquid => 9.0,
        Category::crafting => 8.0,
        _ => 0.0,
    }
}

/// `PrebuildAI`
pub struct PrebuildAI;

impl PrebuildAI {
    /// `sortPlans(Queue<BlockPlan> plans)`: sorted by category priority then build time, then re-added at the front
    /// one by one (so the queue ends up in reverse order).
    pub fn sort_plans(plans: &mut VecDeque<BlockPlan>) {
        let mut copy: Vec<BlockPlan> = plans.drain(..).collect();

        // `Structs.comps(comparingFloat(priority), comparingFloat(buildTime))` (stable, `Float.compare`)
        copy.sort_by(|a, b| {
            arc_core::rt::java::float_compare(priority(a.block.category.get()), priority(b.block.category.get()))
                .cmp(&0)
                .then_with(|| arc_core::rt::java::float_compare(a.block.build_time.get(), b.block.build_time.get()).cmp(&0))
        });

        for plan in copy {
            plans.push_front(plan);
        }
    }
}
