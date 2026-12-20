// port of: Mindustry-160.8/core/src/mindustry/editor/data/MapBundlesView.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::scene::ui::layout::table::Table;
use arc_core::struct_::object_map::ObjectMap;
use arc_core::util::align::Align;
use arc_core::util::io::properties_utils::PropertiesUtils;

use crate::editor::data::asset_view::AssetView;
use crate::editor::data::map_assets_dialog::{show_text_import, show_text_view, MapAssetsDialog};
use crate::gen_::{Icon, Tex};
use crate::mod_::data::bundle_asset::BundleAsset;
use crate::mod_::data::data_asset::DataAssetT;
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data_manager::DataManager;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapBundlesView`
pub struct MapBundlesView;

impl AssetView for MapBundlesView {
    fn build(&self, diag: &Rc<MapAssetsDialog>, list: &Rc<Table>) {
        let h = 50.0;

        let bundles = Vars::state().data.get_bundles();

        list.defaults().pad(4.0);
        for bundle in &bundles {
            let name = bundle.borrow().base().name.clone();
            if diag.search().is_some_and(|s| !name.to_lowercase().contains(&s)) {
                continue;
            }

            let file: Option<Fi> = bundle.borrow().base().get_cache_file();

            if file.is_none() {
                list.button_icon_style_size(Some(Icon::warning()), Styles::gray_squarei(), Vars::iconMed, Rc::new(|| Vars::ui().show_info("@asset.broken"))).size(h);
            } else {
                list.add_empty().size(h);
            }

            let lines = {
                let mut b = bundle.borrow_mut();
                let ba = b.as_any_mut().downcast_mut::<BundleAsset>().expect("BundleAsset");
                ba.try_load_cache();
                ba.cached_bundle.as_ref().map(|c| c.size())
            };

            let (n2, f2) = (name.clone(), file.clone());
            list.button_style(
                &format!(
                    "[accent]{name}\n[lightgray][[{}]",
                    Core::bundle().format("bundle.lines", &[lines.map_or(arc_core::rt::message_format::FmtArg::Str("null".to_string()), |l| arc_core::rt::message_format::FmtArg::Long(l as i64))])
                ),
                Styles::grayt(),
                Some(Rc::new(move || {
                    if let Some(f) = &f2 {
                        match arc_core::rt::throwable::try_catch(|| f.read_string()) {
                            Ok(text) => show_text_view(&n2, &text),
                            Err(e) => Vars::ui().show_exception("", e.get_message().unwrap_or("null"), ""),
                        }
                    }
                })),
            )
            .size_wh(if Vars::mobile() { 390.0 } else { 450.0 }, h)
            .margin(10.0)
            .with(|b| b.get_label().set_alignment2(Align::left, Align::left))
            .disabled(file.is_none());

            let (diag2, bundle2) = (diag.clone(), bundle.clone());
            list.button_icon_style_size(
                Some(Icon::refresh()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, bundle3) = (diag2.clone(), bundle2.clone());
                    show_text_import(
                        &["properties", "txt"],
                        Rc::new(move |s| {
                            bundle3.borrow_mut().update_data(s.as_bytes());
                            MapAssetsDialog::rebuild(&diag3);
                        }),
                    );
                }),
            )
            .size(h);

            let (n2, f2) = (name.clone(), file.clone());
            list.button_icon_style_size(
                Some(Icon::export()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let dialog = BaseDialog::new("@editor.export");
                    dialog.add_close_button();
                    let (d1, n3, f3) = (dialog.clone(), n2.clone(), f2.clone());
                    dialog.cont.pane_cons(move |p| {
                        p.margin(10.0);
                        let (d1, n3, f3) = (d1.clone(), n3.clone(), f3.clone());
                        p.table_background_cons(Some(Tex::button()), move |t| {
                            let style = Styles::flatt();
                            t.defaults().size_wh(280.0, 60.0).left();
                            t.row();
                            let (d2, f4) = (d1.clone(), f3.clone());
                            t.button_image_style(
                                "@copy.clipboard",
                                Icon::copy(),
                                style.clone(),
                                Rc::new(move || {
                                    d2.hide();
                                    if let Some(f) = &f4 {
                                        match arc_core::rt::throwable::try_catch(|| f.read_string()) {
                                            Ok(text) => {
                                                Core::app().set_clipboard_text(&text);
                                                Vars::ui().show_info_fade("@copied");
                                            }
                                            Err(e) => Vars::ui().show_exception("", e.get_message().unwrap_or("null"), ""),
                                        }
                                    }
                                }),
                            )
                            .margin_left(12.0)
                            .disabled(Core::app().get_clipboard_text().is_none());
                            t.row();
                            let (d2, n4, f4) = (d1.clone(), n3.clone(), f3.clone());
                            t.button_image_style(
                                "@export.file",
                                Icon::export(),
                                style,
                                Rc::new(move || {
                                    d2.hide();
                                    let f5 = f4.clone();
                                    FileChooser::export(
                                        &n4,
                                        "properties",
                                        Rc::new(move |dest: &Fi| match &f5 {
                                            Some(f) => {
                                                f.copy_to(dest);
                                                Ok(())
                                            }
                                            None => Ok(()),
                                        }),
                                    );
                                }),
                            )
                            .margin_left(12.0);
                            t.row();
                        });
                    });
                    dialog.show();
                }),
            )
            .size(h)
            .disabled(file.is_none());

            let (diag2, bundle2) = (diag.clone(), bundle.clone());
            list.button_icon_style_size(
                Some(Icon::trash()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, bundle3) = (diag2.clone(), bundle2.clone());
                    Vars::ui().show_confirm_text(
                        "@asset.delete.confirm",
                        Rc::new(move || {
                            Vars::state().data.remove_asset(DataAssetType::bundle, &bundle3);
                            MapAssetsDialog::rebuild(&diag3);
                        }),
                    );
                }),
            )
            .size(h);

            list.row();
        }

        if list.get_children().is_empty() {
            list.add_str("@patch.none");
        }
    }

    fn build_buttons(&self, diag: &Rc<MapAssetsDialog>, buttons: &Rc<Table>) {
        let diag = diag.clone();
        buttons
            .button_image(
                "@add",
                Icon::add(),
                Rc::new(move || {
                    let diag = diag.clone();
                    FileChooser::open(&["properties", "txt"]).submit_multi(Rc::new(move |files: Vec<Fi>| {
                        for file in files {
                            let path = file.name();
                            let text = file.read_string();
                            let r = arc_core::rt::throwable::try_catch(|| {
                                if Vars::state().data.has_asset_path(DataAssetType::bundle, &path) {
                                    Vars::ui().show_error_message(&Core::bundle().format("asset.bundle.exists", &[arc_core::rt::message_format::FmtArg::Str(path.clone())]));
                                    return;
                                }
                                let mut map: ObjectMap<String, String> = ObjectMap::new();
                                PropertiesUtils::load(&mut map, &text);
                                let mut bundle = BundleAsset::new();
                                bundle.base.set_path(&path);
                                bundle.update_data(text.as_bytes());
                                Vars::state().data.add_asset(DataAssetType::bundle, DataManager::wrap(bundle));
                            });
                            if let Err(e) = r {
                                Vars::ui().show_exception("", e.get_message().unwrap_or("null"), "");
                            }
                            MapAssetsDialog::rebuild(&diag);
                        }
                    }));
                }),
            )
            .size_wh(190.0, 64.0);
    }
}
