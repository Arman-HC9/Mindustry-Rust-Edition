// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/LoadDialog.java
// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/SaveDialog.java

//! Port notes: `SaveDialog extends LoadDialog` is the same struct built with [`LoadKind::Save`] (`addSetup` and `modifyButton` differ).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_button::TextButton;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;
use arc_core::rt::message_format::FmtArg;
use arc_core::util::time::Time;

use crate::core::game_state::State as GState;
use crate::game::gamemode::Gamemode;
use crate::game::saves::SaveSlot;
use crate::gen_::Icon;
use crate::io::save_io::SaveIO;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `LoadDialog` or `SaveDialog`
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadKind {
    Load,
    Save,
}

struct State {
    kind: LoadKind,
    dialog: RefCell<std::rc::Weak<BaseDialog>>,
    slots: RefCell<Option<Rc<Table>>>,
    search_string: RefCell<Option<String>>,
    hidden: RefCell<Vec<Gamemode>>,
    search_field: RefCell<Option<Rc<TextField>>>,
    pane: RefCell<Option<Rc<ScrollPane>>>,
    _unused: Cell<()>,
}

/// `LoadDialog`
pub struct LoadDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl LoadDialog {
    /// `new LoadDialog()`
    pub fn new() -> LoadDialog {
        Self::with_title("@loadgame", LoadKind::Load)
    }

    /// `new SaveDialog()`
    pub fn new_save() -> LoadDialog {
        let d = Self::with_title("@savegame", LoadKind::Save);
        let w = Rc::downgrade(&d.dialog);
        d.dialog.update(Rc::new(move || {
            if let Some(d) = w.upgrade() {
                if Vars::state().is_menu() && d.is_shown() {
                    d.hide();
                }
            }
        }));
        d
    }

