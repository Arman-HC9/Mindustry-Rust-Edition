// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/GameOverDialog.java


use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::math::interp;
use arc_core::math::mathf::Mathf;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::time::Time;
use arc_ext_flabel::flabel::f_label::FLabel;

use crate::core::game_state::State;
use crate::game::event_type::{LoseEvent, ResetEvent, WinEvent};
use crate::game::team::Team;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct S {
    winner: Cell<Option<&'static Team>>,
    hud_shown: Cell<bool>,
}

/// `GameOverDialog`
pub struct GameOverDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<S>,
}

impl GameOverDialog {
    /// `new GameOverDialog()`
    pub fn new() -> GameOverDialog {
        let dialog = BaseDialog::new("@gameover");
        dialog.set_fill_parent(true);
        let s = Rc::new(S { winner: Cell::new(None), hud_shown: Cell::new(true) });

        dialog.title_table.remove();

        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
                        s2.hud_shown.set(h.shown_field());
                        h.set_shown(false);
                    }
                    Self::rebuild(&d, &s2);
                }
            }));
        }

        {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || {
                if let Some(h) = Vars::ui().hudfrag.borrow().as_ref() {
                    h.set_shown(s2.hud_shown.get());
                }
            }));
        }

        let dw = Rc::downgrade(&dialog);
        std::mem::forget(Events::on(move |_: &ResetEvent| {
            if let Some(d) = dw.upgrade() {
                d.hide();
            }
        }));

        GameOverDialog { dialog, s }
    }

    /// `show(Team winner)`
    pub fn show_winner(&self, winner: Option<&'static Team>) {
        self.s.winner.set(winner);
        Vars::state().after_game_over = true;
        self.dialog.show();
        if winner.is_some_and(|w| std::ptr::eq(w, Vars::player().team())) {
            Events::fire(&WinEvent);
        } else {
            Events::fire(&LoseEvent);
        }
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.dialog.is_shown()
    }

    /// `rebuild()`
    fn rebuild(dialog: &Rc<BaseDialog>, s: &Rc<S>) {
        dialog.buttons.clear();
        dialog.cont.clear();

        dialog.buttons.margin(10.0);

        let winner = s.winner.get();
        dialog
            .cont
            .table_cons(move |t| {
                let state = Vars::state();
                if let (true, Some(w)) = (state.rules.pvp, winner) {
                    t.add_str(&Core::bundle().format("gameover.pvp", &[FmtArg::Str(w.colored_name())])).center().pad(6.0);
                } else {
                    t.add_str(&if state.is_campaign() {
                        Core::bundle().format("sector.lost", &[FmtArg::Str(state.get_sector().map(|s| s.name()).unwrap_or_default())])
                    } else {
                        "@gameover".to_string()
                    })
                    .center()
                    .pad(6.0);
                }
                t.row();

                if Vars::control().is_high_score() {
                    t.add_str("@highscore").pad(6.0);
                    t.row();
                }

                t.pane_cons(|p| {
                    p.margin(13.0);
                    p.left().defaults().left();
                    p.set_background(Some(Styles::black3()));

                    p.table_cons(|stats| {
                        let state = Vars::state();
                        if state.rules.waves {
                            Self::add_stat(stats, &Core::bundle().get("stats.wave"), state.stats.waves_lasted, 0.0);
                        }
                        Self::add_stat(stats, &Core::bundle().get("stats.unitsCreated"), state.stats.units_created, 0.05);
                        Self::add_stat(stats, &Core::bundle().get("stats.enemiesDestroyed"), state.stats.enemy_units_destroyed, 0.1);
                        Self::add_stat(stats, &Core::bundle().get("stats.built"), state.stats.buildings_built, 0.15);
                        Self::add_stat(stats, &Core::bundle().get("stats.destroyed"), state.stats.buildings_destroyed, 0.2);
                        Self::add_stat(stats, &Core::bundle().get("stats.deconstructed"), state.stats.buildings_deconstructed, 0.25);
                    })
                    .top()
                    .grow()
                    .row();

                    if let Some(cur) = Vars::control().saves.get_current() {
                        p.table_cons(move |pt| {
                            pt.add(FLabel::new(&Core::bundle().get("stats.playtime"))).left().pad(5.0).grow_x();
                            pt.add(FLabel::new(&format!("[accent]{}", cur.get_play_time()))).right().pad(5.0);
                        })
                        .grow_x();
                    }
                })
                .grow()
                .pad(12.0)
                .top();
            })
            .center()
            .min_width(370.0)
            .max_size_wh(600.0, 550.0)
            .grow();

        let state = Vars::state();
        if state.is_campaign() && Vars::net().client() {
            dialog.cont.row();
            dialog.cont.add_str("@gameover.waiting").pad_top(20.0).row();
        }

        if state.is_campaign() {
            if Vars::net().client() {
                let dw = Rc::downgrade(dialog);
                dialog
                    .buttons
                    .button(
                        "@gameover.disconnect",
                        Some(Rc::new(move || {
                            Vars::logic().reset();
                            Vars::net().reset();
                            if let Some(d) = dw.upgrade() {
                                d.hide();
                            }
                            Vars::state().set(State::menu);
                        })),
                    )
                    .size_wh(170.0, 60.0);
            } else {
                let dw = Rc::downgrade(dialog);
                let prev = Vars::state().get_sector();
                dialog
                    .buttons
                    .button(
                        "@continue",
                        Some(Rc::new(move || {
                            if let Some(d) = dw.upgrade() {
                                d.hide();
                            }
                            let planet = Vars::ui().planet.borrow().clone();
                            if let Some(p) = planet {
                                p.show();
                            }

                            if let Some(prev) = prev.clone() {
                                if prev.planet.allow_campaign_rules.get()
                                    && prev.info.borrow().attempts >= 2
                                    && prev.planet.campaign_rules.borrow().difficulty == crate::game::difficulty::Difficulty::normal
                                    && Core::settings().get_bool_once("difficultyguide")
                                {
                                    arc_core::util::time::Time::run_task(10.0, move || {
                                        let dialog = BaseDialog::new("@difficulty.guide.title");
                                        dialog.set_fill_parent(false);
                                        dialog.cont.add_str("@difficulty.guide").width(if Vars::mobile() { 400.0 } else { 500.0 }).wrap().pad(10.0).get().set_alignment2(arc_core::util::align::Align::center, arc_core::util::align::Align::center);
                                        dialog.buttons.defaults().size_wh(200.0, 60.0).pad(2.0);
                                        let dw = Rc::downgrade(&dialog);
                                        dialog.buttons.button_image("@hide", Icon::cancel(), Rc::new(move || {
                                            if let Some(d) = dw.upgrade() {
                                                d.hide();
                                            }
                                        }));
                                        let (dw, planet) = (Rc::downgrade(&dialog), prev.planet);
                                        dialog.buttons.button_image("@difficulty.guide.confirm", Icon::book(), Rc::new(move || {
                                            if let Some(d) = dw.upgrade() {
                                                d.hide();
                                            }
                                            if let Some(c) = Vars::ui().campaign_rules.borrow().as_ref() {
                                                c.show(planet);
                                            }
                                        }));
                                        {
                                            let dw = Rc::downgrade(&dialog);
                                            dialog.key_down(move |key| {
                                                if key == arc_core::input::key_code::KeyCode::escape || key == arc_core::input::key_code::KeyCode::back {
                                                    if let Some(d) = dw.upgrade() {
                                                        d.hide();
                                                    }
                                                }
                                            });
                                        }
                                        dialog.show();
                                    });
                                }
                            }
                        })),
                    )
                    .size_wh(170.0, 60.0);
            }
        } else {
            let dw = Rc::downgrade(dialog);
            dialog
                .buttons
                .button(
                    "@menu",
                    Some(Rc::new(move || {
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                        if !Vars::ui().paused.borrow().clone().is_some_and(|p| p.check_playtest()) {
                            Vars::logic().reset();
                        }
                    })),
                )
                .size_wh(140.0, 60.0);
        }
    }

    /// `addStat(Table parent, String stat, int value, float delay)`
    fn add_stat(parent: &Rc<Table>, stat: &str, value: i32, delay: f32) {
        parent.add(Self::stat_label(stat, value, delay)).top().pad(5.0).grow_x().height(50.0).row();
    }

    /// `GameOverDialog.StatLabel`
    fn stat_label(stat: &str, value: i32, delay: f32) -> Rc<Table> {
        let this = Table::create();
        this.set_transform(true);
        this.set_clip(true);
        this.set_background(Some(Tex::whiteui()));
        this.set_color(&Pal::accent);
        this.margin(2.0);

        let stat_label = FLabel::new(stat);
        stat_label.set_style(Styles::outline_label());
        stat_label.set_wrap(true);
        stat_label.pause();

        let value_label = Label::new_style(Some(""), Some(&Styles::outline_label()));
        value_label.set_alignment(Align::right);

        this.add(stat_label.clone()).left().grow_x().uniform_x().pad_left(5.0);
        this.add(value_label.clone()).right().grow_x().uniform_x().pad_right(5.0);

        let progress = Rc::new(Cell::new(0.0f32));
        let (vl, sl, pr) = (value_label.clone(), stat_label.clone(), progress.clone());
        let c: Color = Pal::darkestGray;
        this.actions(vec![
            Actions::scale_to(0.0, 1.0) as _,
            Actions::delay(delay) as _,
            Actions::parallel(vec![
                Actions::scale_to_interp(1.0, 1.0, 0.3, Some(&interp::pow3Out)) as _,
                Actions::color_interp(&c, 0.3, Some(&interp::pow3Out)) as _,
                Actions::sequence(vec![
                    Actions::delay(0.3) as _,
                    Actions::run(Rc::new(move || {
                        let (vl2, pr2) = (vl.clone(), pr.clone());
                        vl.update(Rc::new(move || {
                            pr2.set((pr2.get() + Time::get().delta / 60.0).min(1.0));
                            let p = pr2.get();
                            let t = if value < 10 { p } else { interp::Interp::apply(&interp::slowFast, p) };
                            vl2.set_text(&format!("{}", Mathf::lerp(0.0, value as f32, t) as i32));
                        }));
                        sl.resume();
                    })) as _,
                ]) as _,
            ]) as _,
        ]);
        this
    }
}

impl Default for GameOverDialog {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _unused(_: &RefCell<()>) {}
