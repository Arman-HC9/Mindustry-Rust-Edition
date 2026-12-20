// port of: Arc-160.8/arc-core/src/arc/math/FloatCounter.java

//! Track properties of a stream of float values: total, min, max, average and a windowed mean.

use super::windowed_mean::WindowedMean;

#[derive(Clone, Debug)]
pub struct FloatCounter {
    /// Provides access to the WindowedMean if any (can be None).
    pub mean: Option<WindowedMean>,
    /// The amount of values added.
    pub count: i32,
    /// The sum of all values.
    pub total: f32,
    /// The smallest value.
    pub min: f32,
    /// The largest value.
    pub max: f32,
    /// The average value (total / count).
    pub average: f32,
    /// The latest raw value.
    pub latest: f32,
    /// The current windowed mean value if available, otherwise the last value.
    pub value: f32,
}

impl FloatCounter {
    /// `window_size`: the size of the mean window (1 or less to avoid a windowed mean).
    pub fn new(window_size: i32) -> Self {
        let mut c = FloatCounter {
            mean: if window_size > 1 { Some(WindowedMean::new(window_size)) } else { None },
            count: 0,
            total: 0.0,
            min: 0.0,
            max: 0.0,
            average: 0.0,
            latest: 0.0,
            value: 0.0,
        };
        c.reset();
        c
    }

    /// Add a value and update all fields.
    pub fn put(&mut self, value: f32) {
        self.latest = value;
        self.total += value;
        self.count += 1;
        self.average = self.total / self.count as f32;
        match &mut self.mean {
            Some(mean) => {
                mean.add(value);
                self.value = mean.mean();
            }
            None => self.value = self.latest,
        }
        if self.mean.as_ref().is_none_or(|m| m.has_enough_data()) {
            if self.value < self.min {
                self.min = self.value;
            }
            if self.value > self.max {
                self.max = self.value;
            }
        }
    }

    /// Reset all values to their default value.
    pub fn reset(&mut self) {
        self.count = 0;
        self.total = 0.0;
        self.min = f32::MAX;
        self.max = f32::from_bits(1); // Float.MIN_VALUE
        self.average = 0.0;
        self.latest = 0.0;
        self.value = 0.0;
        if let Some(mean) = &mut self.mean {
            mean.clear();
        }
    }
}
