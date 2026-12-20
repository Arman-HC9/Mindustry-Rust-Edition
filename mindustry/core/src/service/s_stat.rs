// port of: Mindustry-160.8/core/src/mindustry/service/SStat.java

use std::cell::{Cell, RefCell};

use crate::service::achievement::Achievement;
use crate::vars::Vars;

arc_core::java_enum! {
    pub enum SStat {
    unitsDestroyed,
    attacksWon,
    pvpsWon,
    timesLaunched,
    blocksDestroyed,
    itemsLaunched,
    reactorsOverheated,
    maxUnitActive,
    unitTypesBuilt,
    unitsBuilt,
    bossesDefeated,
    maxPlayersServer,
    mapsMade,
    mapsPublished,
    maxWavesSurvived,
    blocksBuilt,
    maxProduction,
    sectorsControlled,
    schematicsCreated,
    bouldersDeconstructed,
    totalCampaignItems,
    }
}

thread_local! {
    /// `pending`: increments that have not been sent to the game service yet.
    static PENDING: [Cell<i32>; SStat::COUNT] = const { [const { Cell::new(0) }; SStat::COUNT] };
    /// `linked`: achievements that depend on this stat. Lazily initialized.
    static LINKED: RefCell<[Option<Vec<Achievement>>; SStat::COUNT]> = const { RefCell::new([const { None }; SStat::COUNT]) };
}

impl SStat {
    pub const COUNT: usize = 21;
    pub const all: &'static [SStat] = <SStat as arc_core::rt::java::JavaEnum>::ALL;

    fn pending(self) -> i32 {
        PENDING.with(|p| p[self as usize].get())
    }

    fn set_pending(self, v: i32) {
        PENDING.with(|p| p[self as usize].set(v));
    }

    /// `get()`
    pub fn get(self) -> i32 {
        Vars::service().get_stat(self.name(), 0) + self.pending()
    }

    /// `max(int amount)`
    pub fn max(self, amount: i32) {
        if amount > self.get() {
            self.set(amount);
        }
    }

    /// `set(int amount)`
    pub fn set(self, amount: i32) {
        self.set_pending(0);
        Vars::service().set_stat(self.name(), amount);
        Vars::service().store_stats();
        self.check_achievements();
    }

    /// Queues an increment. This does not call into the game service; the value is sent on the next [`SStat::flush_all`].
    /// `add(int amount)`
    pub fn add_amount(self, amount: i32) {
        self.set_pending(self.pending() + amount);
    }

    /// `add()`
    pub fn add(self) {
        self.add_amount(1);
    }

    /// Sends any queued increments to the game service.
    /// `flush()`
    pub fn flush(self) {
        if self.pending() != 0 {
            self.set(self.get());
        }
    }

    /// `flushAll()`
    pub fn flush_all() {
        for stat in Self::all {
            stat.flush();
        }
    }

    /// `checkAchievements()`
    fn check_achievements(self) {
        let linked = LINKED.with(|l| {
            let mut l = l.borrow_mut();
            l[self as usize].get_or_insert_with(|| Achievement::all.iter().copied().filter(|a| a.stat() == Some(self)).collect()).clone()
        });

        for a in linked {
            a.check_completion();
        }
    }
}
