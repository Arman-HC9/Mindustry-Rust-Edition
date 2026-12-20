//! `java.util.HashMap` with the JDK's iteration order: power-of-two table (16 initially, load factor 0.75), spread hash
//! `h ^ (h >>> 16)`, chained buckets in insertion order, order-preserving lo/hi split on resize, `clear()` keeping the
//! table size. Used where Java serializes a `HashMap` in iteration order (e.g. `Settings`).
//!
//! Limitation: bins are never treeified. The JDK turns a bucket into a red-black tree once it holds 9 entries and the
//! table has at least 64 buckets, which changes the order inside that one bucket; with `String.hashCode` keys this
//! needs 9 keys colliding on the same bucket (with a load factor ≤ 0.75, practically never).

use crate::rt::java::JavaHash;

const DEFAULT_INITIAL_CAPACITY: usize = 16;
const LOAD_FACTOR: f32 = 0.75;
const MAXIMUM_CAPACITY: usize = 1 << 30;

struct Node<K, V> {
    hash: i32,
    key: K,
    value: V,
    next: Option<usize>,
}

pub struct JHashMap<K, V> {
    table: Vec<Option<usize>>,
    nodes: Vec<Option<Node<K, V>>>,
    free: Vec<usize>,
    size: usize,
    threshold: usize,
}

impl<K: JavaHash + Eq, V> Default for JHashMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

/// `HashMap.hash(key)`
fn spread(h: i32) -> i32 {
    h ^ ((h as u32) >> 16) as i32
}

impl<K: JavaHash + Eq, V> JHashMap<K, V> {
    /// `new HashMap<>()`
    pub fn new() -> Self {
        JHashMap { table: Vec::new(), nodes: Vec::new(), free: Vec::new(), size: 0, threshold: 0 }
    }

