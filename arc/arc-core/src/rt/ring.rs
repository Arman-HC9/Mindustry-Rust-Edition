//! Ring buffer shared by `Queue`, `IntQueue` and `LongQueue`, with the Java index arithmetic
//! (`head`, `tail`, backing length, resize copies, `removeIndex` cases) reproduced exactly.
//! Slots hold `T`; `empty` is what Java leaves in a freed slot (null / 0).

#[derive(Clone, Debug)]
pub struct Ring<T: Clone> {
    pub size: i32,
    pub values: Vec<T>,
    pub head: i32,
    pub tail: i32,
    empty: T,
    /// Whether `remove_index`/`clear` reset freed slots to `empty` (object queues) or leave them
    /// (primitive queues). `remove_first`/`remove_last` always reset, as in Java.
    clear_slots: bool,
}

impl<T: Clone> Ring<T> {
    pub fn new(initial_size: i32, empty: T, clear_slots: bool) -> Self {
        Ring { size: 0, values: vec![empty.clone(); initial_size as usize], head: 0, tail: 0, empty, clear_slots }
    }

    #[inline]
    fn len(&self) -> i32 {
        self.values.len() as i32
    }

    pub fn add_last(&mut self, object: T) {
        if self.size == self.len() {
            self.resize(self.len() << 1);
        }
        let t = self.tail as usize;
        self.values[t] = object;
        self.tail += 1;
        if self.tail == self.len() {
            self.tail = 0;
        }
        self.size += 1;
    }

    pub fn add_first(&mut self, object: T) {
        if self.size == self.len() {
            self.resize(self.len() << 1);
        }
        let mut head = self.head - 1;
        if head == -1 {
            head = self.len() - 1;
        }
        self.values[head as usize] = object;
        self.head = head;
        self.size += 1;
    }

    pub fn shrink(&mut self) -> &[T] {
        if self.len() != self.size {
            self.resize(self.size);
        }
        &self.values
    }

    pub fn ensure_capacity(&mut self, additional: i32) {
        let needed = self.size + additional;
        if self.len() < needed {
            self.resize(needed);
        }
    }

    pub fn resize(&mut self, new_size: i32) {
        let mut new_array = vec![self.empty.clone(); new_size as usize];
        let (head, tail) = (self.head as usize, self.tail as usize);
        if head < tail {
            new_array[..tail - head].clone_from_slice(&self.values[head..tail]);
        } else if self.size > 0 {
            let rest = self.values.len() - head;
            new_array[..rest].clone_from_slice(&self.values[head..]);
            new_array[rest..rest + tail].clone_from_slice(&self.values[..tail]);
        }
        self.values = new_array;
        self.head = 0;
        self.tail = self.size;
    }

    pub fn remove_first(&mut self) -> T {
        if self.size == 0 {
            panic!("NoSuchElementException: Queue is empty.");
        }
        let h = self.head as usize;
        let result = std::mem::replace(&mut self.values[h], self.empty.clone());
        self.head += 1;
        if self.head == self.len() {
            self.head = 0;
        }
        self.size -= 1;
        result
    }

    pub fn remove_last(&mut self) -> T {
        if self.size == 0 {
            panic!("NoSuchElementException: Queue is empty.");
        }
        let mut tail = self.tail - 1;
        if tail == -1 {
            tail = self.len() - 1;
        }
        let t = tail as usize;
        let result = std::mem::replace(&mut self.values[t], self.empty.clone());
        self.tail = tail;
        self.size -= 1;
        result
    }

    /// Index (from head) of the first value matching `pred`, or -1.
    pub fn index_of_by(&self, mut pred: impl FnMut(&T) -> bool) -> i32 {
        if self.size == 0 {
            return -1;
        }
        let (head, tail) = (self.head, self.tail);
        if head < tail {
            for i in head..tail {
                if pred(&self.values[i as usize]) {
                    return i - head;
                }
            }
        } else {
            for i in head..self.len() {
                if pred(&self.values[i as usize]) {
                    return i - head;
                }
            }
            for i in 0..tail {
                if pred(&self.values[i as usize]) {
                    return i + self.len() - head;
                }
            }
        }
        -1
    }

