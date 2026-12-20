// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/HintsFragment.java

//! Port notes: `Hint` is a trait; `DefaultHint` is one struct built from closures (the Java enum constants), in the enum's order (`order() = ordinal()`).
//! `ui.hints.events` / `placedBlocks` are read by the hint closures through `Vars::ui().hints`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::input::key_code::KeyCode;
use arc_core::math::interp;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;
use arc_core::util::align::Align;

use crate::content::blocks::Blocks;
use crate::content::planets::Planets;
use crate::content::sector_presets::SectorPresets;
use crate::core::ui::UI;
use crate::game::event_type::{BlockBuildBeginEvent, BlockBuildEndEvent, BuildingCommandEvent, ResetEvent, Trigger};
use crate::game::team::Team;

use crate::input::binding::Binding;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::BlockT;
use crate::world::blocks::construct_block::ConstructBuild;
use crate::world::meta::block_flag::BlockFlag;
use crate::world::meta::env::Env;

const FOUT_TIME: f32 = 0.6;

pub const VISIBLE_DESKTOP: i32 = 1;
pub const VISIBLE_MOBILE: i32 = 2;
pub const VISIBLE_ALL: i32 = VISIBLE_DESKTOP | VISIBLE_MOBILE;

/// Hint interface for defining any sort of message appearing at the left.
pub trait Hint {
    /// Hint name for preference storage.
    fn name(&self) -> String;
    /// Displayed text.
    fn text(&self) -> String;
    /// @return true if hint objective is complete
    fn complete(&self) -> bool;
    /// @return whether the hint is ready to be shown
    fn show(&self) -> bool;
    /// @return order integer, determines priority
    fn order(&self) -> i32;
    /// @return whether this hint should be processed, used for platform splits
    fn valid(&self) -> bool;

    /// finishes the hint - it should not be shown again
    fn finish(&self) {
        Core::settings().put(&format!("{}-hint-done", self.name()), true);
    }

    /// @return whether the hint is finished - if true, it should not be shown again
    fn finished(&self) -> bool {
        Core::settings().get_bool_or(&format!("{}-hint-done", self.name()), false)
    }
}

type Boolf = Box<dyn Fn() -> bool>;

/// `HintsFragment.DefaultHint`
pub struct DefaultHint {
    name: &'static str,
    ordinal: i32,
    text: RefCell<Option<String>>,
    visibility: i32,
    finished: Cell<bool>,
    cached: Cell<bool>,
    complete: Boolf,
    shown: Boolf,
}

impl DefaultHint {
    fn new(name: &'static str, ordinal: i32, visibility: i32, shown: Option<Boolf>, complete: Boolf) -> Rc<DefaultHint> {
        Rc::new(DefaultHint { name, ordinal, text: RefCell::new(None), visibility, finished: Cell::new(false), cached: Cell::new(false), complete, shown: shown.unwrap_or_else(|| Box::new(|| true)) })
    }

    /// `DefaultHint.values()`
    pub fn values() -> Vec<Rc<dyn Hint>> {
        let mut out: Vec<Rc<DefaultHint>> = Vec::new();
        let mut add = |name: &'static str, visibility: i32, shown: Option<Boolf>, complete: Boolf| {
            let o = out.len() as i32;
            out.push(DefaultHint::new(name, o, visibility, shown, complete));
        };
        let b = |f: fn() -> bool| -> Boolf { Box::new(f) };

