// port of: Arc-160.8/arc-core/src/arc/math/WindowedMean.java

//! A simple class keeping track of the mean of a stream of values within a certain window.

use super::mathf::{self, Mathf};

#[derive(Clone, Debug)]
pub struct WindowedMean {
    values: Vec<f32>,
    added_values: i32,
    last_value: i32,
    mean: f32,
    dirty: bool,
}

impl WindowedMean {
    pub fn new(window_size: i32) -> Self {
        WindowedMean { values: vec![0.0; window_size as usize], added_values: 0, last_value: 0, mean: 0.0, dirty: true }
    }

    #[inline]
    fn len(&self) -> i32 {
        self.values.len() as i32
    }

    /// Resets the counters (keeps the values, unlike `clear`).
    pub fn reset(&mut self) {
        self.added_values = 0;
        self.last_value = 0;
        self.mean = 0.0;
    }

    pub fn get(&self, index: i32) -> f32 {
        self.values[Mathf::mod_int(index + self.last_value, self.len()) as usize]
    }

    /// Whether the value window is filled with enough data.
    pub fn has_enough_data(&self) -> bool {
        self.added_values >= self.len()
    }

    pub fn clear(&mut self) {
        self.added_values = 0;
        self.last_value = 0;
        self.values.fill(0.0);
        self.dirty = true;
    }

    /// Fills the whole window with `value`.
    pub fn fill(&mut self, value: f32) {
        self.dirty = true;
        self.values.fill(value);
        self.added_values = self.len();
    }

    /// Adds a value to this mean; the oldest value is removed once the window is full.
    pub fn add(&mut self, value: f32) {
        if self.added_values < self.len() {
            self.added_values += 1;
        }
        self.values[self.last_value as usize] = value;
        self.last_value += 1;
        if self.last_value > self.len() - 1 {
            self.last_value = 0;
        }
        self.dirty = true;
    }

    /// The mean of the samples added so far, or 0 if the window is not full yet.
    pub fn mean(&mut self) -> f32 {
        if self.has_enough_data() {
            if self.dirty {
                let mut mean = 0.0f32;
                for v in &self.values {
                    mean += v;
                }
                self.mean = mean / self.len() as f32;
                self.dirty = false;
            }
            self.mean
        } else {
            0.0
        }
    }

    /// The mean of the values added so far, even when the window is not full.
    pub fn raw_mean(&mut self) -> f32 {
        if self.has_enough_data() {
            self.mean()
        } else if self.added_values == 0 {
            0.0
        } else {
            let mut sum = 0.0f32;
            for i in 0..self.last_value as usize {
                sum += self.values[i];
            }
            sum / self.added_values as f32
        }
    }

    /// The oldest value in the window.
    pub fn oldest(&self) -> f32 {
        if self.added_values < self.len() { self.values[0] } else { self.values[self.last_value as usize] }
    }

    /// The value last added.
    pub fn latest(&self) -> f32 {
        self.values[if self.last_value - 1 == -1 { self.len() - 1 } else { self.last_value - 1 } as usize]
    }

    /// The standard deviation of the window, or 0 if it is not full.
    pub fn standard_deviation(&mut self) -> f32 {
        if !self.has_enough_data() {
            return 0.0;
        }
        let mean = self.mean();
        let mut sum = 0.0f32;
        for v in &self.values {
            sum += (v - mean) * (v - mean);
        }
        ((sum / self.len() as f32) as f64).sqrt() as f32
    }

    pub fn lowest(&self) -> f32 {
        let mut lowest = f32::MAX;
        for &v in &self.values {
            lowest = mathf::java_fmin(lowest, v);
        }
        lowest
    }

    /// Note: starts from `Float.MIN_NORMAL`, as in Java.
    pub fn highest(&self) -> f32 {
        let mut highest = f32::MIN_POSITIVE;
        for &v in &self.values {
            highest = mathf::java_fmax(highest, v);
        }
        highest
    }

    pub fn get_count(&self) -> i32 {
        self.added_values
    }

    pub fn get_window_size(&self) -> i32 {
        self.len()
    }

    /// The window values, oldest first.
    pub fn get_window_values(&self) -> Vec<f32> {
        let n = self.added_values as usize;
        if self.has_enough_data() {
            (0..n).map(|i| self.values[(i + self.last_value as usize) % self.values.len()]).collect()
        } else {
            self.values[..n].to_vec()
        }
    }
}
