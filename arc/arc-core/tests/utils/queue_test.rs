// port of: Arc-160.8/arc-core/test/utils/QueueTest.java
use arc_core::rt::java::JavaHash;
use arc_core::rt::throwable::try_catch;
use arc_core::struct_::queue::Queue;

/// `Queue.QueueIterator` (next / remove), as the Java test drives it.
struct Iter {
    index: i32,
}

impl Iter {
    fn new() -> Self {
        Iter { index: 0 }
    }

    fn has_next(&self, q: &Queue<i32>) -> bool {
        self.index < q.size()
    }

    fn next(&mut self, q: &Queue<i32>) -> i32 {
        if self.index >= q.size() {
            panic!("NoSuchElementException: {}", self.index);
        }
        let v = *q.get(self.index);
        self.index += 1;
        v
    }

    fn remove(&mut self, q: &mut Queue<i32>) {
        self.index -= 1;
        q.remove_index(self.index);
    }
}

fn assert_values(q: &Queue<i32>, values: &[i32]) {
    for (i, v) in values.iter().enumerate() {
        assert_eq!(*v, *q.get(i as i32));
    }
}

#[test]
fn resizable_queue_test() {
    let mut q: Queue<i32> = Queue::with_capacity(8);

    assert_eq!(0, q.size(), "New queue is not empty!");

    for i in 0..100 {
        for j in 0..i {
            q.add_last(j);
            let peeked = *q.last();
            assert_eq!(peeked, j, "peekLast shows {peeked}, should be {j} ({i})");
            let size = q.size();
            assert_eq!(size, j + 1, "Size should be {} but is {size} ({i})", j + 1);
        }

        if i != 0 {
            let peek = *q.first();
            assert_eq!(0, peek, "First thing is not zero but {peek} ({i})");
        }

        for j in 0..i {
            let pop = q.remove_first();
            assert_eq!(pop, j, "Popped should be {j} but is {pop} ({i})");

            let size = q.size();
            assert_eq!(size, i - 1 - j, "Size should be {} but is {size} ({i})", i - 1 - j);
        }

        assert_eq!(0, q.size(), "Not empty after cycle {i}");
    }

    for _ in 0..56 {
        q.add_last(42);
    }
    q.clear();
    assert_eq!(0, q.size(), "Clear did not clear properly");
}

/// Same as resizableQueueTest, but in reverse
#[test]
fn resizable_deque_test() {
    let mut q: Queue<i32> = Queue::with_capacity(8);

    assert_eq!(0, q.size(), "New deque is not empty!");

    for i in 0..100 {
        for j in 0..i {
            q.add_first(j);
            let peeked = *q.first();
            assert_eq!(peeked, j, "peek shows {peeked}, should be {j} ({i})");
            let size = q.size();
            assert_eq!(size, j + 1, "Size should be {} but is {size} ({i})", j + 1);
        }

        if i != 0 {
            let peek = *q.last();
            assert_eq!(0, peek, "Last thing is not zero but {peek} ({i})");
        }

        for j in 0..i {
            let pop = q.remove_last();
            assert_eq!(pop, j, "Popped should be {j} but is {pop} ({i})");

            let size = q.size();
            assert_eq!(size, i - 1 - j, "Size should be {} but is {size} ({i})", i - 1 - j);
        }

        assert_eq!(0, q.size(), "Not empty after cycle {i}");
    }

    for _ in 0..56 {
        q.add_first(42);
    }
    q.clear();
    assert_eq!(0, q.size(), "Clear did not clear properly");
}

#[test]
fn get_test() {
    let mut q: Queue<i32> = Queue::with_capacity(7);
    for i in 0..5 {
        for j in 0..4 {
            q.add_last(j);
        }
        assert_eq!(q.get(0), q.first(), "get(0) is not equal to peek ({i})");
        assert_eq!(q.get(q.size() - 1), q.last(), "get(size-1) is not equal to peekLast ({i})");
        for j in 0..4 {
            assert_eq!(*q.get(j), j);
        }
        for _ in 0..4 - 1 {
            q.remove_first();
            assert_eq!(q.get(0), q.first(), "get(0) is not equal to peek ({i})");
        }
        q.remove_first();
        assert_eq!(q.size(), 0); // Failing this means broken test
        let r = try_catch(|| {
            q.get(0);
        });
        let e = r.expect_err("get() on empty queue did not throw");
        assert_eq!(e.class_name, "java.lang.IndexOutOfBoundsException");
    }
}

