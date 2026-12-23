// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/PausedDialog.java

//! Deferred: the Steam lobby options.

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::table::Table;

use crate::editor::map_processors_dialog::MapProcessorsDialog;
use crate::gen_::Icon;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::load_dialog::LoadDialog;
use crate::vars::Vars;

/// `PausedDialog`
pub struct PausedDialog {
    pub dialog: Rc<BaseDialog>,
}

/// The dialogs that belong to the menu.
struct Children {
    processors: Rc<MapProcessorsDialog>,
    save: Rc<LoadDialog>,
    load: Rc<LoadDialog>,
}

impl PausedDialog {
    /// `new PausedDialog()`
    pub fn new() -> PausedDialog {
        let dialog = BaseDialog::new("@menu");
        dialog.should_pause.set(true);

        let children = Rc::new(Children { processors: MapProcessorsDialog::new(), save: Rc::new(LoadDialog::new_save()), load: Rc::new(LoadDialog::new()) });

        dialog.clear_children();
        dialog.add(dialog.title_table.clone()).grow_x().row();

        let rules_corner = Table::create();
        rules_corner.bottom().left();
        {
            let rules_dialog = Rc::new(crate::ui::dialogs::custom_rules_dialog::CustomRulesDialog::new());
            rules_corner
                .button_icon(Some(Icon::book()), Some(Rc::new(move || {
                    let to_edit = Rc::new(RefCell::new(Vars::state().rules.clone()));
                    rules_dialog.show(to_edit.clone(), Rc::new(|| Vars::state().rules.clone()));
                    // apply rule changes only once it is hidden
                    rules_dialog.dialog.hidden(Rc::new(move || {
                        let rules = to_edit.borrow().clone();
                        Vars::state().rules = rules.clone();
                        crate::gen_::call::Call::set_rules(rules);
                    }));
                })))
                .size(70.0)
                .tooltip("@customize")
                .visible_by(Rc::new(|| Vars::state().rules.allow_edit_rules && (Vars::net().server() || !Vars::net().active())));
        }
        dialog.stack(vec![dialog.cont.clone() as _, rules_corner as _]).grow().row();

        let dw = Rc::downgrade(&dialog);
        dialog.shown(Rc::new(move || {
            if let Some(d) = dw.upgrade() {
                Self::rebuild(&d, &children);
            }

            let state = Vars::state();
            if state.is_campaign() {
                if let Some(p) = state.get_planet() {
                    p.save_stats();
                }
            }
        }));

        dialog.add_close_listener();

        PausedDialog { dialog }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.dialog.is_shown()
    }

