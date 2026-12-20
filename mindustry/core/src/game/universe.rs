// port of: Mindustry-160.8/core/src/mindustry/game/Universe.java

//! Updates and handles state of the campaign universe. Has no relevance to other gamemodes.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::math::mathf::Mathf;
use arc_core::util::time::Time;

use crate::game::event_type::{SectorCaptureEvent, TurnEvent};
use crate::game::schematic::Schematic;
use crate::type_::item_seq::ItemSeq;
use crate::type_::planet::Planet;
use crate::vars::Vars;
use crate::world::blocks::storage::core_block::CoreBlock;

pub struct Universe {
    seconds: Cell<i32>,
    net_seconds: Cell<i32>,
    second_counter: Cell<f32>,
    turn: Cell<i32>,
    turn_counter: Cell<f32>,

    last_loadout: RefCell<Option<Rc<Schematic>>>,
    last_launch_resources: RefCell<ItemSeq>,
}

impl Universe {
    pub fn new() -> Universe {
        let u = Universe {
            seconds: Cell::new(0),
            net_seconds: Cell::new(0),
            second_counter: Cell::new(0.0),
            turn: Cell::new(0),
            turn_counter: Cell::new(0.0),
            last_loadout: RefCell::new(None),
            last_launch_resources: RefCell::new(ItemSeq::new()),
        };
        u.load();

        // update base coverage on capture
        Events::on::<SectorCaptureEvent>(|_e| {
            if !Vars::net().client() && Vars::state().is_campaign() {
                if let Some(s) = Vars::state().get_sector() {
                    s.planet.update_base_coverage();
                }
            }
        });
        u
    }

    /// Update regardless of whether the player is in the campaign.
    pub fn update_global(&self) {
        for planet in Vars::content().planets() {
            // update all parentless planets (solar system root), regardless of which one the player is in
            if planet.parent.get().is_none() {
                self.update_planet(planet);
            }
        }
    }

    pub fn turn(&self) -> i32 {
        self.turn.get()
    }

    fn update_planet(&self, planet: &'static Planet) {
        let mut pos = arc_core::math::geom::vec3::Vec3::default();
        planet.add_parent_offset(&mut pos);
        if let Some(par) = planet.parent.get() {
            use arc_core::math::geom::vector::Vector;
            pos.add(&par.position.get());
        }
        planet.position.set(pos);
        let children = planet.children.borrow().clone();
        for child in children {
            self.update_planet(child);
        }
    }

    /// Update planet rotations, global time and relevant state.
    pub fn update(&self) {
        // only update time when not in multiplayer
        if !Vars::net().client() {
            self.second_counter.set(self.second_counter.get() + Time::get().delta / 60.0);
            self.turn_counter.set(self.turn_counter.get() + Time::get().delta);

            // auto-run turns
            if self.turn_counter.get() >= Vars::turnDuration {
                self.turn_counter.set(0.0);
                self.run_turn();
            }

            if self.second_counter.get() >= 1.0 {
                self.seconds.set(self.seconds.get() + self.second_counter.get() as i32);
                self.second_counter.set(self.second_counter.get() % 1.0);

                // save every few seconds
                if self.seconds.get() % 10 == 1 {
                    self.save();
                }
            }
        }

        let state = Vars::state();
        if state.has_sector() {
            let sector = state.get_sector().unwrap();
            let planet = sector.planet;
            if planet.update_lighting.get() && !sector.preset.get().is_some_and(|p| p.no_lighting.get()) {
                // update sector light
                let light = sector.get_light();
                let alpha = Mathf::clamp(
                    Mathf::map(light, planet.light_src_from.get(), planet.light_src_to.get(), planet.light_dst_from.get(), planet.light_dst_to.get()),
                    0.0,
                    1.0,
                );

                // assign and map so darkness is not 100% dark
                state.rules.ambient_light.a = 1.0 - alpha;
                state.rules.lighting = !Mathf::equal(alpha, 1.0);
            }
        }
    }

    pub fn clear_loadout_info(&self) {
        *self.last_loadout.borrow_mut() = None;
        *self.last_launch_resources.borrow_mut() = ItemSeq::new();
        let s = Core::settings();
        s.remove("launch-resources-seq");
        s.remove("lastloadout-core-shard");
        s.remove("lastloadout-core-nucleus");
        s.remove("lastloadout-core-foundation");
    }

    /// `getLaunchResources()`
    pub fn get_launch_resources(&self) -> ItemSeq {
        let v = Core::settings().get_json("launch-resources-seq", Some(&crate::type_::item_seq::ITEM_SEQ_CLASS), || arc_core::rt::reflect::Value::obj(ItemSeq::new()));
        let seq = match v {
            arc_core::rt::reflect::Value::Obj(o) => o.borrow().downcast_ref::<ItemSeq>().expect("ItemSeq").clone(),
            _ => ItemSeq::new(),
        };
        *self.last_launch_resources.borrow_mut() = seq.clone();
        seq
    }

