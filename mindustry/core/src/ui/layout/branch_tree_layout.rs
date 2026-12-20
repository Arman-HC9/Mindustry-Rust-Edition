// port of: Mindustry-160.8/core/src/mindustry/ui/layout/BranchTreeLayout.java

//! Algorithm taken from <a href="https://github.com/abego/treelayout">TreeLayout</a>.

use arc_core::math::geom::rect::Rect;
use arc_core::struct_::float_seq::FloatSeq;

use super::tree_layout::{same_node, upgrade, TreeLayout, TreeNodeRef};

arc_core::java_enum! {
    /// `BranchTreeLayout.TreeLocation`
    pub enum TreeLocation {
        top,
        left,
        bottom,
        right,
    }
}

arc_core::java_enum! {
    /// `BranchTreeLayout.TreeAlignment`
    pub enum TreeAlignment {
        center,
        towardsRoot,
        awayFromRoot,
    }
}

/// `BranchTreeLayout`
pub struct BranchTreeLayout {
    pub root_location: TreeLocation,
    pub alignment: TreeAlignment,
    pub gap_between_levels: f32,
    pub gap_between_nodes: f32,

    size_of_level: FloatSeq,
    bounds_left: f32,
    bounds_right: f32,
    bounds_top: f32,
    bounds_bottom: f32,
}

impl Default for BranchTreeLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl TreeLayout for BranchTreeLayout {
    fn layout(&mut self, root: &TreeNodeRef) {
        self.first_walk(root, None);
        self.calc_size_of_levels(root, 0);
        self.second_walk(root, -root.tree_node().prelim.get(), 0, 0.0);
    }
}

impl BranchTreeLayout {
    /// `BranchTreeLayout()` (`Float.MIN_VALUE` is the smallest positive float, not the most negative)
    pub fn new() -> BranchTreeLayout {
        BranchTreeLayout {
            root_location: TreeLocation::top,
            alignment: TreeAlignment::awayFromRoot,
            gap_between_levels: 10.0,
            gap_between_nodes: 10.0,
            size_of_level: FloatSeq::new(),
            bounds_left: f32::MAX,
            bounds_right: f32::from_bits(1),
            bounds_top: f32::MAX,
            bounds_bottom: f32::from_bits(1),
        }
    }

    /// `getWidthOrHeightOfNode(TreeNode treeNode, boolean returnWidth)`
    fn get_width_or_height_of_node(&self, node: &TreeNodeRef, return_width: bool) -> f32 {
        if return_width { node.tree_node().calc_width() } else { node.tree_node().height.get() }
    }

    /// `getNodeThickness(TreeNode treeNode)`
    fn get_node_thickness(&self, node: &TreeNodeRef) -> f32 {
        self.get_width_or_height_of_node(node, !self.is_level_change_in_y_axis())
    }

    /// `getNodeSize(TreeNode treeNode)`
    fn get_node_size(&self, node: &TreeNodeRef) -> f32 {
        self.get_width_or_height_of_node(node, self.is_level_change_in_y_axis())
    }

    /// `isLevelChangeInYAxis()`
    fn is_level_change_in_y_axis(&self) -> bool {
        self.root_location == TreeLocation::top || self.root_location == TreeLocation::bottom
    }

    /// `getLevelChangeSign()`
    fn get_level_change_sign(&self) -> i32 {
        if self.root_location == TreeLocation::bottom || self.root_location == TreeLocation::right { -1 } else { 1 }
    }

    /// `updateBounds(TreeNode node, float centerX, float centerY)`
    fn update_bounds(&mut self, node: &TreeNodeRef, center_x: f32, center_y: f32) {
        let width = node.tree_node().width.get();
        let height = node.tree_node().height.get();
        let left = center_x - width / 2.0;
        let right = center_x + width / 2.0;
        let top = center_y - height / 2.0;
        let bottom = center_y + height / 2.0;
        if self.bounds_left > left {
            self.bounds_left = left;
        }
        if self.bounds_right < right {
            self.bounds_right = right;
        }
        if self.bounds_top > top {
            self.bounds_top = top;
        }
        if self.bounds_bottom < bottom {
            self.bounds_bottom = bottom;
        }
    }

    /// `getBounds()`
    pub fn get_bounds(&self) -> Rect {
        Rect::new(self.bounds_left, self.bounds_bottom, self.bounds_right - self.bounds_left, self.bounds_top - self.bounds_bottom)
    }

    /// `calcSizeOfLevels(TreeNode node, int level)`
    fn calc_size_of_levels(&mut self, node: &TreeNodeRef, level: i32) {
        let old_size;
        if self.size_of_level.size <= level {
            self.size_of_level.add(0.0);
            old_size = 0.0;
        } else {
            old_size = self.size_of_level.get(level);
        }

        let size = self.get_node_thickness(node);
        if old_size < size {
            self.size_of_level.set(level, size);
        }

        if !node.tree_node().is_leaf() {
            for child in node.tree_node().children_vec() {
                self.calc_size_of_levels(&child, level + 1);
            }
        }
    }

