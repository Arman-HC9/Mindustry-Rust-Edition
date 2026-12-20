// port of: Arc-160.8/arc-core/src/arc/struct/BinaryHeap.java

//! A binary heap that stores nodes which each have a float value and are sorted either lowest
//! first or highest first. Nodes know their index in the heap (`Node::index`), so they can be
//! removed or have their value changed in O(log n). Nodes are shared as `Rc<T>`; their value and
//! index live in `Cell`s, like the mutable Java fields.

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use crate::rt::java::{JavaHash, float_to_int_bits, float_to_string};

/// `BinaryHeap.Node`: the heap-managed part of an element.
#[derive(Debug, Default)]
pub struct Node {
    value: Cell<f32>,
    index: Cell<i32>,
}

impl Node {
    pub fn new(value: f32) -> Self {
        Node { value: Cell::new(value), index: Cell::new(0) }
    }

    pub fn get_value(&self) -> f32 {
        self.value.get()
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&float_to_string(self.value.get()))
    }
}

/// Elements stored in a `BinaryHeap` expose their `Node` (Java: subclasses of `Node`).
pub trait HeapNode {
    fn node(&self) -> &Node;
}

impl HeapNode for Node {
    fn node(&self) -> &Node {
        self
    }
}

pub struct BinaryHeap<T: HeapNode> {
    is_max_heap: bool,
    pub size: i32,
    nodes: Vec<Option<Rc<T>>>,
}

impl<T: HeapNode> Default for BinaryHeap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: HeapNode> BinaryHeap<T> {
    pub fn new() -> Self {
        Self::with_capacity(16, false)
    }

    pub fn with_capacity(capacity: i32, is_max_heap: bool) -> Self {
        let mut nodes = Vec::new();
        nodes.resize_with(capacity as usize, || None);
        BinaryHeap { is_max_heap, size: 0, nodes }
    }

    #[inline]
    fn val(&self, i: i32) -> f32 {
        self.nodes[i as usize].as_ref().unwrap().node().value.get()
    }

    /// Adds the node to the heap using its current value. The node should not already be in the heap.
    pub fn add(&mut self, node: Rc<T>) -> Rc<T> {
        if self.size as usize == self.nodes.len() {
            let new_len = (self.size << 1) as usize;
            self.nodes.resize_with(new_len, || None);
        }
        node.node().index.set(self.size);
        self.nodes[self.size as usize] = Some(node.clone());
        let s = self.size;
        self.size += 1;
        self.up(s);
        node
    }

    /// Sets the node's value and adds it to the heap.
    pub fn add_value(&mut self, node: Rc<T>, value: f32) -> Rc<T> {
        node.node().value.set(value);
        self.add(node)
    }

    /// Returns true if the heap contains the specified node (compares by pointer).
    /// Like Java, this scans the whole backing array and panics on a null slot (non-identity mode).
    pub fn contains(&self, node: &Rc<T>, _identity: bool) -> bool {
        self.nodes.iter().any(|n| n.as_ref().is_some_and(|n| Rc::ptr_eq(n, node)))
    }

    /// Returns the first item in the heap (lowest value, or highest for a max heap). Panics if empty.
    pub fn peek(&self) -> Rc<T> {
        if self.size == 0 {
            panic!("IllegalStateException: The heap is empty.");
        }
        self.nodes[0].clone().unwrap()
    }

    /// Removes the first item in the heap and returns it.
    pub fn pop(&mut self) -> Rc<T> {
        self.remove_index(0)
    }

    /// `remove(T node)`
    pub fn remove(&mut self, node: &Rc<T>) -> Rc<T> {
        self.remove_index(node.node().index.get())
    }

    fn remove_index(&mut self, index: i32) -> Rc<T> {
        let removed = self.nodes[index as usize].take();
        self.size -= 1;
        self.nodes[index as usize] = self.nodes[self.size as usize].take();
        if self.size > 0 && index < self.size {
            self.down(index);
        }
        removed.unwrap()
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn clear(&mut self) {
        for i in 0..self.size as usize {
            self.nodes[i] = None;
        }
        self.size = 0;
    }

    /// Changes the value of the node, which should already be in the heap.
    pub fn set_value(&mut self, node: &Rc<T>, value: f32) {
        let old_value = node.node().value.get();
        node.node().value.set(value);
        if (value < old_value) ^ self.is_max_heap {
            self.up(node.node().index.get());
        } else {
            self.down(node.node().index.get());
        }
    }

    fn up(&mut self, mut index: i32) {
        let node = self.nodes[index as usize].take().unwrap();
        let value = node.node().value.get();
        while index > 0 {
            let parent_index = (index - 1) >> 1;
            let parent_value = self.val(parent_index);
            if (value < parent_value) ^ self.is_max_heap {
                let parent = self.nodes[parent_index as usize].take().unwrap();
                parent.node().index.set(index);
                self.nodes[index as usize] = Some(parent);
                index = parent_index;
            } else {
                break;
            }
        }
        node.node().index.set(index);
        self.nodes[index as usize] = Some(node);
    }

    fn down(&mut self, mut index: i32) {
        let size = self.size;
        let node = self.nodes[index as usize].take().unwrap();
        let value = node.node().value.get();
        loop {
            let left_index = 1 + (index << 1);
            if left_index >= size {
                break;
            }
            let right_index = left_index + 1;
            let left_value = self.val(left_index);
            let right_value = if right_index >= size {
                if self.is_max_heap { f32::from_bits(1) } else { f32::MAX }
            } else {
                self.val(right_index)
            };
            let (child_index, child_value) =
                if (left_value < right_value) ^ self.is_max_heap { (left_index, left_value) } else { (right_index, right_value) };
            if child_value == value || ((child_value > value) ^ self.is_max_heap) {
                break;
            }
            let child = self.nodes[child_index as usize].take().unwrap();
            child.node().index.set(index);
            self.nodes[index as usize] = Some(child);
            index = child_index;
        }
        node.node().index.set(index);
        self.nodes[index as usize] = Some(node);
    }
}

impl<T: HeapNode> PartialEq for BinaryHeap<T> {
    /// Java `equals`: same size and same values in array order.
    fn eq(&self, other: &Self) -> bool {
        other.size == self.size && (0..self.size).all(|i| other.val(i) == self.val(i))
    }
}

impl<T: HeapNode> JavaHash for BinaryHeap<T> {
    fn java_hash(&self) -> i32 {
        let mut h: i32 = 1;
        for i in 0..self.size {
            h = h.wrapping_mul(31).wrapping_add(float_to_int_bits(self.val(i)));
        }
        h
    }
}

impl<T: HeapNode> fmt::Display for BinaryHeap<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let parts: Vec<String> = (0..self.size).map(|i| float_to_string(self.val(i))).collect();
        write!(f, "[{}]", parts.join(", "))
    }
}
