// port of: Mindustry-160.8/core/src/mindustry/editor/data/MapImagesView.java

//! Port notes: the zip import decodes the images one after the other on the calling thread (Java used `mainExecutor`); renaming an
//! image moves its entry in the atlas region map (the `name` stored in the shared region data is not changed).

use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::files::zip_fi::ZipFi;
use arc_core::graphics::color::Color;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::pixmap_io::PixmapIO;
use arc_core::graphics::pixmaps::Pixmaps;
use arc_core::rt::message_format::FmtArg;
use arc_core::rt::zip_output::ZipOutputStream;
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::os::OS;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;

use crate::editor::data::asset_view::AssetView;
use crate::editor::data::map_assets_dialog::MapAssetsDialog;
use crate::gen_::{Icon, Tex};
use crate::mod_::data::data_asset::{DataAsset, DataAssetRef};
use crate::mod_::data::data_asset_type::DataAssetType;
use crate::mod_::data::image_asset::ImageAsset;
use crate::mod_::data_image_packer::DataImagePacker;
use crate::mod_::data_manager::DataManager;
use crate::mod_::data_patcher::DataPatcher;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapImagesView`
pub struct MapImagesView;

fn get_images() -> Vec<DataAssetRef> {
    Vars::state().data.get_images()
}

fn path_name(a: &DataAssetRef) -> (String, String, bool) {
    let b = a.borrow();
    (b.base().path.clone(), b.base().name.clone(), b.as_any().downcast_ref::<ImageAsset>().is_some_and(|i| i.is_generated()))
}

fn too_large(w: i32, h: i32) -> String {
    Core::bundle().format(
        "asset.image.toolarge",
        &[FmtArg::Long(w as i64), FmtArg::Long(h as i64), FmtArg::Long(DataPatcher::maxImageSize as i64), FmtArg::Long(DataPatcher::maxImageSize as i64)],
    )
}

impl AssetView for MapImagesView {
    fn build_buttons(&self, diag: &Rc<MapAssetsDialog>, buttons: &Rc<Table>) {
        let d1 = diag.clone();
        buttons
            .button_image(
                "@add",
                Icon::add(),
                Rc::new(move || {
                    let diag = d1.clone();
                    FileChooser::open(&["png", "jpeg", "jpg"]).submit_multi(Rc::new(move |results: Vec<Fi>| {
                        let mut images = get_images();
                        Vars::state().data.clear_generated_images();
                        images.retain(|i| !path_name(i).2);

                        for result in results {
                            let r = arc_core::rt::throwable::try_catch(|| {
                                let mut pix = Pixmap::new_file(&result);
                                let (width, height) = (pix.width, pix.height);
                                Pixmaps::bleed(&mut pix);
                                let bytes = PixmapIO::write_png_bytes(&pix).unwrap_or_default();
                                pix.dispose();

                                if width > DataPatcher::maxImageSize || height > DataPatcher::maxImageSize {
                                    Vars::ui().show_error_message(&too_large(width, height));
                                    return;
                                }

                                let name = result.name_without_extension();
                                let path = result.name();
                                let other = images.iter().map(path_name).find(|(p, n, _)| p.eq_ignore_ascii_case(&path) || n.eq_ignore_ascii_case(&name));
                                if let Some((op, on, _)) = other {
                                    Vars::ui().show_error_message(&Core::bundle().format("asset.image.exists", &[FmtArg::Str(format!("{on} ({op})"))]));
                                    return;
                                }

                                let hash = Vars::asset_cache().add(&bytes);
                                images.push(DataManager::wrap(ImageAsset::new(&path, &hash)));
                            });
                            if let Err(e) = r {
                                Vars::ui().show_exception("", e);
                            }
                        }

                        Vars::state().data.set_assets(DataAssetType::image, images);
                        Vars::state().data.sort_assets(DataAssetType::image);
                        Vars::state().data.regenerate_content_sprites(true);
                        MapAssetsDialog::rebuild(&diag);
                    }));
                }),
            )
            .size_wh(190.0, 64.0);

        let d1 = diag.clone();
        buttons
            .button_image(
                "@edit",
                Icon::menu(),
                Rc::new(move || {
                    let dialog = BaseDialog::new("@edit.menu");
                    let (dlg, diag) = (dialog.clone(), d1.clone());
                    dialog.cont.pane_cons(move |p| {
                        p.margin(10.0);
                        let (dlg, diag) = (dlg.clone(), diag.clone());
                        p.table_background_cons(Some(Tex::button()), move |t| {
                            let style = Styles::flatt();
                            t.defaults().size_wh(280.0, 60.0).left();
                            let (d2, diag2) = (dlg.clone(), diag.clone());
                            t.button_image_style(
                                "@asset.image.importzip",
                                Icon::download(),
                                style.clone(),
                                Rc::new(move || {
                                    let (d3, diag3) = (d2.clone(), diag2.clone());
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
                                        let diag4 = diag3.clone();
                                        Vars::ui().load_and(move || Self::import_zip(&diag4, &file));
                                    }));
                                }),
                            )
                            .margin_left(12.0);
                            t.row();

                            let d2 = dlg.clone();
                            t.button_image_style(
                                "@asset.image.exportzip",
                                Icon::upload(),
                                style.clone(),
                                Rc::new(move || {
                                    let d3 = d2.clone();
                                    FileChooser::export(
                                        "images",
                                        "zip",
                                        Rc::new(move |file: &Fi| {
                                            d3.hide();
                                            use std::io::Write;
                                            let r = (|| -> std::io::Result<()> {
                                                let mut zos = ZipOutputStream::new(file.write());
                                                for image in get_images() {
                                                    let (path, cache) = {
                                                        let b = image.borrow();
                                                        (b.base().path.clone(), b.base().get_cache_file())
                                                    };
                                                    let Some(cache_file) = cache else { continue };
                                                    zos.put_next_entry(&format!("{path}.png"))?;
                                                    zos.write_all(&cache_file.read_bytes())?;
                                                    zos.close_entry()?;
                                                }
                                                zos.close()?;
                                                Ok(())
                                            })();
                                            r.map_err(|e| e.to_string())
                                        }),
                                    );
                                }),
                            )
                            .margin_left(12.0);
                            t.row();

                            let (d2, diag2) = (dlg.clone(), diag.clone());
                            t.button_image_style(
                                "@asset.clearall",
                                Icon::trash(),
                                style,
                                Rc::new(move || {
                                    d2.hide();
                                    let diag3 = diag2.clone();
                                    Vars::ui().show_confirm_text(
                                        "@asset.image.clearall.confirm",
                                        Rc::new(move || {
                                            Vars::state().data.reload_images_with(Vec::new());
                                            MapAssetsDialog::rebuild(&diag3);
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
                }),
            );
    }

    fn build(&self, diag: &Rc<MapAssetsDialog>, inner: &Rc<Table>) {
        inner.clear_children();
        inner.top().left();

        let size = 200.0;
        let cols = (((Core::graphics().get_width() as f32 - Scl::scl(20.0)) * 0.9 / Scl::scl(size + 14.0)) as i32).max(1);
        let mut i = 0;
        for image in get_images() {
            let (ipath, iname, generated) = path_name(&image);
            // showing generated images is confusing, so don't.
            if generated {
                continue;
            }
            if diag.search().is_some_and(|s| !ipath.to_lowercase().contains(&s)) {
                continue;
            }

            let region_name = format!("{}{iname}", DataImagePacker::regionPrefix);
            let found = Core::atlas().has(&region_name);
            let region = Core::atlas().find_or(&region_name, &Core::atlas().find("nomap"));
            let cache_file = image.borrow().base().get_cache_file();
            let (iwidth, iheight) = if found { (region.width, region.height) } else { (1, 1) };
            let ilength = match &cache_file {
                Some(f) if f.exists() => f.length() as i32,
                _ => 0,
            };

            let show_info: Rc<dyn Fn()> = {
                let (region, ipath, iname, region_name) = (region.clone(), ipath.clone(), iname.clone(), region_name.clone());
                Rc::new(move || {
                    let d = BaseDialog::new("@asset.image.info");
                    let max_size = (Core::graphics().get_height() as f32) / Scl::scl(1.0) * 0.8 - Scl::scl(64.0 + 60.0);
                    d.cont.top();
                    let bi = BorderImage::new_region_thick(&region, 4.0);
                    bi.force_nearest.set(true);
                    bi.draw_alpha.set(true);
                    d.cont.add(bi).scaling(Scaling::fit).size(max_size);
                    d.cont.row();
                    d.cont.row().defaults().left();
                    let env = ipath.contains("blocks/environment/");
                    if !found {
                        d.cont.add_str(&format!("{}{}", Core::bundle().get("asset.image.packfailed"), if env { format!("\n{}", Core::bundle().get("asset.image.packfailed.env")) } else { String::new() }));
                        d.cont.row();
                    }
                    let f = |k: &str, a: Vec<FmtArg>| Core::bundle().format(k, &a);
                    d.cont.add_str(&f("asset.image.name", vec![FmtArg::Str(iname.clone())]));
                    d.cont.row();
                    d.cont.add_str(&f("asset.image.region.name", vec![FmtArg::Str(region_name.clone())]));
                    d.cont.row();
                    d.cont.add_str(&f("asset.image.path", vec![FmtArg::Str(iname.clone())]));
                    d.cont.row();
                    d.cont.add_str(&f("asset.image.env", vec![FmtArg::Str(env.to_string())]));
                    d.cont.row();
                    d.cont.add_str(&f("asset.image.size", vec![FmtArg::Long(iwidth as i64), FmtArg::Long(iheight as i64)]));
                    d.cont.row();
                    d.cont.add_str(&f("asset.image.filesize", vec![FmtArg::Str(Strings::format_byte_count(ilength as i64))]));

                    d.add_close_button();
                    d.show();
                })
            };

            let (image2, diag2, region2, show2, ipath2, iname2, rname2) = (image.clone(), diag.clone(), region.clone(), show_info.clone(), ipath.clone(), iname.clone(), region_name.clone());
            inner
                .table_background_cons(Some(Styles::gray_panel()), move |t| {
                    t.margin(5.0);
                    t.top();
                    let bi = BorderImage::new_region_thick(&region2, 4.0);
                    bi.draw_alpha.set(true);
                    bi.add_listener(Rc::new(HandCursorListener::new()));
                    let s3 = show2.clone();
                    bi.clicked(Rc::new(move || s3()));
                    t.add(bi).scaling(Scaling::fit).size(size - 10.0);
                    t.row();
                    t.add_str(&format!("{}{iname2}", if found { "" } else { "[red]⚠[] " }))
                        .tooltip(&format!("{rname2}\n[lightgray]{ipath2}"))
                        .ellipsis(true)
                        .left()
                        .width(size - 10.0)
                        .grow_x();
                    t.row();
                    t.add_str(&format!("{iwidth}x{iheight}")).tooltip(&Strings::format_byte_count(ilength as i64)).color(&Color::lightGray).left().grow_x();
                    t.row();
                    let (image3, diag3, show3, ipath3, iname3, rname3, region3) = (image2.clone(), diag2.clone(), show2.clone(), ipath2.clone(), iname2.clone(), rname2.clone(), region2.clone());
                    t.table_cons(move |b| {
                        b.left();
                        b.defaults().size((size - 10.0) / 4.0);
                        let istyle = Styles::emptyi();
                        let (image4, diag4, ipath4, iname4, rname4) = (image3.clone(), diag3.clone(), ipath3.clone(), iname3.clone(), rname3.clone());
                        let _ = region3;
                        b.button_icon_style(
                            Icon::pencil(),
                            istyle.clone(),
                            Rc::new(move || {
                                let (image5, diag5, iname5, rname5) = (image4.clone(), diag4.clone(), iname4.clone(), rname4.clone());
                                Vars::ui().show_text_input_len(
                                    "@save.rename",
                                    "@patch.path",
                                    1000,
                                    &ipath4,
                                    Rc::new(move |res: String| {
                                        let res = if !res.ends_with(".png") { format!("{res}.png") } else { res };

                                        if !DataAsset::valid_path(&res) {
                                            Vars::ui().show_error_message("@asset.path.invalid");
                                            return;
                                        }

                                        let fi = Fi::new(&res);
                                        let name = fi.name_without_extension();
                                        let path = fi.path_without_extension();
                                        let other = get_images().iter().filter(|p| !Rc::ptr_eq(p, &image5)).map(path_name).find(|(pp, pn, is_gen)| !is_gen && (pp.eq_ignore_ascii_case(&path) || pn.eq_ignore_ascii_case(&name)));
                                        if let Some((op, on, _)) = other {
                                            Vars::ui().show_error_message(&Core::bundle().format("asset.image.exists", &[FmtArg::Str(format!("{on} ({op})"))]));
                                        } else {
                                            // move and rename associated atlas region
                                            let atlas = Core::atlas();
                                            let existing = atlas.get_region_map().get(&rname5).cloned();
                                            if let Some(r) = existing {
                                                atlas.remove_region_map(&rname5);
                                                atlas.put_region_map(&format!("{}{name}", DataImagePacker::regionPrefix), r);
                                            }

                                            let _ = &iname5;
                                            {
                                                let mut b = image5.borrow_mut();
                                                b.base_mut().set_path(&fi.path());
                                                b.base_mut().name = name;
                                            }
                                            MapAssetsDialog::rebuild(&diag5);
                                        }
                                    }),
                                );
                            }),
                        );
                        let s4 = show3.clone();
                        b.button_icon_style(Icon::info(), istyle.clone(), Rc::new(move || s4()));
                        let (image4, iname4) = (image3.clone(), iname3.clone());
                        b.button_icon_style(
                            Icon::export(),
                            istyle.clone(),
                            Rc::new(move || {
                                let image5 = image4.clone();
                                FileChooser::export(
                                    &iname4,
                                    "png",
                                    Rc::new(move |out: &Fi| {
                                        image5.borrow().base().get_cache_file_no_null().copy_to(out);
                                        Ok(())
                                    }),
                                );
                            }),
                        );
                        let (image4, diag4, rname4) = (image3.clone(), diag3.clone(), rname3.clone());
                        b.button_icon_style(
                            Icon::trash(),
                            istyle,
                            Rc::new(move || {
                                let (image5, diag5, rname5) = (image4.clone(), diag4.clone(), rname4.clone());
                                Vars::ui().show_confirm_text(
                                    "@asset.image.delete.confirm",
                                    Rc::new(move || {
                                        Core::atlas().remove_region_map(&rname5);
                                        Core::atlas().get_drawables().remove(&rname5);
                                        Vars::state().data.remove_asset(DataAssetType::image, &image5);
                                        MapAssetsDialog::rebuild(&diag5);
                                    }),
                                );
                            }),
                        )
                        .pad_top(2.0);
                    })
                    .grow_x();
                })
                .pad(4.0)
                .width(size)
                .uniform_y();
            i += 1;
            if i % cols == 0 {
                inner.row();
            }
        }

        if inner.get_children().is_empty() {
            inner.center().add_str("@none.found").pad(10.0);
        }
    }
}

impl MapImagesView {
    /// the zip import of the "edit" menu
    fn import_zip(diag: &Rc<MapAssetsDialog>, target_file: &Fi) {
        struct Res {
            width: i32,
            height: i32,
            path: Fi,
            hash: Option<Vec<u8>>, // None if width/height invalid
        }

        let r = arc_core::rt::throwable::try_catch(|| {
            let mut results: Vec<Option<Res>> = Vec::new();
            let mut errors: Vec<String> = Vec::new();

            let zipped = ZipFi::new(target_file);
            let mut files: Vec<Fi> = Vec::new();
            zipped.walk(&mut |f| {
                if f.ext_equals("png") {
                    files.push(f);
                }
            });
            for ifile in files {
                let r = arc_core::rt::throwable::try_catch(|| {
                    let bytes = ifile.read_bytes();
                    let mut pix = Pixmap::new_encoded_named(&bytes, &ifile.path());
                    let (width, height) = (pix.width, pix.height);
                    let mut hash = None;

                    if width < DataPatcher::maxImageSize && height < DataPatcher::maxImageSize {
                        Pixmaps::bleed(&mut pix);
                        let bytes = PixmapIO::write_png_bytes(&pix).unwrap_or_default();
                        hash = Some(Vars::asset_cache().add(&bytes));
                    }

                    pix.dispose();
                    Res { width, height, path: ifile.clone(), hash }
                });
                match r {
                    Ok(res) => results.push(Some(res)),
                    Err(e) => {
                        errors.push(format!("[accent]{}[white]: {}", ifile.path(), e.get_message().unwrap_or("null")));
                        results.push(None);
                    }
                }
            }

            zipped.delete(); // closes the zip file
            let mut imported = 0;

            Vars::state().data.clear_generated_images();

            for image in results.into_iter().flatten() {
                if image.width > DataPatcher::maxImageSize || image.height > DataPatcher::maxImageSize || image.hash.is_none() {
                    errors.push(format!("[accent]{}[white]: {}", image.path, too_large(image.width, image.height)));
                    continue;
                }

                let path = image.path.path_without_extension();
                let name = image.path.name_without_extension();
                let other = get_images().iter().map(path_name).find(|(op, on, is_gen)| !is_gen && (op.eq_ignore_ascii_case(&path) || on.eq_ignore_ascii_case(&name)));
                if let Some((op, on, _)) = other {
                    errors.push(format!("[accent]{}[white]: {}", image.path, Core::bundle().format("asset.image.exists", &[FmtArg::Str(format!("{on} ({op})"))]).replace('\n', " ")));
                    continue;
                }
                let mut images = get_images();
                images.retain(|i| {
                    let (_, n, g) = path_name(i);
                    !(g && n == name)
                });
                images.push(DataManager::wrap(ImageAsset::new(&path, &image.hash.unwrap())));
                Vars::state().data.set_assets(DataAssetType::image, images);
                imported += 1;
            }

            Vars::state().data.sort_assets(DataAssetType::image);

            Vars::state().data.reload_images_with(get_images());
            Vars::state().data.regenerate_content_sprites(true);
            MapAssetsDialog::rebuild(diag);

            let idiag = BaseDialog::new("@asset.image.imports");
            if imported > 0 {
                idiag.cont.add_str(&Core::bundle().format("asset.image.imported", &[FmtArg::Long(imported)]));
                idiag.cont.row();
            }
            if !errors.is_empty() {
                idiag.cont.add_str("@asset.image.error").pad_bottom(10.0);
                idiag.cont.row();
                idiag.cont.pane_cons(move |ep| {
                    let text = errors.iter().map(|s| format!("[gray]- []{s}")).collect::<Vec<_>>().join("\n");
                    ep.add_str(&text).label_align2(Align::left, Align::left).grow();
                });
            } else if imported == 0 {
                idiag.cont.add_str("@asset.image.none");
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
