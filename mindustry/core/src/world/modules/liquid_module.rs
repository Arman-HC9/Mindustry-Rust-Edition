// port of: Mindustry-160.8/core/src/mindustry/world/modules/LiquidModule.java

use arc_core::math::mathf::java_fmax;
use arc_core::math::windowed_mean::WindowedMean;
use arc_core::rt::global::Global;
use arc_core::struct_::bits::Bits;
use arc_core::util::interval::Interval;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::type_::liquid::LiquidT;
use crate::vars::Vars;
use crate::world::modules::block_module::BlockModule;

/// The static flow caches shared by every module (`flowTimer`, `cacheFlow`, `cacheSums`, `displayFlow`, `cacheBits`).
struct FlowStatics {
    flow_timer: Interval,
    cache_flow: Option<Vec<WindowedMean>>,
    cache_sums: Option<Vec<f32>>,
    display_flow: Option<Vec<f32>>,
    cache_bits: Bits,
}

static FLOW: Global<FlowStatics> = Global::lazy(|| FlowStatics {
    flow_timer: Interval::with_capacity(2),
    cache_flow: None,
    cache_sums: None,
    display_flow: None,
    cache_bits: Bits::new(),
});

fn id(liquid: &dyn LiquidT) -> usize {
    liquid.id.get() as usize
}

/// `LiquidModule`
#[derive(Clone)]
pub struct LiquidModule {
    liquids: Vec<f32>,
    current: &'static dyn LiquidT,
    /// `flow != null`: the module shares the static flow windows (`flow = cacheFlow`).
    flow: bool,
}

impl Default for LiquidModule {
    fn default() -> Self {
        LiquidModule {
            liquids: vec![0.0; Vars::content().liquids_size() as usize],
            current: Vars::content().liquid(0).expect("NullPointerException: no liquid 0"),
            flow: false,
        }
    }
}

#[allow(non_upper_case_globals)]
impl LiquidModule {
    /// Total number of samples of flow rate that are taken.
    pub const flowWindowSize: i32 = 6;
    /// Interval between which samples are added to the window, in ticks.
    pub const flowPollInterval: f32 = 10.0;
    /// Visual refresh rate of the value, in ticks. Doesn't affect values, just reduces high-frequency flickering.
    pub const flowVisualRefreshInterval: f32 = 15.0;

    /// `LiquidModule()`
    pub fn new() -> LiquidModule {
        LiquidModule::default()
    }

    /// `updateFlow()`
    pub fn update_flow(&mut self) {
        let st = FLOW.get();
        if st.flow_timer.get_id(1, Self::flowPollInterval) {
            let len = Vars::content().liquids_size() as usize;
            if self.liquids.len() != len {
                self.liquids.resize(len, 0.0);
            }

            if !self.flow || st.cache_flow.as_ref().map_or(0, |f| f.len()) != len || st.cache_sums.is_none() || st.cache_flow.is_none() {
                if st.cache_flow.as_ref().is_none_or(|f| f.len() != self.liquids.len()) {
                    st.cache_flow = Some((0..self.liquids.len()).map(|_| WindowedMean::new(Self::flowWindowSize)).collect());
                    st.cache_sums = Some(vec![0.0; self.liquids.len()]);
                    st.display_flow = Some(vec![0.0; self.liquids.len()]);
                } else {
                    for f in st.cache_flow.as_mut().unwrap().iter_mut() {
                        f.reset();
                    }
                    st.cache_sums.as_mut().unwrap().fill(0.0);
                    st.cache_bits.clear();
                }

                st.display_flow.as_mut().unwrap().fill(-1.0);

                self.flow = true;
            }

            let update_flow = st.flow_timer.get(Self::flowVisualRefreshInterval);

            let flow = st.cache_flow.as_mut().unwrap();
            let sums = st.cache_sums.as_mut().unwrap();
            let display = st.display_flow.as_mut().unwrap();
            for i in 0..self.liquids.len() {
                flow[i].add(sums[i]);
                if sums[i] > 0.0 {
                    st.cache_bits.set(i as i32);
                }
                sums[i] = 0.0;

                if update_flow {
                    display[i] = if flow[i].has_enough_data() { flow[i].mean() / Self::flowPollInterval } else { -1.0 };
                }
            }
        }
    }

    /// `stopFlow()`
    pub fn stop_flow(&mut self) {
        self.flow = false;
    }

    /// @return current liquid's flow rate in u/s; any value < 0 means 'not ready'.
    /// `getFlowRate(Liquid liquid)`
    pub fn get_flow_rate(&self, liquid: &dyn LiquidT) -> f32 {
        if !self.flow {
            return -1.0;
        }
        match &FLOW.get().display_flow {
            Some(d) => d[id(liquid)] * 60.0,
            None => -1.0,
        }
    }

