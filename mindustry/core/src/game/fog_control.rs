// port of: Mindustry-160.8/core/src/mindustry/game/FogControl.java

// Deviation: Java runs the static and dynamic fog updates on two daemon threads woken by `notify`; the Rust world statics belong to
// the main thread, so both updates run synchronously at the end of `update()` (same results, no timing difference to observe).
// `FogEvent` (a `@Struct` long in Java) is a plain tuple: it never leaves this class.

use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;

use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::rt::jio::{DataInput, DataOutput};
use arc_core::struct_::bits::Bits;
use arc_core::util::time::Time;

use crate::core::world::World;
use crate::game::event_type::{ResetEvent, TileChangeEvent, TilePreChangeEvent, UnitDestroyEvent, WorldLoadEvent};
use crate::game::team::Team;
use crate::gen_::{Buildingc, Groups};
use crate::io::save_file_reader::CustomChunk;
use crate::vars::Vars;
use crate::world::meta::block_flag::BlockFlag;

const DYNAMIC_UPDATE_INTERVAL: i64 = 1000 / 25; // 25 FPS

/// `FogControl.FogEvent`: (x, y, radius, team)
pub type FogEvent = (i32, i32, i32, i32);

/// `FogControl.FogData`
struct FogData {
    /// dynamic double-buffered data for dynamic (live) coverage
    read: Bits,
    write: Bits,
    /// static map exploration fog
    static_data: Bits,
    /// last dynamic update timestamp.
    last_dynamic_ms: i64,
    /// if true, a dynamic fog update must be scheduled.
    dynamic_updated: bool,
}

impl FogData {
    fn new(len: i32) -> FogData {
        FogData { read: Bits::with_bits(len), write: Bits::with_bits(len), static_data: Bits::with_bits(len), last_dynamic_ms: 0, dynamic_updated: true }
    }
}

thread_local! {
    static WW: Cell<i32> = const { Cell::new(0) };
    static WH: Cell<i32> = const { Cell::new(0) };
}

fn ww() -> i32 {
    WW.with(|c| c.get())
}

fn wh() -> i32 {
    WH.with(|c| c.get())
}

/// `FogControl`
pub struct FogControl {
    /// indexed by team
    fog: RefCell<Option<Vec<Option<FogData>>>>,
    static_events: RefCell<Vec<FogEvent>>,
    dynamic_event_queue: RefCell<Vec<FogEvent>>,
    dynamic_events: RefCell<Vec<FogEvent>>,
    just_loaded: Cell<bool>,
    loaded_static: Cell<bool>,
    last_entity_update_index: Cell<i32>,
}

fn new_fog() -> Vec<Option<FogData>> {
    (0..256).map(|_| None).collect()
}

impl FogControl {
    /// `FogControl()`: registers the listeners; the instance is `Vars.fogControl`.
    pub fn new() -> FogControl {
        Events::on(|_: &ResetEvent| {
            Vars::fog_control().stop();
        });

        Events::on(|_: &WorldLoadEvent| {
            let fc = Vars::fog_control();
            fc.stop();

            fc.loaded_static.set(false);
            fc.just_loaded.set(true);
            WW.with(|c| c.set(Vars::world().width()));
            WH.with(|c| c.set(Vars::world().height()));

            // all old buildings have static light scheduled around them
            let rules = &Vars::state().rules;
            if rules.fog && rules.static_fog {
                fc.push_static_blocks(true);
                // force draw all static stuff immediately
                fc.update_static();

                fc.loaded_static.set(true);
            }
        });

        Events::on(|event: &TileChangeEvent| {
            let fc = Vars::fog_control();
            let tile = &event.tile;
            let Some(build) = tile.build() else { return };
            if Vars::state().rules.fog && tile.is_center() && !build.team().is_only_ai() && tile.block().flags.borrow().contains(BlockFlag::hasFogRadius) {
                fc.mark_dynamic(tile.team());

                if Vars::state().rules.static_fog {
                    // TODO event per team?
                    fc.push_event((tile.x.get() as i32, tile.y.get() as i32, Mathf::round(build.fog_radius()), build.team().id), false);
                }
            }
        });

        // on tile removed, dynamic fog goes away
        Events::on(|e: &TilePreChangeEvent| {
            let fc = Vars::fog_control();
            let Some(build) = e.tile.build() else { return };
            if Vars::state().rules.fog && !build.team().is_only_ai() && e.tile.block().flags.borrow().contains(BlockFlag::hasFogRadius) {
                fc.mark_dynamic(e.tile.team());
            }
        });

        // unit dead -> fog updates
        Events::on(|e: &UnitDestroyEvent| {
            let fc = Vars::fog_control();
            if Vars::state().rules.fog {
                fc.mark_dynamic(e.unit.team());
            }
        });

        crate::io::save_version::add_custom_chunk("static-fog-data", Rc::new(FogChunk));

        FogControl {
            fog: RefCell::new(None),
            static_events: RefCell::new(Vec::new()),
            dynamic_event_queue: RefCell::new(Vec::new()),
            dynamic_events: RefCell::new(Vec::new()),
            just_loaded: Cell::new(false),
            loaded_static: Cell::new(false),
            last_entity_update_index: Cell::new(0),
        }
    }

