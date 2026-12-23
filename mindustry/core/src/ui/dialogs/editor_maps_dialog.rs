// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/EditorMapsDialog.java

use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::log::Log;
use arc_core::util::scaling::Scaling;

use crate::game::event_type::MapMakeEvent;
use crate::gen_::Icon;
use crate::io::map_io::MapIO;
use crate::maps::map::Map;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::map_list_dialog::MapListDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `EditorMapsDialog`
pub struct EditorMapsDialog {
    pub list: MapListDialog,
    this: Weak<EditorMapsDialog>,
}

impl EditorMapsDialog {
    /// `new EditorMapsDialog()`
    pub fn new() -> Rc<EditorMapsDialog> {
        Rc::new_cyclic(|w: &Weak<EditorMapsDialog>| {
            let w2 = w.clone();
            let list = MapListDialog::new(
                "@maps",
                true,
                Rc::new(move |map| {
                    if let Some(s) = w2.upgrade() {
                        s.show_map(map);
                    }
                }),
            );
            let w3 = w.clone();
            list.set_build_buttons(Rc::new(move |buttons: &Rc<Table>| {
                let Some(s) = w3.upgrade() else { return };
                Self::build_buttons(&s, buttons);
            }));
            EditorMapsDialog { list, this: w.clone() }
        })
    }

    /// `show()`
    pub fn show(&self) {
        self.list.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.list.hide();
    }

    /// `buildButtons()`
    fn build_buttons(this: &Rc<EditorMapsDialog>, buttons: &Rc<Table>) {
        let t = this.clone();
        buttons
            .button_image(
                "@editor.newmap",
                Icon::add(),
                Rc::new(move || {
                    let t = t.clone();
                    Vars::ui().show_text_input(
                        "@editor.newmap",
                        "@editor.mapname",
                        "",
                        Rc::new(move |text: String| {
                            let t = t.clone();
                            let text2 = text.clone();
                            let show = move || {
                                let (t, text) = (t.clone(), text2.clone());
                                Vars::ui().load_and(move || {
                                    t.hide();
                                    if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                                        e.show();
                                    }
                                    Vars::editor().tags.borrow_mut().put("name".to_string(), text.clone());
                                    Events::fire(&MapMakeEvent);
                                });
                            };

                            if Vars::maps().by_name(&text).is_some() {
                                Vars::ui().show_error_message("@editor.exists");
                            } else {
                                show();
                            }
                        }),
                    );
                }),
            )
            .size_wh(210.0, 64.0);

