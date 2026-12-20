// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ModBrowserDialog.java

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::graphics::pixmap::Pixmap;
use arc_core::graphics::texture::{Texture, TextureFilter};
use arc_core::rt::main_post::{remote, Remote};
use arc_core::scene::element::{new_element, Element, ElementExt};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::tooltip::Tooltip;
use arc_core::util::align::Align;
use arc_core::util::http::{Http, HttpError};
use arc_core::util::log::Log;
use arc_core::util::scaling::Scaling;
use arc_core::util::serialization::jval::Jval;
use arc_core::util::strings::Strings;

use crate::core::version::Version;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::mod_::mod_listing::ModListing;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

type ListCallback = Rc<dyn Fn(&[ModListing])>;

/// The state shared by the dialog, its callbacks and the icons.
struct State {
    dialog: Rc<BaseDialog>,
    browser_table: RefCell<Option<Rc<Table>>>,
    searchtxt: RefCell<String>,
    mod_list: RefCell<Option<Vec<ModListing>>>,
    fetch_callbacks: RefCell<Vec<ListCallback>>,
    order_date: Cell<bool>,
    fetching_mods: Cell<bool>,
    texture_cache: RefCell<HashMap<String, TextureRegion>>,
}

/// A failed mod-list fetch, sent back to the main thread.
enum ListMsg {
    Loaded(String),
    Failed(String, Option<String>),
}