    fn mark_dynamic(&self, team: &'static Team) {
        if let Some(fog) = self.fog.borrow_mut().as_mut() {
            if let Some(d) = fog[team.id as usize].as_mut() {
                d.dynamic_updated = true;
            }
        }
    }

    /// `getDiscovered(Team team)`: a copy of the static fog bits of the team.
    pub fn get_discovered(&self, team: &'static Team) -> Option<Bits> {
        self.fog.borrow().as_ref().and_then(|f| f[team.id as usize].as_ref().map(|d| d.static_data.clone()))
    }

    /// `isDiscovered(Team team, int x, int y)`
    pub fn is_discovered(&self, team: Option<&'static Team>, x: i32, y: i32) -> bool {
        let rules = &Vars::state().rules;
        let Some(team) = team else { return true };
        if !rules.static_fog || !rules.fog || team.is_ai() {
            return true;
        }

        let fog = self.fog.borrow();
        let Some(data) = fog.as_ref().and_then(|f| f[team.id as usize].as_ref()) else { return false };
        if x < 0 || y < 0 || x >= ww() || y >= wh() {
            return false;
        }
        data.static_data.get(x + y * ww())
    }

    /// `isVisible(Team team, float x, float y)`
    pub fn is_visible(&self, team: Option<&'static Team>, x: f32, y: f32) -> bool {
        self.is_visible_tile(team, World::to_tile(x), World::to_tile(y))
    }

    /// `isVisibleTile(Team team, int x, int y)`
    pub fn is_visible_tile(&self, team: Option<&'static Team>, x: i32, y: i32) -> bool {
        let Some(team) = team else { return true };
        if !Vars::state().rules.fog || team.is_ai() {
            return true;
        }

        let fog = self.fog.borrow();
        let Some(data) = fog.as_ref().and_then(|f| f[team.id as usize].as_ref()) else { return false };
        data.read.get(Mathf::clamp_int(x, 0, ww() - 1) + Mathf::clamp_int(y, 0, wh() - 1) * ww())
    }

    /// `resetFog()`
    pub fn reset_fog(&self) {
        *self.fog.borrow_mut() = None;
    }

    fn stop(&self) {
        self.last_entity_update_index.set(0);
        *self.fog.borrow_mut() = None;
        self.static_events.borrow_mut().clear();
        self.dynamic_events.borrow_mut().clear();
    }

    /// @param initial whether this is the initial update; if true, does not update renderer
    fn push_static_blocks(&self, initial: bool) {
        {
            let mut fog = self.fog.borrow_mut();
            if fog.is_none() {
                *fog = Some(new_fog());
            }
        }

        for build in Groups::build().iter() {
            if build.block().flags.borrow().contains(BlockFlag::hasFogRadius) {
                {
                    let mut fog = self.fog.borrow_mut();
                    let slot = &mut fog.as_mut().unwrap()[build.team().id as usize];
                    if slot.is_none() {
                        *slot = Some(FogData::new(ww() * wh()));
                    }
                }

                let tile = build.tile();
                self.push_event((tile.x.get() as i32, tile.y.get() as i32, Mathf::round(build.fog_radius()), build.team().id), initial);
            }
        }
    }

    /// @param skipRender whether the event is passed to the fog renderer
    fn push_event(&self, event: FogEvent, skip_render: bool) {
        if !Vars::state().rules.static_fog {
            return;
        }

        self.static_events.borrow_mut().push(event);
        if !skip_render && !Vars::headless() && event.3 == Vars::player().team().id {
            Vars::renderer().fog.handle_event(event);
        }
    }

    /// `forceUpdate(Team team, Building build)`
    pub fn force_update(&self, team: &'static Team, build: &dyn Buildingc) {
        let has = self.fog.borrow().as_ref().is_some_and(|f| f[team.id as usize].is_some());
        if Vars::state().rules.fog && has {
            self.mark_dynamic(team);

            if Vars::state().rules.static_fog {
                let tile = build.tile();
                self.push_event((tile.x.get() as i32, tile.y.get() as i32, Mathf::round(build.fog_radius()), build.team().id), false);
            }
        }
    }

