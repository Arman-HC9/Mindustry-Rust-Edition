// port of: Mindustry-160.8/core/src/mindustry/ui/layout/RowTreeLayout.java

use arc_core::struct_::int_seq::IntSeq;

use super::tree_layout::{TreeLayout, TreeNodeRef};

/// `RowTreeLayout`
#[derive(Default)]
pub struct RowTreeLayout;

impl TreeLayout for RowTreeLayout {
    fn layout(&mut self, root: &TreeNodeRef) {
        Self::layout_node(root, 0, &mut IntSeq::new());
    }
}

impl RowTreeLayout {
    /// `layout(TreeNode node, int depth, IntSeq nexts)`
    fn layout_node(node: &TreeNodeRef, depth: i32, nexts: &mut IntSeq) {
        let n = node.tree_node();
        let size = n.height.get() * 5.0;

        if nexts.size < depth + 1 {
            nexts.ensure_capacity(depth + 1);
            nexts.size = depth + 1;
        }

        n.x.set(size * nexts.get(depth) as f32);
        n.y.set(size * depth as f32);
        nexts.incr(depth, 1);
        for child in n.children_vec() {
            Self::layout_node(&child, depth + 1, nexts);
        }
    }
}