/// `ModBrowserDialog`
pub struct ModBrowserDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl ModBrowserDialog {
    /// `new ModBrowserDialog()`
    pub fn new() -> Rc<ModBrowserDialog> {
        let dialog = BaseDialog::new("@mods.browser");
        let s = Rc::new(State {
            dialog: dialog.clone(),
            browser_table: RefCell::new(None),
            searchtxt: RefCell::new(String::new()),
            mod_list: RefCell::new(None),
            fetch_callbacks: RefCell::new(Vec::new()),
            order_date: Cell::new(true),
            fetching_mods: Cell::new(false),
            texture_cache: RefCell::new(HashMap::new()),
        });

        {
            let s = s.clone();
            dialog.cont.table_cons(move |table| {
                table.left();
                table.image(Some(Icon::zoom()));
                let s1 = s.clone();
                table.field(Some(&s.searchtxt.borrow()), Some(Rc::new(move |res: String| {
                    *s1.searchtxt.borrow_mut() = res;
                    Self::rebuild_browser(&s1);
                })))
                .grow_x();
                let s2 = s.clone();
                let b = table
                    .button_icon_style_size(Some(Icon::list()), Styles::emptyi(), 32.0, Rc::new(move || {
                        s2.order_date.set(!s2.order_date.get());
                        Self::rebuild_browser(&s2);
                    }))
                    .size(40.0)
                    .get();
                let (s3, bw) = (s.clone(), Rc::downgrade(&b));
                b.update(Rc::new(move || {
                    if let Some(b) = bw.upgrade() {
                        let mut style = (*b.get_style()).clone();
                        let want = if s3.order_date.get() { Icon::list() } else { Icon::star() };
                        style.image_up = Some(want);
                        b.set_style(Rc::new(style));
                    }
                }));
                let s4 = s.clone();
                b.add_listener(Tooltip::new(move |tip| {
                    let s5 = s4.clone();
                    tip.label(Rc::new(move || Core::bundle().get(if s5.order_date.get() { "mods.browser.sortdate" } else { "mods.browser.sortstars" }))).left();
                }));
            })
            .fill_x()
            .pad_bottom(4.0);
        }

        dialog.cont.row();
        {
            let s = s.clone();
            dialog
                .cont
                .pane_cons(move |tablebrow| {
                    tablebrow.margin(10.0).top();
                    *s.browser_table.borrow_mut() = Some(tablebrow.clone());
                })
                .scroll_x(false);
        }
        dialog.add_close_button();
        dialog.make_button_overlay();

        {
            let s = s.clone();
            BaseDialog::on_resize(&(dialog.clone() as Rc<dyn Element>), Rc::new(move || Self::rebuild_browser(&s)));
        }
        {
            let s = s.clone();
            dialog.shown(Rc::new(move || Self::rebuild_browser(&s)));
        }

        Rc::new(ModBrowserDialog { dialog, s })
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `getCachedMod(String repo)`
    pub fn get_cached_mod(&self, repo: &str) -> Option<ModListing> {
        self.s.mod_list.borrow().as_ref()?.iter().find(|m| m.repo.as_deref().is_some_and(|r| r.eq_ignore_ascii_case(repo))).cloned()
    }

    /// `getModList(Cons<Seq<ModListing>> listener)`
    pub fn get_mod_list(&self, listener: ListCallback) {
        Self::get_mod_list_of(&self.s, listener);
    }

    fn get_mod_list_of(s: &Rc<State>, listener: ListCallback) {
        // mods already fetched, use that
        let list = s.mod_list.borrow().clone();
        if let Some(list) = list {
            listener(&list);
            return;
        }

        // queue more callbacks
        s.fetch_callbacks.borrow_mut().push(listener);

        if s.fetching_mods.get() {
            return;
        }

        Self::get_mod_list_internal(s, 0);
    }

    fn get_mod_list_internal(s: &Rc<State>, index: usize) {
        if index >= Vars::modJsonURLs.len() {
            return;
        }

        s.fetching_mods.set(true);

        let s2 = s.clone();
        let done: Remote<ListMsg> = remote(move |msg: ListMsg| match msg {
            ListMsg::Loaded(text) => match Jval::try_read(&text) {
                Ok(json) => {
                    let mut mods: Vec<ModListing> = json.as_array().iter().map(ModListing::from_jval).collect();

                    // `yyyy-MM-dd'T'HH:mm:ss'Z'`: sorts as text; an unparseable date is "now" (the newest)
                    let key = |m: &ModListing| {
                        let t = m.last_updated.clone().unwrap_or_default();
                        let b = t.as_bytes();
                        if t.len() == 20 && b[4] == b'-' && b[7] == b'-' && b[10] == b'T' && b[13] == b':' && b[16] == b':' && b[19] == b'Z' { t } else { "9999".to_string() }
                    };
                    mods.sort_by_key(key);
                    mods.reverse();

                    s2.fetching_mods.set(false);
                    *s2.mod_list.borrow_mut() = Some(mods.clone());

                    let callbacks: Vec<ListCallback> = s2.fetch_callbacks.borrow_mut().drain(..).collect();
                    for c in callbacks {
                        c(&mods);
                    }
                }
                Err(e) => {
                    // failed to parse, should not happen
                    Log::err("@", &[&e.get_message()]);
                    s2.fetch_callbacks.borrow_mut().clear();
                    s2.fetching_mods.set(false);
                    Vars::ui().show_exception("", e.get_message(), "");
                }
            },
            ListMsg::Failed(message, status) => {
                // failed to fetch (different kind of error)
                s2.fetch_callbacks.borrow_mut().clear();
                s2.fetching_mods.set(false);
                if let Some(m) = Vars::ui().mods.borrow().clone() {
                    m.show_mod_error(&crate::ui::dialogs::mods_dialog::ModError::new(status, message));
                }
                s2.dialog.hide();
            }
        });
        let done = Arc::new(std::sync::Mutex::new(done));

        let (done_ok, done_err) = (done.clone(), done);
        let s3 = s.clone();
        let retry = remote(move |next: usize| Self::get_mod_list_internal(&s3, next));
        Http::get(Vars::modJsonURLs[index])
            .error(move |error: HttpError| {
                if index < Vars::modJsonURLs.len() - 1 {
                    retry.send(index + 1);
                } else {
                    let status = error.status().map(|st| arc_core::rt::java::JavaEnum::java_name(st).to_string());
                    done_err.lock().unwrap().send(ListMsg::Failed(error.to_throwable().message.unwrap_or_default(), status));
                }
            })
            .submit(move |mut response| {
                let text = response.get_result_as_string();
                done_ok.lock().unwrap().send(ListMsg::Loaded(text));
                Ok(())
            });
    }

    /// `downloadDependencies(Seq<String> toImport, Cons<Seq<String>> imported)`
    pub fn download_dependencies(&self, to_import: Vec<String>, imported: Rc<dyn Fn(Vec<String>)>) {
        let s = self.s.clone();
        let remaining = Rc::new(RefCell::new(to_import.clone()));
        Self::get_mod_list_of(
            &s,
            Rc::new(move |listings: &[ModListing]| {
                let mut remaining = remaining.borrow_mut();
                for l in listings {
                    if l.internal_name.as_ref().is_some_and(|n| remaining.contains(n)) {
                        let name = l.internal_name.clone().unwrap();
                        remaining.retain(|r| *r != name);
                        if let Some(m) = Vars::ui().mods.borrow().clone() {
                            m.github_import_mod_listing_args(l.repo.clone().unwrap_or_default(), l.has_java, true);
                        }
                    }
                }
                let mut to_import = to_import.clone();
                to_import.retain(|t| !remaining.contains(t));
                imported(to_import.clone());
                Self::display_dependency_import_status(&remaining, &to_import);
            }),
        );
    }

    /// `displayDependencyImportStatus(Seq<String> failed, Seq<String> success)`
    pub fn display_dependency_import_status(failed: &[String], success: &[String]) {
        let d = arc_core::scene::ui::dialog::Dialog::new("");
        d.set_fill_parent(true);
        d.cont.margin(15.0);

        d.cont.add_str("@mod.dependencies.status").color(&Pal::accent).center();
        d.cont.row();
        d.cont.image_empty().width(300.0).pad(2.0).height(4.0).color(&Pal::accent);
        d.cont.row();

        let (failed_c, success_c) = (failed.to_vec(), success.to_vec());
        d.cont
            .pane_cons(move |p| {
                if !success_c.is_empty() {
                    p.add_str("@mod.dependencies.success").color(&Pal::accent).wrap().fill_x().left().label_align(Align::left);
                    p.row();
                    let list = success_c.clone();
                    p.table_cons(move |t| {
                        for dep in &list {
                            t.add_str(&format!("[accent] > []{dep}")).wrap().grow_x().left().label_align(Align::left);
                            t.row();
                        }
                    })
                    .grow_x()
                    .pad_bottom(8.0)
                    .pad_left(8.0);
                    p.row();
                }

                if !failed_c.is_empty() {
                    p.add_str("@mod.dependencies.failure").color(&Color::scarlet).wrap().fill_x().left().label_align(Align::left);
                    p.row();
                    let list = failed_c.clone();
                    p.table_cons(move |t| {
                        for dep in &list {
                            t.add_str(&format!("[scarlet] > []{dep}")).wrap().grow_x().left().label_align(Align::left);
                            t.row();
                        }
                    })
                    .grow_x()
                    .pad_bottom(8.0)
                    .pad_left(8.0);
                }
            })
            .fill_x();
        d.cont.row();

        if !success.is_empty() {
            d.cont.image_empty().width(300.0).pad(2.0).height(4.0).color(&Pal::accent);
            d.cont.row();
            d.cont.add_str("@mods.reloadexit").center();
            d.cont.row();

            d.hidden(Rc::new(|| {
                Log::info("Exiting to reload mods after dependency auto-import.", &[]);
                Core::app().exit();
            }));
        }

        let dw = Rc::downgrade(&d);
        d.cont
            .button("@ok", Some(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            })))
            .size_wh(300.0, 50.0);
        d.close_on_back();
        d.show();
    }

    /// `rebuildBrowser()`
    fn rebuild_browser(s: &Rc<State>) {
        let installed: Vec<String> = Vars::mods().list().iter().filter_map(|m| m.get_repo()).collect();

        let Some(browser_table) = s.browser_table.borrow().clone() else { return };
        browser_table.clear();
        browser_table.add_str("@loading");

        let cols = ((Core::graphics().get_width() as f32 / Scl::scl(480.0)).max(1.0)) as i32;

        let s2 = s.clone();
        Self::get_mod_list_of(
            s,
            Rc::new(move |rlistings: &[ModListing]| {
                let s = &s2;
                let Some(browser_table) = s.browser_table.borrow().clone() else { return };
                browser_table.clear();
                let mut i = 0;

                let mut listings: Vec<ModListing> = rlistings.to_vec();
                if !s.order_date.get() {
                    listings.sort_by_key(|m| -m.stars);
                }

                let searchtxt = s.searchtxt.borrow().clone();
                for mod_ in listings {
                    let name = mod_.name.clone().unwrap_or_default();
                    let repo = mod_.repo.clone().unwrap_or_default();
                    if ((mod_.has_java || mod_.has_scripts && !mod_.ios_compatible) && Vars::ios())
                        || (!Strings::matches(Some(&searchtxt), Some(&name)) && !Strings::matches(Some(&searchtxt), Some(&repo)))
                    {
                        continue;
                    }

                    let size = 64.0;
                    let m1 = mod_.clone();
                    let (inst, s3) = (installed.clone(), s.clone());

                    browser_table
                        .button_cons(
                            move |con| {
                                con.margin(0.0);
                                con.left();

                                let repo = m1.repo.clone().unwrap_or_default();
                                let img = ModIcon::new(&repo, &m1, &s3, if inst.contains(&repo) { Pal::accent } else { Color::lightGray });
                                con.add(img).size(size).pad(4.0 * 2.0);

                                let info_text = format!(
                                    "[accent]{}{}\n[lightgray]\u{e809} {}{}",
                                    m1.name.clone().unwrap_or_default().replace('\n', ""),
                                    if inst.contains(&repo) { format!("\n[lightgray]{}", Core::bundle().get("mod.installed")) } else { String::new() },
                                    m1.stars,
                                    if !Version::is_at_least(m1.min_game_version.as_deref()) {
                                        format!("\n{}", Core::bundle().format("mod.requiresversion", &[arc_core::rt::message_format::FmtArg::Str(m1.min_game_version.clone().unwrap_or_default())]))
                                    } else if m1.has_java && Strings::parse_double(m1.min_game_version.as_deref().unwrap_or(""), 0.0) < Vars::minJavaModGameVersion as f64 && !m1.legacy_compatible {
                                        format!("\n{}", Core::bundle().get("mod.incompatiblemod"))
                                    } else {
                                        String::new()
                                    }
                                );

                                con.add_str(&info_text).width(358.0).wrap().grow().pad4(4.0, 2.0, 4.0, 6.0).top().left().label_align2(Align::topLeft, Align::topLeft);
                            },
                            Rc::new(move || Self::show_details(&mod_)),
                        )
                        .width(438.0)
                        .pad(4.0)
                        .grow_x()
                        .left()
                        .height(size + 8.0 * 2.0)
                        .fill_y();

                    i += 1;
                    if i % cols == 0 {
                        browser_table.row();
                    }
                }
            }),
        );
    }

    /// The details dialog of a listing (the click handler of a browser entry).
    fn show_details(mod_: &ModListing) {
        let name = mod_.name.clone().unwrap_or_default();
        let sel = BaseDialog::new(&name);
        let m = mod_.clone();
        sel.cont
            .pane_cons(move |p| {
                p.add_str(&format!("{}\n\n[accent]{}[lightgray] {}", m.description.clone().unwrap_or_default(), Core::bundle().get("editor.author"), m.author.clone().unwrap_or_default()))
                    .width(if Vars::mobile() { 400.0 } else { 500.0 })
                    .wrap()
                    .pad(4.0)
                    .label_align2(Align::center, Align::left);
            })
            .grow();
        sel.buttons.defaults().size_wh(150.0, 54.0).pad(2.0);
        let sw = Rc::downgrade(&sel);
        sel.buttons.button_image("@back", Icon::left(), Rc::new(move || {
            if let Some(sel) = sw.upgrade() {
                sel.clear();
                sel.hide();
            }
        }));

        let repo = mod_.repo.clone();
        let found = Vars::mods().list().iter().find(|l| repo.is_some() && repo == l.get_repo()).cloned();
        {
            let (sw, m) = (Rc::downgrade(&sel), mod_.clone());
            sel.buttons.button_image(if found.is_none() { "@mods.browser.add" } else { "@mods.browser.reinstall" }, Icon::download(), Rc::new(move || {
                if let Some(sel) = sw.upgrade() {
                    sel.hide();
                }
                if let Some(mods) = Vars::ui().mods.borrow().clone() {
                    mods.github_import_mod_listing(&m);
                }
            }));
        }

        if Core::graphics().is_portrait() {
            sel.buttons.row();
        }

        {
            let repo = mod_.repo.clone().unwrap_or_default();
            sel.buttons.button_image("@mods.github.open", Icon::link(), Rc::new(move || {
                Core::app().open_uri(&format!("https://github.com/{repo}"));
            }));
        }

        {
            let (repo, has_java) = (mod_.repo.clone().unwrap_or_default(), mod_.has_java);
            sel.buttons.button_image("@mods.browser.view-releases", Icon::zoom(), Rc::new(move || {
                if let Some(mods) = Vars::ui().mods.borrow().clone() {
                    mods.view_releases(&repo, has_java, false);
                }
            }));
        }
        sel.close_on_back();
        sel.show();
    }
}