    /// `updateLaunchResources(ItemSeq stacks)`
    pub fn update_launch_resources(&self, stacks: ItemSeq) {
        Core::settings().put_json("launch-resources-seq", &arc_core::rt::reflect::Value::obj(stacks.clone()));
        *self.last_launch_resources.borrow_mut() = stacks;
    }

    /// Updates selected loadout for future deployment. Creates an empty schematic with a single core block.
    pub fn update_loadout(&self, block: &'static CoreBlock) {
        let size = block.size.get();
        let schem = Schematic::new(
            vec![crate::game::schematic::Stile::new(block, 0, 0, None, 0)],
            arc_core::struct_::string_map::StringMap::new(),
            size,
            size,
        );
        self.update_loadout_schem(block, Rc::new(schem));
    }

    /// Updates selected loadout for future deployment.
    pub fn update_loadout_schem(&self, block: &'static CoreBlock, schem: Rc<Schematic>) {
        Core::settings().put(
            &format!("lastloadout-{}", block.name),
            schem.file.as_ref().map_or(String::new(), |f| f.name_without_extension()),
        );
        *self.last_loadout.borrow_mut() = Some(schem);
    }

    /// @return the last selected loadout for this specific core type.
    /// `getLoadout(CoreBlock core)`
    pub fn get_loadout(&self, core: &'static CoreBlock) -> Option<Rc<Schematic>> {
        // for tools - schem
        let Some(schematics) = Vars::schematics_opt() else { return Some(crate::content::loadouts::Loadouts::basic_shard()) };

        // find last used loadout file name
        let file = Core::settings().get_string_or(&format!("lastloadout-{}", core.name), Some("")).unwrap_or_default();

        // use default (first) schematic if not found
        let all = schematics.get_loadouts(core);
        let schem = all.iter().find(|s| s.file.as_ref().is_some_and(|f| f.name_without_extension() == file)).cloned();

        schem.or_else(|| all.first().cloned())
    }

    /// `getLastLoadout()`
    pub fn get_last_loadout(&self) -> Rc<Schematic> {
        if self.last_loadout.borrow().is_none() {
            let state = Vars::state();
            let l = match state.rules.sector.as_ref().and_then(|s| s.planet.generator.get()) {
                Some(g) => g.pg().basic.default_loadout.borrow().clone().expect("NullPointerException: defaultLoadout"),
                None => crate::content::loadouts::Loadouts::basic_shard(),
            };
            *self.last_loadout.borrow_mut() = Some(l);
        }
        self.last_loadout.borrow().clone().unwrap()
    }