    /// `hasFlowLiquid(Liquid liquid)`
    pub fn has_flow_liquid(&self, liquid: &dyn LiquidT) -> bool {
        self.flow && FLOW.get().cache_bits.get(id(liquid) as i32)
    }

    /// Last received or loaded liquid. Only valid for liquid modules with 1 type of liquid.
    /// `current()`
    pub fn current(&self) -> &'static dyn LiquidT {
        self.current
    }

    /// `reset(Liquid liquid, float amount)`
    pub fn reset(&mut self, liquid: &'static dyn LiquidT, amount: f32) {
        self.liquids.fill(0.0);
        self.liquids[id(liquid)] = amount;
        self.current = liquid;
    }

    /// `set(Liquid liquid, float amount)`
    pub fn set(&mut self, liquid: &'static dyn LiquidT, amount: f32) {
        if amount >= self.liquids[id(self.current)] {
            self.current = liquid;
        }
        self.liquids[id(liquid)] = amount;
    }

    /// `currentAmount()`
    pub fn current_amount(&self) -> f32 {
        self.liquids[id(self.current)]
    }

    /// `get(Liquid liquid)`
    pub fn get(&self, liquid: &dyn LiquidT) -> f32 {
        self.liquids[id(liquid)]
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.liquids.fill(0.0);
    }

    /// `add(Liquid liquid, float amount)`
    pub fn add(&mut self, liquid: &'static dyn LiquidT, amount: f32) {
        self.liquids[id(liquid)] += amount;
        self.current = liquid;

        if self.flow {
            FLOW.get().cache_sums.as_mut().expect("NullPointerException")[id(liquid)] += java_fmax(amount, 0.0);
        }
    }

    /// `handleFlow(Liquid liquid, float amount)`
    pub fn handle_flow(&mut self, liquid: &dyn LiquidT, amount: f32) {
        if self.flow {
            FLOW.get().cache_sums.as_mut().expect("NullPointerException")[id(liquid)] += java_fmax(amount, 0.0);
        }
    }

    /// `remove(Liquid liquid, float amount)`
    pub fn remove(&mut self, liquid: &'static dyn LiquidT, amount: f32) {
        // cap to prevent negative removal
        let cur = self.liquids[id(liquid)];
        self.add(liquid, java_fmax(-amount, -cur));
    }

    /// `each(LiquidConsumer cons)`
    pub fn each(&self, mut cons: impl FnMut(&'static dyn LiquidT, f32)) {
        for i in 0..self.liquids.len() {
            if self.liquids[i] > 0.0 {
                cons(Vars::content().liquid(i as i32).expect("NullPointerException"), self.liquids[i]);
            }
        }
    }

    /// `sum(LiquidCalculator calc)`
    pub fn sum(&self, mut calc: impl FnMut(&'static dyn LiquidT, f32) -> f32) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..self.liquids.len() {
            if self.liquids[i] > 0.0 {
                sum += calc(Vars::content().liquid(i as i32).expect("NullPointerException"), self.liquids[i]);
            }
        }
        sum
    }

    /// `checkArrayCapacity(int size)`
    pub fn check_array_capacity(&mut self, size: i32) {
        if self.liquids.len() != size as usize {
            self.liquids.resize(size as usize, 0.0);
        }
        let st = FLOW.get();
        st.cache_flow = None;
        st.cache_sums = None;
        st.display_flow = None;
        self.flow = false;
    }
}

impl BlockModule for LiquidModule {
    fn write(&self, write: &mut Writes) {
        let amount = self.liquids.iter().filter(|&&l| l > 0.0).count() as i32;

        write.s(amount); // amount of liquids

        for i in 0..self.liquids.len() {
            if self.liquids[i] > 0.0 {
                write.s(i as i32); // liquid ID
                write.f(self.liquids[i]); // liquid amount
            }
        }
    }

    fn read_legacy(&mut self, read: &mut Reads, legacy: bool) {
        self.liquids.fill(0.0);
        let count = if legacy { read.ub() } else { read.s() as i32 };

        for _ in 0..count {
            let liq = Vars::content().liquid(if legacy { read.ub() } else { read.s() as i32 });
            let amount = read.f();
            if let Some(liq) = liq {
                let liquidid = id(liq);
                self.liquids[liquidid] = amount;
                if amount > self.liquids[id(self.current)] {
                    self.current = liq;
                }
            }
        }
    }
}
