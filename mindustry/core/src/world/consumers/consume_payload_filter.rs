// port of: Mindustry-160.8/core/src/mindustry/world/consumers/ConsumePayloadFilter.java

use std::rc::Rc;

use crate::ctype::unlockable_content::UnlockableT;
use crate::gen_::Buildingc;
use crate::vars::Vars;
use crate::world::consumers::consume::{Consume, ConsumeT};

/// `ConsumePayloadFilter`
pub struct ConsumePayloadFilter {
    pub consume: Consume,
    /// cache fitting blocks to prevent search over all blocks later
    pub fitting: Vec<&'static dyn UnlockableT>,
    pub filter: Rc<dyn Fn(&'static dyn UnlockableT) -> bool>,
}

impl ConsumePayloadFilter {
    /// `ConsumePayloadFilter(Boolf<UnlockableContent> filter)`
    pub fn new(filter: Rc<dyn Fn(&'static dyn UnlockableT) -> bool>) -> ConsumePayloadFilter {
        let mut fitting: Vec<&'static dyn UnlockableT> = Vars::content().blocks().into_iter().map(|b| b as &'static dyn UnlockableT).collect();
        fitting.extend(Vars::content().units().into_iter().map(|u| u as &'static dyn UnlockableT));
        fitting.retain(|c| filter(*c));
        ConsumePayloadFilter { consume: Consume::new(), fitting, filter }
    }
}

impl ConsumeT for ConsumePayloadFilter {
    crate::consume_base!(consume);

    fn build(&self, build: &std::rc::Rc<dyn Buildingc>, table: &std::rc::Rc<arc_core::scene::ui::layout::table::Table>) {
        use crate::ui::req_image::ReqImage;
        use crate::world::meta::stat_values::StatValues;
        use crate::ui::multi_req_image::MultiReqImage;
        let me = crate::world::consumers::consume::static_ref(self);
        let image = MultiReqImage::new();
        for block in crate::vars::Vars::content().blocks() {
            let u: &'static dyn crate::ctype::unlockable_content::UnlockableT = block;
            if (me.filter)(u) && crate::ctype::unlockable_content::UnlockableExt::unlocked_now(u) {
                let b2 = build.clone();
                image.add_display(ReqImage::new(StatValues::stack_content(u, 1), std::rc::Rc::new(move || b2.get_payloads().is_some_and(|inv| inv.contains_amount(u, 1)))));
            }
        }

        table.add(image).size(8.0 * 4.0);
    }

    fn display(&self, stats: &mut crate::world::meta::stats::Stats) {
        use crate::world::meta::{stat::Stat, stat_values::StatValues};
        let booster = self.consume.booster.get();
        stats.add(if booster { Stat::booster() } else { Stat::input() }, StatValues::content_all(self.fitting.clone()));
    }

    fn efficiency(&self, build: &dyn Buildingc) -> f32 {
        let payloads = build.get_payloads().expect("NullPointerException: payloads");
        for block in self.fitting.iter() {
            if payloads.contains_amount(*block, 1) {
                return 1.0;
            }
        }
        0.0
    }

    fn trigger(&self, build: &dyn Buildingc) {
        let payloads = build.get_payloads().expect("NullPointerException: payloads");
        for block in self.fitting.iter() {
            if payloads.contains_amount(*block, 1) {
                payloads.remove(*block);
                return;
            }
        }
    }
}