        add("desktopMove", VISIBLE_DESKTOP, None, Box::new(|| Core::input().axis_bind(&Binding::move_x()) != 0.0 || Core::input().axis_bind(&Binding::move_y()) != 0.0));
        add("zoom", VISIBLE_DESKTOP, None, Box::new(|| Core::input().axis(KeyCode::scroll) != 0.0));
        add("breaking", VISIBLE_ALL, Some(Box::new(|| is_tutorial() && Vars::state().rules.default_team.data().get_count(Blocks::conveyor()) > 5)), Box::new(|| events_contains("break")));
        add("desktopShoot", VISIBLE_DESKTOP, Some(Box::new(|| is_serpulo() && Vars::state().enemies > 0)), Box::new(|| Vars::player().shooting()));
        add("depositItems", VISIBLE_ALL, Some(Box::new(|| !Vars::player().dead() && Vars::player().unit().is_some_and(|u| u.has_item()))), Box::new(|| !Vars::player().dead() && !Vars::player().unit().is_some_and(|u| u.has_item())));
        add("desktopPause", VISIBLE_DESKTOP, Some(Box::new(|| is_tutorial() && !Vars::net().active() && Vars::state().wave >= 2)), Box::new(|| Core::input().key_tap_bind(&Binding::pause())));
        add(
            "unitControl",
            VISIBLE_ALL,
            Some(Box::new(|| is_serpulo() && Vars::state().rules.default_team.data().units.borrow().len() > 2 && !Vars::net().active() && !Vars::player().dead())),
            Box::new(|| !Vars::player().dead() && Vars::player().unit().is_some_and(|u| !u.spawned_by_core())),
        );
        add(
            "unitSelectControl",
            VISIBLE_ALL,
            // if the player is on fungal pass or has *ever* played fungal pass, don't show this hint, it's redundant.
            // in general, this should only be necessary if the player is doing a custom game or sequence-broke somehow
            Some(Box::new(|| {
                let state = Vars::state();
                is_serpulo()
                    && state.rules.default_team.data().units.borrow().len() > 3
                    && !Vars::net().active()
                    && !Vars::player().dead()
                    && !state.get_sector().is_some_and(|s| s.preset.get().is_some_and(|p| std::ptr::eq(p, SectorPresets::fungal_pass())))
                    && !SectorPresets::fungal_pass().sector().save.borrow().is_none()
            })),
            Box::new(|| {
                let input = Vars::control().input();
                input.command_mode.get()
                    && input.selected_units.borrow().first().is_some_and(|u| {
                        u.controller_ref().is_some_and(|c| (*c).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>().is_some_and(|ai| ai.target_pos.borrow().is_some()))
                    })
            }),
        );
        add("respawn", VISIBLE_MOBILE, Some(Box::new(|| !Vars::player().dead() && Vars::player().unit().is_some_and(|u| !u.spawned_by_core()))), Box::new(|| !Vars::player().dead() && Vars::player().unit().is_some_and(|u| u.spawned_by_core())));
        add(
            "launch",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let rules = &Vars::state().rules;
                (is_tutorial() || rules.sector.as_ref().is_some_and(|s| std::ptr::eq(&**s, &*SectorPresets::onset().sector()))) && rules.sector.as_ref().is_some_and(|s| s.is_captured())
            })),
            Box::new(|| Vars::ui().planet.borrow().as_ref().is_some_and(|p| p.is_shown())),
        );
        add(
            "schematicSelect",
            VISIBLE_DESKTOP,
            Some(Box::new(|| placed_contains(Blocks::router()) || placed_contains(Blocks::duct_router()))),
            Box::new(|| Core::input().key_release_bind(&Binding::schematic_select()) || Core::input().key_tap_bind(&Binding::pick())),
        );
        add(
            "conveyorPathfind",
            VISIBLE_ALL,
            Some(Box::new(|| crate::input::input_handler::InputHandler::block().is_some_and(|b| same(b, Blocks::titanium_conveyor())))),
            Box::new(|| Core::input().key_release_bind(&Binding::diagonal_placement()) || (Vars::mobile() && Core::settings().get_bool("swapdiagonal"))),
        );
        add("boost", VISIBLE_DESKTOP, Some(Box::new(|| !Vars::player().dead() && Vars::player().unit().is_some_and(|u| u.type_().can_boost.get()))), Box::new(|| Core::input().key_down_bind(&Binding::boost())));
        add(
            "blockInfo",
            VISIBLE_ALL,
            Some(Box::new(|| crate::input::input_handler::InputHandler::block().is_some_and(|b| same(b, Blocks::graphite_press())))),
            Box::new(|| Vars::ui().content.borrow().as_ref().is_some_and(|c| c.dialog.is_shown())),
        );
        add("derelict", VISIBLE_ALL, Some(Box::new(|| events_contains("derelictmouse") && !is_tutorial())), Box::new(|| events_contains("derelictbreak")));
        add(
            "payloadPickup",
            VISIBLE_ALL,
            Some(Box::new(|| is_serpulo() && !Vars::player().dead() && Vars::player().unit().and_then(|u| u.as_payloadc().map(|p| p.payloads().is_empty())).unwrap_or(false))),
            Box::new(|| Vars::player().unit().and_then(|u| u.as_payloadc().map(|p| !p.payloads().is_empty())).unwrap_or(false)),
        );
        add(
            "payloadDrop",
            VISIBLE_ALL,
            Some(Box::new(|| !Vars::player().dead() && Vars::player().unit().and_then(|u| u.as_payloadc().map(|p| !p.payloads().is_empty())).unwrap_or(false))),
            Box::new(|| Vars::player().unit().and_then(|u| u.as_payloadc().map(|p| p.payloads().is_empty())).unwrap_or(false)),
        );
        add(
            "waveFire",
            VISIBLE_ALL,
            Some(Box::new(|| events_contains("fire") && crate::ctype::unlockable_content::UnlockableExt::unlocked_now(Blocks::wave()))),
            Box::new(|| !Vars::indexer().get_flagged(Vars::state().rules.default_team, BlockFlag::extinguisher).is_empty()),
        );
        add("rebuildSelect", VISIBLE_ALL, Some(Box::new(|| Vars::state().rules.default_team.data().plans.borrow().len() >= 10)), Box::new(|| Vars::control().input().is_rebuild_selecting()));
        add(
            "guardian",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let state = Vars::state();
                state.boss().is_some_and(|b| is_serpulo() && b.armor() >= 4.0 && crate::ctype::unlockable_content::UnlockableExt::unlocked(Blocks::salvo()) && !b.is_flying())
            })),
            Box::new(|| Vars::state().boss().is_none()),
        );
        add("cannotUpgrade", VISIBLE_ALL, Some(Box::new(|| events_contains("cannotupgrade"))), Box::new(|| false));
        add(
            "factoryControl",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let state = Vars::state();
                !(state.is_campaign() && state.rules.sector.as_ref().is_some_and(|s| s.preset.get().is_some_and(|p| std::ptr::eq(p, SectorPresets::onset()))))
                    && state.rules.default_team.data().get_buildings(Blocks::tank_fabricator()).len() + state.rules.default_team.data().get_buildings(Blocks::ground_factory()).len() > 0
            })),
            Box::new(|| events_contains("factorycontrol")),
        );
        add(
            "coreUpgrade",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let state = Vars::state();
                state.is_campaign()
                    && state.rules.sector.as_ref().is_some_and(|s| std::ptr::eq(s.planet, Planets::serpulo()))
                    && crate::ctype::unlockable_content::UnlockableExt::unlocked(Blocks::core_foundation())
                    && state.rules.default_team.core().is_some_and(|c| same(c.block(), Blocks::core_shard()) && c.items().as_ref().is_some_and(|i| i.has_stacks(&Blocks::core_foundation().requirements.borrow())))
            })),
            Box::new(|| placed_contains(Blocks::core_foundation())),
        );
        add(
            "serpuloCoreZone",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let state = Vars::state();
                state.is_campaign()
                    && state.get_planet().is_some_and(|p| std::ptr::eq(p, Planets::serpulo()))
                    && Vars::indexer().is_block_present(Blocks::core_zone())
                    && (!state.rules.attack_mode
                        || state.stats.get_destroyed(Blocks::core_shard()) + state.stats.get_destroyed(Blocks::core_foundation()) + state.stats.get_destroyed(Blocks::core_nucleus()) > 0)
            })),
            Box::new(|| Vars::state().rules.default_team.data().cores.borrow().len() > 1),
        );
        add(
            "presetLaunch",
            VISIBLE_ALL,
            Some(Box::new(|| Vars::state().is_campaign() && Vars::state().get_sector().is_some_and(|s| s.preset.get().is_none()))),
            Box::new(|| Vars::state().is_campaign() && Vars::state().get_sector().is_some_and(|s| s.preset.get().is_some_and(|p| std::ptr::eq(p, SectorPresets::frozen_forest())))),
        );
        add(
            "presetDifficulty",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let state = Vars::state();
                state.is_campaign()
                    && state.get_sector().is_some_and(|s| s.preset.get().is_none() && s.threat.get() >= 0.5)
                    // appear only when the player hasn't progressed much in the game yet
                    && !SectorPresets::tar_fields().sector().is_captured()
            })),
            Box::new(|| Vars::state().is_campaign() && Vars::state().get_sector().is_some_and(|s| s.preset.get().is_some())),
        );
        add(
            "coreIncinerate",
            VISIBLE_ALL,
            Some(Box::new(|| {
                let state = Vars::state();
                state.is_campaign()
                    && state.rules.default_team.core().is_some_and(|c| c.items().as_ref().is_some_and(|i| i.get(crate::content::items::Items::copper()) >= c.find_class::<crate::world::blocks::storage::core_block::CoreBuild>().map_or(0, |b| b.storage_capacity.get()) - 10))
            })),
            Box::new(|| false),
        );
        let _ = b;
        out.into_iter().map(|h| h as Rc<dyn Hint>).collect()
    }
}

