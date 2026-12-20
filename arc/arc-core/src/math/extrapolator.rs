// port of: Arc-160.8/arc-core/src/arc/math/Extrapolator.java

//! Extrapolates the position of a networked value from timed samples (positions and velocities
//! of `size` components), estimating latency and update interval.

#[derive(Clone, Debug)]
pub struct Extrapolator {
    snap_pos: Vec<f32>,
    snap_vel: Vec<f32>,
    aim_pos: Vec<f32>,
    last_packet_pos: Vec<f32>,
    tmp_arr: Vec<f32>,
    tmp_arr2: Vec<f32>,
    snap_time: f64,
    aim_time: f64,
    last_packet_time: f64,
    latency: f64,
    update_time: f64,
    size: i32,
}

fn copy_array(dest: &mut [f32], src: &[f32]) {
    dest[..src.len()].copy_from_slice(src);
}

impl Extrapolator {
    pub fn new(size: i32) -> Self {
        let n = size as usize;
        Extrapolator {
            snap_pos: vec![0.0; n],
            snap_vel: vec![0.0; n],
            aim_pos: vec![0.0; n],
            last_packet_pos: vec![0.0; n],
            tmp_arr: vec![0.0; n],
            tmp_arr2: vec![0.0; n],
            snap_time: 0.0,
            aim_time: 0.0,
            last_packet_time: 0.0,
            latency: 0.0,
            update_time: 0.0,
            size,
        }
    }

    /// `addSample(double packetTime, double curTime, float[] pos)`: the velocity is derived from the last sample.
    pub fn add_sample(&mut self, packet_time: f64, cur_time: f64, pos: &[f32]) -> bool {
        let mut vel = std::mem::take(&mut self.tmp_arr2);
        if (packet_time - self.last_packet_time).abs() > 1e-4 {
            let dt = 1.0 / (packet_time - self.last_packet_time);
            for i in 0..self.size as usize {
                vel[i] = ((pos[i] - self.last_packet_pos[i]) as f64 * dt) as f32;
            }
        } else {
            vel.fill(0.0);
        }
        let r = self.add_sample_vel(packet_time, cur_time, pos, &vel);
        self.tmp_arr2 = vel;
        r
    }

    /// `addSample(double packetTime, double curTime, float[] pos, float[] vel)`
    pub fn add_sample_vel(&mut self, packet_time: f64, cur_time: f64, pos: &[f32], vel: &[f32]) -> bool {
        if !self.estimates(packet_time, cur_time) {
            return false;
        }
        copy_array(&mut self.last_packet_pos, pos);
        self.last_packet_time = packet_time;
        // Java calls readPosition(curTime, snapPos): output aliases snapPos, element by element.
        let mut snap = self.snap_pos.clone();
        self.read_position_vel(cur_time, &mut snap, None);
        self.snap_pos = snap;
        self.aim_time = cur_time + self.update_time;
        let mut dt = self.aim_time - packet_time;
        self.snap_time = cur_time;
        for i in 0..self.size as usize {
            self.aim_pos[i] = (pos[i] as f64 + vel[i] as f64 * dt) as f32;
        }
        if (self.aim_time - self.snap_time).abs() < 1e-4 {
            copy_array(&mut self.snap_vel, vel);
        } else {
            dt = 1.0 / (self.aim_time - self.snap_time);
            for i in 0..self.size as usize {
                self.snap_vel[i] = ((self.aim_pos[i] - self.snap_pos[i]) as f64 * dt) as f32;
            }
        }
        true
    }

    /// `addSample(double packetTime, double curTime, float pos)` (size 1 only).
    pub fn add_sample1(&mut self, packet_time: f64, cur_time: f64, pos: f32) -> bool {
        self.check_array_size_one();
        self.tmp_arr[0] = pos;
        let arr = self.tmp_arr.clone();
        self.add_sample(packet_time, cur_time, &arr)
    }

    /// `addSample(double packetTime, double curTime, float pos, float vel)` (size 1 only).
    pub fn add_sample1_vel(&mut self, packet_time: f64, cur_time: f64, pos: f32, vel: f32) -> bool {
        self.check_array_size_one();
        self.tmp_arr[0] = pos;
        self.tmp_arr2[0] = vel;
        let (p, v) = (self.tmp_arr.clone(), self.tmp_arr2.clone());
        self.add_sample_vel(packet_time, cur_time, &p, &v)
    }

    /// `reset(double packetTime, double curTime, float[] pos)`: zero velocity.
    pub fn reset(&mut self, packet_time: f64, cur_time: f64, pos: &[f32]) {
        self.tmp_arr.fill(0.0);
        let vel = self.tmp_arr.clone();
        self.reset_vel(packet_time, cur_time, pos, &vel);
    }

