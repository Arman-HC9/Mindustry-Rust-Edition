// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ModsDialog.java
// PORT-INCOMPLETE: the Steam buttons (`platform.viewListing/publish`). Deviation: the import of a downloaded mod runs on the main thread (the downloads run on the HTTP threads).

use std::cell::{Cell as StdCell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;
use arc_core::rt::main_post::{remote, Remote};
use arc_core::rt::throwable::Throwable;
use arc_core::util::http::{Http, HttpError, HttpResponse};
use arc_core::util::log::Log;
use arc_core::util::serialization::jval::Jval;
use crate::mod_::mod_listing::ModListing;
use crate::ui::dialogs::mod_browser_dialog::ModBrowserDialog;

use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::mod_::mods::{LoadedMod, ModState};
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::vars::Vars;

use arc_core::rt::jregex::Pattern;
use arc_core::util::strings::Strings;

use crate::core::version::Version;

pub struct ModsDialog {
    pub dialog: Rc<BaseDialog>,
    pub browser: RefCell<Option<Rc<ModBrowserDialog>>>,
    import_progress: Arc<AtomicU32>,
    cancelled_import: Arc<AtomicBool>,
    current_content: RefCell<Option<Rc<BaseDialog>>>,
    downloads: RefCell<Option<Rc<BaseDialog>>>,
    mod_details: RefCell<Option<Rc<BaseDialog>>>,
    scroll: StdCell<f32>,
    /// only records mods that have a valid repo!
    mod_to_listing: RefCell<Vec<(Rc<LoadedMod>, ModListing)>>,
    with_updates: RefCell<Vec<Rc<LoadedMod>>>,
    updater_element: RefCell<Option<Rc<arc_core::scene::element::FnElement>>>,
    /// the handler of the messages of the HTTP threads
    msg: RefCell<Option<Remote<ImportMsg>>>,
    /// the dialog that shows `@mods.browser.fetching`
    release_loading: RefCell<Option<Rc<BaseDialog>>>,
    this: RefCell<Weak<ModsDialog>>,
}

/// An error of an import or of a mod listing fetch, as plain data (it comes from an HTTP thread).
#[derive(Clone, Debug)]
pub struct ModError {
    /// the Java name of the `HttpStatus` of a `HttpStatusException`
    pub status: Option<String>,
    pub message: String,
    /// the messages of the causes
    pub causes: Vec<String>,
}

impl ModError {
    /// An error with no other causes.
    pub fn new(status: Option<String>, message: String) -> ModError {
        ModError { status, causes: vec![message.clone()], message }
    }

    fn from_http(e: &HttpError) -> ModError {
        let t = e.to_throwable();
        let mut causes: Vec<String> = arc_core::util::strings::Strings::get_causes(&t).iter().filter_map(|c| c.message.clone()).collect();
        causes.push(t.message.clone().unwrap_or_default());
        ModError { status: e.status().map(|s| arc_core::rt::java::JavaEnum::java_name(s).to_string()), message: t.message.unwrap_or_default(), causes }
    }
}

/// What the HTTP threads send to the main thread.
enum ImportMsg {
    Fail(ModError),
    /// the zip of a mod was downloaded to `file`
    Downloaded { repo: String, file: String, force_enable: bool },
    /// the JSON of the releases of a repository
    Releases { repo: String, is_java: bool, reinstall: bool, json: String },
    ReleasesFailed(ModError),
}

/// What an import running on the HTTP threads needs (all of it can cross threads).
#[derive(Clone)]
struct ImportCtx {
    msg: Remote<ImportMsg>,
    progress: Arc<AtomicU32>,
    cancelled: Arc<AtomicBool>,
    tmp_dir: String,
    repo: String,
    force_enable: bool,
}

impl ImportCtx {
    fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Relaxed)
    }

    /// `importFail(Throwable t)`
    fn fail(&self, e: HttpError) {
        self.msg.send(ImportMsg::Fail(ModError::from_http(&e)));
    }

    /// `handleMod(String repo, HttpResponse result, boolean forceEnable)` (the download part)
    fn handle_mod(&self, mut result: HttpResponse) -> Result<(), Throwable> {
        use std::io::{Read, Write};
        let file = format!("{}/{}.zip", self.tmp_dir, self.repo.replace('/', ""));
        let len = result.get_content_length();

        let mut copy = || -> std::io::Result<bool> {
            let mut out = std::fs::File::create(&file)?;
            let Some(mut input) = result.get_result_as_stream() else { return Ok(true) };
            let (mut buf, mut total) = ([0u8; 4096], 0i64);
            loop {
                let n = input.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])?;
                total += n as i64;
                if self.cancelled() {
                    return Ok(false);
                }
                if len > 0 {
                    self.progress.store((total as f32 / len as f32).to_bits(), Ordering::Relaxed);
                }
            }
            Ok(true)
        };

        match copy() {
            Ok(true) => {
                if !self.cancelled() {
                    self.msg.send(ImportMsg::Downloaded { repo: self.repo.clone(), file, force_enable: self.force_enable });
                }
            }
            Ok(false) => {}
            Err(e) => {
                if !self.cancelled() {
                    self.msg.send(ImportMsg::Fail(ModError::new(None, e.to_string())));
                }
            }
        }
        Ok(())
    }

    /// `githubImportJavaMod(String repo, String release, boolean forceEnable)`
    fn import_java_mod(&self, release: Option<String>) {
        // grab latest release
        let (ctx, ctx_err) = (self.clone(), self.clone());
        Http::get(&format!("{}/repos/{}/releases/{}", Vars::ghApi, self.repo, release.as_deref().unwrap_or("latest")))
            .error(move |e| ctx_err.fail(e))
            .submit(move |mut res| {
                if ctx.cancelled() {
                    return Ok(());
                }
                let json = Jval::read(&res.get_result_as_string());
                let assets: Vec<Jval> = json.get("assets").map(|a| a.as_array().iter().cloned().collect()).unwrap_or_default();

                // prioritize dexed jar, as that's what Sonnicon's mod template outputs
                let name = |j: &Jval| j.get_string("name");
                let dexed = assets.iter().find(|j| name(j).starts_with("dexed") && name(j).ends_with(".jar"));
                let asset = dexed.or_else(|| assets.iter().find(|j| name(j).ends_with(".jar")));

                if let Some(asset) = asset {
                    // grab actual file
                    let url = asset.get_string("browser_download_url");
                    let (ctx2, ctx_err2) = (ctx.clone(), ctx.clone());
                    Http::get(&url).error(move |e| ctx_err2.fail(e)).submit(move |result| {
                        if ctx2.cancelled() {
                            return Ok(());
                        }
                        ctx2.handle_mod(result)
                    });
                    Ok(())
                } else {
                    Err(Throwable::new("arc.util.ArcRuntimeException", Some("No JAR file found in releases. Make sure you have a valid jar file in the mod's latest Github Release.")))
                }
            });
    }

    /// `githubImportBranch(String branch, String repo, String release, boolean forceEnable)`
    fn import_branch(&self, branch: &str, release: Option<String>) {
        let follow = |ctx: ImportCtx| {
            move |loc: HttpResponse| -> Result<(), Throwable> {
                if ctx.cancelled() {
                    return Ok(());
                }
                if let Some(location) = loc.get_header("Location").map(str::to_string) {
                    let (ctx2, ctx_err) = (ctx.clone(), ctx.clone());
                    Http::get(&location).error(move |e| ctx_err.fail(e)).submit(move |result| {
                        if ctx2.cancelled() {
                            return Ok(());
                        }
                        ctx2.handle_mod(result)
                    });
                    Ok(())
                } else {
                    ctx.handle_mod(loc)
                }
            }
        };

        match release {
            Some(release) => {
                let (ctx, ctx_err) = (self.clone(), self.clone());
                Http::get(&format!("{}/repos/{}/releases/{}", Vars::ghApi, self.repo, release)).error(move |e| ctx_err.fail(e)).submit(move |mut res| {
                    if ctx.cancelled() {
                        return Ok(());
                    }
                    let zip_url = Jval::read(&res.get_result_as_string()).get_string("zipball_url");
                    let ctx_err2 = ctx.clone();
                    Http::get(&zip_url).error(move |e| ctx_err2.fail(e)).submit(follow(ctx.clone()));
                    Ok(())
                });
            }
            None => {
                let ctx_err = self.clone();
                Http::get(&format!("{}/repos/{}/zipball/{}", Vars::ghApi, self.repo, branch)).error(move |e| ctx_err.fail(e)).submit(follow(self.clone()));
            }
        }
    }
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

        let this = Rc::new(ModsDialog {
            dialog: dialog.clone(),
            browser: RefCell::new(None),
            import_progress: Arc::new(AtomicU32::new(0)),
            cancelled_import: Arc::new(AtomicBool::new(false)),
            current_content: RefCell::new(None),
            downloads: RefCell::new(None),
            mod_details: RefCell::new(None),
            scroll: StdCell::new(0.0),
            mod_to_listing: RefCell::new(Vec::new()),
            with_updates: RefCell::new(Vec::new()),
            updater_element: RefCell::new(None),
            msg: RefCell::new(None),
            release_loading: RefCell::new(None),
            this: RefCell::new(Weak::new()),
        });
        let t = Rc::downgrade(&this);
        *this.this.borrow_mut() = t.clone();
        {
            let t = t.clone();
            *this.msg.borrow_mut() = Some(remote(move |m: ImportMsg| {
                if let Some(t) = t.upgrade() {
                    t.handle_msg(m);
                }
            }));
        }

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

                t.with_updates.borrow_mut().clear();
                t.refresh_mod_updates();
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

        let t1 = t.clone();
        dialog.hidden(Rc::new(move || {
            if Vars::mods().requires_reload() {
                Vars::mods().reload();
            }

            if let Some(t) = t1.upgrade() {
                if let Some(e) = t.updater_element.borrow_mut().take() {
                    arc_core::scene::element::ElementExt::remove(&*e);
                }
            }
        }));

        *this.browser.borrow_mut() = Some(ModBrowserDialog::new());

        this
    }

    /// `refreshModUpdates()`
    pub fn refresh_mod_updates(self: &Rc<Self>) {
        let mut repo_to_mod: Vec<(String, Rc<LoadedMod>)> = Vec::new();
        for mod_ in Vars::mods().get_mods() {
            if let Some(repo) = mod_.get_repo() {
                if !mod_.has_steam_id() {
                    repo_to_mod.push((repo, mod_));
                }
            }
        }

        let Some(browser) = self.browser.borrow().clone() else { return };
        let t = Rc::downgrade(self);
        browser.get_mod_list(Rc::new(move |list: &[ModListing]| {
            let Some(t) = t.upgrade() else { return };
            t.with_updates.borrow_mut().clear();
            for entry in list {
                let Some((_, mod_)) = repo_to_mod.iter().find(|(r, _)| Some(r) == entry.repo.as_ref()) else { continue };
                {
                    let mut m = t.mod_to_listing.borrow_mut();
                    m.retain(|(k, _)| !Rc::ptr_eq(k, mod_));
                    m.push((mod_.clone(), entry.clone()));
                }
                let release = entry.get_matching_release();
                // Only compare to the release that fits the current version the client is using, if one exists; don't look for updates that don't match the version
                let version = release.map_or(entry.version.as_deref(), |r| Some(r.version.as_str()));
                if Strings::check_newer_semver(version, mod_.meta.version.as_deref()) {
                    t.with_updates.borrow_mut().push(mod_.clone());
                }
            }

            if !t.with_updates.borrow().is_empty() {
                t.setup();
            }
        }));
    }

    /// `hasUpdate(LoadedMod mod)`
    pub fn has_update(&self, mod_: &Rc<LoadedMod>) -> bool {
        self.with_updates.borrow().iter().any(|m| Rc::ptr_eq(m, mod_))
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
                    let bstyle2 = bstyle.clone();

                    let (t3, d3) = (t2.clone(), Rc::downgrade(&dialog));
                    dialog.cont.table_background_cons(Some(Tex::button()), move |t| {
                        t.defaults().size_wh(300.0, 70.0);
                        t.margin(12.0);

                        let (t4, d4) = (t3.clone(), d3.clone());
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

                        t.row();

                        t.button_image_style("@mod.import.github", Icon::github(), bstyle2, Rc::new(move || {
                            if let Some(d) = d4.upgrade() {
                                d.hide();
                            }

                            let t5 = t4.clone();
                            Vars::ui().show_text_input_len("@mod.import.github", "", 64, &Core::settings().get_string_or("lastmod", Some("")).unwrap_or_default(), Rc::new(move |text: String| {
                                // clean up the text in case somebody inputs a URL or adds random spaces
                                let mut text = text.trim().replace(' ', "");
                                if let Some(rest) = text.strip_prefix("https://github.com/") {
                                    text = rest.to_string();
                                }

                                Core::settings().put("lastmod", text.clone());
                                let Some(this) = t5.upgrade() else { return };
                                let listing = this.browser.borrow().as_ref().and_then(|b| b.get_cached_mod(&text));
                                match listing {
                                    // auto-choose release when a listing is found
                                    Some(l) => this.github_import_mod_listing(&l),
                                    // this will auto-detect whether it's java, then grab latest release unconditionally
                                    // TODO: would be nice to grab version-appropriate release but I don't want to copy-paste browser logic for this
                                    None => this.github_import_mod(&text, false, None, true),
                                }
                            }));
                        }))
                        .margin(12.0);
                    });
                    dialog.add_close_button();
                    dialog.show();
                }))
                .margin(12.0);

            let t6 = t_import.clone();
            buttons
                .button_image_style("@mods.browser", Icon::menu(), Styles::flat_bordert(), Rc::new(move || {
                    if let Some(b) = t6.upgrade().and_then(|t| t.browser.borrow().clone()) {
                        b.show();
                    }
                }))
                .margin(12.0);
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

                    if this2.upgrade().is_some_and(|t| t.has_update(&mod_)) {
                        let (t_u, m_u) = (this2.clone(), mod_.clone());
                        let version = this2.upgrade().and_then(|t| t.mod_to_listing.borrow().iter().find(|(k, _)| Rc::ptr_eq(k, &mod_)).map(|(_, l)| l.version.clone().unwrap_or_default()));
                        ptable
                            .button_cons_style(
                                move |b| {
                                    b.margin(6.0);
                                    b.left();
                                    b.image(Some(Icon::download())).color(&Color::lightGray).size(Vars::iconMed).pad_right(8.0);
                                    b.add_str(&Core::bundle().format("mods.update.available", &[arc_core::rt::message_format::FmtArg::Str(version.unwrap_or_else(|| "<unknown>".to_string()))]));
                                },
                                Rc::new(Styles::grayt().button.clone()),
                                Rc::new(move || {
                                    if let Some(t) = t_u.upgrade() {
                                        t.github_import_mod(&m_u.get_repo().unwrap_or_default(), m_u.is_java(), None, false);
                                    }
                                }),
                            )
                            .width(w)
                            .height(48.0)
                            .pad_top(-4.0)
                            .row();
                    }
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

            if self.with_updates.borrow().len() > 1 {
                let t_all = Rc::downgrade(self);
                cont.button_cons_style(
                    |b| {
                        b.margin(6.0);
                        b.image(Some(Icon::download())).size(Vars::iconMed).pad_right(8.0);
                        b.add_str("@mods.update.all");
                        b.image(Some(Icon::download())).size(Vars::iconMed).pad_left(8.0);
                    },
                    Rc::new(Styles::grayt().button.clone()),
                    Rc::new(move || {
                        let Some(t) = t_all.upgrade() else { return };
                        let queue: Vec<Rc<LoadedMod>> = t.with_updates.borrow().clone();
                        let index = Rc::new(StdCell::new(0usize));

                        // TODO: this is an awful hack that forces mods to be downloaded in sequence
                        // handling callbacks in the functions is extremely tedious, so this is the cleanest method I could find
                        t.cancelled_import.store(false, Ordering::Relaxed);
                        if let Some(e) = t.updater_element.borrow_mut().take() {
                            e.remove();
                        }
                        let element = arc_core::scene::element::FnElement::new(|_| {});
                        let tw = Rc::downgrade(&t);
                        *element.on_act.borrow_mut() = Some(Box::new(move |this, _| {
                            let Some(t) = tw.upgrade() else { return };
                            if index.get() >= queue.len() || t.cancelled_import.load(Ordering::Relaxed) {
                                this.remove();
                            } else if !Vars::ui().loadfrag.borrow().as_ref().is_some_and(|l| l.shown()) {
                                // loading not shown, queue next one
                                let next = queue[index.get()].clone();
                                index.set(index.get() + 1);

                                t.github_import_mod(&next.get_repo().unwrap_or_default(), next.is_java(), None, false);
                            }
                        }));
                        arc_core::scene::group::Group::add_child(&*t.dialog, element.clone());
                        *t.updater_element.borrow_mut() = Some(element);
                    }),
                )
                .pad_top(8.0)
                .width(w)
                .height(60.0)
                .pad_top(12.0)
                .row();
            }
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
                            t.with_updates.borrow_mut().retain(|m| !Rc::ptr_eq(m, &m_c));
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
    fn show_mod(this: &Rc<Self>, mod_: &Rc<LoadedMod>) {
        let display = mod_.meta.display_name.clone().unwrap_or_default();
        let details = BaseDialog::new(&display);
        *this.mod_details.borrow_mut() = Some(details.clone());

        details.add_close_button();

        if !Vars::mobile() {
            let m = mod_.clone();
            details.buttons.button_image("@mods.openfolder", Icon::link(), Rc::new(move || { Core::app().open_folder(&m.file.absolute_path()); }));
        }

        if let Some(repo) = mod_.get_repo() {
            let show_import = !mod_.has_steam_id();
            let r = repo.clone();
            details.buttons.button_image("@mods.github.open", Icon::link(), Rc::new(move || {
                Core::app().open_uri(&format!("https://github.com/{r}"));
            }));
            if Vars::mobile() && show_import {
                details.buttons.row();
            }
            if show_import {
                let (t, m) = (Rc::downgrade(this), mod_.clone());
                details.buttons.button_image("@mods.browser.reinstall", Icon::download(), Rc::new(move || {
                    if let Some(t) = t.upgrade() {
                        t.view_releases(&repo, m.is_java(), true);
                    }
                }));
            }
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

        let all: Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT> = Vars::content()
            .get_content_map()
            .iter()
            .flat_map(|l| l.iter())
            .filter_map(|c| c.as_unlockable())
            .filter(|u| u.content().minfo.borrow().mod_.as_ref().is_some_and(|m| Rc::ptr_eq(m, mod_)) && !crate::ctype::unlockable_content::UnlockableExt::is_hidden(*u))
            .collect();
        if !all.is_empty() {
            details.cont.row();
            let (t, m) = (Rc::downgrade(this), mod_.clone());
            details
                .cont
                .button_image("@mods.viewcontent", Icon::book(), Rc::new(move || {
                    let d = BaseDialog::new(&m.meta.display_name.clone().unwrap_or_default());
                    let all = all.clone();
                    d.cont
                        .pane_cons(move |cs| {
                            let mut i = 0;
                            for c in all.iter().copied() {
                                let b = cs
                                    .button_icon_style_size(
                                        Some(Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&c.unlockable_part().ui_icon.borrow().clone().unwrap_or_default()))),
                                        Styles::flati(),
                                        Vars::iconMed,
                                        Rc::new(move || {
                                            if let Some(d) = Vars::ui().content.borrow().as_ref() {
                                                d.show(c);
                                            }
                                        }),
                                    )
                                    .size(50.0)
                                    .tooltip(&c.unlockable_part().localized_name.borrow())
                                    .get();
                                let bw = Rc::downgrade(&b);
                                b.update(Rc::new(move || {
                                    if let Some(b) = bw.upgrade() {
                                        let over = b.is_over();
                                        let target = if over { Color::white } else { Color::lightGray };
                                        let img = b.get_image();
                                        let mut col = img.color();
                                        col.lerp(&target, 0.4 * arc_core::util::time::Time::get().delta);
                                        img.set_color(&col);
                                    }
                                }));

                                i += 1;
                                if i % ((Core::graphics().get_width() as f32 / Scl::scl(110.0)).min(14.0) as i32).max(1) == 0 {
                                    cs.row();
                                }
                            }
                        })
                        .grow();
                    d.add_close_button();
                    d.show();
                    if let Some(t) = t.upgrade() {
                        *t.current_content.borrow_mut() = Some(d);
                    }
                }))
                .size_wh(300.0, 50.0)
                .pad(4.0);
        }

        details.show();
    }
}


