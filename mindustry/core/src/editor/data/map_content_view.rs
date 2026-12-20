// port of: Mindustry-160.8/core/src/mindustry/editor/data/MapContentView.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;

use crate::ctype::content_type::ContentType;
use crate::editor::data::asset_view::AssetView;
use crate::editor::data::map_assets_dialog::{show_text_import, show_text_view, show_warnings, MapAssetsDialog};
use crate::gen_::{Icon, Iconc, Tex};
use crate::graphics::pal::Pal;
use crate::mod_::data::content_asset::ContentAsset;
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data_manager::DataManager;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `unsafeNamePattern = [\[\]{}`!@#$%^&*();:,]`
fn has_unsafe_char(name: &str) -> bool {
    name.chars().any(|c| "[]{}`!@#$%^&*();:,".contains(c))
}

/// `contentIcons`
fn content_icon(type_: ContentType) -> Option<DrawableRef> {
    Some(match type_ {
        ContentType::item => Icon::r#box(),
        ContentType::liquid => Icon::liquid(),
        ContentType::unit => Icon::units(),
        ContentType::block => Icon::distribution(),
        ContentType::planet => Icon::planet(),
        ContentType::weather => Icon::drizzle(),
        ContentType::status => Icon::power(),
        _ => return None,
    })
}

/// `MapContentView`
pub struct MapContentView;

impl AssetView for MapContentView {
    fn build(&self, diag: &Rc<MapAssetsDialog>, list: &Rc<Table>) {
        let h = 50.0;

        let contents = Vars::state().data.get_content();

        let mut last_type: Option<ContentType> = None;

        list.defaults().pad(4.0);
        for content in &contents {
            let (name, type_, warnings, errored, data, cont) = {
                let b = content.borrow();
                let c = b.as_any().downcast_ref::<ContentAsset>().expect("ContentAsset");
                (c.base.name.clone(), c.type_, c.warnings.clone(), c.errored, c.data.clone(), c.content)
            };
            if diag.search().is_some_and(|s| !name.to_lowercase().contains(&s)) {
                continue;
            }

            if last_type != Some(type_) {
                last_type = Some(type_);
                list.table_cons(move |t| {
                    t.left();
                    if let Some(i) = content_icon(type_) {
                        t.image(Some(i)).color(&Color::lightGray).size(Vars::iconSmall);
                    }
                    t.add_str(&format!("@content.{}", type_.name())).left().color(&Color::lightGray).pad_left(12.0).pad_right(4.0);
                    t.image(Some(Tex::whiteui())).grow_x().color(&Color::lightGray).height(4.0);
                })
                .colspan(6)
                .fill_x()
                .pad_bottom(8.0);
                list.row();
            }

            if !warnings.is_empty() {
                let mut warns: Vec<String> = Vec::new();
                if errored {
                    warns.push(format!("{} This content has critical errors, and cannot be used until the errors are fixed.", Iconc::warning));
                }
                warns.extend(warnings.iter().cloned());
                list.button_icon_style_size(Some(Icon::warning()), Styles::gray_squarei(), Vars::iconMed, Rc::new(move || show_warnings("@asset.content.errors", &warns))).size(h);
            } else {
                list.add_empty().size(h);
            }

            let icon: DrawableRef = match cont.and_then(|c| c.as_unlockable()) {
                Some(u) => {
                    let ui_icon = u.ui_icon.borrow().clone().filter(|r| r.found());
                    let full_icon = u.full_icon.borrow().clone().filter(|r| r.found());
                    match ui_icon.or(full_icon) {
                        Some(r) => Rc::new(TextureRegionDrawable::new_region(&r)),
                        None => content_icon(type_).unwrap_or_else(Icon::warning),
                    }
                }
                None => content_icon(type_).unwrap_or_else(Icon::warning),
            };
            list.button_icon_style_size(Some(icon), Styles::gray_squarei(), Vars::iconMed, Rc::new(|| {})).touchable(Touchable::disabled).size(h);

            let (n2, d2) = (name.clone(), data.clone());
            list.button_style(
                &format!("[accent]{name}\n[lightgray]{}", Core::bundle().get(&format!("content.{}", type_.name()))),
                Styles::grayt(),
                Some(Rc::new(move || show_text_view(&n2, &d2))),
            )
            .size_wh(if Vars::mobile() { 390.0 } else { 450.0 }, h)
            .margin(10.0)
            .with(|b| b.get_label().set_alignment2(Align::left, Align::left));

            let (diag2, content2) = (diag.clone(), content.clone());
            list.button_icon_style_size(
                Some(Icon::refresh()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, content3) = (diag2.clone(), content2.clone());
                    show_text_import(
                        &["json", "hjson", "json5"],
                        Rc::new(move |str_| {
                            if let Some(c) = content3.borrow_mut().as_any_mut().downcast_mut::<ContentAsset>() {
                                c.data = str_;
                            }
                            let diag4 = diag3.clone();
                            Vars::ui().load_and(move || {
                                Vars::state().data.reload_content(false);
                                Vars::state().data.regenerate_content_sprites(false);
                                MapAssetsDialog::rebuild(&diag4);
                            });
                        }),
                    );
                }),
            )
            .size(h);

