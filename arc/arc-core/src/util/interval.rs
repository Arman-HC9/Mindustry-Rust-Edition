// port of: Arc-160.8/arc-core/src/arc/util/Interval.java

use crate::util::time::Time;

#[derive(Clone, Debug)]
pub struct Interval {
    pub times: Vec<f32>,
}

impl Default for Interval {
    fn default() -> Self {
        Self::new()
    }
}

impl Interval {
    /// `Interval()`
    pub fn new() -> Self {
        Self::with_capacity(1)
    }

    /// `Interval(int capacity)`
    pub fn with_capacity(capacity: i32) -> Self {
        Interval { times: vec![0.0; capacity as usize] }
    }

    /// `get(float time)`
    pub fn get(&mut self, time: f32) -> bool {
        self.get_id(0, time)
    }

    /// `get(int id, float time)`
    pub fn get_id(&mut self, id: i32, time: f32) -> bool {
        if id as usize >= self.times.len() {
            panic!("RuntimeException: Out of bounds! Max timer size is {}!", self.times.len());
        }
        let got = self.check(id, time);
        if got {
            self.times[id as usize] = Time::get().time;
        }
        got
    }

    pub fn check(&self, id: i32, time: f32) -> bool {
        let now = Time::get().time;
        now - self.times[id as usize] >= time || now < self.times[id as usize]
    }

    pub fn reset(&mut self, id: i32, time: f32) {
        self.times[id as usize] = Time::get().time - time;
    }

    pub fn clear(&mut self) {
        self.times.fill(0.0);
    }

    pub fn get_time(&self, id: i32) -> f32 {
        Time::get().time - self.times[id as usize]
    }

    pub fn get_times(&mut self) -> &mut [f32] {
        &mut self.times
    }
}