    /// `update()`
    pub fn update(&self) {
        {
            let mut fog = self.fog.borrow_mut();
            if fog.is_none() {
                *fog = Some(new_fog());
            }
        }

        // force update static
        if Vars::state().rules.static_fog && !self.loaded_static.get() {
            self.push_static_blocks(false);
            self.update_static();
            self.loaded_static.set(true);
        }

        // clear to prepare for queuing fog radius from units and buildings
        self.dynamic_event_queue.borrow_mut().clear();

        // update fog visibility manually
        if Vars::state().rules.fog && !Vars::headless() && Groups::build().size() > 0 {
            let size = Groups::build().size();
            let chunk_size = 5; // fraction of entity list to iterate each frame
            let chunks = chunk_size.min(size);

            let iterated = 1.max(size / chunks);
            let mut steps = 0;
            let mut i = self.last_entity_update_index.get() % size;

            while steps < iterated {
                Groups::build().index(i).update_fog_visibility();

                steps += 1;
                i += 1;

                if i >= size {
                    i = 0;
                }
            }

            self.last_entity_update_index.set(i);
        }

        let present: Vec<_> = Vars::state().teams.present.borrow().clone();
        for team in present {
            // AI teams do not have fog
            if team.team.is_only_ai() {
                continue;
            }
            // separate for each team
            let mut unit_event_queue: Vec<FogEvent> = Vec::new();

            {
                let mut fog = self.fog.borrow_mut();
                let slot = &mut fog.as_mut().unwrap()[team.team.id as usize];
                if slot.is_none() {
                    *slot = Some(FogData::new(ww() * wh()));
                }
            }

            // TODO slow?
            let units: Vec<_> = team.units.borrow().clone();
            for unit in units {
                let (tx, ty) = (unit.tile_x(), unit.tile_y());
                let pos = tx + ty * ww();
                let fog_radius = unit.type_().fog_radius.get();
                if fog_radius <= 0.0 {
                    continue;
                }
                let event = (tx, ty, fog_radius as i32, team.team.id);

                // always update the dynamic events, but only *flush* the results when necessary?
                unit_event_queue.push(event);

                if unit.last_fog_pos() != pos {
                    self.push_event(event, false);
                    unit.set_last_fog_pos(pos);
                    self.mark_dynamic(team.team);
                }
            }

            // if it's time for an update, flush *everything* onto the update queue
            let due = {
                let mut fog = self.fog.borrow_mut();
                let data = fog.as_mut().unwrap()[team.team.id as usize].as_mut().unwrap();
                if data.dynamic_updated && Time::time_since_millis(data.last_dynamic_ms) > DYNAMIC_UPDATE_INTERVAL {
                    data.dynamic_updated = false;
                    data.last_dynamic_ms = Time::millis();
                    true
                } else {
                    false
                }
            };
            if due {
                // add building updates
                for build in Vars::indexer().get_flagged(team.team, BlockFlag::hasFogRadius).iter() {
                    let tile = build.tile();
                    self.dynamic_event_queue.borrow_mut().push((tile.x.get() as i32, tile.y.get() as i32, Mathf::round(build.fog_radius()), build.team().id));
                }

                // add unit updates
                self.dynamic_event_queue.borrow_mut().extend(unit_event_queue);
            }
        }

        let queued = std::mem::take(&mut *self.dynamic_event_queue.borrow_mut());
        if !queued.is_empty() {
            // flush unit events over when something happens
            {
                let mut ev = self.dynamic_events.borrow_mut();
                ev.clear();
                ev.extend(queued);
            }

            // force update so visibility doesn't have a pop-in
            self.just_loaded.set(false);
            self.update_dynamic();
        }

        // wake up, it's time to draw some circles
        if Vars::state().rules.static_fog && !self.static_events.borrow().is_empty() {
            self.update_static();
        }
    }

    fn update_static(&self) {
        let events = std::mem::take(&mut *self.static_events.borrow_mut());
        let mut fog = self.fog.borrow_mut();
        let Some(fog) = fog.as_mut() else { return };
        for (x, y, rad, team) in events {
            if let Some(data) = fog[team as usize].as_mut() {
                circle(&mut data.static_data, x, y, rad);
            }
        }
    }

