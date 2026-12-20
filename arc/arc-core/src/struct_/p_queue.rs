// port of: Arc-160.8/arc-core/src/arc/struct/PQueue.java

//! A binary-heap priority queue with a comparator (the smallest element comes first).
//! Same sift and growth logic as Java (and `java.util.PriorityQueue`), so equal elements come out
//! in the same order.

use std::rc::Rc;

use crate::rt::java::Comparator;

pub struct PQueue<E> {
    pub queue: Vec<Option<E>>,
    pub size: i32,
    pub comparator: Comparator<E>,
}

const CAPACITY_RATIO_LOW: f32 = 1.5;
const CAPACITY_RATIO_HI: f32 = 2.0;

impl<E: Ord + 'static> Default for PQueue<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: Ord + 'static> PQueue<E> {
    /// `PQueue()`: capacity 12, natural ordering.
    pub fn new() -> Self {
        Self::with_comparator(12, Rc::new(|a: &E, b: &E| crate::rt::java::int_compare(a, b)))
    }
}

impl<E> PQueue<E> {
    /// `PQueue(int initialCapacity, Comparator<E> comparator)`
    pub fn with_comparator(initial_capacity: i32, comparator: Comparator<E>) -> Self {
        let mut queue = Vec::with_capacity(initial_capacity as usize);
        queue.resize_with(initial_capacity as usize, || None);
        PQueue { queue, size: 0, comparator }
    }

    pub fn empty(&self) -> bool {
        self.size == 0
    }

    pub fn add(&mut self, e: E) -> bool {
        let i = self.size;
        if i as usize >= self.queue.len() {
            self.grow_to_size(i + 1);
        }
        self.size = i + 1;
        if i == 0 {
            self.queue[0] = Some(e);
        } else {
            self.sift_up(i, e);
        }
        true
    }

    pub fn peek(&self) -> Option<&E> {
        if self.size == 0 { None } else { self.queue[0].as_ref() }
    }

    pub fn get(&self, index: i32) -> Option<&E> {
        if index >= self.size { None } else { self.queue[index as usize].as_ref() }
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    pub fn clear(&mut self) {
        for i in 0..self.size as usize {
            self.queue[i] = None;
        }
        self.size = 0;
    }

    /// Removes and returns the head (the smallest element), or None if empty.
    pub fn poll(&mut self) -> Option<E> {
        if self.size == 0 {
            return None;
        }
        self.size -= 1;
        let s = self.size as usize;
        let result = self.queue[0].take();
        let x = self.queue[s].take();
        if s != 0 {
            self.sift_down(0, x.unwrap());
        }
        result
    }

    fn sift_up(&mut self, mut k: i32, x: E) {
        while k > 0 {
            let parent = ((k - 1) as u32 >> 1) as i32;
            if (self.comparator)(&x, self.queue[parent as usize].as_ref().unwrap()) >= 0 {
                break;
            }
            self.queue[k as usize] = self.queue[parent as usize].take();
            k = parent;
        }
        self.queue[k as usize] = Some(x);
    }

    fn sift_down(&mut self, mut k: i32, x: E) {
        let half = (self.size as u32 >> 1) as i32; // loop while a non-leaf
        while k < half {
            let mut child = (k << 1) + 1; // assume left child is least
            let right = child + 1;
            if right < self.size
                && (self.comparator)(self.queue[child as usize].as_ref().unwrap(), self.queue[right as usize].as_ref().unwrap()) > 0
            {
                child = right;
            }
            if (self.comparator)(&x, self.queue[child as usize].as_ref().unwrap()) <= 0 {
                break;
            }
            self.queue[k as usize] = self.queue[child as usize].take();
            k = child;
        }
        self.queue[k as usize] = Some(x);
    }

    fn grow_to_size(&mut self, min_capacity: i32) {
        if min_capacity < 0 {
            panic!("ArcRuntimeException: Capacity upper limit exceeded.");
        }
        let old_capacity = self.queue.len() as i32;
        let mut new_capacity = if old_capacity < 64 {
            ((old_capacity + 1) as f32 * CAPACITY_RATIO_HI) as i32
        } else {
            (old_capacity as f32 * CAPACITY_RATIO_LOW) as i32
        };
        if new_capacity < 0 {
            new_capacity = i32::MAX;
        }
        if new_capacity < min_capacity {
            new_capacity = min_capacity;
        }
        self.queue.resize_with(new_capacity as usize, || None);
    }
}
