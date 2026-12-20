// port of: Arc-160.8/arc-core/src/arc/struct/Bits.java

//! A bitset, without size limitation, allows comparison via bitwise operators to other bitfields.
//! Word growth follows Java exactly (`checkCapacity(len)` grows to `len + 1` words).

use crate::rt::java::{JavaHash, lushr};

#[derive(Clone, Debug)]
pub struct Bits {
    pub bits: Vec<i64>,
}

impl Default for Bits {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
fn bit(index: i32) -> i64 {
    // Java `1L << index` masks the shift distance to 6 bits.
    1i64.wrapping_shl(index as u32)
}

#[inline]
fn word_of(index: i32) -> usize {
    (index as u32 >> 6) as usize
}

impl Bits {
    pub fn new() -> Self {
        Bits { bits: vec![0] }
    }

    /// Creates a bit set whose initial size is large enough to explicitly represent bits with indices
    /// in the range 0 through nbits-1.
    pub fn with_bits(nbits: i32) -> Self {
        let mut b = Self::new();
        b.check_capacity((nbits as u32 >> 6) as usize);
        b
    }

    /// Copies the common words of `other` into this set.
    pub fn set_from(&mut self, other: &Bits) {
        let length = self.bits.len().min(other.bits.len());
        self.bits[..length].copy_from_slice(&other.bits[..length]);
    }

    pub fn get(&self, index: i32) -> bool {
        let word = word_of(index);
        word < self.bits.len() && (self.bits[word] & bit(index)) != 0
    }

    /// Returns the bit at the given index and clears it in one go.
    pub fn get_and_clear(&mut self, index: i32) -> bool {
        let word = word_of(index);
        if word >= self.bits.len() {
            return false;
        }
        let old_bits = self.bits[word];
        self.bits[word] &= !bit(index & 0x3F);
        self.bits[word] != old_bits
    }

    /// Returns the bit at the given index and sets it in one go (true if it was already set).
    pub fn get_and_set(&mut self, index: i32) -> bool {
        let word = word_of(index);
        self.check_capacity(word);
        let old_bits = self.bits[word];
        self.bits[word] |= bit(index & 0x3F);
        self.bits[word] == old_bits
    }

    /// `set(int index, boolean value)`
    pub fn set_value(&mut self, index: i32, value: bool) {
        if value {
            self.set(index);
        } else {
            self.clear_bit(index);
        }
    }

    /// `set(int index)`
    pub fn set(&mut self, index: i32) {
        let word = word_of(index);
        self.check_capacity(word);
        self.bits[word] |= bit(index & 0x3F);
    }

    /// `set(int from, int to)`: sets the bits from `from` (inclusive) to `to` (exclusive).
    pub fn set_range(&mut self, from: i32, to: i32) {
        if from == to {
            return;
        }
        let start_word_index = word_of(from);
        let end_word_index = word_of(to.wrapping_sub(1));
        self.check_capacity(end_word_index);
        let mask: i64 = -1;
        let first_word_mask = mask.wrapping_shl(from as u32);
        let last_word_mask = lushr(mask, to.wrapping_neg());
        if start_word_index == end_word_index {
            self.bits[start_word_index] |= first_word_mask & last_word_mask;
        } else {
            self.bits[start_word_index] |= first_word_mask;
            for i in start_word_index + 1..end_word_index {
                self.bits[i] = mask;
            }
            self.bits[end_word_index] |= last_word_mask;
        }
    }

    pub fn flip(&mut self, index: i32) {
        let word = word_of(index);
        self.check_capacity(word);
        self.bits[word] ^= bit(index & 0x3F);
    }

    fn check_capacity(&mut self, len: usize) {
        if len >= self.bits.len() {
            self.bits.resize(len + 1, 0);
        }
    }

    /// `clear(int index)`
    pub fn clear_bit(&mut self, index: i32) {
        let word = word_of(index);
        if word >= self.bits.len() {
            return;
        }
        self.bits[word] &= !bit(index & 0x3F);
    }

    /// Clears the entire bitset (keeps its capacity).
    pub fn clear(&mut self) {
        self.bits.fill(0);
    }

    /// The number of bits currently stored, not the highest set bit.
    pub fn num_bits(&self) -> i32 {
        (self.bits.len() as i32) << 6
    }