    fn update_dynamic(&self) {
        let mut cleared = [false; 256];

        let events = std::mem::take(&mut *self.dynamic_events.borrow_mut());
        let mut fog = self.fog.borrow_mut();
        let Some(fog) = fog.as_mut() else { return };

        // draw step
        for (x, y, rad, team) in events {
            if rad <= 0 {
                continue;
            }

            if let Some(data) = fog[team as usize].as_mut() {
                // clear the buffer, since it is being re-drawn
                if !cleared[team as usize] {
                    cleared[team as usize] = true;

                    data.write.clear();
                }

                // radius is always +1 to keep up with visuals
                circle(&mut data.write, x, y, rad + 1);
            }
        }

        // swap step
        for i in 0..256 {
            if cleared[i] {
                let data = fog[i].as_mut().unwrap();

                // swap buffers, flushing the data that was just drawn
                std::mem::swap(&mut data.read, &mut data.write);
            }
        }
    }
}

impl Default for FogControl {
    fn default() -> Self {
        Self::new()
    }
}

/// The `CustomChunk` side of `FogControl` ("static-fog-data").
struct FogChunk;

impl CustomChunk for FogChunk {
    fn write(&self, stream: &mut dyn DataOutput) -> io::Result<()> {
        let fc = Vars::fog_control();
        let fog = fc.fog.borrow();
        let fog = fog.as_ref().expect("NullPointerException: fog");
        let used = fog.iter().filter(|f| f.is_some()).count() as i32;

        stream.write_byte(used)?;
        stream.write_short(Vars::world().width())?;
        stream.write_short(Vars::world().height())?;

        for (i, slot) in fog.iter().enumerate() {
            if let Some(d) = slot {
                stream.write_byte(i as i32)?;
                let data = &d.static_data;
                let size = ww() * wh();

                let mut pos = 0;
                while pos < size {
                    let mut consecutives = 0;
                    let cur = data.get(pos);
                    while consecutives < 127 && pos < size {
                        if cur != data.get(pos) {
                            break;
                        }

                        consecutives += 1;
                        pos += 1;
                    }
                    let mask = if cur { 0b1000_0000 } else { 0 };
                    stream.write(mask | consecutives)?;
                }
            }
        }
        Ok(())
    }

    fn read(&self, stream: &mut dyn DataInput) -> io::Result<()> {
        let fc = Vars::fog_control();
        if fc.fog.borrow().is_none() {
            *fc.fog.borrow_mut() = Some(new_fog());
        }

        let teams = stream.read_unsigned_byte()?;
        let w = stream.read_short()? as i32;
        let h = stream.read_short()? as i32;
        let len = w * h;

        WW.with(|c| c.set(w));
        WH.with(|c| c.set(h));

        for _ in 0..teams {
            let team = stream.read_unsigned_byte()? as usize;
            let mut data = FogData::new(len);

            let mut pos = 0;
            while pos < len {
                let b = stream.read_byte()? as i32 & 0xff;
                let sign = (b & 0b1000_0000) != 0;
                let consec = b & 0b0111_1111;

                if sign {
                    data.static_data.set_range(pos, pos + consec);
                }
                pos += consec;
            }
            fc.fog.borrow_mut().as_mut().unwrap()[team] = Some(data);
        }
        Ok(())
    }

    fn should_write(&self) -> bool {
        let rules = &Vars::state().rules;
        rules.fog && rules.static_fog && Vars::fog_control().fog.borrow().is_some()
    }
}

fn circle(arr: &mut Bits, x: i32, y: i32, radius: i32) {
    let mut f = 1 - radius;
    let mut dd_fx = 1;
    let mut dd_fy = -2 * radius;
    let mut px = 0;
    let mut py = radius;

    hline(arr, x, x, y + radius);
    hline(arr, x, x, y - radius);
    hline(arr, x - radius, x + radius, y);

    while px < py {
        if f >= 0 {
            py -= 1;
            dd_fy += 2;
            f += dd_fy;
        }
        px += 1;
        dd_fx += 2;
        f += dd_fx;
        hline(arr, x - px, x + px, y + py);
        hline(arr, x - px, x + px, y - py);
        hline(arr, x - py, x + py, y + px);
        hline(arr, x - py, x + py, y - px);
    }
}

fn hline(arr: &mut Bits, mut x1: i32, mut x2: i32, y: i32) {
    if y < 0 || y >= wh() {
        return;
    }

    if x1 > x2 {
        std::mem::swap(&mut x1, &mut x2);
    }

    if x1 >= ww() {
        return;
    }
    if x2 < 0 {
        return;
    }

    if x1 < 0 {
        x1 = 0;
    }
    if x2 >= ww() {
        x2 = ww() - 1;
    }
    x2 += 1;
    let off = y * ww();

    arr.set_range(off + x1, off + x2);
}
