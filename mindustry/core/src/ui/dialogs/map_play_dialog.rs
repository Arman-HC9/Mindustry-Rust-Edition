// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/MapPlayDialog.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::scaling::Scaling;

use crate::game::gamemode::Gamemode;
use crate::game::rules::Rules;
use crate::gen_::{Icon, Tex};
use crate::maps::map::Map;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::custom_rules_dialog::CustomRulesDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    play_listener: RefCell<Option<Rc<dyn Fn()>>>,
    dialog: CustomRulesDialog,
    rules: RefCell<Rc<RefCell<Rules>>>,
    selected_gamemode: RefCell<Gamemode>,
    last_map: RefCell<Option<Rc<Map>>>,
}

/// `MapPlayDialog`
pub struct MapPlayDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl MapPlayDialog {
    /// `new MapPlayDialog()`
    pub fn new() -> MapPlayDialog {
        let dialog = BaseDialog::new("");
        dialog.set_fill_parent(false);
        let s = Rc::new(State {
            play_listener: RefCell::new(None),
            dialog: CustomRulesDialog::new_edit_rule(true),
            rules: RefCell::new(Rc::new(RefCell::new(Rules::default()))),
            selected_gamemode: RefCell::new(Gamemode::survival),
            last_map: RefCell::new(None),
        });

        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    let last = s2.last_map.borrow().clone();
                    if let (Some(map), Some(d)) = (last, dw.upgrade()) {
                        let rules = s2.rules.borrow().clone();
                        Self::show_map(&d, &s2, map, false);
                        *s2.rules.borrow_mut() = rules;
                    }
                }),
            );
        }

        MapPlayDialog { dialog, s }
    }

    /// `playListener`
    pub fn set_play_listener(&self, l: Option<Rc<dyn Fn()>>) {
        *self.s.play_listener.borrow_mut() = l;
    }

    /// `show(Map map)`
    pub fn show(&self, map: Rc<Map>) {
        Self::show_map(&self.dialog, &self.s, map, false);
    }

    /// `show(Map map, boolean playtesting)`
    pub fn show_playtesting(&self, map: Rc<Map>, playtesting: bool) {
        Self::show_map(&self.dialog, &self.s, map, playtesting);
    }

    fn show_map(dialog: &Rc<BaseDialog>, s: &Rc<State>, map: Rc<Map>, playtesting: bool) {
        *s.last_map.borrow_mut() = Some(map.clone());
        dialog.title.set_text(&map.name());
        dialog.cont.clear_children();

        // reset to any valid mode after switching to attack (one must exist)
        if !s.selected_gamemode.borrow().valid(&map) {
            *s.selected_gamemode.borrow_mut() = Gamemode::all.iter().copied().find(|m| m.valid(&map)).unwrap_or(Gamemode::survival);
        }

        *s.rules.borrow_mut() = Rc::new(RefCell::new(map.apply_rules(*s.selected_gamemode.borrow())));

        let selmode = Table::create();
        selmode.add_str("@level.mode").colspan(2);
        selmode.row();

        {
            let (s2, map2) = (s.clone(), map.clone());
            selmode.table_background_cons(Some(Tex::button()), move |modes| {
                let mut i = 0;
                for mode in Gamemode::all.iter().copied() {
                    if mode.hidden() {
                        continue;
                    }

                    let (s3, m3, s4) = (s2.clone(), map2.clone(), s2.clone());
                    modes
                        .button_style(
                            &mode.to_string_(),
                            Styles::flat_toggle_menut(),
                            Some(Rc::new(move || {
                                *s3.selected_gamemode.borrow_mut() = mode;
                                *s3.rules.borrow_mut() = Rc::new(RefCell::new(m3.apply_rules(mode)));
                            })),
                        )
                        .update(move |b| b.set_checked(*s4.selected_gamemode.borrow() == mode))
                        .size_wh(140.0, if Vars::mobile() { 44.0 } else { 54.0 })
                        .disabled(!mode.valid(&map2));
                    if i % 2 == 1 {
                        modes.row();
                    }
                    i += 1;
                }
            });
        }

        {
            let dw = Rc::downgrade(dialog);
            let _ = dw;
            selmode.button("?", Some(Rc::new(Self::display_game_mode_help))).width(50.0).fill_y().pad_left(18.0);
        }

        dialog.cont.add(selmode);
        dialog.cont.row();
        {
            let (s2, map2) = (s.clone(), map.clone());
            dialog
                .cont
                .button_image(
                    "@customize",
                    Icon::settings(),
                    Rc::new(move || {
                        let (s3, m3) = (s2.clone(), map2.clone());
                        let rules = s2.rules.borrow().clone();
                        s2.dialog.show(
                            rules,
                            Rc::new(move || {
                                let fresh = m3.apply_rules(*s3.selected_gamemode.borrow());
                                *s3.rules.borrow_mut() = Rc::new(RefCell::new(fresh.clone()));
                                fresh
                            }),
                        );
                    }),
                )
                .height(50.0)
                .width(230.0);
        }
        dialog.cont.row();
        {
            let border = BorderImage::new_texture_thick(&map.safe_texture(), 3.0);
            dialog.cont.add(border.clone()).size(if Vars::mobile() && !Core::graphics().is_portrait() { 150.0 } else { 250.0 });
            border.set_scaling(Scaling::fit);
        }
        // only maps with survival are valid for high scores
        if Gamemode::survival.valid(&map) {
            dialog.cont.row();
            let m2 = map.clone();
            dialog.cont.label(Rc::new(move || Core::bundle().format("level.highscore", &[FmtArg::Long(m2.get_high_score() as i64)]))).pad(3.0);
        }

        dialog.buttons.clear_children();
        dialog.add_close_button();

        {
            let (s2, m2, dw) = (s.clone(), map, Rc::downgrade(dialog));
            dialog
                .buttons
                .button_image(
                    "@play",
                    Icon::play(),
                    Rc::new(move || {
                        let listener = s2.play_listener.borrow().clone();
                        if let Some(l) = listener {
                            l();
                        }
                        let rules = s2.rules.borrow().borrow().clone();
                        Vars::control().play_map_playtest(m2.clone(), rules, playtesting);
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                        if let Some(c) = Vars::ui().custom.borrow().as_ref() {
                            c.hide();
                        }
                    }),
                )
                .size_wh(210.0, 64.0);
        }

        dialog.show();
    }

    /// `displayGameModeHelp()`
    fn display_game_mode_help() {
        let d = BaseDialog::new(&Core::bundle().get("mode.help.title"));
        d.set_fill_parent(false);
        let table = Table::create();
        table.defaults().pad(1.0);
        let pane = ScrollPane::new(Some(table.clone()));
        pane.set_fade_scroll_bars(false);
        table.row();
        for mode in Gamemode::all.iter().copied() {
            if mode.hidden() {
                continue;
            }
            table.label_wrap(&format!("[accent]{}:[] [lightgray]{}", mode.to_string_(), mode.description())).width(400.0);
            table.row();
        }

        d.cont.add(pane);
        let dw = Rc::downgrade(&d);
        d.buttons
            .button(
                "@ok",
                Some(Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                })),
            )
            .size_wh(110.0, 50.0)
            .pad(10.0);
        d.show();
    }
}

impl Default for MapPlayDialog {
    fn default() -> Self {
        Self::new()
    }
}
