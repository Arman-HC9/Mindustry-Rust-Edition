// port of: Mindustry-160.8/core/src/mindustry/ui/layout/RadialTreeLayout.java

use std::collections::VecDeque;

use arc_core::math::mathf::{degRad, Mathf};

use super::tree_layout::{same_node, TreeLayout, TreeNodeRef};

/// `RadialTreeLayout`
#[derive(Default)]
pub struct RadialTreeLayout {
    pub start_radius: f32,
    pub delta: f32,
    /// `visited`: an insertion-ordered set (identity)
    visited: Vec<TreeNodeRef>,
    queue: VecDeque<TreeNodeRef>,
}

impl TreeLayout for RadialTreeLayout {
    fn layout(&mut self, root: &TreeNodeRef) {
        self.start_radius = root.tree_node().height.get() * 2.4;
        self.delta = root.tree_node().height.get() * 20.4;

        self.bfs(root, true);

        let all: Vec<TreeNodeRef> = self.visited.clone();
        for node in all.iter() {
            let leaves = self.bfs(node, false);
            node.tree_node().leaves.set(leaves);
        }

        self.radialize(root, self.start_radius, 0.0, 360.0);
    }
}

impl RadialTreeLayout {
    /// `radialize(TreeNode root, float radius, float from, float to)`
    fn radialize(&self, root: &TreeNodeRef, radius: f32, from: f32, to: f32) {
        let mut angle = from;
        let r = root.tree_node();

        for child in r.children_vec() {
            let c = child.tree_node();
            let next_angle = angle + (c.leaves.get() as f32 / r.leaves.get() as f32 * (to - from));

            let x = radius * Mathf::cos((angle + next_angle) / 2.0 * degRad);
            let y = radius * Mathf::sin((angle + next_angle) / 2.0 * degRad);

            c.x.set(x);
            c.y.set(y);

            if !c.children_vec().is_empty() {
                self.radialize(&child, radius + self.delta, angle, next_angle);
            }
            angle = next_angle;
        }
    }

    /// `bfs(TreeNode node, boolean assign)`
    fn bfs(&mut self, node: &TreeNodeRef, assign: bool) -> i32 {
        self.visited.clear();
        self.queue.clear();
        if assign {
            node.tree_node().number.set(0);
        }
        let mut leaves = 0;

        self.visited.push(node.clone());
        self.queue.push_front(node.clone());

        while let Some(current) = self.queue.pop_front() {
            let children = current.tree_node().children_vec();
            if children.is_empty() {
                leaves += 1;
            }

            for child in children {
                if assign {
                    child.tree_node().number.set(current.tree_node().number.get() + 1);
                }
                if !self.visited.iter().any(|v| same_node(v, &child)) {
                    self.visited.push(child.clone());
                    self.queue.push_back(child);
                }
            }
        }

        leaves
    }
}