/// The GitHub importer and the releases viewer.
impl ModsDialog {
    /// `handleMod(...)` and the other results of the HTTP threads, on the main thread.
    fn handle_msg(self: &Rc<Self>, m: ImportMsg) {
        match m {
            ImportMsg::Fail(e) => {
                if !self.cancelled_import.load(Ordering::Relaxed) {
                    self.show_mod_error(&e);
                }
            }
            ImportMsg::Downloaded { repo, file, force_enable } => {
                if self.cancelled_import.load(Ordering::Relaxed) {
                    return;
                }
                let fi = arc_core::files::fi::Fi::get(&file);
                match Vars::mods().import_mod_force(&fi, force_enable) {
                    Ok(mod_) => {
                        mod_.set_repo(&repo);
                        fi.delete();
                        self.with_updates.borrow_mut().retain(|l| l.get_repo().as_deref() != Some(repo.as_str()));

                        self.setup();
                        Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
                        if let Some(d) = self.downloads.borrow().as_ref() {
                            d.hide();
                        }
                        if let Some(d) = self.mod_details.borrow().as_ref() {
                            d.hide();
                        }
                    }
                    Err(e) => {
                        fi.delete();
                        self.show_mod_error(&ModError::new(None, e));
                    }
                }
            }
            ImportMsg::Releases { repo, is_java, reinstall, json } => {
                if let Some(l) = self.release_loading.borrow_mut().take() {
                    l.hide();
                }
                self.show_releases(&repo, is_java, reinstall, &json);
            }
            ImportMsg::ReleasesFailed(e) => {
                self.show_mod_error(&e);
                if let Some(l) = self.release_loading.borrow_mut().take() {
                    l.hide();
                }
            }
        }
    }

