// port of: Mindustry-160.8/core/src/mindustry/game/AttackIndicators.java

use arc_core::math::geom::point2::Point2;
use arc_core::struct_::int_int_map::IntIntMap;
use arc_core::struct_::long_seq::LongSeq;
use arc_core::util::time::Time;

use crate::gen_::Indicator;

/// `IndicatorStruct`: read by the struct generator (`gen_::Indicator`).
#[cfg(any())]
#[struct_]
struct IndicatorStruct {
    pos: i32,
    time: f32,
}

/// Updates and stores attack indicators for the minimap.
pub struct AttackIndicators {
    indicators: LongSeq,
    pos_to_index: IntIntMap,
}

impl Default for AttackIndicators {
    fn default() -> Self {
        Self::new()
    }
}

impl AttackIndicators {
    const duration: f32 = 15.0 * 60.0;

    /// `new AttackIndicators()`
    pub fn new() -> AttackIndicators {
        AttackIndicators { indicators: LongSeq::with_ordered_capacity(false, 16), pos_to_index: IntIntMap::new() }
    }

    /// `list()`
    pub fn list(&self) -> &LongSeq {
        &self.indicators
    }

    /// `clear()`
    pub fn clear(&mut self) {
        self.indicators.clear();
        self.pos_to_index.clear();
    }

    /// `add(int x, int y)`
    pub fn add(&mut self, x: i32, y: i32) {
        let pos = Point2::pack(x, y);
        let index = self.pos_to_index.get_or(pos, -1);

        // there is an existing indicator...
        if index != -1 {
            // reset its time (new attack)
            self.indicators.items[index as usize] = Indicator::set_time(self.indicators.items[index as usize], 0.0);
        } else {
            // new indicator created
            self.indicators.add(Indicator::get(pos, 0.0));
            self.pos_to_index.put(pos, self.indicators.size - 1);
        }
    }

    /// `update()`
    pub fn update(&mut self) {
        let mut i = 0;
        while i < self.indicators.size {
            let mut l = self.indicators.items[i as usize];
            l = Indicator::set_time(l, Indicator::time(l) + Time::get().delta);
            self.indicators.items[i as usize] = l;

            if Indicator::time(l) >= Self::duration {
                // remove the indicator as it has timed out, make sure to not skip the next one
                self.indicators.remove_index(i);
                self.pos_to_index.remove(Indicator::pos(l));

                if self.indicators.size > 0 {
                    // relocation of head to this new index
                    self.pos_to_index.put(Indicator::pos(self.indicators.items[i as usize]), i);
                }

                i -= 1;
            }
            i += 1;
        }
    }
}
