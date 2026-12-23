// port of: Mindustry-160.8/core/src/mindustry/editor/data/MapAssetsDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::files::zip_fi::ZipFi;
use arc_core::rt::zip_output::ZipOutputStream;
use arc_core::scene::element::ElementExt;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::os::OS;
use arc_core::util::strings::Strings;

use crate::ctype::content_type::ContentType;
use crate::editor::data::asset_view::AssetView;
use crate::editor::data::map_audio_view::MapAudioView;
use crate::editor::data::map_bundles_view::MapBundlesView;
use crate::editor::data::map_content_view::MapContentView;
use crate::editor::data::map_images_view::MapImagesView;
use crate::editor::data::map_patches_view::MapPatchesView;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::mod_::data::content_asset::ContentAsset;
use crate::mod_::data::data_asset::DataAssetRef;
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data_manager::DataManager;
use crate::mod_::data_patcher::DataPatcher;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

fn type_icon(type_: DataAssetType) -> DrawableRef {
    match type_.ordinal() {
        0 => Icon::fileCode(),
        1 => Icon::r#box(),
        2 => Icon::fileText(),
        3 => Icon::image(),
        4 => Icon::volumeUp(),
        _ => Icon::music(),
    }
}

/// `MapAssetsDialog`
pub struct MapAssetsDialog {
    pub dialog: Rc<BaseDialog>,
    views: Vec<Rc<dyn AssetView>>,
    pub search_field: RefCell<Option<Rc<TextField>>>,
    pub search_string: RefCell<Option<String>>,
    list: RefCell<Option<Rc<Table>>>,
    current_type: Cell<DataAssetType>,
}