    /// The "logical size": index of the highest set bit plus one, or 0.
    pub fn length(&self) -> i32 {
        for word in (0..self.bits.len()).rev() {
            let bits_at_word = self.bits[word];
            if bits_at_word != 0 {
                for b in (0..=63).rev() {
                    if (bits_at_word & bit(b)) != 0 {
                        return ((word as i32) << 6) + b + 1;
                    }
                }
            }
        }
        0
    }

    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|&b| b == 0)
    }

    /// Index of the first set bit at or after `from_index`, or -1.
    pub fn next_set_bit(&self, from_index: i32) -> i32 {
        let mut word = word_of(from_index);
        let bits_length = self.bits.len();
        if word >= bits_length {
            return -1;
        }
        let mut bits_at_word = self.bits[word];
        if bits_at_word != 0 {
            for i in (from_index & 0x3f)..64 {
                if (bits_at_word & bit(i)) != 0 {
                    return ((word as i32) << 6) + i;
                }
            }
        }
        word += 1;
        while word < bits_length {
            if word != 0 {
                bits_at_word = self.bits[word];
                if bits_at_word != 0 {
                    for i in 0..64 {
                        if (bits_at_word & bit(i)) != 0 {
                            return ((word as i32) << 6) + i;
                        }
                    }
                }
            }
            word += 1;
        }
        -1
    }

    /// Index of the first clear bit at or after `from_index`.
    pub fn next_clear_bit(&self, from_index: i32) -> i32 {
        let mut word = word_of(from_index);
        let bits_length = self.bits.len();
        if word >= bits_length {
            return (bits_length as i32) << 6;
        }
        let mut bits_at_word = self.bits[word];
        for i in (from_index & 0x3f)..64 {
            if (bits_at_word & bit(i)) == 0 {
                return ((word as i32) << 6) + i;
            }
        }
        word += 1;
        while word < bits_length {
            if word == 0 {
                return (word as i32) << 6;
            }
            bits_at_word = self.bits[word];
            for i in 0..64 {
                if (bits_at_word & bit(i)) == 0 {
                    return ((word as i32) << 6) + i;
                }
            }
            word += 1;
        }
        (bits_length as i32) << 6
    }

    /// Logical AND; words beyond `other` are cleared.
    pub fn and(&mut self, other: &Bits) {
        let common_words = self.bits.len().min(other.bits.len());
        for i in 0..common_words {
            self.bits[i] &= other.bits[i];
        }
        for b in self.bits.iter_mut().skip(common_words) {
            *b = 0;
        }
    }

    /// Clears all of the bits in this set whose corresponding bit is set in `other`.
    pub fn and_not(&mut self, other: &Bits) {
        let n = self.bits.len().min(other.bits.len());
        for i in 0..n {
            self.bits[i] &= !other.bits[i];
        }
    }

    /// Logical OR (grows to `other.len + 1` words when `other` is longer, as in Java).
    pub fn or(&mut self, other: &Bits) {
        let common_words = self.bits.len().min(other.bits.len());
        for i in 0..common_words {
            self.bits[i] |= other.bits[i];
        }
        if common_words < other.bits.len() {
            self.check_capacity(other.bits.len());
            self.bits[common_words..other.bits.len()].copy_from_slice(&other.bits[common_words..]);
        }
    }

    /// Logical XOR (grows like `or`).
    pub fn xor(&mut self, other: &Bits) {
        let common_words = self.bits.len().min(other.bits.len());
        for i in 0..common_words {
            self.bits[i] ^= other.bits[i];
        }
        if common_words < other.bits.len() {
            self.check_capacity(other.bits.len());
            self.bits[common_words..other.bits.len()].copy_from_slice(&other.bits[common_words..]);
        }
    }

    /// True if any bit is set in both sets.
    pub fn intersects(&self, other: &Bits) -> bool {
        let n = self.bits.len().min(other.bits.len());
        (0..n).rev().any(|i| (self.bits[i] & other.bits[i]) != 0)
    }

    /// True if every bit set in `other` is set in this set.
    pub fn contains_all(&self, other: &Bits) -> bool {
        let bits_length = self.bits.len();
        let other_bits_length = other.bits.len();
        for i in bits_length..other_bits_length {
            if other.bits[i] != 0 {
                return false;
            }
        }
        for i in (0..bits_length.min(other_bits_length)).rev() {
            if (self.bits[i] & other.bits[i]) != other.bits[i] {
                return false;
            }
        }
        true
    }
}

impl JavaHash for Bits {
    fn java_hash(&self) -> i32 {
        let word = (self.length() as u32 >> 6) as usize;
        let mut hash: i32 = 0;
        // Java indexes `bits[word]` too, which throws when the highest set bit is the last of the
        // last word; indexing panics the same way.
        for i in 0..=word {
            hash = hash.wrapping_mul(127).wrapping_add((self.bits[i] ^ lushr(self.bits[i], 32)) as i32);
        }
        hash
    }
}

impl PartialEq for Bits {
    fn eq(&self, other: &Self) -> bool {
        let common_words = self.bits.len().min(other.bits.len());
        if self.bits[..common_words] != other.bits[..common_words] {
            return false;
        }
        if self.bits.len() == other.bits.len() {
            return true;
        }
        self.length() == other.length()
    }
}