    /// `new LoadDialog(String title)`
    pub fn with_title(title: &str, kind: LoadKind) -> LoadDialog {
        let dialog = BaseDialog::new(title);
        let s = Rc::new(State {
            kind,
            dialog: RefCell::new(Rc::downgrade(&dialog)),
            slots: RefCell::new(None),
            search_string: RefCell::new(None),
            hidden: RefCell::new(Vec::new()),
            search_field: RefCell::new(None),
            pane: RefCell::new(None),
            _unused: Cell::new(()),
        });
        let this = LoadDialog { dialog: dialog.clone(), s: s.clone() };
        Self::setup(&dialog, &s);

        {
            let (d, s2) = (Rc::downgrade(&dialog), s.clone());
            dialog.shown(Rc::new(move || {
                if let Some(d) = d.upgrade() {
                    *s2.search_string.borrow_mut() = Some(String::new());
                    Self::setup(&d, &s2);
                }
            }));
        }
        {
            let (d, s2) = (Rc::downgrade(&dialog), s.clone());
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    if let Some(d) = d.upgrade() {
                        Self::setup(&d, &s2);
                    }
                }),
            );
        }

        dialog.add_close_button();
        Self::add_setup(&dialog, &s);
        this
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();

        if Core::app().is_desktop() {
            if let Some(f) = self.s.search_field.borrow().clone() {
                Core::scene().set_keyboard_focus(Some(f));
            }
        }
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        dialog.cont.clear();

        let slots = Table::create();
        s.hidden.borrow_mut().clear();
        let pane = ScrollPane::new(Some(slots.clone()));
        *s.slots.borrow_mut() = Some(slots);
        *s.pane.borrow_mut() = Some(pane.clone());

        Self::rebuild(s);

        let search = Table::create();
        search.image(Some(Icon::zoom()));
        let s2 = s.clone();
        let search_field = search
            .field(
                Some(""),
                Some(Rc::new(move |t: String| {
                    *s2.search_string.borrow_mut() = if !t.is_empty() { Some(t.to_lowercase()) } else { None };
                    Self::rebuild(&s2);
                })),
            )
            .max_text_length(50)
            .grow_x()
            .get();
        search_field.set_message_text(Some("@save.search"));
        for mode in Gamemode::all.iter().copied() {
            let name = format!("mode{}", Strings::capitalize(mode.name()));
            let icon = Vars::ui().get_icon(&name);
            let sandbox = mode == Gamemode::sandbox;
            let found = icon.as_texture_region_drawable().and_then(|d| d.get_region()).is_some_and(|r| Core::atlas().is_found(&r));
            if found || sandbox {
                let s2 = s.clone();
                search
                    .button_icon_style(
                        if sandbox { Icon::terrain() } else { icon },
                        Styles::empty_togglei(),
                        Rc::new(move || {
                            {
                                let mut h = s2.hidden.borrow_mut();
                                if let Some(i) = h.iter().position(|m| *m == mode) {
                                    h.remove(i);
                                } else {
                                    h.push(mode);
                                }
                            }
                            Self::rebuild(&s2);
                        }),
                    )
                    .size(60.0)
                    .pad_left(-12.0)
                    .checked_by({
                        let s2 = s.clone();
                        move |_| !s2.hidden.borrow().contains(&mode)
                    })
                    .tooltip(&format!("@mode.{}.name", mode.name()));
            }
        }
        *s.search_field.borrow_mut() = Some(search_field);

        pane.set_fade_scroll_bars(false);
        pane.set_scrolling_disabled(true, false);

        dialog.cont.add(search).grow_x();
        dialog.cont.row();
        dialog.cont.add(pane).grow_y();
    }

    /// `rebuild()`
    fn rebuild(s: &Rc<State>) {
        let (Some(slots), Some(pane)) = (s.slots.borrow().clone(), s.pane.borrow().clone()) else { return };
        slots.clear();
        slots.margin_right(24.0).margin_left(20.0);

        {
            let pane = pane.clone();
            Time::run_task(2.0, move || {
                Core::scene().set_scroll_focus(Some(pane.clone()));
            });
        }

        let mut array = Vars::control().saves.get_save_slots();
        array.sort_by_key(|slot| std::cmp::Reverse(slot.get_timestamp()));

        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(470.0)) as i32).max(1);
        let mut i = 0;
        let mut any = false;

        for slot in array {
            let search = s.search_string.borrow().clone();
            if slot.is_hidden()
                || search.as_ref().is_some_and(|q| !Strings::strip_colors(&slot.get_name()).to_lowercase().contains(q.as_str()))
                || (!s.hidden.borrow().is_empty() && s.hidden.borrow().contains(&slot.mode()))
            {
                continue;
            }

            any = true;

            let button = TextButton::new_style("", Styles::grayt());
            button.get_label().remove();
            button.clear_children();

            button.defaults().left();

            {
                let (slot, s2) = (slot.clone(), s.clone());
                button
                    .table_cons(move |title| {
                        title.add_str(&format!("[accent]{}", slot.get_name())).left().grow_x().width(230.0).wrap();

                        let (slot, s2) = (slot.clone(), s2.clone());
                        title
                            .table_cons(move |t| {
                                t.right();
                                t.defaults().size(40.0);

                                let sl = slot.clone();
                                t.button_icon_style(Icon::save(), Styles::empty_togglei(), Rc::new(move || sl.set_autosave(!sl.is_autosave()))).checked(slot.is_autosave()).right();

                                let (sl, s3) = (slot.clone(), s2.clone());
                                t.button_icon_style(
                                    Icon::trash(),
                                    Styles::emptyi(),
                                    Rc::new(move || {
                                        let (sl, s4) = (sl.clone(), s3.clone());
                                        Vars::ui().show_confirm(
                                            "@confirm",
                                            "@save.delete.confirm",
                                            Rc::new(move || {
                                                sl.delete();
                                                Self::rebuild(&s4);
                                            }),
                                        );
                                    }),
                                )
                                .right();

                                let (sl, s3) = (slot.clone(), s2.clone());
                                t.button_icon_style(
                                    Icon::pencil(),
                                    Styles::emptyi(),
                                    Rc::new(move || {
                                        let (sl2, s4) = (sl.clone(), s3.clone());
                                        Vars::ui().show_text_input("@save.rename", "@save.rename.text", &sl.get_name(), Rc::new(move |text: String| {
                                            sl2.set_name(&text);
                                            Self::rebuild(&s4);
                                        }));
                                    }),
                                )
                                .right();

                                let sl = slot.clone();
                                t.button_icon_style(
                                    Icon::export(),
                                    Styles::emptyi(),
                                    Rc::new(move || {
                                        if sl.has_external_assets() && !sl.is_being_played() {
                                            Vars::ui().show_info("@save.export.needsload");
                                        } else {
                                            let sl = sl.clone();
                                            FileChooser::export(&sl.get_name(), Vars::saveExtension, Rc::new(move |f: &Fi| sl.export_file(f)));
                                        }
                                    }),
                                )
                                .right();
                            })
                            .pad_right(-10.0)
                            .grow_x();
                    })
                    .grow_x()
                    .colspan(2);
            }
            button.row();

            let color = "[lightgray]";
            let def = Core::atlas().find("nomap");

            let im = arc_core::scene::ui::image::Image::new_region(&def);
            let border = crate::ui::border_image::BorderImage::new_region_thick(&def, 4.0);
            let _ = im;
            {
                let (bw, def, slot) = (Rc::downgrade(&border), def.clone(), slot.clone());
                border.update(Rc::new(move || {
                    let Some(im) = bw.upgrade() else { return };
                    let cur = im.get_region();
                    let is_def = cur.texture.as_ref().is_some_and(|t| def.texture.as_ref().is_some_and(|d| Rc::ptr_eq(t, d)) && cur.u == def.u && cur.v == def.v);
                    if is_def {
                        if let Some(text) = slot.preview_texture() {
                            im.set_drawable_region(&arc_core::graphics::g2d::texture_region::TextureRegion::new_texture(&text));
                        }
                    }
                    im.set_scaling(arc_core::util::scaling::Scaling::fit);
                }));
            }
            button.left().add(border).left().size(160.0).pad_right(6.0);

            {
                let slot = slot.clone();
                button
                    .table_cons(move |meta| {
                        meta.left().top();
                        meta.defaults().pad_bottom(-2.0).left().width(280.0);
                        meta.row();
                        let map = match slot.get_map() {
                            None => Core::bundle().get("unknown"),
                            Some(m) => m.name(),
                        };
                        meta.label_wrap(&Core::bundle().format("save.map", &[FmtArg::Str(format!("{color}{map}"))]));
                        meta.row();
                        meta.label_wrap(&format!("{} /{} {}", slot.mode().to_string_(), color, Core::bundle().format("save.wave", &[FmtArg::Str(format!("{color}{}", slot.get_wave()))])));
                        meta.row();
                        let sl = slot.clone();
                        meta.label_wrap_prov(Rc::new(move || Core::bundle().format("save.autosave", &[FmtArg::Str(format!("{color}{}", Core::bundle().get(if sl.is_autosave() { "on" } else { "off" })))])));
                        meta.row();
                        let sl = slot.clone();
                        meta.label_wrap_prov(Rc::new(move || Core::bundle().format("save.playtime", &[FmtArg::Str(format!("{color}{}", sl.get_play_time()))])));
                        meta.row();
                        meta.label_wrap(&format!("{color}{}", slot.get_date()));
                        meta.row();
                    })
                    .left()
                    .grow_x()
                    .width(260.0);
            }

            Self::modify_button(s, &button, &slot);
            slots.add(button).uniform_x().fill_x().pad(4.0).pad_right(8.0).margin(10.0);

            i += 1;
            if i % cols == 0 {
                slots.row();
            }
        }

        if !any {
            slots.add_str("@save.none");
        }
    }

    /// `addSetup()`
    fn add_setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        match s.kind {
            LoadKind::Load => {
                let s2 = s.clone();
                dialog
                    .buttons
                    .button_image(
                        "@save.import",
                        Icon::add(),
                        Rc::new(move || {
                            let s3 = s2.clone();
                            FileChooser::open(&["msav"]).submit_multi(Rc::new(move |files: Vec<Fi>| {
                                for file in files {
                                    if SaveIO::is_save_valid(&file) {
                                        let meta = SaveIO::get_meta(&file);

                                        match meta {
                                            Ok(m) if m.rules.sector.is_some() => Vars::ui().show_error_message("@save.nocampaign"),
                                            _ => {
                                                if let Err(e) = arc_core::rt::throwable::try_catch(|| Vars::control().saves.import_save(&file)).and_then(|r| r.map_err(Into::into)) {
                                                    arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                                                    Vars::ui().show_exception("@save.import.fail", e);
                                                }
                                            }
                                        }
                                    } else {
                                        Vars::ui().show_error_message("@save.import.invalid");
                                    }
                                }

                                Self::rebuild(&s3);
                            }));
                        }),
                    )
                    .fill_x()
                    .margin(10.0);
            }
            LoadKind::Save => {
                let dw = Rc::downgrade(dialog);
                let s2 = s.clone();
                dialog
                    .buttons
                    .button_image(
                        "@save.new",
                        Icon::add(),
                        Rc::new(move || {
                            let (dw, s3) = (dw.clone(), s2.clone());
                            Vars::ui().show_text_input_len(
                                "@save",
                                "@save.newslot",
                                30,
                                "",
                                Rc::new(move |text: String| {
                                    let (dw, s4) = (dw.clone(), s3.clone());
                                    Vars::ui().load_and_text(
                                        "@saving",
                                        move || {
                                            Vars::control().saves.add_save(&text);
                                            let (dw, s5) = (dw.clone(), s4.clone());
                                            arc_core::rt::main_post::post(move || {
                                                let (dw, s6) = (dw.clone(), s5.clone());
                                                arc_core::rt::main_post::post(move || {
                                                    if let Some(d) = dw.upgrade() {
                                                        Self::setup(&d, &s6);
                                                    }
                                                });
                                            });
                                        },
                                    );
                                }),
                            );
                        }),
                    )
                    .fill_x()
                    .margin(10.0);
            }
        }
    }

    /// `modifyButton(TextButton button, SaveSlot slot)`
    fn modify_button(s: &Rc<State>, button: &Rc<TextButton>, slot: &Rc<SaveSlot>) {
        let (bw, slot, kind) = (Rc::downgrade(button), slot.clone(), s.kind);
        let s2 = s.clone();
        button.clicked(Rc::new(move || {
            let Some(button) = bw.upgrade() else { return };
            if button.children_pressed() {
                return;
            }
            match kind {
                LoadKind::Load => Self::run_load_save(&slot),
                LoadKind::Save => {
                    let (slot, dw) = (slot.clone(), s2.dialog.borrow().clone());
                    Vars::ui().show_confirm("@overwrite", "@save.overwrite", Rc::new(move || Self::save(&dw, &slot)));
                }
            }
        }));
    }

    /// `SaveDialog.save(SaveSlot slot)`
    fn save(dialog: &std::rc::Weak<BaseDialog>, slot: &Rc<SaveSlot>) {
        Vars::ui().loadfrag.borrow().as_ref().unwrap().show_text("@saving");

        let (slot, dialog) = (slot.clone(), dialog.clone());
        Time::run_task(5.0, move || {
            if let Some(d) = dialog.upgrade() {
                d.hide();
            }
            Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
            if let Err(e) = arc_core::rt::throwable::try_catch(|| slot.save()) {
                arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                Vars::ui().show_exception(&format!("[accent]{}", Core::bundle().get("savefail")), e);
            }
        });
    }

    /// `runLoadSave(SaveSlot slot)`
    pub fn run_load_save(slot: &Rc<SaveSlot>) {
        let slot2 = slot.clone();
        slot.cautious_load(Rc::new(move || {
            let slot = slot2.clone();
            Vars::ui().load_and(move || Self::load_slot(&slot));
        }));
    }

    fn load_slot(slot: &Rc<SaveSlot>) {
        {
            if let Some(d) = Vars::ui().load.borrow().as_ref() {
                d.hide();
            }
            if let Some(p) = Vars::ui().paused.borrow().as_ref() {
                p.hide();
            }
            Vars::net().reset();
            match slot.load() {
                Ok(()) => {
                    let state = Vars::state();
                    state.rules.editor = false;
                    state.rules.sector = None.into();
                    state.set(GState::playing);
                    Self::show_missing_assets();
                }
                Err(e) => {
                    arc_core::util::log::Log::err("@", &[&e]);
                    Vars::logic().reset();
                    Vars::ui().show_error_message("@save.corrupted");
                }
            }
        }
    }

    /// The `@save.assets.missing` dialog of `runLoadSave`.
    fn show_missing_assets() {
        let missing = Vars::state().data.get_missing_assets();
        if missing.is_empty() {
            return;
        }
        let d = BaseDialog::new("@save.assets.missing");
        d.cont.add_str("@save.assets.missing.info").label_align(Align::center).expand_x().wrap().colspan(2);
        d.cont.row();

        let list: Vec<String> = missing.iter().map(|a| format!("[accent]{}: [lightgray]{}", a.borrow().get_type().name(), a.borrow().base().path)).collect();
        let col = arc_core::scene::ui::layout::collapser::Collapser::new_cons(
            move |base| {
                base.pane_cons(move |t| {
                    t.margin(14.0);
                    for line in &list {
                        t.add_str(line).left().row();
                    }
                });
            },
            true,
        );
        let (c1, c2) = (col.clone(), col.clone());
        d.cont.button_style("@save.assets.missing.list", Styles::togglet(), Some(Rc::new(move || c1.toggle()))).size_wh(180.0, 50.0).checked_by(move |_| !c2.is_collapsed()).fill_x().right();
        let dw = Rc::downgrade(&d);
        d.cont.button("@ok", Some(Rc::new(move || {
            if let Some(d) = dw.upgrade() {
                d.hide();
            }
        }))).size_wh(110.0, 50.0).fill_x().left();
        d.cont.row();
        d.cont.add(col).colspan(2).pad(2.0);

        d.show();
    }
}

impl Default for LoadDialog {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _t(_: &Image, _: &TextureRegion) {}