impl MapAssetsDialog {
    /// `new MapAssetsDialog()`
    pub fn new() -> Rc<MapAssetsDialog> {
        let dialog = BaseDialog::new(""); // title is not displayed
        let this = Rc::new(MapAssetsDialog {
            dialog: dialog.clone(),
            views: vec![
                Rc::new(MapPatchesView) as Rc<dyn AssetView>,
                Rc::new(MapContentView),
                Rc::new(MapBundlesView),
                Rc::new(MapImagesView),
                Rc::new(MapAudioView::new(DataAssetType::sound)),
                Rc::new(MapAudioView::new(DataAssetType::music)),
            ],
            search_field: RefCell::new(None),
            search_string: RefCell::new(None),
            list: RefCell::new(None),
            current_type: Cell::new(DataAssetType::music),
        });

        let t2 = this.clone();
        dialog.shown(Rc::new(move || {
            *t2.search_string.borrow_mut() = None;
            if let Some(f) = t2.search_field.borrow().as_ref() {
                f.set_text(Some(""));
            }
            Self::change_type(&t2, DataAssetType::patch);
        }));

        let t2 = this.clone();
        dialog.hidden(Rc::new(move || {
            if let Some(l) = t2.list.borrow().as_ref() {
                l.clear_children();
            }
            // in case items are added
            DataPatcher::fix_content_arrays();
            // show new blocks
            if let Some(e) = Vars::ui().editor.borrow().as_ref() {
                e.rebuild_block_selection_default();
            }
        }));

        dialog.make_button_overlay();
        dialog.title_table.remove();

        let types = Table::create();
        types.defaults().size(50.0).pad(4.0);

        let t2 = this.clone();
        types.button_icon_style(Icon::menu(), Styles::gray_squarei(), Rc::new(move || Self::show_edit_menu(&t2)));

        types.image(Some(Tex::whiteui())).color(&Pal::accent).size_wh(4.0, 50.0);

        for type_ in DataAssetType::all() {
            let type_ = *type_;
            let (t2, t3) = (this.clone(), this.clone());
            types
                .button_icon_style(type_icon(type_), Styles::gray_togglei(), Rc::new(move || Self::change_type(&t2, type_)))
                .checked_by(move |_| t3.current_type.get() == type_)
                .tooltip(&type_.localized());
        }
        types.image(Some(Tex::whiteui())).color(&Pal::accent).size_wh(4.0, 50.0);

        let t2 = this.clone();
        types
            .table_background_cons(Some(Styles::gray_panel()), move |t| {
                t.margin(8.0);
                let t3 = t2.clone();
                t.label(Rc::new(move || t3.current_type.get().localized()));
            })
            .height(50.0)
            .width(f32::NEG_INFINITY);

        types.add_empty().grow_x();

        types
            .button_image_style("@asset.guide", Icon::link(), Styles::grayt(), Rc::new(|| {
                Core::app().open_uri(Vars::patchesGuideURL);
            }))
            .margin_left(10.0)
            .size_wh(200.0, 50.0)
            .pad(4.0);

        dialog.cont.top().left();

        dialog.cont.add(types).grow_x().left();
        dialog.cont.row();

        let t2 = this.clone();
        dialog
            .cont
            .table_cons(move |search| {
                search.image(Some(Icon::zoom()));

                let t3 = t2.clone();
                let field = search
                    .field(
                        Some(""),
                        Some(Rc::new(move |t: String| {
                            *t3.search_string.borrow_mut() = if !t.is_empty() { Some(t.to_lowercase()) } else { None };
                            Self::rebuild(&t3);
                        })),
                    )
                    .grow_x()
                    .get();
                field.set_message_text(Some("@search"));
                *t2.search_field.borrow_mut() = Some(field);
            })
            .grow_x();
        dialog.cont.row();

        let t2 = this.clone();
        dialog
            .cont
            .pane_cons(move |t| {
                *t2.list.borrow_mut() = Some(t.clone());
            })
            .grow()
            .top();

        this
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `searchString`
    pub fn search(&self) -> Option<String> {
        self.search_string.borrow().clone()
    }

    /// `changeType(DataAssetType type)`
    pub fn change_type(this: &Rc<MapAssetsDialog>, type_: DataAssetType) {
        this.current_type.set(type_);

        this.dialog.buttons.clear_children();
        this.dialog.add_close_button();
        this.views[type_.ordinal() as usize].build_buttons(this, &this.dialog.buttons);

        // make sure new assets appear correctly when switching to the content view
        if type_ == DataAssetType::content {
            Vars::state().data.reload_content(false);
            Vars::state().data.regenerate_content_sprites(false);
        }

        Self::rebuild(this);
    }

    /// `rebuild()`
    pub fn rebuild(this: &Rc<MapAssetsDialog>) {
        let Some(list) = this.list.borrow().clone() else { return };
        list.center().top();
        list.clear_children();
        list.margin_bottom(70.0);

        this.views[this.current_type.get().ordinal() as usize].build(this, &list);
    }

    /// `showEditMenu()`
    fn show_edit_menu(this: &Rc<MapAssetsDialog>) {
        let dialog = BaseDialog::new("@edit.menu");
        let (d1, t1) = (dialog.clone(), this.clone());
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            let (d1, t1) = (d1.clone(), t1.clone());
            p.table_background_cons(Some(Tex::button()), move |t| {
                let style = Styles::flatt();
                t.defaults().size_wh(280.0, 60.0).left();
                let (d2, t2) = (d1.clone(), t1.clone());
                t.button_image_style(
                    "@asset.importzip",
                    Icon::download(),
                    style.clone(),
                    Rc::new(move || {
                        let (d3, t3) = (d2.clone(), t2.clone());
                        FileChooser::open(&["zip"]).submit(Rc::new(move |file: Fi| {
                            // Android doesn't allow accessing the file contents outside the callback; other platforms either copy it already, or don't have dumb permission issues
                            let file = if OS::get().is_android {
                                let target = Vars::tmp_directory().child(&file.name());
                                file.copy_to(&target);
                                target
                            } else {
                                file
                            };

                            d3.hide();
                            let t4 = t3.clone();
                            Vars::ui().load_and(move || Self::import_zip(&t4, &file));
                        }));
                    }),
                )
                .margin_left(12.0);
                t.row();

                let d2 = d1.clone();
                t.button_image_style(
                    "@asset.exportzip",
                    Icon::upload(),
                    style.clone(),
                    Rc::new(move || {
                        let d3 = d2.clone();
                        FileChooser::export(
                            "assets",
                            "zip",
                            Rc::new(move |file: &Fi| {
                                d3.hide();
                                Self::export_zip(file).map_err(|e| e.to_string())
                            }),
                        );
                    }),
                )
                .margin_left(12.0);
                t.row();

                let (d2, t2) = (d1.clone(), t1.clone());
                t.button_image_style(
                    "@asset.clearall",
                    Icon::trash(),
                    style,
                    Rc::new(move || {
                        d2.hide();
                        let t3 = t2.clone();
                        Vars::ui().show_confirm_text(
                            "@asset.clearall.confirm",
                            Rc::new(move || {
                                Vars::state().data.unload();
                                Self::rebuild(&t3);
                            }),
                        );
                    }),
                )
                .margin_left(12.0);
                t.row();
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    fn export_zip(file: &Fi) -> std::io::Result<()> {
        use std::io::Write;
        let mut zos = ZipOutputStream::new(file.write());
        for asset in Vars::state().data.get_all_assets() {
            let a = asset.borrow();
            let path = a.get_full_path();
            if a.is_always_embedded() {
                zos.put_next_entry(&path)?;
                zos.write_all(&a.get_data())?;
                zos.close_entry()?;
            } else {
                let Some(cache_file) = a.base().get_cache_file() else { continue };

                zos.put_next_entry(&path)?;
                zos.write_all(&cache_file.read_bytes())?;
                zos.close_entry()?;
            }
        }
        zos.close()?;
        Ok(())
    }

    fn import_zip(this: &Rc<MapAssetsDialog>, target_file: &Fi) {
        let r = arc_core::rt::throwable::try_catch(|| {
            let mut results: Vec<DataAssetRef> = Vec::new();
            let zipped = ZipFi::new(target_file);
            let mut errors: Vec<String> = Vec::new();
            let data = &Vars::state().data;
            // force regen
            data.clear_generated_images();

            for type_ in DataAssetType::all() {
                let type_ = *type_;
                let folder = zipped.child(type_.folder());
                let ext_ok = |f: &Fi| type_.extensions().contains(&f.extension().to_lowercase().as_str());

                // content has sub-dirs based on type, which need to be passed as context to the reader
                if type_ == DataAssetType::content {
                    for ctype in ContentAsset::loadableContent {
                        let subfolder = folder.child(ctype.folder_name());
                        let files = subfolder.find_all_by(ext_ok);

                        for cfile in files.iter() {
                            let path = cfile.absolute_path()[subfolder.absolute_path().len() + 1..].to_string();
                            if data.has_asset_name_or_path(type_, &Strings::get_file_name_without_extension(&path), &path) {
                                errors.push(format!("Asset of type '{}' with name/path '{path}' already exists.", type_.name()));
                                continue;
                            }

                            match arc_core::rt::throwable::try_catch(|| ContentAsset::new(&path, ctype, &cfile.read_string())) {
                                Ok(asset) => results.push(DataManager::wrap(asset)),
                                Err(e) => {
                                    Log::err_throwable(&e);
                                    errors.push(format!("Error loading content asset: {cfile}: {}", Strings::get_simple_message(&e)));
                                }
                            }
                        }
                    }
                } else {
                    let files = folder.find_all_by(ext_ok);

                    for cfile in files.iter() {
                        let path = cfile.absolute_path()[folder.absolute_path().len() + 1..].to_string();
                        if data.has_asset_name_or_path(type_, &Strings::get_file_name_without_extension(&path), &path) {
                            errors.push(format!("Asset of type '{}' with name/path '{path}' already exists.", type_.name()));
                            continue;
                        }
                        let r = arc_core::rt::throwable::try_catch(|| {
                            let mut asset = type_.create();
                            asset.read_from_zip(&path, cfile);
                            asset
                        });
                        match r {
                            Ok(asset) => results.push(DataManager::wrap_boxed(asset)),
                            Err(e) => {
                                Log::err_throwable(&e);
                                errors.push(format!("Error loading data asset: {cfile}: {}", Strings::get_simple_message(&e)));
                            }
                        }
                    }
                }
            }

            // close zip file contents
            zipped.delete();

            if !results.is_empty() {
                let mut prev = data.get_all_assets();
                prev.extend(results.iter().cloned());
                prev.sort_by(|a, b| a.borrow().compare_to(&*b.borrow()).cmp(&0));
                data.load(prev);
                if !data.get_content().is_empty() {
                    // TODO: packs twice (bad)
                    data.regenerate_content_sprites(false);
                }
                Self::rebuild(this);
            }

            let idiag = BaseDialog::new("@asset.image.imports");
            if !results.is_empty() {
                idiag.cont.add_str(&Core::bundle().format("asset.imported", &[arc_core::rt::message_format::FmtArg::Long(results.len() as i64)]));
                idiag.cont.row();
            }
            if !errors.is_empty() {
                idiag.cont.add_str("@asset.image.error").pad_bottom(10.0);
                idiag.cont.row();
                idiag.cont.pane_cons(move |ep| {
                    let text = errors.iter().map(|s| format!("[gray]- []{s}")).collect::<Vec<_>>().join("\n");
                    ep.add_str(&text).label_align2(Align::left, Align::left).grow();
                });
            } else if results.is_empty() {
                idiag.cont.add_str("@asset.import.none");
            }
            let d = idiag.clone();
            idiag.buttons.button_image("@ok", Icon::ok(), Rc::new(move || d.hide())).size_wh(200.0, 64.0);
            idiag.show();
        });
        if let Err(e) = r {
            Vars::ui().show_exception("", e);
        }
    }
}

/// The "import" dialog shared by the views (clipboard or file): calls `handler` with the text.
pub fn show_text_import(extensions: &'static [&'static str], handler: Rc<dyn Fn(String)>) {
    let dialog = BaseDialog::new("@editor.import");
    let d1 = dialog.clone();
    dialog.cont.pane_cons(move |p| {
        p.margin(10.0);
        let (d1, handler) = (d1.clone(), handler.clone());
        p.table_background_cons(Some(Tex::button()), move |t| {
            let style = Styles::flatt();
            t.defaults().size_wh(280.0, 60.0).left();
            t.row();
            let (d2, h2) = (d1.clone(), handler.clone());
            t.button_image_style(
                "@load.clipboard",
                Icon::copy(),
                style.clone(),
                Rc::new(move || {
                    d2.hide();
                    if let Some(text) = Core::app().get_clipboard_text() {
                        h2(text);
                    }
                }),
            )
            .margin_left(12.0)
            .disabled_by(|_| Core::app().get_clipboard_text().is_none());
            t.row();
            let (d2, h2) = (d1.clone(), handler.clone());
            t.button_image_style(
                "@import.file",
                Icon::download(),
                style,
                Rc::new(move || {
                    let (d3, h3) = (d2.clone(), h2.clone());
                    FileChooser::open(extensions).submit(Rc::new(move |file: Fi| {
                        d3.hide();
                        h3(file.read_string());
                    }));
                }),
            )
            .margin_left(12.0);
            t.row();
        });
    });

    dialog.add_close_button();
    dialog.show();
}

/// A dialog showing a monospace text (the raw patch/content/bundle).
pub fn show_text_view(title: &str, text: &str) {
    let dialog = BaseDialog::new(title);
    let text = text.replace('\t', "  ");
    dialog
        .cont
        .top()
        .pane_cons(move |p| {
            p.top();
            let text = text.clone();
            p.table_background_cons(Some(Styles::gray_panel()), move |inner| {
                inner.add_str(&text).style_label(&Styles::mono_label()).grow().wrap().left().label_align(Align::left);
            })
            .margin(6.0)
            .grow_x()
            .pad(5.0);
            p.row();
        })
        .grow();
    dialog.add_close_button();
    dialog.show();
}

/// A dialog listing warnings (monospace panels).
pub fn show_warnings(title: &str, warnings: &[String]) {
    let dialog = BaseDialog::new(title);
    let warnings: Vec<String> = warnings.iter().map(|w| w.replace('\t', "  ")).collect();
    dialog
        .cont
        .top()
        .pane_cons(move |p| {
            p.top();
            for warning in &warnings {
                let w = warning.clone();
                p.table_background_cons(Some(Styles::gray_panel()), move |inner| {
                    inner.add_str(&w).style_label(&Styles::mono_label()).grow().wrap();
                })
                .margin(6.0)
                .grow_x()
                .pad(3.0);
                p.row();
            }
        })
        .grow();
    dialog.add_close_button();
    dialog.show();
}

#[allow(dead_code)]
fn _content_type(_: ContentType) {}