    /// `getLevelCount()`
    pub fn get_level_count(&self) -> i32 {
        self.size_of_level.size
    }

    /// `getGapBetweenNodes(TreeNode a, TreeNode b)`
    pub fn get_gap_between_nodes(&self, _a: &TreeNodeRef, _b: &TreeNodeRef) -> f32 {
        self.gap_between_nodes
    }

    /// `getSizeOfLevel(int level)`
    pub fn get_size_of_level(&self, level: i32) -> f32 {
        if level < 0 {
            panic!("IllegalArgumentException: level must be >= 0");
        }
        if level >= self.get_level_count() {
            panic!("IllegalArgumentException: level must be < levelCount");
        }

        self.size_of_level.get(level)
    }

    /// `getAncestor(TreeNode node)`
    fn get_ancestor(node: &TreeNodeRef) -> TreeNodeRef {
        upgrade(&node.tree_node().ancestor).unwrap_or_else(|| node.clone())
    }

    /// `getDistance(TreeNode v, TreeNode w)`
    fn get_distance(&self, v: &TreeNodeRef, w: &TreeNodeRef) -> f32 {
        let size_of_nodes = self.get_node_size(v) + self.get_node_size(w);

        size_of_nodes / 2.0 + self.get_gap_between_nodes(v, w)
    }

    /// `nextLeft(TreeNode v)`
    fn next_left(v: &TreeNodeRef) -> Option<TreeNodeRef> {
        if v.tree_node().is_leaf() { upgrade(&v.tree_node().thread) } else { v.tree_node().children_vec().first().cloned() }
    }

    /// `nextRight(TreeNode v)`
    fn next_right(v: &TreeNodeRef) -> Option<TreeNodeRef> {
        if v.tree_node().is_leaf() { upgrade(&v.tree_node().thread) } else { v.tree_node().children_vec().last().cloned() }
    }

    /// `getNumber(TreeNode node, TreeNode parentNode)`
    fn get_number(node: &TreeNodeRef, parent_node: &TreeNodeRef) -> i32 {
        if node.tree_node().number.get() == -1 {
            for (number, child) in (1..).zip(parent_node.tree_node().children_vec()) {
                child.tree_node().number.set(number);
            }
        }
        node.tree_node().number.get()
    }

    /// `ancestor(TreeNode vIMinus, TreeNode parentOfV, TreeNode defaultAncestor)`
    fn ancestor(v_i_minus: &TreeNodeRef, parent_of_v: &TreeNodeRef, default_ancestor: &TreeNodeRef) -> TreeNodeRef {
        let ancestor = Self::get_ancestor(v_i_minus);
        if upgrade(&ancestor.tree_node().parent).is_some_and(|p| same_node(&p, parent_of_v)) { ancestor } else { default_ancestor.clone() }
    }

    /// `moveSubtree(TreeNode wMinus, TreeNode wPlus, TreeNode parent, float shift)`
    fn move_subtree(w_minus: &TreeNodeRef, w_plus: &TreeNodeRef, parent: &TreeNodeRef, shift: f32) {
        let subtrees = Self::get_number(w_plus, parent) - Self::get_number(w_minus, parent);
        let (p, m) = (w_plus.tree_node(), w_minus.tree_node());
        p.change.set(p.change.get() - shift / subtrees as f32);
        p.shift.set(p.shift.get() + shift);
        m.change.set(m.change.get() + shift / subtrees as f32);
        p.prelim.set(p.prelim.get() + shift);
        p.mode.set(p.mode.get() + shift);
    }

