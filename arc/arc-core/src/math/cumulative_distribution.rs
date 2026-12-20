// port of: Arc-160.8/arc-core/src/arc/math/CumulativeDistribution.java

//! A cumulative distribution: values with interval sizes, sampled by probability.

use super::mathf::Mathf;
use crate::struct_::seq::Seq;

/// `CumulativeDistribution.CumulativeValue`
#[derive(Clone, Debug)]
pub struct CumulativeValue<T> {
    pub value: T,
    pub frequency: f32,
    pub interval: f32,
}

#[derive(Clone, Debug)]
pub struct CumulativeDistribution<T> {
    values: Seq<CumulativeValue<T>>,
}

impl<T: Clone> Default for CumulativeDistribution<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> CumulativeDistribution<T> {
    pub fn new() -> Self {
        CumulativeDistribution { values: Seq::with_ordered_capacity(false, 10) }
    }

    /// Adds a value with a given interval size to the distribution.
    pub fn add_interval(&mut self, value: T, interval_size: f32) {
        self.values.add(CumulativeValue { value, frequency: 0.0, interval: interval_size });
    }

    /// Adds a value with interval size 0 (use `generate_uniform` afterwards).
    pub fn add(&mut self, value: T) {
        self.values.add(CumulativeValue { value, frequency: 0.0, interval: 0.0 });
    }

    /// Generates the cumulative distribution (must be called after the values are added).
    pub fn generate(&mut self) {
        let mut sum = 0.0f32;
        for v in self.values.iter_mut() {
            sum += v.interval;
            v.frequency = sum;
        }
    }

    /// Generates the cumulative distribution in [0,1] where each interval is normalized.
    pub fn generate_normalized(&mut self) {
        let mut sum = 0.0f32;
        for v in self.values.iter() {
            sum += v.interval;
        }
        let mut interval_sum = 0.0f32;
        for v in self.values.iter_mut() {
            interval_sum += v.interval / sum;
            v.frequency = interval_sum;
        }
    }

    /// Generates the cumulative distribution in [0,1] where each value has the same frequency.
    pub fn generate_uniform(&mut self) {
        let freq = 1.0 / self.values.size() as f32;
        for (i, v) in self.values.iter_mut().enumerate() {
            v.interval = freq;
            v.frequency = (i + 1) as f32 * freq;
        }
    }

    /// The value whose interval contains `probability` (binary search).
    pub fn value_at(&self, probability: f32) -> &T {
        let mut imax = self.values.size() - 1;
        let mut imin = 0;
        while imin <= imax {
            let imid = imin + ((imax - imin) / 2);
            let value = self.values.get(imid);
            if probability < value.frequency {
                imax = imid - 1;
            } else if probability > value.frequency {
                imin = imid + 1;
            } else {
                break;
            }
        }
        &self.values.get(imin).value
    }

    /// A value sampled with `Mathf.random()`.
    pub fn value(&self) -> &T {
        self.value_at(Mathf::random())
    }

    pub fn size(&self) -> i32 {
        self.values.size()
    }

    pub fn get_interval(&self, index: i32) -> f32 {
        self.values.get(index).interval
    }

    pub fn get_value(&self, index: i32) -> &T {
        &self.values.get(index).value
    }

    /// Sets the interval size of the first entry holding `obj` (Java compares by identity).
    pub fn set_interval_of(&mut self, obj: &T, interval_size: f32)
    where
        T: PartialEq,
    {
        if let Some(v) = self.values.iter_mut().find(|v| v.value == *obj) {
            v.interval = interval_size;
        }
    }

    pub fn set_interval(&mut self, index: i32, interval_size: f32) {
        self.values.get_mut(index).interval = interval_size;
    }

    pub fn clear(&mut self) {
        self.values.clear();
    }
}