    /// `size()`
    pub fn size(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    fn node(&self, i: usize) -> &Node<K, V> {
        self.nodes[i].as_ref().unwrap()
    }

    fn node_mut(&mut self, i: usize) -> &mut Node<K, V> {
        self.nodes[i].as_mut().unwrap()
    }

    fn find(&self, key: &K) -> Option<usize> {
        if self.table.is_empty() {
            return None;
        }
        let hash = spread(key.java_hash());
        let mut e = self.table[(hash as u32 as usize) & (self.table.len() - 1)];
        while let Some(i) = e {
            let n = self.node(i);
            if n.hash == hash && n.key == *key {
                return Some(i);
            }
            e = n.next;
        }
        None
    }

    /// `get(key)`
    pub fn get(&self, key: &K) -> Option<&V> {
        self.find(key).map(|i| &self.node(i).value)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.find(key).map(|i| &mut self.node_mut(i).value)
    }

    /// `containsKey(key)`
    pub fn contains_key(&self, key: &K) -> bool {
        self.find(key).is_some()
    }

    fn alloc(&mut self, node: Node<K, V>) -> usize {
        match self.free.pop() {
            Some(i) => {
                self.nodes[i] = Some(node);
                i
            }
            None => {
                self.nodes.push(Some(node));
                self.nodes.len() - 1
            }
        }
    }

    /// `put(key, value)`: returns the previous value.
    pub fn put(&mut self, key: K, value: V) -> Option<V> {
        if self.table.is_empty() {
            self.resize();
        }
        let hash = spread(key.java_hash());
        let n = self.table.len();
        let idx = (hash as u32 as usize) & (n - 1);
        match self.table[idx] {
            None => {
                let i = self.alloc(Node { hash, key, value, next: None });
                self.table[idx] = Some(i);
            }
            Some(mut p) => loop {
                {
                    let node = self.node(p);
                    if node.hash == hash && node.key == key {
                        return Some(std::mem::replace(&mut self.node_mut(p).value, value));
                    }
                }
                match self.node(p).next {
                    Some(next) => p = next,
                    None => {
                        let i = self.alloc(Node { hash, key, value, next: None });
                        self.node_mut(p).next = Some(i);
                        break;
                    }
                }
            },
        }
        self.size += 1;
        if self.size > self.threshold {
            self.resize();
        }
        None
    }

    fn resize(&mut self) {
        let old_cap = self.table.len();
        let old_thr = self.threshold;
        let (new_cap, new_thr);
        if old_cap > 0 {
            if old_cap >= MAXIMUM_CAPACITY {
                self.threshold = i32::MAX as usize;
                return;
            }
            new_cap = old_cap << 1;
            new_thr = if new_cap < MAXIMUM_CAPACITY && old_cap >= DEFAULT_INITIAL_CAPACITY { old_thr << 1 } else { (new_cap as f32 * LOAD_FACTOR) as usize };
        } else {
            new_cap = DEFAULT_INITIAL_CAPACITY;
            new_thr = (DEFAULT_INITIAL_CAPACITY as f32 * LOAD_FACTOR) as usize;
        }
        self.threshold = new_thr;
        let old = std::mem::replace(&mut self.table, vec![None; new_cap]);
        for (j, head) in old.into_iter().enumerate() {
            let Some(head) = head else { continue };
            if self.node(head).next.is_none() {
                let h = self.node(head).hash as u32 as usize;
                self.table[h & (new_cap - 1)] = Some(head);
                continue;
            }
            let (mut lo_head, mut lo_tail, mut hi_head, mut hi_tail): (Option<usize>, Option<usize>, Option<usize>, Option<usize>) = (None, None, None, None);
            let mut e = Some(head);
            while let Some(i) = e {
                let next = self.node(i).next;
                if (self.node(i).hash as u32 as usize) & old_cap == 0 {
                    match lo_tail {
                        None => lo_head = Some(i),
                        Some(t) => self.node_mut(t).next = Some(i),
                    }
                    lo_tail = Some(i);
                } else {
                    match hi_tail {
                        None => hi_head = Some(i),
                        Some(t) => self.node_mut(t).next = Some(i),
                    }
                    hi_tail = Some(i);
                }
                e = next;
            }
            if let Some(t) = lo_tail {
                self.node_mut(t).next = None;
                self.table[j] = lo_head;
            }
            if let Some(t) = hi_tail {
                self.node_mut(t).next = None;
                self.table[j + old_cap] = hi_head;
            }
        }
    }

    /// `remove(key)`: returns the removed value.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        if self.table.is_empty() {
            return None;
        }
        let hash = spread(key.java_hash());
        let idx = (hash as u32 as usize) & (self.table.len() - 1);
        let mut prev: Option<usize> = None;
        let mut e = self.table[idx];
        while let Some(i) = e {
            let (matches, next) = {
                let n = self.node(i);
                (n.hash == hash && n.key == *key, n.next)
            };
            if matches {
                match prev {
                    None => self.table[idx] = next,
                    Some(p) => self.node_mut(p).next = next,
                }
                self.size -= 1;
                let node = self.nodes[i].take().unwrap();
                self.free.push(i);
                return Some(node.value);
            }
            prev = Some(i);
            e = next;
        }
        None
    }

    /// `clear()`: the table keeps its size, like Java.
    pub fn clear(&mut self) {
        if self.size > 0 || !self.nodes.is_empty() {
            for slot in self.table.iter_mut() {
                *slot = None;
            }
            self.nodes.clear();
            self.free.clear();
            self.size = 0;
        }
    }

    /// `entrySet()` iteration order.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        let mut bucket = 0usize;
        let mut cur: Option<usize> = None;
        std::iter::from_fn(move || {
            loop {
                if let Some(i) = cur {
                    let n = self.node(i);
                    cur = n.next;
                    return Some((&n.key, &n.value));
                }
                if bucket >= self.table.len() {
                    return None;
                }
                cur = self.table[bucket];
                bucket += 1;
            }
        })
    }

    /// `keySet()` iteration order.
    pub fn keys(&self) -> impl Iterator<Item = &K> {
        self.iter().map(|(k, _)| k)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order() {
        let mut m: JHashMap<String, i32> = JHashMap::new();
        for (i, k) in ["b", "a", "zz", "Aa", "BB", "c"].iter().enumerate() {
            m.put(k.to_string(), i as i32);
        }
        // "zz" (3904), "Aa" and "BB" (2112) share bucket 0: insertion order inside the bucket
        let keys: Vec<&str> = m.keys().map(|s| s.as_str()).collect();
        assert_eq!(keys, ["zz", "Aa", "BB", "a", "b", "c"]);
        assert_eq!(m.remove(&"Aa".to_string()), Some(3));
        assert_eq!(m.get(&"BB".to_string()), Some(&4));
        assert_eq!(m.size(), 5);
    }
}