#[test]
fn remove_test() {
    let mut q: Queue<i32> = Queue::new();

    // Test head < tail.
    for j in 0..=6 {
        q.add_last(j);
    }
    assert_values(&q, &[0, 1, 2, 3, 4, 5, 6]);
    q.remove_index(0);
    assert_values(&q, &[1, 2, 3, 4, 5, 6]);
    q.remove_index(1);
    assert_values(&q, &[1, 3, 4, 5, 6]);
    q.remove_index(4);
    assert_values(&q, &[1, 3, 4, 5]);
    q.remove_index(2);
    assert_values(&q, &[1, 3, 5]);

    // Test head >= tail and index >= head.
    q.clear();
    for j in (0..=2).rev() {
        q.add_first(j);
    }
    for j in 3..=6 {
        q.add_last(j);
    }
    assert_values(&q, &[0, 1, 2, 3, 4, 5, 6]);
    q.remove_index(1);
    assert_values(&q, &[0, 2, 3, 4, 5, 6]);
    q.remove_index(0);
    assert_values(&q, &[2, 3, 4, 5, 6]);

    // Test head >= tail and index < tail.
    q.clear();
    for j in (0..=2).rev() {
        q.add_first(j);
    }
    for j in 3..=6 {
        q.add_last(j);
    }
    assert_values(&q, &[0, 1, 2, 3, 4, 5, 6]);
    q.remove_index(5);
    assert_values(&q, &[0, 1, 2, 3, 4, 6]);
    q.remove_index(5);
    assert_values(&q, &[0, 1, 2, 3, 4]);
}

#[test]
fn index_of_test() {
    let mut q: Queue<i32> = Queue::new();

    // Test head < tail.
    for j in 0..=6 {
        q.add_last(j);
    }
    for j in 0..=6 {
        assert_eq!(q.index_of(&j), j);
    }

    // Test head >= tail.
    q.clear();
    for j in (0..=2).rev() {
        q.add_first(j);
    }
    for j in 3..=6 {
        q.add_last(j);
    }
    for j in 0..=6 {
        assert_eq!(q.index_of(&j), j);
    }
}

fn iterate_and_remove(q: &mut Queue<i32>) {
    let mut iter = Iter::new();
    for j in 0..=6 {
        assert_eq!(iter.next(q), j);
    }
    let mut iter = Iter::new();
    iter.next(q);
    iter.remove(q);
    assert_values(q, &[1, 2, 3, 4, 5, 6]);
    iter.next(q);
    iter.remove(q);
    assert_values(q, &[2, 3, 4, 5, 6]);
    iter.next(q);
    iter.next(q);
    iter.remove(q);
    assert_values(q, &[2, 4, 5, 6]);
    iter.next(q);
    iter.next(q);
    iter.next(q);
    iter.remove(q);
    assert_values(q, &[2, 4, 5]);
}

#[test]
fn iterator_test() {
    let mut q: Queue<i32> = Queue::new();

    // Test head < tail.
    for j in 0..=6 {
        q.add_last(j);
    }
    iterate_and_remove(&mut q);

    // Test head >= tail.
    q.clear();
    for j in (0..=2).rev() {
        q.add_first(j);
    }
    for j in 3..=6 {
        q.add_last(j);
    }
    iterate_and_remove(&mut q);
}

#[test]
fn iterator_remove_edge_case_test() {
    //See #4300
    let mut queue: Queue<i32> = Queue::new();

    //Simulate normal usage
    for i in 0..100 {
        queue.add_last(i);
        if i > 50 {
            queue.remove_first();
        }
    }

    let mut it = Iter::new();
    while it.has_next(&queue) {
        it.next(&queue);
        it.remove(&mut queue);
    }

    queue.add_last(1337);

    let i = *queue.first();
    assert_eq!(1337, i);
}

#[test]
fn to_string_test() {
    let mut q: Queue<i32> = Queue::with_capacity(1);
    assert_eq!("[]", q.to_string());
    q.add_last(4);
    assert_eq!("[4]", q.to_string());
    q.add_last(5);
    q.add_last(6);
    q.add_last(7);
    assert_eq!("[4, 5, 6, 7]", q.to_string());
}

fn assert_equals_and_hash(q1: &Queue<i32>, q2: &Queue<i32>) {
    assert!(q1 == q2);
    assert_eq!(q1.java_hash(), q2.java_hash(), "Hash codes are not equal");
}

#[test]
fn hash_equals_test() {
    let mut q1: Queue<i32> = Queue::new();
    let mut q2: Queue<i32> = Queue::new();

    assert_equals_and_hash(&q1, &q2);
    q1.add_first(1);
    assert!(q1 != q2);
    q2.add_first(1);
    assert_equals_and_hash(&q1, &q2);

    q1.clear();
    q1.add_last(1);
    q1.add_last(2);
    q2.add_last(2);
    assert_equals_and_hash(&q1, &q2);

    for i in 0..100 {
        q1.add_last(i);
        q1.add_last(i);
        q1.remove_first();

        assert!(q1 != q2);

        q2.add_last(i);
        q2.add_last(i);
        q2.remove_first();

        assert_equals_and_hash(&q1, &q2);
    }
}
