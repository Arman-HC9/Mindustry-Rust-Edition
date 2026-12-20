// port of: Arc-160.8/arc-core/src/arc/struct/EnumSet.java

//! A set of enum constants stored as an int bit mask of their ordinals (at most 32 constants).

use crate::rt::java::JavaEnum;

#[derive(Clone, Debug, PartialEq)]
pub struct EnumSet<T: JavaEnum> {
    mask: i32,
    /// The constants, in the order given to `of`.
    pub array: Vec<T>,
    pub size: i32,
}

impl<T: JavaEnum> EnumSet<T> {
    pub fn of(arr: &[T]) -> Self {
        let mut mask = 0;
        for t in arr {
            mask |= 1i32.wrapping_shl(t.ordinal() as u32);
        }
        EnumSet { mask, array: arr.to_vec(), size: arr.len() as i32 }
    }

    /// Returns a set with `add` appended, or this set if it is already present.
    pub fn with(&self, add: T) -> Self {
        if !self.contains(add) {
            let mut copy = self.array.clone();
            copy.push(add);
            return Self::of(&copy);
        }
        self.clone()
    }

    pub fn contains(&self, t: T) -> bool {
        (self.mask & 1i32.wrapping_shl(t.ordinal() as u32)) != 0
    }

    pub fn contains_any(&self, other: &EnumSet<T>) -> bool {
        (self.mask & other.mask) != 0
    }

    pub fn contains_all(&self, other: &EnumSet<T>) -> bool {
        (self.mask & other.mask) == other.mask
    }
}