fn same(a: &dyn BlockT, b: &dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

fn is_tutorial() -> bool {
    let rules = &Vars::state().rules;
    rules.sector.as_ref().is_some_and(|s| std::ptr::eq(&**s, &*SectorPresets::ground_zero().sector()))
}

fn is_serpulo() -> bool {
    !Vars::state().rules.has_env(Env::scorching)
}

fn events_contains(name: &str) -> bool {
    Vars::ui().hints.borrow().as_ref().is_some_and(|h| h.s.events.borrow().iter().any(|e| e == name))
}

fn placed_contains(block: &dyn BlockT) -> bool {
    Vars::ui().hints.borrow().as_ref().is_some_and(|h| h.s.placed_blocks.borrow().iter().any(|b| same(*b, block)))
}

impl Hint for DefaultHint {
    fn name(&self) -> String {
        self.name.to_string()
    }

    fn finished(&self) -> bool {
        if !self.cached.get() {
            self.cached.set(true);
            self.finished.set(Core::settings().get_bool_or(&format!("{}-hint-done", self.name), false));
        }
        self.finished.get()
    }

    fn finish(&self) {
        self.finished.set(true);
        Core::settings().put(&format!("{}-hint-done", self.name), true);
    }

    fn text(&self) -> String {
        if self.text.borrow().is_none() {
            let bundle = Core::bundle();
            let mut text = if Vars::mobile() && bundle.has(&format!("hint.{}.mobile", self.name)) { bundle.get(&format!("hint.{}.mobile", self.name)) } else { bundle.get(&format!("hint.{}", self.name)) };
            if !Vars::mobile() {
                text = text.replace("tap", "click").replace("Tap", "Click");
            }
            *self.text.borrow_mut() = Some(text);
        }
        UI::format_icons(self.text.borrow().as_ref().unwrap())
    }

    fn complete(&self) -> bool {
        (self.complete)()
    }

    fn show(&self) -> bool {
        // no dependencies
        (self.shown)()
    }

    fn order(&self) -> i32 {
        self.ordinal
    }

    fn valid(&self) -> bool {
        (Vars::mobile() && (self.visibility & VISIBLE_MOBILE) != 0) || (!Vars::mobile() && (self.visibility & VISIBLE_DESKTOP) != 0)
    }
}

struct State {
    /// All hints to be displayed in the game.
    hints: RefCell<Vec<Rc<dyn Hint>>>,
    current: RefCell<Option<Rc<dyn Hint>>>,
    group: Rc<WidgetGroup>,
    events: RefCell<Vec<String>>,
    placed_blocks: RefCell<Vec<&'static dyn BlockT>>,
    last: RefCell<Option<Rc<Table>>>,
}

/// `HintsFragment`
pub struct HintsFragment {
    s: Rc<State>,
}

impl Default for HintsFragment {
    fn default() -> Self {
        Self::new()
    }
}

impl HintsFragment {
    /// `new HintsFragment()`
    pub fn new() -> HintsFragment {
        HintsFragment {
            s: Rc::new(State {
                hints: RefCell::new(DefaultHint::values()),
                current: RefCell::new(None),
                group: WidgetGroup::create(vec![]),
                events: RefCell::new(Vec::new()),
                placed_blocks: RefCell::new(Vec::new()),
                last: RefCell::new(None),
            }),
        }
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let s = self.s.clone();
        s.group.set_fill_parent(true);
        s.group.set_touchable(Touchable::childrenOnly);
        s.group.visible_by(Rc::new(|| Core::settings().get_bool_or("hints", true) && Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown())));
        {
            let s2 = s.clone();
            s.group.update(Rc::new(move || {
                let current = s2.current.borrow().clone();
                if let Some(current) = current {
                    // current got completed
                    if current.complete() {
                        Self::complete(&s2);
                    } else if !current.show() {
                        // current became hidden
                        Self::hide(&s2);
                    }
                } else if !s2.hints.borrow().is_empty() {
                    // check one hint each frame to see if it should be shown.
                    let hint = s2.hints.borrow().iter().find(|h| h.show()).cloned();
                    match hint {
                        Some(h) if h.complete() => {
                            s2.hints.borrow_mut().retain(|x| !Rc::ptr_eq(x, &h));
                        }
                        Some(h) if !Vars::renderer().is_cutscene() && Vars::state().is_game() && crate::game::saves::Saves::instance().get_total_playtime() > 8000 => {
                            Self::display(&s2, h);
                        }
                        _ => {
                            // moused over a derelict structure
                            let input = Core::input();
                            let build = Vars::world().build_world(input.mouse_world_x(), input.mouse_world_y());
                            if build.is_some_and(|b| std::ptr::eq(b.team(), Team::derelict())) {
                                s2.events.borrow_mut().push("derelictmouse".to_string());
                            }
                        }
                    }
                }
            }));
        }
        parent.add_child(s.group.clone() as ElementRef);

        Self::check_next(&s);

        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |event: &BlockBuildEndEvent| {
                let mine = match (&event.unit, Vars::player().unit()) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, &b),
                    (None, None) => true,
                    _ => false,
                };
                if !event.breaking && mine {
                    s2.placed_blocks.borrow_mut().push(event.tile.block());
                }

                if event.breaking {
                    s2.events.borrow_mut().push("break".to_string());
                }
            }));
        }

        {
            let s2 = s.clone();
            std::mem::forget(Events::run(Trigger::cannotUpgrade, move || s2.events.borrow_mut().push("cannotupgrade".to_string())));
            let s2 = s.clone();
            std::mem::forget(Events::run(Trigger::fireCreate, move || s2.events.borrow_mut().push("fire".to_string())));
            let s2 = s.clone();
            std::mem::forget(Events::on(move |_: &ResetEvent| {
                s2.placed_blocks.borrow_mut().clear();
                s2.events.borrow_mut().clear();
            }));
            let s2 = s.clone();
            std::mem::forget(Events::on(move |e: &BuildingCommandEvent| {
                if e.building.find_class::<crate::world::blocks::payloads::payload_block::PayloadBlockBuild>().is_some() {
                    s2.events.borrow_mut().push("factorycontrol".to_string());
                }
            }));
            let s2 = s.clone();
            std::mem::forget(Events::on(move |e: &BlockBuildBeginEvent| {
                let mine = match (&e.unit, Vars::player().unit()) {
                    (Some(a), Some(b)) => Rc::ptr_eq(a, &b),
                    (None, None) => true,
                    _ => false,
                };
                if mine {
                    let derelict = e.tile.build().and_then(|b| b.find_class::<ConstructBuild>().and_then(|c| c.prev_build.borrow().clone())).is_some_and(|v| v.iter().any(|b| std::ptr::eq(b.team(), Team::derelict())));
                    if derelict {
                        s2.events.borrow_mut().push("derelictbreak".to_string());
                    }
                }
            }));
        }
    }

    /// `checkNext()`
    fn check_next(s: &Rc<State>) {
        if s.current.borrow().is_some() {
            return;
        }

        s.hints.borrow_mut().retain(|h| !(!h.valid() || h.finished() || (h.show() && h.complete())));
        // stable sort by order
        s.hints.borrow_mut().sort_by_key(|h| h.order());

        let first = s.hints.borrow().iter().find(|h| h.show()).cloned();
        if let Some(first) = first {
            if !Vars::renderer().is_cutscene() && Vars::state().is_game() {
                s.hints.borrow_mut().retain(|x| !Rc::ptr_eq(x, &first));
                Self::display(s, first);
            }
        }
    }

    /// `display(Hint hint)`
    fn display(s: &Rc<State>, hint: Rc<dyn Hint>) {
        if s.current.borrow().is_some() {
            return;
        }

        let s2 = s.clone();
        let text = hint.text();
        Table::fill_group_table(&*s.group, None, move |t| {
            *s2.last.borrow_mut() = Some(t.clone());
            t.left();
            t.table_background_cons(Some(Styles::black5()), move |cont| {
                cont.actions(vec![Actions::alpha(0.0), Actions::alpha_interp(1.0, 1.0, Some(&interp::smooth))]);
                cont.margin(6.0).add_str(&text).width(if Vars::mobile() { 270.0 } else { 400.0 }).left().label_align(Align::left).wrap();
            });
            t.row();
            let s3 = s2.clone();
            t.button_style("@hint.skip", Styles::nonet(), Some(Rc::new(move || {
                if s3.current.borrow().is_some() {
                    Self::complete(&s3);
                }
            })))
            .size_wh(112.0, 40.0)
            .left();
        });

        *s.current.borrow_mut() = Some(hint);
    }

    /// Completes and hides the current hint.
    fn complete(s: &Rc<State>) {
        let current = s.current.borrow().clone();
        let Some(current) = current else { return };

        current.finish();
        s.hints.borrow_mut().retain(|x| !Rc::ptr_eq(x, &current));

        Self::hide(s);
    }

    /// Hides the current hint, but does not complete it.
    fn hide(s: &Rc<State>) {
        // hide previous child if found
        let last = s.last.borrow().clone();
        if let Some(last) = last {
            last.actions(vec![
                Actions::parallel(vec![
                    Actions::alpha_interp(0.0, FOUT_TIME, Some(&interp::smooth)),
                    Actions::translate_by_interp(0.0, Scl::scl(-200.0), FOUT_TIME, Some(&interp::smooth)),
                ]),
                Actions::remove(),
            ]);
        }
        // check for next hint to display immediately
        *s.current.borrow_mut() = None;
        *s.last.borrow_mut() = None;
        Self::check_next(s);
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.s.current.borrow().is_some()
    }
}