    /// `reset(double packetTime, double curTime, float[] pos, float[] vel)`
    pub fn reset_vel(&mut self, packet_time: f64, cur_time: f64, pos: &[f32], vel: &[f32]) {
        self.last_packet_time = packet_time;
        copy_array(&mut self.last_packet_pos, pos);
        self.snap_time = cur_time;
        copy_array(&mut self.snap_pos, pos);
        self.update_time = cur_time - packet_time;
        self.latency = self.update_time;
        self.aim_time = cur_time + self.update_time;
        copy_array(&mut self.snap_vel, vel);
        for i in 0..self.size as usize {
            self.aim_pos[i] = (self.snap_pos[i] as f64 + self.snap_vel[i] as f64 * self.update_time) as f32;
        }
    }

    /// `reset(double packetTime, double curTime, float pos)` (size 1 only).
    pub fn reset1(&mut self, packet_time: f64, cur_time: f64, pos: f32) {
        self.check_array_size_one();
        self.reset1_vel(packet_time, cur_time, pos, 0.0);
    }

    /// `reset(double packetTime, double curTime, float pos, float vel)` (size 1 only).
    pub fn reset1_vel(&mut self, packet_time: f64, cur_time: f64, pos: f32, vel: f32) {
        self.check_array_size_one();
        self.last_packet_time = packet_time;
        self.last_packet_pos[0] = pos;
        self.snap_time = cur_time;
        self.snap_pos[0] = pos;
        self.update_time = cur_time - packet_time;
        self.latency = self.update_time;
        self.aim_time = cur_time + self.update_time;
        self.snap_vel[0] = vel;
        self.aim_pos[0] = (self.snap_pos[0] as f64 + self.snap_vel[0] as f64 * self.update_time) as f32;
    }

    /// `readPosition(double forTime, float[] outPos)`
    pub fn read_position(&self, for_time: f64, out_pos: &mut [f32]) -> bool {
        self.read_position_vel(for_time, out_pos, None)
    }

    /// Writes the extrapolated position (and velocity) at `for_time`; false if out of the valid range.
    pub fn read_position_vel(&self, mut for_time: f64, out_pos: &mut [f32], mut out_vel: Option<&mut [f32]>) -> bool {
        let mut is_ok = true;
        // asking for something before the allowable time?
        if for_time < self.snap_time {
            for_time = self.snap_time;
            is_ok = false;
        }
        // asking for something very far in the future?
        let max_range = self.aim_time + self.update_time;
        if for_time > max_range {
            for_time = max_range;
            is_ok = false;
        }
        // calculate the interpolated position
        for i in 0..self.size as usize {
            if let Some(v) = out_vel.as_deref_mut() {
                v[i] = self.snap_vel[i];
            }
            out_pos[i] = (self.snap_pos[i] as f64 + self.snap_vel[i] as f64 * (for_time - self.snap_time)) as f32;
        }
        if !is_ok {
            if let Some(v) = out_vel {
                v.fill(0.0);
            }
        }
        is_ok
    }

    /// `readPosition(double forTime)` (size 1 only): the position, or 0 if out of range.
    pub fn read_position1(&mut self, for_time: f64) -> f32 {
        self.check_array_size_one();
        let mut arr = std::mem::take(&mut self.tmp_arr);
        let ok = self.read_position(for_time, &mut arr);
        let r = if ok { arr[0] } else { 0.0 };
        self.tmp_arr = arr;
        r
    }

    pub fn estimate_latency(&self) -> f64 {
        self.latency
    }

    pub fn estimate_update_time(&self) -> f64 {
        self.update_time
    }

    fn estimates(&mut self, packet: f64, cur: f64) -> bool {
        if packet <= self.last_packet_time {
            return false;
        }
        let mut lat = cur - packet;
        if lat < 0.0 {
            lat = 0.0;
        }
        if lat > self.latency {
            self.latency = (self.latency + lat) * 0.5;
        } else {
            self.latency = (self.latency * 7.0 + lat) * 0.125;
        }
        let tick = packet - self.last_packet_time;
        if tick > self.update_time {
            self.update_time = (self.update_time + tick) * 0.5;
        } else {
            self.update_time = (self.update_time * 7.0 + tick) * 0.125;
        }
        true
    }

    fn check_array_size_one(&self) {
        if self.size != 1 {
            panic!("UnsupportedOperationException: This function should be called only when size = 1!");
        }
    }
}
