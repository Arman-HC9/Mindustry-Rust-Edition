// port of: Mindustry-160.8/core/src/mindustry/ui/layout/TreeLayout.java

//! Port notes: `TreeNode<T extends TreeNode>` is a struct embedded in the user's node type, which implements
//! [`TreeNodeT`]; the graph links (`children`, `parent`, `thread`, `ancestor`) are shared handles (`parent`, `thread` and
//! `ancestor` are weak, they only point back into the tree). `children == null` is `None`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// A node of any class that embeds a [`TreeNode`].
pub trait TreeNodeT {
    fn tree_node(&self) -> &TreeNode;
}

/// `TreeNodeRef`: a shared node.
pub type TreeNodeRef = Rc<dyn TreeNodeT>;

/// `TreeLayout`
pub trait TreeLayout {
    /// `layout(TreeNode root)`
    fn layout(&mut self, root: &TreeNodeRef);
}

/// `TreeLayout.TreeNode`
pub struct TreeNode {
    pub width: Cell<f32>,
    pub height: Cell<f32>,
    pub x: Cell<f32>,
    pub y: Cell<f32>,

    // should be initialized by user
    pub children: RefCell<Option<Vec<TreeNodeRef>>>,
    pub parent: RefCell<Option<Weak<dyn TreeNodeT>>>,

    // internal stuff
    pub mode: Cell<f32>,
    pub prelim: Cell<f32>,
    pub change: Cell<f32>,
    pub shift: Cell<f32>,
    pub cached_width: Cell<f32>,
    pub number: Cell<i32>,
    pub leaves: Cell<i32>,
    pub thread: RefCell<Option<Weak<dyn TreeNodeT>>>,
    pub ancestor: RefCell<Option<Weak<dyn TreeNodeT>>>,
}

impl Default for TreeNode {
    fn default() -> Self {
        Self::new()
    }
}

impl TreeNode {
    pub fn new() -> TreeNode {
        TreeNode {
            width: Cell::new(0.0),
            height: Cell::new(0.0),
            x: Cell::new(0.0),
            y: Cell::new(0.0),
            children: RefCell::new(None),
            parent: RefCell::new(None),
            mode: Cell::new(0.0),
            prelim: Cell::new(0.0),
            change: Cell::new(0.0),
            shift: Cell::new(0.0),
            cached_width: Cell::new(-1.0),
            number: Cell::new(-1),
            leaves: Cell::new(0),
            thread: RefCell::new(None),
            ancestor: RefCell::new(None),
        }
    }

    /// `isLeaf()`
    pub fn is_leaf(&self) -> bool {
        self.children.borrow().as_ref().is_none_or(|c| c.is_empty())
    }

    /// `calcWidth()`
    pub fn calc_width(&self) -> f32 {
        let children = self.children.borrow();
        let Some(children) = children.as_ref() else { return self.width.get() };
        if self.cached_width.get() > 0.0 {
            return self.cached_width.get();
        }

        let mut c_width = 0.0;
        for node in children.iter() {
            c_width += node.tree_node().calc_width();
        }
        let w = self.width.get().max(c_width);
        self.cached_width.set(w);
        w
    }

    /// The children (empty when `null`).
    pub fn children_vec(&self) -> Vec<TreeNodeRef> {
        self.children.borrow().clone().unwrap_or_default()
    }
}

/// The identity of two nodes.
pub fn same_node(a: &TreeNodeRef, b: &TreeNodeRef) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}

/// The strong handle of an optional weak link.
pub fn upgrade(link: &RefCell<Option<Weak<dyn TreeNodeT>>>) -> Option<TreeNodeRef> {
    link.borrow().as_ref().and_then(|w| w.upgrade())
}