    /// `apportion(TreeNode v, TreeNode defaultAncestor, TreeNode leftSibling, TreeNode parentOfV)`
    fn apportion(&self, v: &TreeNodeRef, mut default_ancestor: TreeNodeRef, left_sibling: Option<&TreeNodeRef>, parent_of_v: &TreeNodeRef) -> TreeNodeRef {
        let Some(left_sibling) = left_sibling else { return default_ancestor };

        let mut v_o_plus = v.clone();
        let mut v_i_plus = v.clone();
        let mut v_i_minus = left_sibling.clone();

        let mut v_o_minus = parent_of_v.tree_node().children_vec()[0].clone();

        let mut s_i_plus = v_i_plus.tree_node().mode.get();
        let mut s_o_plus = v_o_plus.tree_node().mode.get();
        let mut s_i_minus = v_i_minus.tree_node().mode.get();
        let mut s_o_minus = v_o_minus.tree_node().mode.get();

        let mut next_right_v_i_minus = Self::next_right(&v_i_minus);
        let mut next_left_v_i_plus = Self::next_left(&v_i_plus);

        while let (Some(nr), Some(nl)) = (next_right_v_i_minus.clone(), next_left_v_i_plus.clone()) {
            v_i_minus = nr;
            v_i_plus = nl;
            v_o_minus = Self::next_left(&v_o_minus).expect("NullPointerException: vOMinus");
            v_o_plus = Self::next_right(&v_o_plus).expect("NullPointerException: vOPlus");
            *v_o_plus.tree_node().ancestor.borrow_mut() = Some(std::rc::Rc::downgrade(v));
            let shift = (v_i_minus.tree_node().prelim.get() + s_i_minus) - (v_i_plus.tree_node().prelim.get() + s_i_plus) + self.get_distance(&v_i_minus, &v_i_plus);

            if shift > 0.0 {
                Self::move_subtree(&Self::ancestor(&v_i_minus, parent_of_v, &default_ancestor), v, parent_of_v, shift);
                s_i_plus += shift;
                s_o_plus += shift;
            }
            s_i_minus += v_i_minus.tree_node().mode.get();
            s_i_plus += v_i_plus.tree_node().mode.get();
            s_o_minus += v_o_minus.tree_node().mode.get();
            s_o_plus += v_o_plus.tree_node().mode.get();

            next_right_v_i_minus = Self::next_right(&v_i_minus);
            next_left_v_i_plus = Self::next_left(&v_i_plus);
        }

        if let Some(nr) = &next_right_v_i_minus {
            if Self::next_right(&v_o_plus).is_none() {
                *v_o_plus.tree_node().thread.borrow_mut() = Some(std::rc::Rc::downgrade(nr));
                let m = v_o_plus.tree_node();
                m.mode.set(m.mode.get() + s_i_minus - s_o_plus);
            }
        }

        if let Some(nl) = &next_left_v_i_plus {
            if Self::next_left(&v_o_minus).is_none() {
                *v_o_minus.tree_node().thread.borrow_mut() = Some(std::rc::Rc::downgrade(nl));
                let m = v_o_minus.tree_node();
                m.mode.set(m.mode.get() + s_i_plus - s_o_minus);
                default_ancestor = v.clone();
            }
        }
        default_ancestor
    }

    /// `executeShifts(TreeNode v)`
    fn execute_shifts(v: &TreeNodeRef) {
        let mut shift = 0.0;
        let mut change = 0.0;

        let children = v.tree_node().children_vec();
        for w in children.iter().rev() {
            let w = w.tree_node();
            change += w.change.get();
            w.prelim.set(w.prelim.get() + shift);
            w.mode.set(w.mode.get() + shift);
            shift += w.shift.get() + change;
        }
    }

    /// `firstWalk(TreeNode v, TreeNode leftSibling)`
    fn first_walk(&self, v: &TreeNodeRef, left_sibling: Option<&TreeNodeRef>) {
        let vn = v.tree_node();
        if vn.is_leaf() {
            if let Some(ls) = left_sibling {
                vn.prelim.set(ls.tree_node().prelim.get() + self.get_distance(v, ls));
            }
        } else {
            let children = vn.children_vec();
            let mut default_ancestor = children[0].clone();
            let mut previous_child: Option<TreeNodeRef> = None;
            for w in children.iter() {
                self.first_walk(w, previous_child.as_ref());
                default_ancestor = self.apportion(w, default_ancestor, previous_child.as_ref(), v);
                previous_child = Some(w.clone());
            }
            Self::execute_shifts(v);
            let midpoint = (children[0].tree_node().prelim.get() + children[children.len() - 1].tree_node().prelim.get()) / 2.0;
            if let Some(ls) = left_sibling {
                vn.prelim.set(ls.tree_node().prelim.get() + self.get_distance(v, ls));
                vn.mode.set(vn.prelim.get() - midpoint);
            } else {
                vn.prelim.set(midpoint);
            }
        }
    }

    /// `secondWalk(TreeNode v, float m, int level, float levelStart)`
    fn second_walk(&mut self, v: &TreeNodeRef, m: f32, level: i32, level_start: f32) {
        let level_change_sign = self.get_level_change_sign() as f32;
        let level_change_on_y_axis = self.is_level_change_in_y_axis();
        let level_size = self.get_size_of_level(level);

        let vn = v.tree_node();
        let mut x = vn.prelim.get() + m;

        let mut y = if self.alignment == TreeAlignment::center {
            level_start + level_change_sign * (level_size / 2.0)
        } else if self.alignment == TreeAlignment::towardsRoot {
            level_start + level_change_sign * (self.get_node_thickness(v) / 2.0)
        } else {
            level_start + level_size - level_change_sign * (self.get_node_thickness(v) / 2.0)
        };

        if !level_change_on_y_axis {
            std::mem::swap(&mut x, &mut y);
        }

        vn.x.set(x);
        vn.y.set(y);
        self.update_bounds(v, x, y);

        if !vn.is_leaf() {
            let next_level_start = level_start + (level_size + self.gap_between_levels) * level_change_sign;
            for w in vn.children_vec() {
                self.second_walk(&w, m + vn.mode.get(), level + 1, next_level_start);
            }
        }
    }
}