        let t = this.clone();
        buttons
            .button_image(
                "@editor.importmap",
                Icon::upload(),
                Rc::new(move || {
                    let t = t.clone();
                    FileChooser::open(&[Vars::mapExtension]).submit_multi(Rc::new(move |files: Vec<Fi>| {
                        let t = t.clone();
                        Vars::ui().load_and(move || {
                            for file in &files {
                                t.try_import_map(file, None);
                            }
                        });
                    }));
                }),
            )
            .size_wh(210.0, 64.0);
    }

    /// `tryImportMap(Fi file, Cons<Map> success)`
    pub fn try_import_map(self: &Rc<Self>, file: &Fi, success: Option<Rc<dyn Fn(Rc<Map>)>>) {
        let (this, file) = (self.clone(), file.clone());
        crate::editor::map_editor_dialog::try_catch_map_error(Rc::new(move || {
            if MapIO::is_image(&file) {
                Vars::ui().show_error_message("@editor.errorimage");
                return;
            }

            let map = match MapIO::create_map(&file, true) {
                Ok(m) => m,
                Err(e) => panic!("{e}"),
            };

            // when you attempt to import a save, it will have no name, so generate one
            let name = map.tags.borrow().get(&"name".to_string()).cloned().unwrap_or_else(|| {
                let mut number = 0;
                loop {
                    let result = format!("unknown{number}");
                    number += 1;
                    if Vars::maps().by_name(&result).is_none() {
                        break format!("unknown{number}");
                    }
                }
            });

            let conflict = Vars::maps().all().into_iter().find(|m| m.name().eq_ignore_ascii_case(&name));

            match conflict {
                Some(c) if !c.custom => {
                    Vars::ui().show_info(&Core::bundle().format("editor.import.exists", &[arc_core::rt::message_format::FmtArg::from(name.as_str())]));
                }
                Some(c) => {
                    let (this, map, success) = (this.clone(), map.clone(), success.clone());
                    Vars::ui().show_confirm(
                        "@confirm",
                        &Core::bundle().format("editor.overwrite.confirm", &[arc_core::rt::message_format::FmtArg::from(map.name().as_str())]),
                        Rc::new(move || {
                            let (this, map, success, c) = (this.clone(), map.clone(), success.clone(), c.clone());
                            crate::editor::map_editor_dialog::try_catch_map_error(Rc::new(move || {
                                Vars::maps().remove_map(&c);
                                let imported = Vars::maps().import_map(&map.file).unwrap_or_else(|e| panic!("{e}"));
                                this.list.refresh();

                                if let Some(s) = &success {
                                    s(imported);
                                }
                            }));
                        }),
                    );
                }
                None => {
                    let imported = Vars::maps().import_map(&map.file).unwrap_or_else(|e| panic!("{e}"));
                    this.list.refresh();
                    if let Some(s) = &success {
                        s(imported);
                    }
                }
            }
        }));
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.list.is_shown()
    }

    /// `showMap(Map map)`
    pub fn show_map(&self, map: Rc<Map>) {
        let dialog = BaseDialog::new("@editor.mapinfo");
        self.list.set_active_dialog(Some(dialog.clone()));
        dialog.add_close_button();

        let mapsize = if Core::graphics().is_portrait() { 160.0 } else { 300.0 };
        let table = dialog.cont.clone();

        let img = Image::new_texture(&map.safe_texture());
        img.set_scaling(Scaling::fit);
        let border = BorderImage::new_texture(&map.safe_texture());
        border.set_scaling(Scaling::fit);
        table.stack(vec![img as _, border as _]).size(mapsize);

        {
            let map = map.clone();
            table
                .table_background_cons(Some(Styles::black()), move |desc| {
                    desc.top();
                    let t = Table::create();
                    t.margin(6.0);

                    let pane = ScrollPane::new(Some(t.clone() as _));
                    desc.add(pane).grow();

                    t.top();
                    t.defaults().pad_top(10.0).left();

                    t.add_str("@editor.mapname").pad_right(10.0).color(&Color::gray).pad_top(0.0);
                    t.row();
                    t.add_str(&map.name()).grow_x().wrap().pad_top(2.0);
                    t.row();
                    t.add_str("@editor.author").pad_right(10.0).color(&Color::gray);
                    t.row();
                    let author = if !map.custom && map.tags.borrow().get(&"author".to_string()).is_none_or(|a| a.is_empty()) { "Anuke".to_string() } else { map.author() };
                    t.add_str(&author).grow_x().wrap().pad_top(2.0);
                    t.row();

                    if map.tags.borrow().get(&"description".to_string()).is_some_and(|d| !d.is_empty()) {
                        t.add_str("@editor.description").pad_right(10.0).color(&Color::gray).top();
                        t.row();
                        t.add_str(&map.description()).grow_x().wrap_fit(true).pad_top(2.0);
                    }
                })
                .height(mapsize)
                .width(mapsize);
        }

        table.row();

        {
            let (map, d, this) = (map.clone(), dialog.clone(), self.this.clone());
            table
                .button_image(
                    "@editor.openin",
                    Icon::export(),
                    Rc::new(move || {
                        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                                e.begin_edit_map(&map.file);
                            }
                        }));
                        match r {
                            Ok(()) => {
                                d.hide();
                                if let Some(t) = this.upgrade() {
                                    t.hide();
                                }
                            }
                            Err(e) => {
                                let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                                Log::err(&msg, &[]);
                                Vars::ui().show_error_message("@error.mapnotfound");
                            }
                        }
                    }),
                )
                .fill_x()
                .height(54.0)
                .margin_left(10.0);
        }

        {
            let (map2, d, this) = (map.clone(), dialog.clone(), self.this.clone());
            // `steam` is false on this target: the workshop branch (`platform.viewListing`) is never taken
            table
                .button_image(
                    "@delete",
                    Icon::trash(),
                    Rc::new(move || {
                        let (map, d, this) = (map2.clone(), d.clone(), this.clone());
                        Vars::ui().show_confirm(
                            "@confirm",
                            &Core::bundle().format("map.delete", &[arc_core::rt::message_format::FmtArg::from(map.name().as_str())]),
                            Rc::new(move || {
                                Vars::maps().remove_map(&map);
                                d.hide();
                                if let Some(t) = this.upgrade() {
                                    t.list.refresh();
                                }
                            }),
                        );
                    }),
                )
                .fill_x()
                .height(54.0)
                .margin_left(10.0)
                .disabled(!map.workshop.get() && !map.custom);
        }

        dialog.show();
    }
}
