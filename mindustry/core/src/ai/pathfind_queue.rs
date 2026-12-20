// port of: Mindustry-160.8/core/src/mindustry/ai/PathfindQueue.java

const CAPACITY_RATIO_LOW: f64 = 1.5;
const CAPACITY_RATIO_HI: f64 = 2.0;

/// A priority queue.
#[derive(Clone, Debug)]
pub struct PathfindQueue {
    /// Priority queue represented as a balanced binary heap: the two children of queue[n] are queue[2*n+1] and
    /// queue[2*(n+1)]. The priority queue is ordered by the elements' natural ordering: For each node n in the heap and
    /// each descendant d of n, n <= d. The element with the lowest value is in queue[0], assuming the queue is nonempty.
    pub queue: Vec<i32>,
    /// Weights of each object in the queue.
    pub weights: Vec<f32>,
    /// The number of elements in the priority queue.
    pub size: i32,
}

impl Default for PathfindQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl PathfindQueue {
    /// `PathfindQueue()`
    pub fn new() -> PathfindQueue {
        Self::with_capacity(12)
    }

    /// `PathfindQueue(int initialCapacity)`
    pub fn with_capacity(initial_capacity: i32) -> PathfindQueue {
        if initial_capacity < 0 {
            panic!("NegativeArraySizeException: {initial_capacity}");
        }
        PathfindQueue { queue: vec![0; initial_capacity as usize], weights: vec![0.0; initial_capacity as usize], size: 0 }
    }

    /// `empty()`
    pub fn empty(&self) -> bool {
        self.size == 0
    }

    /// Inserts the specified element into this priority queue.
    /// @return true if the element was added to this queue, else false
    /// `add(int e, float weight)`
    pub fn add(&mut self, e: i32, weight: f32) -> bool {
        let i = self.size;
        if i as usize >= self.queue.len() {
            self.grow_to_size(i + 1);
        }
        self.size = i + 1;
        if i == 0 {
            self.queue[0] = e;
            self.weights[0] = weight;
        } else {
            self.sift_up(i, e, weight);
        }
        true
    }

    /// Retrieves, but does not remove, the head of this queue. If this queue is empty, `0` is returned.
    /// `peek()`
    pub fn peek(&self) -> i32 {
        if self.size == 0 { 0 } else { self.queue[0] }
    }

    /// Removes all of the elements from this priority queue. The queue will be empty after this call returns.
    /// `clear()`
    pub fn clear(&mut self) {
        self.size = 0;
    }

    /// Retrieves and removes the head of this queue, or returns `0` if this queue is empty.
    /// `poll()`
    pub fn poll(&mut self) -> i32 {
        if self.size == 0 {
            return 0;
        }
        self.size -= 1;
        let s = self.size;
        let result = self.queue[0];
        let x = self.queue[s as usize];
        if s != 0 {
            let w = self.weights[s as usize];
            self.sift_down(0, x, w);
        }
        result
    }

    /// Inserts item x at position k, maintaining heap invariant by promoting x up the tree until it is greater than or
    /// equal to its parent, or is the root.
    /// `siftUp(int k, int x, float weight)`
    fn sift_up(&mut self, mut k: i32, x: i32, weight: f32) {
        while k > 0 {
            let parent = ((k - 1) as u32 >> 1) as i32;
            let e = self.queue[parent as usize];
            if weight >= self.weights[parent as usize] {
                break;
            }
            self.queue[k as usize] = e;
            self.weights[k as usize] = self.weights[parent as usize];
            k = parent;
        }
        self.queue[k as usize] = x;
        self.weights[k as usize] = weight;
    }

    /// Inserts item x at position k, maintaining heap invariant by demoting x down the tree repeatedly until it is less
    /// than or equal to its children or is a leaf.
    /// `siftDown(int k, int x, float weight)`
    fn sift_down(&mut self, mut k: i32, x: i32, weight: f32) {
        // loop while a non-leaf
        let half = (self.size as u32 >> 1) as i32;
        while k < half {
            // assume left child is least
            let mut child = (k << 1) + 1;
            let mut c = self.queue[child as usize];
            let right = child + 1;
            if right < self.size && self.weights[child as usize] > self.weights[right as usize] {
                child = right;
                c = self.queue[child as usize];
            }
            if weight <= self.weights[child as usize] {
                break;
            }
            self.queue[k as usize] = c;
            self.weights[k as usize] = self.weights[child as usize];
            k = child;
        }
        self.queue[k as usize] = x;
        self.weights[k as usize] = weight;
    }

    /// Increases the capacity of the array.
    /// `growToSize(int minCapacity)`
    fn grow_to_size(&mut self, min_capacity: i32) {
        if min_capacity < 0 {
            // overflow
            panic!("ArcRuntimeException: Capacity upper limit exceeded.");
        }
        let old_capacity = self.queue.len() as i32;
        // Double size if small; else grow by 50%
        let mut new_capacity = if old_capacity < 64 {
            arc_core::rt::java::d2i((old_capacity + 1) as f64 * CAPACITY_RATIO_HI)
        } else {
            arc_core::rt::java::d2i(old_capacity as f64 * CAPACITY_RATIO_LOW)
        };
        if new_capacity < 0 {
            // overflow
            new_capacity = i32::MAX;
        }
        if new_capacity < min_capacity {
            new_capacity = min_capacity;
        }
        self.queue.resize(new_capacity as usize, 0);
        self.weights.resize(new_capacity as usize, 0.0);
    }
}
