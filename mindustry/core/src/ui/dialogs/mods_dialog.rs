// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ModsDialog.java

// PORT-INCOMPLETE: the GitHub importer (`githubImportMod`, `githubImportJavaMod`, `viewReleases`, the update checks) and the mod browser
// (`ModBrowserDialog`: `browser`, `refreshModUpdates`, `hasUpdate`), the Steam buttons, `showModError`, the content viewer of a mod.

use std::cell::{Cell as StdCell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;
use arc_core::util::log::Log;

use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::mod_::mods::{LoadedMod, ModState};
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

use arc_core::rt::jregex::Pattern;
use arc_core::util::strings::Strings;

use crate::core::version::Version;

pub struct ModsDialog {
    pub dialog: Rc<BaseDialog>,
    scroll: StdCell<f32>,
    current_content: RefCell<Option<Rc<BaseDialog>>>,
}

impl ModsDialog {
    /// `modVersionPattern`
    fn mod_version_pattern() -> Pattern {
        Pattern::compile(r"\[[vb](\d+)(?:\.(\d+))?\]")
    }

    /// @return {major, minor} parsed from a leading/trailing "[v{major}]" or "[v{major}.{minor}]" tag, or null if none is found at either end (or the numbers are unparseable).
    /// `parseVersionTag(String str)`
    pub fn parse_version_tag(str_: Option<&str>) -> Option<[i32; 2]> {
        let str_ = str_?;
        let pattern = Self::mod_version_pattern();
        let mut m = pattern.matcher(str_);
        while m.find() {
            if m.start() == 0 || m.end() == str_.len() {
                let major = Strings::parse_int(m.group(1).unwrap_or_default());
                //any major version below 15 is likely a major-version tag like [v7] and should be ignored
                if major == i32::MIN || major < 15 {
                    return None;
                }
                let minor = match m.group(2) {
                    Some(g) => Strings::parse_int(g),
                    None => 0,
                };
                if minor == i32::MIN {
                    return None;
                }
                return Some([major, minor]);
            }
        }
        None
    }

    /// `parseVersion(String str)`
    pub fn parse_version(str_: Option<&str>) -> Option<[i32; 2]> {
        let str_ = str_.filter(|s| !s.is_empty())?;

        let dot = str_.find('.');
        let major_str = dot.map_or(str_, |d| &str_[..d]);
        let minor_str = dot.map(|d| &str_[d + 1..]);

        if major_str.is_empty() || (dot.is_some() && (minor_str.unwrap().is_empty() || str_[dot.unwrap() + 1..].contains('.'))) {
            return None;
        }

        let major = Strings::parse_int(major_str);
        if major == i32::MIN {
            return None;
        }
        let minor = match minor_str {
            Some(m) => Strings::parse_int(m),
            None => 0,
        };
        if minor == i32::MIN {
            return None;
        }

        Some([major, minor])
    }

    /// @return whether the specified release name and its tags match the current game build (e.g. "Bingus Mod [v160]" should only match build 160)
    /// `matchesGameVersion(String releaseTitle)`
    pub fn matches_game_version(release_title: Option<&str>) -> bool {
        Self::matches_game_version_tag(Self::parse_version_tag(release_title))
    }

    /// `matchesGameVersion(int[] tag)`
    pub fn matches_game_version_tag(tag: Option<[i32; 2]>) -> bool {
        //version not specified, matches anything.
        let Some(tag) = tag else { return true };
        //must match exactly; custom builds (-1) do not match.
        //for revisions, either match if the revision is unspecified (v160 -> matches ALL 160.x builds), OR, if it is specified, match the exact version (the mod author must have had a good reason for it)
        Version::get().build == tag[0] && (tag[1] == 0 || Version::get().revision == tag[1])
    }
}

/// `new ModsDialog()` and the dialog's methods.
impl ModsDialog {
    /// `new ModsDialog()`
    pub fn new() -> Rc<ModsDialog> {
        let dialog = BaseDialog::new("@mods");
        dialog.add_close_button();

        if Vars::mods().list().iter().any(|m| m.failed()) {
            // `@mods.restore` is wired below, once the `Rc` of the dialog exists
        } else {
            //no room for both buttons on mobile
            dialog.buttons.button_image("@mods.guide", Icon::link(), Rc::new(|| { Core::app().open_uri(Vars::modGuideURL); })).size_wh(210.0, 64.0);
        }

        if !Vars::mobile() {
            dialog.buttons.button_image("@mods.openfolder", Icon::link(), Rc::new(|| { Core::app().open_folder(&Vars::mod_directory().absolute_path()); }));
        }

        let this = Rc::new(ModsDialog { dialog: dialog.clone(), scroll: StdCell::new(0.0), current_content: RefCell::new(None) });
        let t = Rc::downgrade(&this);

        if Vars::mods().list().iter().any(|m| m.failed()) {
            let t2 = t.clone();
            dialog.buttons.button_image("@mods.restore", Icon::power(), Rc::new(move || {
                for m in Vars::mods().list() {
                    if m.failed() {
                        Vars::mods().set_enabled(&m, true);
                    }
                }
                if let Some(t) = t2.upgrade() {
                    t.setup();
                }
            }));
        }

        let t1 = t.clone();
        dialog.shown(Rc::new(move || {
            if let Some(t) = t1.upgrade() {
                t.setup();
            }
        }));
        let t1 = t.clone();
        BaseDialog::on_resize(
            &(dialog.clone() as Rc<dyn arc_core::scene::element::Element>),
            Rc::new(move || {
                if let Some(t) = t1.upgrade() {
                    t.setup();
                }
            }),
        );

        let t1 = t.clone();
        std::mem::forget(arc_core::events::Events::on(move |_: &crate::game::event_type::ResizeEvent| {
            if let Some(t) = t1.upgrade() {
                if let Some(c) = t.current_content.borrow_mut().take() {
                    c.hide();
                }
            }
        }));

        dialog.hidden(Rc::new(|| {
            if Vars::mods().requires_reload() {
                Vars::mods().reload();
            }
        }));

        this
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `setup()`
    pub fn setup(self: &Rc<Self>) {
        let h = 110.0f32;
        let w = (Core::graphics().get_width() as f32 / Scl::scl(1.05) - Scl::scl(28.0)).min(520.0);

        let cont = self.dialog.cont.clone();
        cont.clear();
        cont.defaults().width((Core::graphics().get_width() as f32 / Scl::scl(1.05)).min(556.0)).pad(4.0);
        cont.add_str("@mod.reloadrequired").visible_by(Rc::new(|| Vars::mods().requires_reload())).center().get().set_alignment(Align::center);
        cont.row();

        let this = Rc::downgrade(self);
        let t_import = this.clone();
        cont.table_cons(move |buttons| {
            buttons.left().defaults().grow_x().height(60.0).uniform_x();

            let style = Styles::flat_bordert();
            let t2 = t_import.clone();
            buttons
                .button_image_style("@mod.import", Icon::add(), style, Rc::new(move || {
                    let dialog = BaseDialog::new("@mod.import");
                    let bstyle = Styles::flatt();

                    let (t3, d3) = (t2.clone(), Rc::downgrade(&dialog));
                    dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
                        t.defaults().size_wh(300.0, 70.0);
                        t.margin(12.0);

                        t.button_image_style("@mod.import.file", Icon::file(), bstyle, Rc::new(move || {
                            if let Some(d) = d3.upgrade() {
                                d.hide();
                            }
                            let t4 = t3.clone();
                            FileChooser::open(&["zip", "jar"]).submit_multi(Rc::new(move |files| {
                                for file in files {
                                    if let Err(e) = Vars::mods().import_mod(&file) {
                                        Vars::ui().show_exception("", &e, "");
                                        Log::err("@", &[&e]);
                                    }
                                }
                                if let Some(t) = t4.upgrade() {
                                    t.setup();
                                }
                            }));
                        }))
                        .margin(12.0);
                    });
                    dialog.add_close_button();
                    dialog.show();
                }))
                .margin(12.0);
            // PORT-INCOMPLETE: the `@mod.import.github` button and `@mods.browser` (ModBrowserDialog)
        })
        .width(w);

        cont.row();

        if !Vars::mods().list().is_empty() {
            let pane_table = Table::create();
            pane_table.margin(10.0).top();
            let (this2, ptable) = (this.clone(), pane_table.clone());

            let rebuild: Rc<dyn Fn(String)> = Rc::new(move |query: String| {
                ptable.clear();
                let mut any = false;
                let mut any_disabled = false;
                for mod_ in Vars::mods().list() {
                    let display = mod_.meta.display_name.clone().unwrap_or_default();
                    if !Strings::matches(Some(&query), Some(&display)) {
                        continue;
                    }
                    any = true;
                    if !mod_.enabled() && !any_disabled {
                        any_disabled = true;
                        ptable.row();
                        ptable.image_empty().grow_x().height(4.0).pad(6.0).color(&Pal::gray).row();
                    }

                    let (m1, t1) = (mod_.clone(), this2.clone());
                    let state_details = Self::get_state_details(&mod_);
                    let (m_btn, t_btn) = (mod_.clone(), this2.clone());
                    ptable
                        .button_cons_style(
                            move |t| Self::build_row(t, &m_btn, &t_btn, state_details.clone(), h),
                            Rc::new(Styles::grayt().button.clone()),
                            Rc::new(move || {
                                if let Some(t) = t1.upgrade() {
                                    Self::show_mod(&t, &m1);
                                }
                            }),
                        )
                        .size_wh(w, h)
                        .grow_x()
                        .pad(4.0)
                        .pad_top(8.0)
                        .row();
                }

                if !any {
                    ptable.add_str("@none.found").color(&Color::lightGray).pad(4.0);
                }
            });

            if !Vars::mobile() || Core::graphics().is_portrait() {
                let rb = rebuild.clone();
                cont.table_cons(move |search| {
                    search.image(Some(Icon::zoom())).pad_right(8.0);
                    search.field(Some(""), Some(Rc::new(move |q: String| rb(q)))).grow_x();
                })
                .fill_x()
                .pad_bottom(4.0);
            }

            cont.row();
            rebuild(String::new());
            let pane = ScrollPane::new(Some(pane_table));
            pane.set_scrolling_disabled_x(true);
            cont.add(pane.clone()).grow();
            pane.set_scroll_y_force(self.scroll.get());
            let (this3, pw) = (Rc::downgrade(self), Rc::downgrade(&pane));
            pane.update(Rc::new(move || {
                if let (Some(t), Some(p)) = (this3.upgrade(), pw.upgrade()) {
                    t.scroll.set(p.get_scroll_y());
                }
            }));
            cont.row();
        } else {
            cont.table_background_cons(Some(Styles::black6()), |t| {
                t.add_str("@mods.none");
            })
            .height(80.0);
        }

        cont.row();
    }

    /// The content of the button of one mod in the list.
    fn build_row(t: &Rc<arc_core::scene::ui::button::Button>, mod_: &Rc<LoadedMod>, this: &std::rc::Weak<ModsDialog>, state_details: Option<String>, h: f32) {
        t.top().left();
        t.margin(12.0);

        if let Some(details) = state_details {
            t.add_listener(arc_core::scene::ui::tooltip::Tooltip::new(move |f| {
                f.background(Some(Styles::black8())).margin(4.0).add_str(&details).grow_x().width(400.0).wrap();
            }));
        }

        t.defaults().left().top();
        let m_title = mod_.clone();
        t.table_cons(move |title1| {
            title1.left();

            let img = BorderImage::new();
            match m_title.icon_texture.borrow().as_ref() {
                Some(tex) => {
                    let mut r = arc_core::graphics::g2d::texture_region::TextureRegion::default();
                    r.set_texture(tex);
                    img.set_drawable(Some(Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&r))));
                }
                None => img.set_drawable(Some(Tex::nomap())),
            }
            img.border(&Pal::accent);
            title1.add(img).size(h - 8.0).pad_top(-8.0).pad_left(-8.0).pad_right(8.0);

            let m_text = m_title.clone();
            title1
                .table_cons(move |text| {
                    let hide_disabled = !m_text.is_supported() || m_text.has_unmet_dependencies() || m_text.has_content_errors();
                    let short_desc = m_text.meta.short_description();
                    let name = Strings::strip_colors(&m_text.meta.display_name.clone().unwrap_or_default());
                    let tail = if m_text.enabled() || hide_disabled {
                        if !short_desc.is_empty() { format!("[lightgray]{short_desc}") } else { String::new() }
                    } else {
                        Core::bundle().get(if m_text.failed() { "mod.failed" } else { "mod.disabled" })
                    };
                    text.add_str(&format!("[accent]{name}\n{tail}")).ellipsis(true).top().width(300.0).grow_x().left();
                    text.row();

                    if let Some(state) = Self::get_state_text(&m_text) {
                        text.label_wrap(&state).grow_x().row();
                    }
                })
                .top()
                .grow_x();

            title1.add_empty().grow_x();
        })
        .grow_x()
        .grow_y()
        .left();

        let (m_right, t_right) = (mod_.clone(), this.clone());
        t.table_cons(move |right| {
            right.right();
            let (m_a, t_a) = (m_right.clone(), t_right.clone());
            right
                .button_icon_style_size(Some(if m_right.enabled() { Icon::downOpen() } else { Icon::upOpen() }), Styles::clear_nonei(), 0.0, Rc::new(move || {
                    Vars::mods().set_enabled(&m_a, !m_a.enabled());
                    if let Some(t) = t_a.upgrade() {
                        t.setup();
                    }
                }))
                .size(50.0)
                .disabled(!m_right.is_supported());

            let (m_b, t_b) = (m_right.clone(), t_right.clone());
            right
                .button_icon_style_size(Some(Icon::trash()), Styles::clear_nonei(), 0.0, Rc::new(move || {
                    let (m_c, t_c) = (m_b.clone(), t_b.clone());
                    Vars::ui().show_confirm("@confirm", "@mod.remove.confirm", Rc::new(move || {
                        Vars::mods().remove_mod(&m_c);
                        if let Some(t) = t_c.upgrade() {
                            t.setup();
                        }
                    }));
                }))
                .size(50.0);
        })
        .grow_x()
        .right()
        .pad_right(-8.0)
        .pad_top(-8.0);
    }

    /// `getStateText(LoadedMod item)`
    fn get_state_text(item: &Rc<LoadedMod>) -> Option<String> {
        Some(
            if item.is_outdated() {
                "@mod.incompatiblemod"
            } else if item.is_blacklisted() {
                "@mod.blacklisted"
            } else if !item.is_supported() {
                "@mod.incompatiblegame"
            } else if item.state.get() == ModState::circularDependencies {
                "@mod.circulardependencies"
            } else if item.state.get() == ModState::incompleteDependencies {
                "@mod.incompletedependencies"
            } else if item.has_unmet_dependencies() {
                "@mod.unmetdependencies"
            } else if item.has_content_errors() {
                "@mod.erroredcontent"
            } else if item.meta.hidden {
                "@mod.multiplayer.compatible"
            } else {
                return None;
            }
            .to_string(),
        )
    }

    /// `getStateDetails(LoadedMod item)`
    fn get_state_details(item: &Rc<LoadedMod>) -> Option<String> {
        use arc_core::rt::message_format::FmtArg;
        Some(if item.is_outdated() {
            "@mod.incompatiblemod.details".to_string()
        } else if item.is_blacklisted() {
            "@mod.blacklisted.details".to_string()
        } else if !item.is_supported() {
            Core::bundle().format("mod.requiresversion.details", &[FmtArg::Str(item.meta.min_game_version.clone().unwrap_or_default())])
        } else if item.state.get() == ModState::circularDependencies {
            "@mod.circulardependencies.details".to_string()
        } else if item.state.get() == ModState::incompleteDependencies {
            Core::bundle().format("mod.incompletedependencies.details", &[FmtArg::Str(item.missing_dependencies.borrow().join(", "))])
        } else if item.has_unmet_dependencies() {
            Core::bundle().format("mod.missingdependencies.details", &[FmtArg::Str(item.missing_dependencies.borrow().join(", "))])
        } else if item.has_content_errors() {
            "@mod.erroredcontent.details".to_string()
        } else {
            return None;
        })
    }

    /// `showMod(LoadedMod mod)`
    fn show_mod(_this: &Rc<Self>, mod_: &Rc<LoadedMod>) {
        let display = mod_.meta.display_name.clone().unwrap_or_default();
        let details = BaseDialog::new(&display);

        details.add_close_button();

        if !Vars::mobile() {
            let m = mod_.clone();
            details.buttons.button_image("@mods.openfolder", Icon::link(), Rc::new(move || { Core::app().open_folder(&m.file.absolute_path()); }));
        }

        let m = mod_.clone();
        details
            .cont
            .pane_cons(move |desc| {
                desc.center();
                desc.defaults().pad_top(10.0).left();

                desc.add_str("@editor.name").pad_right(10.0).color(&Color::gray).pad_top(0.0);
                desc.row();
                desc.add_str(&m.meta.display_name.clone().unwrap_or_default()).grow_x().wrap().pad_top(2.0);
                desc.row();
                if let Some(author) = &m.meta.author {
                    desc.add_str("@editor.author").pad_right(10.0).color(&Color::gray);
                    desc.row();
                    desc.add_str(author).grow_x().wrap().pad_top(2.0);
                    desc.row();
                }
                if let Some(version) = &m.meta.version {
                    desc.add_str("@mod.version").pad_right(10.0).color(&Color::gray).top();
                    desc.row();
                    desc.add_str(version).grow_x().wrap().pad_top(2.0);
                    desc.row();
                }
                if let Some(description) = &m.meta.description {
                    desc.add_str("@editor.description").pad_right(10.0).color(&Color::gray).top();
                    desc.row();
                    desc.add_str(description).grow_x().wrap().pad_top(2.0);
                    desc.row();
                }

                if let Some(state) = Self::get_state_details(&m) {
                    desc.add_str("@mod.disabled").pad_top(13.0).pad_bottom(-6.0).row();
                    desc.add_str(&state).grow_x().wrap().row();
                }
            })
            .width((Core::graphics().get_width() as f32 / Scl::scl(1.0)).min(600.0));

        // PORT-INCOMPLETE: `@mods.viewcontent` (the grid of the content of the mod), `@mods.github.open`, `@mods.browser.reinstall`
        details.show();
    }
}