    /// `rebuild()`
    fn rebuild(dialog: &Rc<BaseDialog>, children: &Rc<Children>) {
        let cont = dialog.cont.clone();
        cont.clear();

        let dw = Rc::downgrade(dialog);
        dialog.update(Rc::new({
            let dw = dw.clone();
            move || {
                if let Some(d) = dw.upgrade() {
                    if Vars::state().is_menu() && d.is_shown() {
                        d.hide();
                    }
                }
            }
        }));

        let hide = {
            let dw = dw.clone();
            Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }) as Rc<dyn Fn()>
        };
        let state = Vars::state();

        if !Vars::mobile() {
            let dwid = 220.0f32;
            cont.defaults().width(dwid).height(55.0).pad(5.0);

            let show_objective = state.rules.sector.as_ref().and_then(|s| s.preset.get()).is_some_and(|p| crate::ctype::unlockable_content::UnlockableExt::unlockable_part(p).description.borrow().is_some());

            if show_objective {
                cont.button_image(
                    "@objective",
                    Icon::info(),
                    Rc::new(|| {
                        let state = Vars::state();
                        let text = state.rules.sector.as_ref().and_then(|s| s.preset.get()).and_then(|p| crate::ctype::unlockable_content::UnlockableExt::unlockable_part(p).description.borrow().clone()).unwrap_or_else(|| "oh dear".to_string());
                        Vars::ui().full_text.borrow().as_ref().unwrap().show("@objective", &text);
                    }),
                )
                .pad_top(-60.0);
            }

            let h = hide.clone();
            cont.button_image(
                "@abandon",
                Icon::cancel(),
                Rc::new(move || {
                    let planet = Vars::ui().planet.borrow().clone();
                    if let (Some(p), Some(sector)) = (planet, Vars::state().rules.sector.0.clone()) {
                        let h = h.clone();
                        p.abandon_sector_confirm(&sector, Some(Rc::new(move || h())));
                    }
                }),
            )
            .pad_top(-60.0)
            .colspan(if show_objective { 1 } else { 2 })
            .width(if show_objective { dwid } else { dwid * 2.0 + 10.0 })
            .disabled_by(|_| Vars::net().client() || Vars::state().game_over)
            .visible_by(Rc::new(|| Vars::state().rules.sector.is_some()))
            .row();

            let h = hide.clone();
            cont.button_image("@back", Icon::left(), Rc::new(move || h())).name("back");
            cont.button_image("@settings", Icon::settings(), Rc::new(|| Vars::ui().settings.borrow().as_ref().unwrap().show())).name("settings");

            if !state.is_campaign() && !state.is_editor() {
                cont.row();
                let ch = children.clone();
                cont.button_image("@savegame", Icon::save(), Rc::new(move || ch.save.show()));
                let ch = children.clone();
                cont.button_image("@loadgame", Icon::upload(), Rc::new(move || ch.load.show())).disabled_by(|_| Vars::net().active());
            }

            cont.row();

            // the button runs out of space when the editor button is added, so use the mobile text
            let is_editor = state.is_editor();
            cont.button_image(
                if is_editor { "@hostserver.mobile" } else { "@hostserver" },
                Icon::host(),
                Rc::new(|| {
                    Vars::ui().host.borrow().as_ref().unwrap().dialog.show();
                }),
            )
            .disabled_by(|_| !(!Vars::net().active()))
            .colspan(if is_editor { 1 } else { 2 })
            .width(if is_editor { dwid } else { dwid * 2.0 + 10.0 })
            .update(|e| {
                e.set_text(if Vars::state().is_editor() { "@hostserver.mobile" } else { "@hostserver" });
            });

            if is_editor {
                let (h, ch) = (hide.clone(), children.clone());
                cont.button_image("@editor.worldprocessors", Icon::logic(), Rc::new(move || {
                    h();
                    ch.processors.show();
                }));
            }

            cont.row();

            let dw2 = dw.clone();
            cont.button_image("@quit", Icon::exit(), Rc::new(move || Self::show_quit_confirm(&dw2)))
                .colspan(2)
                .width(dwid + 10.0)
                .update(|s| {
                    let cur = Vars::control().saves.get_current();
                    s.set_text(if cur.is_some_and(|c| c.is_autosave()) { "@save.quit" } else { "@quit" });
                });
        } else {
            cont.defaults().size(130.0).pad(5.0);
            let h = hide.clone();
            cont.button_row("@back", Some(Icon::play()), Rc::new(move || h()));
            cont.button_row("@settings", Some(Icon::settings()), Rc::new(|| Vars::ui().settings.borrow().as_ref().unwrap().show()));

            if !state.is_campaign() && !state.is_editor() {
                let ch = children.clone();
                cont.button_row("@save", Some(Icon::save()), Rc::new(move || ch.save.show()));

                cont.row();

                let ch = children.clone();
                cont.button_row(
                    "@load",
                    Some(Icon::download()),
                    Rc::new(move || {
                        if Vars::net().active() {
                            Vars::ui().database.borrow().as_ref().unwrap().show();
                        } else {
                            ch.load.show();
                        }
                    }),
                )
                .update(|t| {
                    let active = Vars::net().active();
                    if let Some(image) = t.get_children().first().and_then(|e| e.find_class::<Image>()) {
                        image.set_drawable(Some(if active { Icon::book() } else { Icon::download() }));
                    }
                    t.set_text(if active { "@database" } else { "@load" });
                });
            } else if state.is_campaign() {
                cont.button_row(
                    "@research",
                    Some(Icon::tree()),
                    Rc::new(|| {
                        if let Some(r) = Vars::ui().research.borrow().as_ref() {
                            r.show();
                        }
                    }),
                );

                cont.row();

                let h = hide.clone();
                cont.button_row(
                    "@planetmap",
                    Some(Icon::map()),
                    Rc::new(move || {
                        h();
                        let planet = Vars::ui().planet.borrow().clone();
                        if let Some(p) = planet {
                            p.show();
                        }
                    }),
                );
            } else {
                cont.row();
            }

            cont.button_row("@hostserver.mobile", Some(Icon::host()), Rc::new(|| Vars::ui().host.borrow().as_ref().unwrap().dialog.show())).disabled_by(|_| Vars::net().active());

            let dw2 = dw.clone();
            cont.button_row("@quit", Some(Icon::exit()), Rc::new(move || Self::show_quit_confirm(&dw2))).update(|s| {
                let current = Vars::control().saves.get_current();
                s.set_text(if current.is_some_and(|c| c.is_autosave()) { "@save.quit" } else { "@quit" });
                if let Some(label) = s.get_label_cell() {
                    label.grow_x().wrap();
                }
            });
        }
    }

    /// `showQuitConfirm()`
    fn show_quit_confirm(dialog: &std::rc::Weak<BaseDialog>) {
        let dw = dialog.clone();
        let quit: Rc<dyn Fn()> = Rc::new(move || {
            Self::run_exit_save();
            if let Some(d) = dw.upgrade() {
                d.hide();
            }
        });

        if Vars::confirm_exit() {
            Vars::ui().show_confirm("@confirm", "@quit.confirm", quit);
        } else {
            quit();
        }
    }

    /// `checkPlaytest()`
    pub fn check_playtest(&self) -> bool {
        let testing = Vars::state().playtesting_map.clone();
        if let Some(testing) = testing {
            // no exit save here
            Vars::logic().reset();
            let editor = Vars::ui().editor.borrow().clone();
            if let Some(editor) = editor {
                editor.resume_after_playtest(&testing);
            }
            return true;
        }
        false
    }

    /// `runExitSave()`
    pub fn run_exit_save() {
        Self::run_exit_save_with(true);
    }

    /// `runExitSave(boolean save)`
    pub fn run_exit_save_with(save: bool) {
        let net = Vars::net();
        let was_client = net.client();
        if net.client() {
            Vars::net_client().disconnect_quietly();
        }

        let state = Vars::state();
        if state.is_editor() && !was_client {
            let editor = Vars::ui().editor.borrow().clone();
            if let Some(editor) = editor {
                editor.resume_editing();
                return;
            }
        } else if Vars::ui().paused.borrow().clone().is_some_and(|p| p.check_playtest()) {
            return;
        }

        let cur = Vars::control().saves.get_current();
        if cur.as_ref().is_none_or(|c| !c.is_autosave()) || was_client || state.game_over || Vars::disable_save() {
            Vars::logic().reset();
            return;
        }

        if save {
            Vars::ui().load_and_text("@saving", move || {
                if let Some(c) = Vars::control().saves.get_current() {
                    if let Err(e) = arc_core::rt::throwable::try_catch(|| c.save()) {
                        arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                        Vars::ui().show_exception(&format!("[accent]{}", Core::bundle().get("savefail")), e);
                    }
                }
                Vars::logic().reset();
            });
        }
    }
}

impl Default for PausedDialog {
    fn default() -> Self {
        Self::new()
    }
}
