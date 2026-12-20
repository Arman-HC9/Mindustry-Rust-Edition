// port of: Mindustry-160.8/core/src/mindustry/editor/data/MapPatchesView.java

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::serialization::json_value::JsonValue;
use arc_core::util::serialization::jval::Jval;

use crate::editor::data::asset_view::AssetView;
use crate::editor::data::map_assets_dialog::{show_text_import, show_text_view, show_warnings, MapAssetsDialog};
use crate::gen_::Icon;
use crate::mod_::data::data_asset::DataAssetRef;
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data::patch_asset::PatchAsset;
use crate::mod_::data_manager::DataManager;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapPatchesView`
pub struct MapPatchesView;

impl AssetView for MapPatchesView {
    fn build_buttons(&self, diag: &Rc<MapAssetsDialog>, buttons: &Rc<Table>) {
        let diag = diag.clone();
        buttons
            .button_image(
                "@add",
                Icon::add(),
                Rc::new(move || {
                    let diag = diag.clone();
                    show_text_import(
                        &["json", "hjson", "json5"],
                        Rc::new(move |s| {
                            Self::add_patch(&s);
                            MapAssetsDialog::rebuild(&diag);
                        }),
                    );
                }),
            )
            .size_wh(190.0, 64.0);
    }

    fn build(&self, diag: &Rc<MapAssetsDialog>, list: &Rc<Table>) {
        let h = 50.0;

        let patches = Vars::state().data.get_patches();

        list.defaults().pad(4.0);
        for patch in &patches {
            let (name, text, warnings, json) = {
                let b = patch.borrow();
                let p = b.as_any().downcast_ref::<PatchAsset>().expect("PatchAsset");
                (p.base.name.clone(), p.patch.clone(), p.warnings.clone(), p.json.clone())
            };
            if diag.search().is_some_and(|s| !name.to_lowercase().contains(&s)) {
                continue;
            }

            let fields = Self::count_fields(&json);

            if !warnings.is_empty() {
                let w = warnings.clone();
                list.button_icon_style_size(Some(Icon::warning()), Styles::gray_squarei(), Vars::iconMed, Rc::new(move || show_warnings("@patch.errors", &w))).size(h);
            } else {
                list.add_empty().size(h);
            }

            let (n2, t2) = (name.clone(), text.clone());
            list.button_style(
                &format!(
                    "{}[lightgray][[{}]",
                    if name.is_empty() { "<unnamed>\n".to_string() } else { format!("[accent]{name}\n") },
                    Core::bundle().format("patch.fields", &[arc_core::rt::message_format::FmtArg::Long(fields as i64)])
                ),
                Styles::grayt(),
                Some(Rc::new(move || {
                    show_text_view(&Core::bundle().format("patch.set", &[arc_core::rt::message_format::FmtArg::Str(if n2.is_empty() { "<unnamed>".to_string() } else { n2.clone() })]), &t2);
                })),
            )
            .size_wh(if Vars::mobile() { 390.0 } else { 450.0 }, h)
            .margin(10.0)
            .with(|b| b.get_label().set_alignment2(Align::left, Align::left));

            let t2 = text.clone();
            list.button_icon_style_size(
                Some(Icon::copy()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    Core::app().set_clipboard_text(&t2);
                    Vars::ui().show_info_fade("@copied");
                }),
            )
            .size(h);

            let (diag2, patches2, patch2) = (diag.clone(), patches.clone(), patch.clone());
            list.button_icon_style_size(
                Some(Icon::refresh()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, idx) = (diag2.clone(), patches2.iter().position(|p| Rc::ptr_eq(p, &patch2)).map_or(-1, |i| i as i32));
                    show_text_import(
                        &["json", "hjson", "json5"],
                        Rc::new(move |s| {
                            Self::add_patch_at(&s, idx);
                            MapAssetsDialog::rebuild(&diag3);
                        }),
                    );
                }),
            )
            .size(h);

            let (diag2, patch2) = (diag.clone(), patch.clone());
            list.button_icon_style_size(
                Some(Icon::trash()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, patch3) = (diag2.clone(), patch2.clone());
                    Vars::ui().show_confirm_text(
                        "@patch.delete.confirm",
                        Rc::new(move || {
                            let mut patches = Vars::state().data.get_patches();
                            patches.retain(|p| !Rc::ptr_eq(p, &patch3));
                            Vars::state().data.reload_patches(patches);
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
}

impl MapPatchesView {
    /// `addPatch(String patch)`
    fn add_patch(patch: &str) {
        Self::add_patch_at(patch, -1);
    }

    /// `addPatch(String patch, int replaceIndex)`
    fn add_patch_at(patch: &str, replace_index: i32) {
        let data = &Vars::state().data;
        let mut patches: Vec<DataAssetRef> = data.get_patches();
        let old_patches = patches.clone();

        let r = arc_core::rt::throwable::try_catch(|| {
            Jval::read(patch); // validation

            let asset = DataManager::wrap(PatchAsset::new(patch));
            if replace_index == -1 {
                patches.push(asset);
            } else {
                patches[replace_index as usize] = asset;
            }

            data.reload_patches(patches.clone());
        });
        if let Err(e) = r {
            data.set_assets(DataAssetType::patch, old_patches);
            Vars::ui().show_exception("@patch.importerror", e.get_message().unwrap_or("null"), "");
        }
    }

    /// `countFields(JsonValue value)`
    fn count_fields(value: &JsonValue) -> i32 {
        if value.is_object() || value.is_array() {
            let mut sum = 0;
            for child in value.iter() {
                sum += Self::count_fields(&child);
            }
            sum.max(1)
        } else {
            1
        }
    }
}