    /// `showModError(Throwable error)`
    pub fn show_mod_error(&self, error: &ModError) {
        if let Some(lf) = Vars::ui().loadfrag.borrow().as_ref() {
            lf.hide();
        }

        if error.causes.iter().any(|c| c.contains("trust anchor") || c.contains("SSL") || c.contains("protocol")) {
            Vars::ui().show_error_message("@feature.unsupported");
        } else if let Some(status) = &error.status {
            use arc_core::rt::message_format::FmtArg;
            Vars::ui().show_error_message(&Core::bundle().format("connectfail", &[FmtArg::Str(Strings::capitalize(&status.to_lowercase()))]));
        } else if error.message.to_lowercase().contains("writable dex") {
            Vars::ui().show_exception("@error.moddex", &error.message, "");
        } else {
            Vars::ui().show_exception("", &error.message, "");
        }
    }

    /// `viewReleases(String repo, boolean isJava, boolean reinstall)`
    pub fn view_releases(&self, repo: &str, is_java: bool, reinstall: bool) {
        let load = BaseDialog::new("");
        load.cont.add_str(&format!("[accent]{}", Core::bundle().get("mods.browser.fetching")));
        load.show();
        *self.release_loading.borrow_mut() = Some(load);

        let Some(msg) = self.msg.borrow().clone() else { return };
        let (msg_err, repo_s) = (msg.clone(), repo.to_string());
        Http::get(&format!("{}/repos/{}/releases", Vars::ghApi, repo))
            .error(move |e| msg_err.send(ImportMsg::ReleasesFailed(ModError::from_http(&e))))
            .submit(move |mut res| {
                msg.send(ImportMsg::Releases { repo: repo_s.clone(), is_java, reinstall, json: res.get_result_as_string() });
                Ok(())
            });
    }