            let (n2, d2) = (name.clone(), data.clone());
            list.button_icon_style_size(
                Some(Icon::export()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let dialog = BaseDialog::new("@editor.export");
                    dialog.add_close_button();
                    let (d1, n3, data3) = (dialog.clone(), n2.clone(), d2.clone());
                    dialog.cont.pane_cons(move |p| {
                        p.margin(10.0);
                        let (d1, n3, data3) = (d1.clone(), n3.clone(), data3.clone());
                        p.table_background_cons(Some(Tex::button()), move |t| {
                            let style = Styles::flatt();
                            t.defaults().size_wh(280.0, 60.0).left();
                            t.row();
                            let (d2, data4) = (d1.clone(), data3.clone());
                            t.button_image_style(
                                "@copy.clipboard",
                                Icon::copy(),
                                style.clone(),
                                Rc::new(move || {
                                    d2.hide();
                                    Core::app().set_clipboard_text(&data4);
                                    Vars::ui().show_info_fade("@copied");
                                }),
                            )
                            .margin_left(12.0)
                            .disabled(Core::app().get_clipboard_text().is_none());
                            t.row();
                            let (d2, n4, data4) = (d1.clone(), n3.clone(), data3.clone());
                            t.button_image_style(
                                "@export.file",
                                Icon::export(),
                                style,
                                Rc::new(move || {
                                    d2.hide();
                                    let data5 = data4.clone();
                                    FileChooser::export(&n4, "json", Rc::new(move |file: &Fi| {
                                        file.write_string(&data5);
                                        Ok(())
                                    }));
                                }),
                            )
                            .margin_left(12.0);
                            t.row();
                        });
                    });
                    dialog.show();
                }),
            )
            .size(h);

            let (diag2, content2) = (diag.clone(), content.clone());
            list.button_icon_style_size(
                Some(Icon::trash()),
                Styles::gray_squarei(),
                Vars::iconMed,
                Rc::new(move || {
                    let (diag3, content3) = (diag2.clone(), content2.clone());
                    Vars::ui().show_confirm_text(
                        "@asset.delete.confirm",
                        Rc::new(move || {
                            Vars::state().data.remove_asset(DataAssetType::content, &content3);
                            let c = content3.borrow().as_any().downcast_ref::<ContentAsset>().and_then(|c| c.content);
                            Vars::content().remove(c);
                            Vars::state().data.reload_content(false);
                            MapAssetsDialog::rebuild(&diag3);
                        }),
                    );
                }),
            )
            .size(h);

            list.row();
        }

        if list.get_children().is_empty() {
            list.add_str("@none.found");
        }
    }

    fn build_buttons(&self, diag: &Rc<MapAssetsDialog>, buttons: &Rc<Table>) {
        let diag = diag.clone();
        buttons.button_image("@add", Icon::add(), Rc::new(move || Self::show_import(&diag))).size_wh(190.0, 64.0);
    }
}

impl MapContentView {
    /// `addContent(MapAssetsDialog diag, ContentType type, String path, String data)`
    fn add_content(diag: &Rc<MapAssetsDialog>, type_: ContentType, path: &str, data: &str) {
        let (diag, path, data) = (diag.clone(), path.to_string(), data.to_string());
        Vars::ui().load_and(move || {
            let asset = DataManager::wrap(ContentAsset::new(&path, type_, &data));
            Vars::state().data.add_asset(DataAssetType::content, asset);
            Vars::state().data.reload_content(false);
            Vars::state().data.regenerate_content_sprites(false);
            MapAssetsDialog::rebuild(&diag);
        });
    }

