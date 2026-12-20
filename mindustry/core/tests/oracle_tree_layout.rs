//! Oracle for the tree layouts (golden: oracle/golden/TreeLayoutOracle.txt).
use std::collections::VecDeque;
use std::rc::Rc;

use arc_core::math::rand::Rand;
use arc_core::rt::java::float_to_string as f;
use mindustry::ui::layout::branch_tree_layout::{BranchTreeLayout, TreeAlignment, TreeLocation};
use mindustry::ui::layout::radial_tree_layout::RadialTreeLayout;
use mindustry::ui::layout::row_tree_layout::RowTreeLayout;
use mindustry::ui::layout::tree_layout::{TreeLayout, TreeNode, TreeNodeRef, TreeNodeT};

const GOLDEN: &str = include_str!("../../../oracle/golden/TreeLayoutOracle.txt");

struct N {
    node: TreeNode,
    id: i32,
}

impl TreeNodeT for N {
    fn tree_node(&self) -> &TreeNode {
        &self.node
    }
}

fn build(rand: &mut Rand, depth: i32, counter: &mut i32, parent: Option<&TreeNodeRef>) -> TreeNodeRef {
    let n = Rc::new(N { node: TreeNode::new(), id: *counter });
    *counter += 1;
    let nr: TreeNodeRef = n.clone();
    if let Some(p) = parent {
        *n.node.parent.borrow_mut() = Some(Rc::downgrade(p));
    }
    n.node.width.set(20.0 + rand.random_int_range(0, 4) as f32 * 8.0);
    n.node.height.set(30.0);
    let kids = if depth >= 4 { 0 } else if depth == 0 { 3 } else { rand.random_int_range(0, 3) };
    let mut children = Vec::new();
    for _ in 0..kids {
        children.push(build(rand, depth + 1, counter, Some(&nr)));
    }
    *n.node.children.borrow_mut() = Some(children);
    nr
}

fn dump(name: &str, root: &TreeNodeRef, out: &mut Vec<String>) {
    let mut s = format!("{name}:");
    let mut q: VecDeque<TreeNodeRef> = VecDeque::new();
    q.push_back(root.clone());
    while let Some(n) = q.pop_front() {
        let nn = n.tree_node();
        let id = unsafe { (*(Rc::as_ptr(&n) as *const N)).id };
        s += &format!(" {}({},{})", id, f(nn.x.get()), f(nn.y.get()));
        for c in nn.children_vec() {
            q.push_back(c);
        }
    }
    out.push(s);
}

#[test]
fn oracle_tree_layout() {
    let mut out = Vec::new();
    for seed in 1..=3 {
        for loc in [TreeLocation::top, TreeLocation::left, TreeLocation::bottom, TreeLocation::right] {
            for al in [TreeAlignment::center, TreeAlignment::towardsRoot, TreeAlignment::awayFromRoot] {
                let root = build(&mut Rand::with_seed(seed), 0, &mut 0, None);
                let mut layout = BranchTreeLayout::new();
                layout.root_location = loc;
                layout.alignment = al;
                layout.gap_between_levels = 12.0;
                layout.gap_between_nodes = 7.0;
                layout.layout(&root);
                let b = layout.get_bounds();
                dump(&format!("branch s{} {} {} b={},{},{},{}", seed, loc.name(), al.name(), f(b.x), f(b.y), f(b.width), f(b.height)), &root, &mut out);
            }
        }
        let root = build(&mut Rand::with_seed(seed), 0, &mut 0, None);
        RowTreeLayout.layout(&root);
        dump(&format!("row s{seed}"), &root, &mut out);
        let root = build(&mut Rand::with_seed(seed), 0, &mut 0, None);
        RadialTreeLayout::default().layout(&root);
        dump(&format!("radial s{seed}"), &root, &mut out);
    }

    let golden: Vec<&str> = GOLDEN.lines().collect();
    assert_eq!(out.len(), golden.len());
    for (i, (a, b)) in out.iter().zip(golden.iter()).enumerate() {
        assert_eq!(a, b, "line {i}");
    }
}