    /// The part of `viewReleases` that runs once the releases are known.
    fn show_releases(self: &Rc<Self>, repo: &str, is_java: bool, reinstall: bool, json: &str) {
        let releases: Vec<Jval> = match Jval::try_read(json) {
            Ok(j) => j.as_array().iter().cloned().collect(),
            Err(e) => {
                self.show_mod_error(&ModError::new(None, e.get_message().to_string()));
                return;
            }
        };

        if releases.is_empty() {
            if reinstall && !is_java {
                self.github_import_mod(repo, is_java, None, false);
            } else {
                Vars::ui().show_info("@mods.browser.noreleases");
            }
            return;
        }

        let downloads = BaseDialog::new("@mods.browser.releases");
        let (this, repo_s) = (Rc::downgrade(self), repo.to_string());
        let darkest = Tex::whiteui().as_texture_region_drawable().map(|d| d.tint(&Pal::darkestGray));
        downloads
            .cont
            .pane_cons(move |p| {
                if reinstall && !is_java {
                    let (this, repo_s) = (this.clone(), repo_s.clone());
                    p.table_background_cons(darkest.clone(), move |t| {
                        t.add_str("@mods.browser.current").top().left().grow_x().wrap().pad(5.0).pad_bottom(15.0);
                        t.row();
                        let (this, repo_s) = (this.clone(), repo_s.clone());
                        t.table_cons(move |b| {
                            b.defaults().size_wh(150.0, 54.0).pad(2.0);
                            let r = repo_s.clone();
                            b.button_image("@mods.github.open", Icon::link(), Rc::new(move || {
                                Core::app().open_uri(&format!("https://github.com/{r}"));
                            }));
                            let (this, r) = (this.clone(), repo_s.clone());
                            b.button_image("@mods.browser.add", Icon::download(), Rc::new(move || {
                                if let Some(t) = this.upgrade() {
                                    t.github_import_mod(&r, is_java, None, false);
                                }
                            }));
                        })
                        .right();
                    })
                    .margin(5.0)
                    .grow_x()
                    .pad(5.0);
                    p.row();
                }

                let count = releases.len();
                for (j, release) in releases.iter().enumerate() {
                    let (this, repo_s, release, darkest) = (this.clone(), repo_s.clone(), release.clone(), darkest.clone());
                    p.table_background_cons(darkest, move |t| {
                        let latest = if j == 0 { format!(" {}", Core::bundle().get("mods.browser.latest")) } else { String::new() };
                        t.add_str(&format!("[accent]{}{}", release.get_string("name"), latest)).top().left().grow_x().wrap().pad(5.0);
                        t.row();
                        t.add_str(&release.get_string("published_at").chars().take(10).collect::<String>().replace('-', "/")).top().left().grow_x().wrap().pad(5.0).color(&Color::gray);
                        t.row();
                        t.table_cons(move |b| {
                            b.defaults().size_wh(150.0, 54.0).pad(2.0);
                            let rel = release.clone();
                            b.button_image("@mods.github.open-release", Icon::link(), Rc::new(move || {
                                Core::app().open_uri(&rel.get_string("html_url"));
                            }));
                            let (this, repo_s, rel) = (this.clone(), repo_s.clone(), release.clone());
                            b.button_image("@mods.browser.add", Icon::download(), Rc::new(move || {
                                let release_url = rel.get_string("url");
                                if let Some(t) = this.upgrade() {
                                    t.github_import_mod(&repo_s, is_java, Some(release_url[release_url.rfind('/').map_or(0, |i| i + 1)..].to_string()), true);
                                }
                            }));
                        })
                        .right();
                    })
                    .margin(5.0)
                    .grow_x()
                    .pad(5.0);

                    if j < count - 1 {
                        p.row();
                    }
                }
            })
            .width(500.0)
            .scroll_x(false)
            .fill_y();
        let dw = Rc::downgrade(&downloads);
        downloads
            .buttons
            .button_image("@back", Icon::left(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.clear();
                    d.hide();
                }
            }))
            .size_wh(150.0, 54.0)
            .pad(2.0);
        downloads.close_on_back();
        downloads.show();
        *self.downloads.borrow_mut() = Some(downloads);
    }

    /// `githubImportMod(ModListing mod)`
    pub fn github_import_mod_listing(&self, mod_: &ModListing) {
        let matching = mod_.get_matching_release().map(|r| r.id.clone());
        self.github_import_mod(&mod_.repo.clone().unwrap_or_default(), mod_.has_java, matching, true);
    }

    /// `githubImportMod(String repo, boolean isJava, boolean forceEnable)`
    pub fn github_import_mod_listing_args(&self, repo: String, is_java: bool, force_enable: bool) {
        self.github_import_mod(&repo, is_java, None, force_enable);
    }

    /// `githubImportMod(String repo, boolean isJava, String release, boolean forceEnable)`
    pub fn github_import_mod(&self, repo: &str, is_java: bool, release: Option<String>, force_enable: bool) {
        self.import_progress.store(0f32.to_bits(), Ordering::Relaxed);
        self.cancelled_import.store(false, Ordering::Relaxed);
        let ui = Vars::ui();
        let lf = ui.loadfrag.borrow().clone().expect("loadfrag");
        lf.show_text(&Core::bundle().format("mods.downloading", &[arc_core::rt::message_format::FmtArg::Str(repo.to_string())]));
        let progress = self.import_progress.clone();
        lf.set_progress_prov(Rc::new(move || f32::from_bits(progress.load(Ordering::Relaxed))));
        let (cancelled, lf2) = (self.cancelled_import.clone(), Rc::downgrade(&lf));
        lf.set_button(Rc::new(move || {
            if let Some(lf) = lf2.upgrade() {
                lf.hide();
            }
            cancelled.store(true, Ordering::Relaxed);
        }));

        let Some(msg) = self.msg.borrow().clone() else { return };
        let ctx = ImportCtx {
            msg,
            progress: self.import_progress.clone(),
            cancelled: self.cancelled_import.clone(),
            tmp_dir: Vars::tmp_directory().absolute_path(),
            repo: repo.to_string(),
            force_enable,
        };

        if is_java {
            ctx.import_java_mod(release);
        } else {
            let (ctx2, ctx_err) = (ctx.clone(), ctx.clone());
            Http::get(&format!("{}/repos/{}", Vars::ghApi, repo)).error(move |e| ctx_err.fail(e)).submit(move |mut res| {
                if ctx2.cancelled() {
                    return Ok(());
                }
                let json = Jval::read(&res.get_result_as_string());
                let main_branch = json.get_string("default_branch");
                let language = json.get_string_or("language", "<none>").unwrap_or_default();

                // this is a crude heuristic for class mods; only required for direct github import
                // TODO make a more reliable way to distinguish java mod repos
                if language == "Java" || language == "Kotlin" || language == "Groovy" || language == "Scala" {
                    ctx2.import_java_mod(release.clone());
                } else {
                    ctx2.import_branch(&main_branch, release.clone());
                }
                Ok(())
            });
        }
    }
}