    /// Runs possible events. Resets event counter.
    pub fn run_turn(&self) {
        self.turn.set(self.turn.get() + 1);

        let new_seconds_passed = (Vars::turnDuration / 60.0) as i32;
        let state = Vars::state();
        let current = state.get_planet();

        // update relevant sectors
        for planet in Vars::content().planets() {
            // do not update other planets
            if let Some(cur) = current {
                if !std::ptr::eq(cur, planet) && !cur.update_group.borrow().iter().any(|p| std::ptr::eq(*p, planet)) && !planet.update_group.borrow().iter().any(|p| std::ptr::eq(*p, cur)) {
                    continue;
                }
            }

            let sectors: Vec<Rc<crate::type_::sector::Sector>> = planet.sectors.borrow().clone();
            let legacy = planet.campaign_rules.borrow().legacy_launch_pads;

            if legacy {
                // first pass: clear import stats
                for sector in &sectors {
                    if sector.has_base() && !sector.is_being_played() {
                        sector.info.borrow_mut().last_imported.clear();
                    }
                }

                // second pass: update export & import statistics
                for sector in &sectors {
                    if sector.has_base() && !sector.is_being_played() && !sector.is_attacked() {
                        // export to another sector
                        let dest = sector.info.borrow().destination.clone();
                        if let Some(to) = dest {
                            if to.has_base() && std::ptr::eq(to.planet, planet) {
                                let mut items = ItemSeq::new();
                                // calculated exported items to this sector
                                sector.info.borrow().export.each(|item, stat| items.add_amount(item.0, (stat.mean * new_seconds_passed as f32) as i32));
                                to.add_items(&items);
                                to.info.borrow_mut().last_imported.add_seq(&items);
                            }
                        }
                    }
                }
            }

            // third pass: everything else
            for sector in &sectors {
                if !sector.has_base() {
                    continue;
                }

                if sector.info.borrow().import_rate_cache.is_some() {
                    crate::type_::sector::Sector::refresh_import_rates(sector, planet);
                }

                // if it is being attacked, capture time is 0; otherwise, increment the timer
                if sector.is_attacked() {
                    sector.info.borrow_mut().minutes_captured = 0.0;
                } else {
                    sector.info.borrow_mut().minutes_captured += Vars::turnDuration / 60.0 / 60.0;
                }

                // attacked sectors are frozen in time; don't update those
                if sector.is_attacked() {
                    continue;
                }

                // increment seconds passed for this sector by the time that just passed with this turn
                if !sector.is_being_played() {
                    {
                        let mut info = sector.info.borrow_mut();

                        // add production, making sure that it's capped
                        let mut adds: Vec<(&'static crate::type_::item::Item, i32)> = Vec::new();
                        info.production.each(|item, stat| adds.push((item.0, (stat.mean * new_seconds_passed as f32) as i32)));
                        for (item, amount) in adds {
                            let cap = info.storage_capacity - info.items.get(item);
                            info.items.add_amount(item, amount.min(cap));
                        }

                        if legacy {
                            let mut caps: Vec<(&'static crate::type_::item::Item, f32)> = Vec::new();
                            for (item, stat) in info.export.entries() {
                                let neg_prod = info.production.get(item).is_none_or(|p| p.mean < 0.0);
                                if info.items.get(item.0) <= 0 && neg_prod && stat.mean > 0.0 {
                                    // cap export by import when production is negative.
                                    // TODO remove
                                    caps.push((item.0, (info.last_imported.get(item.0) as f32 / new_seconds_passed as f32).min(stat.mean)));
                                }
                            }
                            for (item, mean) in caps {
                                if let Some(st) = info.export.get_mut(&crate::game::sector_info::ItemKey(item)) {
                                    st.mean = mean;
                                }
                            }
                        }

                        // prevent negative values with unloaders
                        info.items.check_negative();
                    }

                    sector.save_info();
                }

                // queue random invasions
                let (min_captured, has_spawns) = {
                    let i = sector.info.borrow();
                    (i.minutes_captured, i.has_spawns)
                };
                if sector.planet.campaign_rules.borrow().sector_invasion && min_captured > Vars::invasionGracePeriod && has_spawns {
                    let count = sector.near().count(|s| s.has_enemy_base() && !s.has_base() && s.preset.get().is_none_or(|p| !p.require_unlock.get()));

                    // invasion chance depends on # of nearby bases
                    if count > 0 && Mathf::chance((Vars::baseInvasionChance * (0.8 + (count - 1) as f32 * 0.3)) as f64) {
                        let (win_wave, wave) = {
                            let i = sector.info.borrow();
                            (i.win_wave, i.wave)
                        };
                        let wave_max = win_wave.max(if sector.is_being_played() { state.wave } else { wave }) + Mathf::random_int_range(2, 4) * 5;

                        // assign invasion-related things
                        if sector.is_being_played() {
                            let st = Vars::state();
                            st.rules.win_wave = wave_max;
                            st.rules.waves = true;
                            st.rules.attack_mode = false;
                            // enabling waves may force changes in campaign rules
                            let cr = planet.campaign_rules.borrow().clone();
                            cr.apply(planet, &mut st.rules);
                            // update rules in multiplayer
                            if Vars::net().server() {
                                crate::gen_::call::Call::set_rules(st.rules.clone());
                            }
                        } else {
                            {
                                let mut i = sector.info.borrow_mut();
                                i.win_wave = wave_max;
                                i.waves = true;
                                i.attack = false;
                            }
                            sector.save_info();
                        }

                        Events::fire(&crate::game::event_type::SectorInvasionEvent { sector: sector.clone() });
                    }
                }
            }
        }

        Events::fire(&TurnEvent);

        self.save();
    }

    pub fn update_net_seconds(&self, value: i32) {
        self.net_seconds.set(value);
    }

    pub fn seconds_mod(&self, mod_: f32, scale: f32) -> f32 {
        (self.seconds() as f32 / scale) % mod_
    }

    pub fn seconds(&self) -> i32 {
        // use networked seconds when playing as client
        if Vars::net().client() { self.net_seconds.get() } else { self.seconds.get() }
    }

    pub fn set_seconds(&self, seconds: f32) {
        self.seconds.set(seconds as i32);
        self.second_counter.set(seconds - self.seconds.get() as f32);

        self.save();
    }

    pub fn secondsf(&self) -> f32 {
        self.seconds() as f32 + self.second_counter.get()
    }

    fn save(&self) {
        let s = Core::settings();
        s.put_int("utimei", self.seconds.get());
        s.put_int("turn", self.turn.get());
    }

    fn load(&self) {
        let s = Core::settings();
        self.seconds.set(s.get_int("utimei"));
        self.turn.set(s.get_int("turn"));
    }
}

impl Default for Universe {
    fn default() -> Self {
        Self::new()
    }
}