    fn check_index(&self, index: i32) {
        if index < 0 {
            panic!("IndexOutOfBoundsException: index can't be < 0: {index}");
        }
        if index >= self.size {
            panic!("IndexOutOfBoundsException: index can't be >= size: {} >= {}", index, self.size);
        }
    }

    /// Java `System.arraycopy(values, src, values, dst, n)` within the backing array.
    fn copy_within(&mut self, src: i32, dst: i32, n: i32) {
        if n <= 0 {
            return;
        }
        let (src, dst, n) = (src as usize, dst as usize, n as usize);
        if src > dst {
            for k in 0..n {
                self.values[dst + k] = self.values[src + k].clone();
            }
        } else {
            for k in (0..n).rev() {
                self.values[dst + k] = self.values[src + k].clone();
            }
        }
    }

    pub fn remove_index(&mut self, index: i32) -> T {
        self.check_index(index);
        let (head, tail) = (self.head, self.tail);
        let mut index = index + head;
        let value;
        if head < tail {
            // index is between head and tail.
            value = self.values[index as usize].clone();
            self.copy_within(index + 1, index, tail - index);
            if self.clear_slots {
                self.values[tail as usize] = self.empty.clone();
            }
            self.tail -= 1;
        } else if index >= self.len() {
            // index is between 0 and tail.
            index -= self.len();
            value = self.values[index as usize].clone();
            self.copy_within(index + 1, index, tail - index);
            self.tail -= 1;
        } else {
            // index is between head and values.length.
            value = self.values[index as usize].clone();
            self.copy_within(head, head + 1, index - head);
            if self.clear_slots {
                self.values[head as usize] = self.empty.clone();
            }
            self.head += 1;
            if self.head == self.len() {
                self.head = 0;
            }
        }
        self.size -= 1;
        value
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn first(&self) -> &T {
        if self.size == 0 {
            panic!("NoSuchElementException: Queue is empty.");
        }
        &self.values[self.head as usize]
    }

    pub fn last(&self) -> &T {
        if self.size == 0 {
            panic!("NoSuchElementException: Queue is empty.");
        }
        let mut tail = self.tail - 1;
        if tail == -1 {
            tail = self.len() - 1;
        }
        &self.values[tail as usize]
    }

    fn slot(&self, index: i32) -> usize {
        let mut i = self.head + index;
        if i >= self.len() {
            i -= self.len();
        }
        i as usize
    }

    pub fn get(&self, index: i32) -> &T {
        self.check_index(index);
        &self.values[self.slot(index)]
    }

    pub fn get_mut(&mut self, index: i32) -> &mut T {
        self.check_index(index);
        let s = self.slot(index);
        &mut self.values[s]
    }

    pub fn set(&mut self, index: i32, value: T) {
        self.check_index(index);
        let s = self.slot(index);
        self.values[s] = value;
    }

    pub fn clear(&mut self) {
        if self.size == 0 {
            return;
        }
        if self.clear_slots {
            let (head, tail) = (self.head as usize, self.tail as usize);
            if head < tail {
                for v in &mut self.values[head..tail] {
                    *v = self.empty.clone();
                }
            } else {
                for v in &mut self.values[head..] {
                    *v = self.empty.clone();
                }
                for v in &mut self.values[..tail] {
                    *v = self.empty.clone();
                }
            }
        }
        self.head = 0;
        self.tail = 0;
        self.size = 0;
    }

    /// Values from head to tail.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        (0..self.size).map(move |i| &self.values[self.slot(i)])
    }

    /// Java `toString()` element order (walks from head until `tail`, with `%` wrap).
    pub fn to_string_with(&self, mut f: impl FnMut(&T) -> String) -> String {
        if self.size == 0 {
            return "[]".into();
        }
        let len = self.len();
        let mut sb = String::with_capacity(64);
        sb.push('[');
        sb.push_str(&f(&self.values[self.head as usize]));
        let mut i = (self.head + 1) % len;
        while i != self.tail {
            sb.push_str(", ");
            sb.push_str(&f(&self.values[i as usize]));
            i = (i + 1) % len;
        }
        sb.push(']');
        sb
    }
}