/// The anonymous `BorderImage` of an entry: it requests its icon the first time it is drawn.
struct ModIcon {
    border: BorderImage,
    repo: String,
    has_icon: bool,
    icon_hash: String,
    state: Rc<State>,
    last: RefCell<Option<TextureRegion>>,
}

impl ModIcon {
    const VT: arc_core::scene::element::ElementVt = arc_core::scene::element::ElementVt { draw: Self::draw, ..BorderImage::VT };

    fn new(repo: &str, mod_: &ModListing, state: &Rc<State>, border: Color) -> Rc<ModIcon> {
        let b = new_element(ModIcon { border: BorderImage::new_part(), repo: repo.to_string(), has_icon: mod_.has_icon, icon_hash: mod_.icon_hash.clone(), state: state.clone(), last: RefCell::new(None) });
        Image::init(&*b, None, Scaling::stretch, Align::center);
        b.border.border(&border);
        b.set_drawable(Some(Tex::nomap()));
        b.border.pad.set(Scl::scl(4.0));
        b
    }

    fn draw(this: &dyn Element) {
        BorderImage::draw(this);
        let s = this.find_class::<ModIcon>().expect("ModIcon");

        // textures are only requested when the rendering happens; this assists with culling
        let missing = !s.state.texture_cache.borrow().contains_key(&s.repo);
        if missing {
            let nomap = Core::atlas().find("nomap");
            s.state.texture_cache.borrow_mut().insert(s.repo.clone(), nomap.clone());
            *s.last.borrow_mut() = Some(nomap);

            if s.has_icon {
                let cache_folder: Fi = if Vars::mobile() { Core::files().cache("modIconCache") } else { Vars::data_directory().child("modIconCache") };
                cache_folder.mkdirs();
                let cache_file = cache_folder.child(&format!("{}.png", Strings::sanitize_filename(&format!("{}_{}", s.repo, s.icon_hash))));

                let state = s.state.clone();
                let repo = s.repo.clone();
                let set_texture = remote(move |(repo2, bytes): (String, Vec<u8>)| {
                    let _ = &state;
                    let mut pix = Pixmap::new_encoded(&bytes);
                    let tex = Rc::new(Texture::new_pixmap(&pix));
                    tex.set_filter(TextureFilter::linear);
                    state.texture_cache.borrow_mut().insert(repo2, TextureRegion::new_texture(&tex));
                    pix.dispose();
                });

                if !cache_file.exists() {
                    // fetch from Github
                    let repo_name = repo.replace('/', "_");
                    let cache_path = cache_file.path();
                    let (set_a, set_b) = (set_texture.clone(), set_texture);
                    let (repo_a, repo_b, path_a, path_b) = (repo.clone(), repo.clone(), cache_path.clone(), cache_path);
                    let repo_name2 = repo_name.clone();
                    let fetch = move |set: Remote<(String, Vec<u8>)>, repo: String, path: String| {
                        move |mut res: arc_core::util::http::HttpResponse| {
                            let bytes = res.get_result();
                            // checks that the image is valid before caching it
                            let _ = Pixmap::new_encoded(&bytes);
                            Fi::get(&path).write_bytes(&bytes);
                            set.send((repo.clone(), bytes));
                            Ok(())
                        }
                    };
                    let fetch_b = fetch;
                    Http::get(&format!("https://raw.githubusercontent.com/Anuken/MindustryMods/master/icons/{repo_name}"))
                        .error(move |err: HttpError| {
                            // github ratelimited the client, try jsdelivr instead
                            let not_found = err.status().is_some_and(|st| st == arc_core::util::http::HttpStatus::NOT_FOUND);
                            if !not_found {
                                Http::get(&format!("https://cdn.jsdelivr.net/gh/anuken/mindustrymods/icons/{repo_name2}"))
                                    .error(|_| {}) // nothing I can do about it
                                    .timeout(15_000)
                                    .submit(fetch_b(set_b.clone(), repo_b.clone(), path_b.clone()));
                            }
                        })
                        .timeout(15_000)
                        .submit(fetch(set_a, repo_a, path_a));
                } else {
                    // load from cache
                    let bytes = cache_file.read_bytes();
                    if std::panic::catch_unwind(|| Pixmap::new_encoded(&bytes)).is_ok() {
                        set_texture.send((repo, bytes));
                    } else {
                        cache_file.delete();
                    }
                }
            }
        }

        let next = s.state.texture_cache.borrow().get(&s.repo).cloned();
        let changed = match (&*s.last.borrow(), &next) {
            (Some(a), Some(b)) => a.texture.as_ref().map(Rc::as_ptr) != b.texture.as_ref().map(Rc::as_ptr) || a.u != b.u || a.v != b.v,
            (None, Some(_)) => true,
            _ => false,
        };
        if changed {
            let next = next.unwrap();
            *s.last.borrow_mut() = Some(next.clone());
            s.set_drawable(Some(Rc::new(TextureRegionDrawable::new_region(&next))));
        }
    }
}

arc_core::impl_element!(ModIcon, border, ModIcon::VT);

impl std::ops::Deref for ModIcon {
    type Target = BorderImage;

    fn deref(&self) -> &BorderImage {
        &self.border
    }
}