    /// `showImport(MapAssetsDialog diag)`
    fn show_import(diag: &Rc<MapAssetsDialog>) {
        let selected = Rc::new(Cell::new(ContentType::item));
        let invalid = Rc::new(Cell::new(false));

        let choose = BaseDialog::new("@asset.content.add");
        choose.set_fill_parent(false);
        choose.close_on_back();
        choose.cont.add_str("@name").pad_right(10.0);
        let inv = invalid.clone();
        let name_field_cell: Rc<RefCell<Option<Rc<TextField>>>> = Rc::new(RefCell::new(None));
        let nf = name_field_cell.clone();
        let name_field = choose
            .cont
            .field(
                Some(""),
                Some(Rc::new(move |text: String| {
                    // `t.changed(...)`: re-validate on each change
                    let valid = Self::is_safe_content_name(&text);
                    inv.set(Vars::content().by_name(&text).is_some() || !valid);
                })),
            )
            .width(400.0)
            .get();
        name_field.set_filter(Some(Rc::new(|_field: &TextField, c: u16| !char::from_u32(c as u32).is_some_and(|c| c.is_whitespace()))));
        name_field.set_validator(Some(Rc::new(|s: &str| Self::is_safe_content_name(s))));
        *nf.borrow_mut() = Some(name_field.clone());
        choose.cont.row();

        choose.cont.add_str("@asset.content.type").pad_right(10.0);
        let sel = selected.clone();
        choose.cont.table_cons(move |t| {
            let sel2 = sel.clone();
            t.table_background_cons(Some(Styles::gray_panel()), move |c| {
                c.margin(8.0);
                let sel3 = sel2.clone();
                c.label(Rc::new(move || format!("@content.{}", sel3.get().name())));
            })
            .height(50.0)
            .pad(4.0)
            .margin_left(5.0)
            .margin_right(5.0)
            .width(160.0);

            t.image(Some(Tex::whiteui())).color(&Pal::accent).size_wh(4.0, 50.0).pad(4.0);

            for type_ in ContentAsset::loadableContent {
                let (s1, s2) = (sel.clone(), sel.clone());
                t.button_icon_style_size(content_icon(type_), Styles::gray_togglei(), Vars::iconMed, Rc::new(move || s1.set(type_)))
                    .checked_by(move |_| s2.get() == type_)
                    .size(50.0)
                    .pad(4.0)
                    .tooltip(&format!("@content.{}", type_.name()));
            }
        });

        choose.cont.row();

        let (inv, nf2) = (invalid.clone(), name_field.clone());
        choose
            .cont
            .label(Rc::new(move || if !nf2.is_valid() { "@asset.content.badname".to_string() } else { "@asset.content.exists".to_string() }))
            .colspan(2)
            .visible_by(Rc::new(move || inv.get()));

        let c = choose.clone();
        choose.buttons.button_image("@cancel", Icon::cancel(), Rc::new(move || c.hide())).size_wh(170.0, 64.0);

        let (c, d, s, nf2, inv2) = (choose.clone(), diag.clone(), selected.clone(), name_field.clone(), invalid.clone());
        let disabled_now = name_field.get_text().is_empty() || invalid.get();
        let _ = disabled_now;
        choose
            .buttons
            .button_image(
                "@asset.content.import.file",
                Icon::fileText(),
                Rc::new(move || {
                    if nf2.get_text().is_empty() || inv2.get() {
                        return;
                    }
                    let (c, d, s, nf3) = (c.clone(), d.clone(), s.clone(), nf2.clone());
                    FileChooser::open(&["json", "json5", "hjson"]).submit(Rc::new(move |file: Fi| {
                        c.hide();
                        Self::add_content(&d, s.get(), &format!("{}.json", nf3.get_text()), &file.read_string());
                        MapAssetsDialog::rebuild(&d);
                    }));
                }),
            )
            .size_wh(200.0, 64.0);

        let (c, d, s, nf2, inv2) = (choose.clone(), diag.clone(), selected.clone(), name_field.clone(), invalid.clone());
        choose
            .buttons
            .button_image(
                "@asset.content.import.clipboard",
                Icon::copy(),
                Rc::new(move || {
                    if nf2.get_text().is_empty() || inv2.get() {
                        return;
                    }
                    let Some(text) = Core::app().get_clipboard_text() else { return };

                    c.hide();
                    Self::add_content(&d, s.get(), &format!("{}.json", nf2.get_text()), &text);
                }),
            )
            .size_wh(200.0, 64.0);
        choose.show();
    }

    /// `isSafeContentName(String name)`
    pub fn is_safe_content_name(name: &str) -> bool {
        Strings::is_safe_filename(name) && !has_unsafe_char(name)
    }
}

#[allow(dead_code)]
fn _unused() {
    let _ = show_text_import;
}
