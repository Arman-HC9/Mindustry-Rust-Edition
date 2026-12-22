// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/JoinDialog.java

//! Port notes: the Steam lobbies (banner, banned hosts, header text) are deferred. Composition (`JoinDialog` holds the `Rc<BaseDialog>` and a shared [`State`] the Java fields/closures use). The ping/discover callbacks
//! cross threads through `rt::main_post::remote*` (the UI is not `Send`). The persisted `servers` setting is a `Seq<Server>` of `ServerData`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::Ordering;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_ext_freetype::freetype::free_type_font_generator::IGNORE_DIRTY;
use arc_core::input::key_code::KeyCode;
use arc_core::rt::message_format::FmtArg;
use arc_core::rt::reflect::{self, DynList, FromValue, HasClass, ToValue, Value};
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::image_button::ImageButtonStyle;
use arc_core::scene::ui::layout::collapser::Collapser;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_button::TextButtonStyle;
use arc_core::util::align::Align;
use arc_core::util::http::Http;
use arc_core::util::log::Log;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;
use arc_core::util::timer::{Task, Timer};
use mindustry_attrs::Reflect;

use crate::game::event_type::ClientPreConnectEvent;
use crate::gen_::{Icon, Iconc, Tex};
use crate::graphics::pal::Pal;
use crate::net::host::Host;
use crate::net::packets::KickReason;
use crate::net::server_group::ServerGroup;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::dialogs::palette_dialog::PaletteDialog;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;

const FAVORITE_COUNT_OFFSET: i32 = 9_999_999;

/// mirror of `Vars.fetchedServers` readable from the HTTP thread
static FETCHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// `Strings.count(String, char)`
fn count_char(s: &str, c: char) -> usize {
    s.chars().filter(|x| *x == c).count()
}

/// `JoinDialog.Server`: the persisted part (`ip`, `port`).
#[derive(Clone, Default, Reflect)]
#[java(class = "mindustry.ui.dialogs.JoinDialog$Server")]
pub struct ServerData {
    pub ip: String,
    pub port: i32,
}

impl ServerData {
    fn new() -> ServerData {
        ServerData { ip: String::new(), port: 0 }
    }

    /// `setIP(String ip)`
    fn set_ip(&mut self, ip: &str) {
        let parsed = (|| -> Option<(String, i32)> {
            let is_ipv6 = count_char(ip, ':') > 1;
            let n = ip.len();
            if is_ipv6 && ip.rfind("]:").is_some_and(|i| i != n - 1) {
                let idx = ip.find("]:")?;
                Some((ip[1..idx].to_string(), ip[idx + 2..].parse().ok()?))
            } else if !is_ipv6 && ip.rfind(':').is_some_and(|i| i != n - 1) {
                let idx = ip.rfind(':')?;
                Some((ip[..idx].to_string(), ip[idx + 1..].parse().ok()?))
            } else {
                Some((ip.to_string(), Vars::port))
            }
        })();
        match parsed {
            Some((ip, port)) => {
                self.ip = ip;
                self.port = port;
            }
            None => {
                self.ip = ip.to_string();
                self.port = Vars::port;
            }
        }
    }

    /// `displayIP()`
    fn display_ip(&self) -> String {
        if count_char(&self.ip, ':') > 1 {
            if self.port != Vars::port { format!("[{}]:{}", self.ip, self.port) } else { self.ip.clone() }
        } else {
            format!("{}{}", self.ip, if self.port != Vars::port { format!(":{}", self.port) } else { String::new() })
        }
    }
}

/// a server of the "remote" list with its transient UI state (`content`, `lastHost`)
struct Server {
    data: RefCell<ServerData>,
    content: RefCell<Option<Rc<Table>>>,
    last_host: RefCell<Option<Host>>,
}

impl Server {
    fn new(data: ServerData) -> Rc<Server> {
        Rc::new(Server { data: RefCell::new(data), content: RefCell::new(None), last_host: RefCell::new(None) })
    }
}

struct State {
    dialog: RefCell<Option<Rc<BaseDialog>>>,
    servers: RefCell<Vec<Rc<Server>>>,
    add: Rc<BaseDialog>,
    renaming: RefCell<Option<Rc<Server>>>,
    local: Rc<Table>,
    remote: Rc<Table>,
    global: Rc<Table>,
    hosts: Rc<Table>,
    total_hosts: Cell<i32>,
    refreshes: Cell<i32>,
    show_hidden: Cell<bool>,
    style: Rc<arc_core::scene::ui::text_button::TextButtonStyle>,
    last_ip: RefCell<String>,
    last_port: Cell<i32>,
    last_columns: Cell<i32>,
    ping: RefCell<Option<Task>>,
    server_search: RefCell<String>,
    sort_ping: Cell<bool>,
    /// whether the task that ends `FreeTypeFontData.ignoreDirty` is scheduled
    font_ignore_dirty_task: Cell<bool>,
}

/// `JoinDialog`
pub struct JoinDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

fn dlg(s: &State) -> Rc<BaseDialog> {
    s.dialog.borrow().clone().expect("join dialog")
}

impl JoinDialog {
    /// `new JoinDialog()`
    pub fn new() -> JoinDialog {
        let dialog = BaseDialog::new("@joingame");

        dialog.make_button_overlay();

        #[allow(clippy::field_reassign_with_default)]
        let style = {
        let mut style = TextButtonStyle::default();
        style.over = Some(Styles::flat_over());
        style.font = Some(Fonts::def());
        style.font_color = Some(Color::white);
        style.disabled_font_color = Some(Color::gray);
        style.down = Some(Styles::flat_over());
        style.up = Some(Styles::black5());
        style
        };

        let add = BaseDialog::new("@joingame.title");
        let s = Rc::new(State {
            dialog: RefCell::new(Some(dialog.clone())),
            servers: RefCell::new(Vec::new()),
            add: add.clone(),
            renaming: RefCell::new(None),
            local: Table::create(),
            remote: Table::create(),
            global: Table::create(),
            hosts: Table::create(),
            total_hosts: Cell::new(0),
            refreshes: Cell::new(0),
            show_hidden: Cell::new(false),
            style: Rc::new(style),
            last_ip: RefCell::new(String::new()),
            last_port: Cell::new(0),
            last_columns: Cell::new(-1),
            ping: RefCell::new(None),
            server_search: RefCell::new(String::new()),
            sort_ping: Cell::new(true),
            font_ignore_dirty_task: Cell::new(false),
        });

        Self::load_servers(&s);

        // mobile players don't get information >:(
        let info_button = !Vars::steam() && !Vars::mobile();

        if info_button {
            dialog.buttons.add_empty().width(60.0);
        }
        dialog.buttons.add_empty().grow_x().width(-1.0);

        dialog.add_close_button_width(if Vars::mobile() { 190.0 } else { 210.0 });

        {
            let s2 = s.clone();
            dialog.buttons.button_image("@server.add", Icon::add(), Rc::new(move || {
                *s2.renaming.borrow_mut() = None;
                s2.add.show();
            }));
        }

        dialog.buttons.add_empty().grow_x().width(-1.0);
        if info_button {
            dialog.buttons.button("?", Some(Rc::new(|| Vars::ui().show_info("@join.info")))).size_wh(60.0, 64.0);
        }

        add.cont.add_str("@joingame.ip").pad_right(5.0).left();

        let field = add
            .cont
            .field(Some(&Core::settings().get_string("ip").unwrap_or_default()), Some(Rc::new(|text: String| {
                Core::settings().put("ip", text.as_str());
            })))
            .size_wh(320.0, 54.0)
            .max_text_length(100)
            .get();

        add.cont.row();
        add.buttons.defaults().size_wh(140.0, 60.0).pad(4.0);
        {
            let aw = Rc::downgrade(&add);
            add.buttons.button("@cancel", Some(Rc::new(move || {
                if let Some(a) = aw.upgrade() {
                    a.hide();
                }
            })));
        }
        {
            let (s2, aw) = (s.clone(), Rc::downgrade(&add));
            add.buttons
                .button("@ok", Some(Rc::new(move || {
                    let ip = Core::settings().get_string("ip").unwrap_or_default();
                    let renaming = s2.renaming.borrow().clone();
                    match renaming {
                        None => {
                            let mut data = ServerData::new();
                            data.set_ip(&ip);
                            s2.servers.borrow_mut().push(Server::new(data));
                        }
                        Some(r) => r.data.borrow_mut().set_ip(&ip),
                    }
                    Self::save_servers(&s2);
                    Self::setup_remote(&s2);
                    Self::refresh_remote(&s2);
                    if let Some(a) = aw.upgrade() {
                        a.hide();
                    }
                })))
                .disabled_by(|_| Core::settings().get_string("ip").unwrap_or_default().is_empty() || Vars::net().active());
        }

        {
            let (s2, aw) = (s.clone(), Rc::downgrade(&add));
            add.shown(Rc::new(move || {
                let Some(a) = aw.upgrade() else { return };
                let renaming = s2.renaming.borrow().clone();
                a.title.set_text(if renaming.is_some() { "@server.edit" } else { "@server.add" });
                if let Some(r) = renaming {
                    field.set_text(Some(&r.data.borrow().display_ip()));
                }
            }));
        }

        {
            let s2 = s.clone();
            dialog.key_down(move |key: KeyCode| {
                if key == KeyCode::f5 {
                    Self::refresh_all(&s2);
                }
            });
        }

        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                Self::setup(&s2);
                Self::refresh_all(&s2);

                if !Vars::steam() {
                    arc_core::rt::main_post::post(|| {
                        if !Core::settings().get_bool_once("joininfo") {
                            Vars::ui().show_info("@join.info");
                        }
                    });
                }
            }));
        }

        {
            let s2 = s.clone();
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    // only refresh on resize when the minimum dimension is smaller than the maximum preferred width
                    // this means that refreshes on resize will only happen for small phones that need the list to fit in portrait mode
                    // also resize if number of cols changes
                    if (Core::graphics().get_width().min(Core::graphics().get_height()) as f32) / Scl::scl(1.0) * 0.9 < 500.0 || s2.last_columns.get() != Self::columns() {
                        Self::setup(&s2);
                        Self::refresh_all(&s2);
                    }

                    s2.last_columns.set(Self::columns());
                }),
            );
        }

        JoinDialog { dialog, s }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `refreshAll()`
    fn refresh_all(s: &Rc<State>) {
        s.refreshes.set(s.refreshes.get() + 1);

        Self::refresh_local(s);
        Self::refresh_remote(s);
        if Core::settings().get_bool_or("communityservers", true) {
            Self::refresh_community(s);
        }
    }

    /// `setupRemote()`
    fn setup_remote(s: &Rc<State>) {
        s.remote.clear();

        let servers = s.servers.borrow().clone();
        for server in servers {
            let (s2, srv) = (s.clone(), server.clone());
            let button = s
                .remote
                .button_cons_style(|_| {}, Rc::new(s.style.button.clone()), {
                    let (s3, srv, bw) = (s2.clone(), srv.clone(), Rc::new(RefCell::new(None::<std::rc::Weak<Button>>)));
                    let _ = &bw;
                    Rc::new(move || {
                        let host = srv.last_host.borrow().clone();
                        if let Some(h) = host {
                            Events::fire(&ClientPreConnectEvent { host: h.clone() });
                            Self::safe_connect(&s3, &h.address, h.port, h.version);
                        } else {
                            let d = srv.data.borrow().clone();
                            Self::connect(&s3, &d.ip, d.port);
                        }
                    })
                })
                .width(Self::target_width())
                .grow_y()
                .top()
                .left()
                .pad(4.0)
                .get();

            if s.remote.get_children().len() as i32 % Self::columns() == 0 {
                s.remote.row();
            }

            let inner = Table::create_background(Some(Tex::whiteui()));
            inner.set_color(&Pal::gray);

            button.clear_children();
            button.add(inner.clone()).grow_x();

            inner.add_str(&format!("[accent]{}", server.data.borrow().display_ip())).left().pad_left(10.0).wrap().style_label(&Styles::outline_label()).grow_x();

            let (s3, srv) = (s.clone(), server.clone());
            inner.button_icon_style(Icon::upOpen(), Styles::emptyi(), Rc::new(move || Self::move_remote(&s3, &srv, -1))).margin(3.0).pad_top(6.0).top().right();

            let (s3, srv) = (s.clone(), server.clone());
            inner.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || Self::move_remote(&s3, &srv, 1))).margin(3.0).pad(2.0).pad_top(6.0).top().right();

            let (s3, srv) = (s.clone(), server.clone());
            inner.button_icon_style(Icon::refresh(), Styles::emptyi(), Rc::new(move || Self::refresh_server(&s3, &srv))).margin(3.0).pad(2.0).pad_top(6.0).top().right();

            let (s3, srv) = (s.clone(), server.clone());
            inner
                .button_icon_style(Icon::pencil(), Styles::emptyi(), Rc::new(move || {
                    *s3.renaming.borrow_mut() = Some(srv.clone());
                    s3.add.show();
                }))
                .margin(3.0)
                .pad(2.0)
                .pad_top(6.0)
                .top()
                .right();

            let (s3, srv) = (s.clone(), server.clone());
            inner
                .button_icon_style(Icon::trash(), Styles::emptyi(), Rc::new(move || {
                    let (s4, srv) = (s3.clone(), srv.clone());
                    Vars::ui().show_confirm("@confirm", "@server.delete", Rc::new(move || {
                        s4.servers.borrow_mut().retain(|x| !Rc::ptr_eq(x, &srv));
                        Self::save_servers(&s4);
                        Self::setup_remote(&s4);
                        Self::refresh_remote(&s4);
                    }));
                }))
                .margin(3.0)
                .pad(2.0)
                .pad(6.0)
                .top()
                .right();

            button.row();

            let content = button.table_cons(|_| {}).grow().get();
            *server.content.borrow_mut() = Some(content);
        }
    }

    /// `moveRemote(Server server, int sign)`
    fn move_remote(s: &Rc<State>, server: &Rc<Server>, sign: i32) {
        let index = s.servers.borrow().iter().position(|x| Rc::ptr_eq(x, server)).map(|i| i as i32).unwrap_or(-1);

        if index + sign < 0 {
            return;
        }
        if index + sign > s.servers.borrow().len() as i32 - 1 {
            return;
        }

        {
            let mut v = s.servers.borrow_mut();
            let item = v.remove(index as usize);
            v.insert((index + sign) as usize, item);
        }

        Self::save_servers(s);
        Self::setup_remote(s);
        let servers = s.servers.borrow().clone();
        for other in servers {
            let host = other.last_host.borrow().clone();
            match host {
                Some(h) => Self::setup_server(s, &other, h),
                None => Self::refresh_server(s, &other),
            }
        }
    }

    /// `refreshRemote()`
    fn refresh_remote(s: &Rc<State>) {
        let servers = s.servers.borrow().clone();
        for server in servers {
            Self::refresh_server(s, &server);
        }
    }

    /// `refreshServer(Server server)`
    fn refresh_server(s: &Rc<State>, server: &Rc<Server>) {
        let Some(content) = server.content.borrow().clone() else { return };
        content.clear();

        content.background(Some(Tex::whitePane()));
        content.set_color(&Pal::gray);

        content.label(Rc::new(|| format!("{}{}", Core::bundle().get("server.refreshing"), Strings::animated(Time::get().time, 4, 11.0, ".")))).grow().center().label_align(Align::center).pad_bottom(4.0);

        let (s2, srv) = (s.clone(), server.clone());
        let ok = arc_core::rt::main_post::remote(move |host: Host| Self::setup_server(&s2, &srv, host));
        let srv = server.clone();
        let fail = arc_core::rt::main_post::remote(move |_e: String| {
            let Some(content) = srv.content.borrow().clone() else { return };
            content.clear();

            content.background(Some(Tex::whitePane()));
            content.set_color(&Pal::gray);
            content.add_str("@host.invalid").grow().center().label_align(Align::center);
        });
        let d = server.data.borrow().clone();
        Vars::net().ping_host(&d.ip, d.port, Box::new(move |h| ok.send(h)), Box::new(move |e| fail.send(e)));
    }

    /// `setupServer(Server server, Host host)`
    fn setup_server(s: &Rc<State>, server: &Rc<Server>, host: Host) {
        *server.last_host.borrow_mut() = Some(host.clone());
        let Some(content) = server.content.borrow().clone() else { return };
        content.clear();
        Self::build_server(s, &host, &content, false, true);
    }

    /// `buildServer(Host host, Table content, boolean local, boolean addName)`
    fn build_server(_s: &Rc<State>, host: &Host, content: &Table, local: bool, add_name: bool) {
        content.top().left();
        let is_banned = local && Vars::steam() && host.description == "[banned]";
        let version_string = format!("{}{}", Self::get_version_string(host), if is_banned { "[red] [banned]" } else { "" });

        let twidth = Self::target_width() - 40.0;

        content.background(None);

        let color = Pal::gray;

        if add_name {
            let (name, vs) = (host.name.clone(), version_string.clone());
            content
                .table_background_cons(Some(Tex::whiteui()), move |t| {
                    t.left();
                    t.set_color(&color);

                    t.add_str(&format!("{}   {}", name, vs).replace('\n', " ")).style_label(&Styles::outline_label()).pad_left(10.0).width(twidth).left().ellipsis(true);
                })
                .grow_x()
                .height(36.0)
                .row();
        }

        let host = host.clone();
        content
            .table_background_cons(Some(Tex::whitePane()), move |t| {
                t.top().left();
                t.set_color(&color);
                t.left();

                if !host.description.is_empty() && !is_banned {
                    // limit newlines.
                    let mut count = 0;
                    let mut result = String::with_capacity(host.description.len());
                    for c in host.description.chars() {
                        if c == '\n' {
                            count += 1;
                            if count < 3 {
                                result.push(c);
                            }
                        } else {
                            result.push(c);
                        }
                    }
                    t.add_str(&format!("[gray]{result}")).width(twidth).left().wrap();
                    t.row();
                }

                t.add_str(&format!(
                    "[lightgray]{}",
                    Core::bundle().format(
                        &format!("players{}", if host.players == 1 && host.player_limit <= 0 { ".single" } else { "" }),
                        &[FmtArg::Str(format!(
                            "{}{}{}{}",
                            if host.players == 0 { "[lightgray]" } else { "[accent]" },
                            host.players,
                            if host.player_limit > 0 { format!("[lightgray]/[accent]{}", host.player_limit) } else { String::new() },
                            "[lightgray]"
                        ))]
                    )
                ))
                .left()
                .row();

                t.add_str(
                    &format!(
                        "[lightgray]{}[lightgray] / {}",
                        Core::bundle().format("save.map", &[FmtArg::Str(host.mapname.clone())]),
                        host.mode_name.clone().unwrap_or_else(|| host.mode.to_string())
                    )
                    .replace('\n', " "),
                )
                .width(twidth)
                .left()
                .ellipsis(true)
                .row();

                if host.ping > 0 {
                    t.add_str(&format!("{} {}ms", char::from_u32(Iconc::chartBar as u32).unwrap_or(' '), host.ping)).style_label(&Styles::outline_label()).color(&Pal::gray).left();
                }
            })
            .grow_y()
            .grow_x()
            .left()
            .bottom();
    }

    /// `setup()`
    fn setup(s: &Rc<State>) {
        s.local.clear();
        s.remote.clear();
        s.global.clear();
        let w = Self::target_width();

        s.hosts.clear();
        // since the buttons are an overlay, make room for that
        s.hosts.margin_bottom(70.0);

        Self::section(s, if Vars::steam() { "@servers.local.steam" } else { "@servers.local" }, &s.local, false);
        Self::section(s, "@servers.remote", &s.remote, false);
        if Core::settings().get_bool_or("communityservers", true) {
            Self::section(s, "@servers.global", &s.global, true);
        }

        let pane = ScrollPane::new(Some(s.hosts.clone()));
        pane.set_fade_scroll_bars(false);
        pane.set_scrolling_disabled(true, false);

        Self::setup_remote(s);

        let dialog = dlg(s);
        dialog.cont.clear();
        dialog
            .cont
            .table_cons(|t| {
                t.add_str("@name").pad_right(10.0);
                t.field(Some(&Core::settings().get_string("name").unwrap_or_default()), Some(Rc::new(|text: String| {
                    Vars::player().set_name(text.clone());
                    Core::settings().put("name", text.as_str());
                })))
                .grow()
                .pad(8.0)
                .max_text_length(Vars::maxNameLength);

                let button = t
                    .button_icon_style_size(Some(Tex::whiteui()), Styles::squarei(), 40.0, Rc::new(|| {
                        let p = PaletteDialog::new();
                        p.show(Rc::new(|color| {
                            Vars::player().color().set_color(&color);
                            Core::settings().put("color-0", color.rgba8888());
                        }));
                        std::mem::forget(p);
                    }))
                    .size(54.0)
                    .get();
                let bw = Rc::downgrade(&button);
                button.update(Rc::new(move || {
                    if let Some(b) = bw.upgrade() {
                        let mut style = (*b.get_style()).clone();
                        style.image_up_color = Some(*Vars::player().color());
                        b.set_style(Rc::new(style));
                    }
                }));
            })
            .width(w)
            .height(70.0)
            .pad(4.0);
        dialog.cont.row();
        dialog.cont.add(pane).width((w + 5.0) * Self::columns() as f32 + 33.0).pad(0.0);
        dialog.cont.row();
    }

    /// `section(String label, Table servers, boolean eye)`
    fn section(s: &Rc<State>, label: &'static str, servers: &Rc<Table>, eye: bool) {
        let coll = Collapser::new(servers.clone(), Core::settings().get_bool_or(&format!("collapsed-{label}"), false));
        coll.set_duration(0.1);

        let (s2, coll2) = (s.clone(), coll.clone());
        s.hosts
            .table_cons(move |name| {
                name.add_str(label).pad(10.0).grow_x().left().color(&Pal::accent);

                if eye {
                    let s3 = s2.clone();
                    let b = name.button_icon_style(Icon::chartBar(), Styles::emptyi(), Rc::new(move || {
                        s3.sort_ping.set(!s3.sort_ping.get());
                        Core::settings().put("sort-servers-ping", s3.sort_ping.get());
                        Self::refresh_community(&s3);
                    }));
                    let (s3, bw) = (s2.clone(), Rc::downgrade(&b.get()));
                    b.get().update(Rc::new(move || {
                        if let Some(i) = bw.upgrade() {
                            let mut st = (*i.get_style()).clone();
                            st.image_up = Some(if s3.sort_ping.get() { Icon::chartBar() } else { Icon::players() });
                            i.set_style(Rc::new(st));
                        }
                    }));
                    let s3 = s2.clone();
                    b.size(40.0).right().pad_right(3.0).tooltip_cons(move |t| {
                        t.set_background(Some(Styles::black8()));
                        t.margin(4.0);
                        let s4 = s3.clone();
                        t.label(Rc::new(move || if s4.sort_ping.get() { "@servers.sortping".to_string() } else { "@servers.sortplayers".to_string() }));
                    });

                    let s3 = s2.clone();
                    let b = name.button_icon_style(Icon::eyeSmall(), Styles::emptyi(), Rc::new(move || {
                        s3.show_hidden.set(!s3.show_hidden.get());
                        Self::refresh_community(&s3);
                    }));
                    let (s3, bw) = (s2.clone(), Rc::downgrade(&b.get()));
                    b.get().update(Rc::new(move || {
                        if let Some(i) = bw.upgrade() {
                            let mut st = (*i.get_style()).clone();
                            st.image_up = Some(if s3.show_hidden.get() { Icon::eyeSmall() } else { Icon::eyeOffSmall() });
                            i.set_style(Rc::new(st));
                        }
                    }));
                    b.size(40.0).right().pad_right(3.0).tooltip("@servers.showhidden");
                }

                let c = coll2.clone();
                let b = name.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || {
                    c.toggle_animated(false);
                    Core::settings().put(&format!("collapsed-{label}"), c.is_collapsed());
                }));
                let (c, bw) = (coll2.clone(), Rc::downgrade(&b.get()));
                b.get().update(Rc::new(move || {
                    if let Some(i) = bw.upgrade() {
                        let mut st = (*i.get_style()).clone();
                        st.image_up = Some(if !c.is_collapsed() { Icon::upOpen() } else { Icon::downOpen() });
                        i.set_style(Rc::new(st));
                    }
                }));
                b.size(40.0).right().pad_right(10.0);
            })
            .grow_x();
        s.hosts.row();
        s.hosts.image(None).grow_x().pad(5.0).pad_left(10.0).pad_right(10.0).height(3.0).color(&Pal::accent);
        s.hosts.row();
        if eye {
            let s2 = s.clone();
            s.hosts
                .table_cons(move |t| {
                    t.add_str("@search").pad_right(10.0);
                    let s3 = s2.clone();
                    let f = t
                        .field(Some(&s2.server_search.borrow()), Some(Rc::new(move |text: String| {
                            let collapsed = text.trim().split(' ').filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ").to_lowercase();
                            *s3.server_search.borrow_mut() = collapsed;
                        })))
                        .grow()
                        .pad(8.0)
                        .get();
                    let s3 = s2.clone();
                    f.key_down(move |code: KeyCode| {
                        if code == KeyCode::enter {
                            Self::refresh_community(&s3);
                        }
                    });
                    let s3 = s2.clone();
                    t.button_icon_style(Icon::zoom(), Styles::emptyi(), Rc::new(move || Self::refresh_community(&s3))).size(54.0);
                })
                .width((Self::target_width() + 5.0) * Self::columns() as f32)
                .height(70.0)
                .pad(4.0)
                .row();
        }
        s.hosts.add(coll).width((Self::target_width() + 5.0) * Self::columns() as f32);
        s.hosts.row();
    }

    /// `refreshLocal()`
    fn refresh_local(s: &Rc<State>) {
        s.total_hosts.set(0);

        s.local.clear();
        s.local.background(None);
        s.local
            .table_background_cons(Some(Tex::button()), |t| {
                t.label(Rc::new(|| format!("[accent]{}{}", Core::bundle().get("hosts.discovering.any"), Strings::animated(Time::get().time, 4, 10.0, ".")))).pad(10.0);
            })
            .grow_x();
        let (s2, s3) = (s.clone(), s.clone());
        Vars::net().discover_servers(Rc::new(move |h| Self::add_local_host(&s2, h)), Box::new(move || Self::finish_local_hosts(&s3)));
    }

    /// `refreshCommunity()`
    fn refresh_community(s: &Rc<State>) {
        let cur = s.refreshes.get();

        s.global.clear();
        s.global.background(None);

        if !Vars::fetched_servers() {
            Self::fetch_servers();
        }

        // if the servers have been fetched, use the fetched list
        // otherwise use the cached list + the extra servers that may have been included by mods
        let servers: Vec<Rc<ServerGroup>> = if Vars::fetched_servers() {
            Vars::default_servers().clone()
        } else {
            let mut v = Vars::cached_servers().clone();
            v.extend(Vars::default_servers().iter().cloned());
            v
        };

        for i in 0..servers.len() {
            let group = servers[(i + servers.len() / 2) % servers.len()].clone();
            let hidden = group.hidden();
            if hidden && !s.show_hidden.get() {
                continue;
            }

            // [header table, group table]
            let group_table: Rc<RefCell<[Option<Rc<Table>>; 2]>> = Rc::new(RefCell::new([None, None]));
            // the count carried by the header (`userObject`)
            let counts: Rc<Cell<i32>> = Rc::new(Cell::new(0));

            let favorite = group.favorite();
            if group.prioritized {
                Self::add_header(s, &group_table, &counts, &group, hidden, favorite, false);
            } else if favorite {
                Self::add_header(s, &group_table, &counts, &group, hidden, true, true); // weird behaviour if false?
            }
            // table containing all groups
            for address in &group.addresses {
                let resaddress = if address.contains(':') { address.split(':').next().unwrap_or("").to_string() } else { address.clone() };
                let resport = if address.contains(':') { Strings::parse_int(address.split(':').nth(1).unwrap_or("")) } else { Vars::port };
                let (s2, group, gt, counts) = (s.clone(), group.clone(), group_table.clone(), counts.clone());
                let ok = arc_core::rt::main_post::remote(move |res: Host| {
                    if s2.refreshes.get() != cur {
                        return;
                    }

                    // don't recache the texture for a while
                    if !s2.font_ignore_dirty_task.replace(true) {
                        IGNORE_DIRTY.store(true, Ordering::Relaxed);
                        let s3 = s2.clone();
                        Time::run_task(0.6 * 60.0, move || {
                            IGNORE_DIRTY.store(false, Ordering::Relaxed);
                            s3.font_ignore_dirty_task.set(false);
                        });
                    }

                    let search = s2.server_search.borrow().clone();
                    if !search.is_empty()
                        && !(group.name.to_lowercase().contains(&search)
                            || Strings::strip_colors(&res.name.to_lowercase()).contains(&search)
                            || Strings::strip_colors(&res.description.to_lowercase()).contains(&search)
                            || Strings::strip_colors(&res.mapname.to_lowercase()).contains(&search)
                            || res.mode_name.as_ref().is_some_and(|m| Strings::strip_colors(&m.to_lowercase()).contains(&search)))
                    {
                        return;
                    }

                    let missing = gt.borrow()[0].as_ref().is_none_or(|t| !t.base().visible.get());
                    if missing {
                        Self::add_header(&s2, &gt, &counts, &group, hidden, favorite, true);
                    }

                    let mut needs_sort = false;

                    // hub servers are ignored
                    if !s2.sort_ping.get() && !Strings::strip_colors(&res.name).to_lowercase().contains("hub") {
                        let count = counts.get();
                        // hack: apply large numerical offset to favorite servers
                        let actual_count = if count >= FAVORITE_COUNT_OFFSET { res.players + FAVORITE_COUNT_OFFSET } else { res.players };
                        needs_sort = actual_count > count;
                        counts.set(count.max(actual_count));
                    }

                    let container = gt.borrow()[1].clone();
                    if let Some(container) = container {
                        Self::add_community_host(&s2, &res, &container);
                    }

                    if needs_sort && !s2.sort_ping.get() {
                        // when the count changes, sort by player count, descending
                        Self::sort_global(&s2);
                    }

                    if let Some(h) = gt.borrow()[0].clone() {
                        h.margin(5.0);
                        h.pack();
                    }
                });
                Vars::net().ping_host(&resaddress, resport, Box::new(move |h| ok.send(h)), Box::new(|_e| {}));
            }
        }
    }

    /// the re-sorting of the community list of `refreshCommunity()` (by the player counts stored in the header user objects)
    fn sort_global(s: &Rc<State>) {
        let mut children: Vec<ElementRef> = s.global.get_children().to_vec();
        let key = |e: &ElementRef| -> i32 {
            e.base().user_object.borrow().as_ref().and_then(|o| o.downcast_ref::<Cell<i32>>().map(|c| -c.get())).unwrap_or(0)
        };
        children.sort_by_key(key);
        s.global.clear_children();
        for child in children {
            s.global.add_ref(child);
            s.global.row();
        }
    }

    /// `addHeader(Table[] groupTable, ServerGroup group, boolean hidden, boolean favorite, boolean doInit)`
    fn add_header(s: &Rc<State>, group_table: &Rc<RefCell<[Option<Rc<Table>>; 2]>>, counts: &Rc<Cell<i32>>, group: &Rc<ServerGroup>, hidden: bool, favorite: bool, do_init: bool) {
        // outlined separately
        if group_table.borrow()[0].is_none() {
            let gt = group_table.clone();
            counts.set(if favorite { FAVORITE_COUNT_OFFSET } else { 0 });
            let c = counts.clone();
            s.global
                .table_cons(move |t| {
                    gt.borrow_mut()[0] = Some(t.clone());
                    // `userObject` carries the count (shared cell)
                    *t.base().user_object.borrow_mut() = Some(Rc::new(Cell::new(c.get())) as Rc<dyn std::any::Any>);
                })
                .fill_x()
                .left()
                .row();
        }
        let head_table = group_table.borrow()[0].clone().expect("header");
        head_table.visible_by(Rc::new(move || do_init));
        if !do_init {
            return;
        }

        let (s2, group2, gt) = (s.clone(), group.clone(), group_table.clone());
        head_table
            .table_cons(move |head| {
                let col = if group2.prioritized { Pal::accent } else { Color::lightGray };
                if !group2.name.is_empty() {
                    head.add_str(&group2.name).color(&col).pad_right(4.0);
                }
                head.image(None).height(3.0).grow_x().color(&col);

                // button for showing/hiding servers
                let st = ImageButtonStyle { image_up_color: Some(if favorite { Pal::accent } else { Color::lightGray }), image_down_color: Some(Color::white), ..Default::default() };
                let g = group2.clone();
                let star = head.button_icon_style(Icon::star(), Rc::new(st), Rc::new(|| {})).size(40.0).get();
                {
                    let sw = Rc::downgrade(&star);
                    star.clicked(Rc::new(move || {
                        g.set_favorite(!g.favorite());
                        if let Some(b) = sw.upgrade() {
                            let mut st = (*b.get_style()).clone();
                            st.image_up_color = Some(if g.favorite() { Pal::accent } else { Pal::lightishGray });
                            b.set_style(Rc::new(st));
                        }
                    }));
                    let mut st = (*star.get_style()).clone();
                    st.image_up_color = Some(if favorite { Pal::accent } else { Pal::lightishGray });
                    star.set_style(Rc::new(st));
                }

                // button for showing/hiding servers
                let (g, s3, gt2) = (group2.clone(), s2.clone(), gt.clone());
                let eye = head.button_icon_style(if hidden { Icon::eyeOffSmall() } else { Icon::eyeSmall() }, Styles::grayi(), Rc::new(|| {})).size(40.0).get();
                let ew = Rc::downgrade(&eye);
                eye.clicked(Rc::new(move || {
                    g.set_hidden(!g.hidden());
                    if let Some(b) = ew.upgrade() {
                        let mut st = (*b.get_style()).clone();
                        st.image_up = Some(if g.hidden() { Icon::eyeOffSmall() } else { Icon::eyeSmall() });
                        b.set_style(Rc::new(st));
                    }
                    if g.hidden() && !s3.show_hidden.get() {
                        if let Some(h) = gt2.borrow()[0].as_ref() {
                            h.remove();
                        }
                    }
                }));
                let g = group2.clone();
                eye.add_listener(arc_core::scene::ui::tooltip::Tooltip::new(move |t| {
                    t.set_background(Some(Styles::black6()));
                    t.margin(4.0);
                    let g = g.clone();
                    t.label(Rc::new(move || if !g.hidden() { "@server.shown".to_string() } else { "@server.hidden".to_string() }));
                }));
            })
            .width(Self::target_width() * Self::columns() as f32)
            .pad_bottom(-2.0)
            .row();

        let row = head_table.row();
        let _ = row;
        let inner = head_table.table_cons(|_| {}).top().left().grow().get();
        group_table.borrow_mut()[1] = Some(inner);
    }

    /// `columns()`
    fn columns() -> i32 {
        arc_core::math::mathf::Mathf::clamp_int(((Core::graphics().get_width() as f32 / Scl::scl(1.0) * 0.9) / Self::target_width()) as i32, 1, 4)
    }

    /// `addCommunityHost(Host host, Table container)`
    fn add_community_host(s: &Rc<State>, host: &Host, container: &Rc<Table>) {
        s.global.background(None);
        let version_string = Self::get_version_string(host);
        let w = Self::target_width();

        container.left().top();

        let (s2, h2) = (s.clone(), host.clone());
        let bw: Rc<RefCell<Option<std::rc::Weak<Button>>>> = Rc::new(RefCell::new(None));
        let bw2 = bw.clone();
        let button = container
            .button_cons_style(|_| {}, Rc::new(s.style.button.clone()), Rc::new(move || {
                if bw2.borrow().as_ref().and_then(|w| w.upgrade()).is_some_and(|b| b.children_pressed()) {
                    return;
                }

                Events::fire(&ClientPreConnectEvent { host: h2.clone() });
                if !Core::settings().get_bool_or("server-disclaimer", false) {
                    let (s3, h3) = (s2.clone(), h2.clone());
                    Vars::ui().show_custom_confirm(
                        "@warning",
                        "@servers.disclaimer",
                        "@ok",
                        "@back",
                        Rc::new(move || {
                            Core::settings().put("server-disclaimer", true);
                            Self::safe_connect(&s3, &h3.address, h3.port, h3.version);
                        }),
                        Rc::new(|| {
                            Core::settings().put("server-disclaimer", false);
                        }),
                    );
                } else {
                    Self::safe_connect(&s2, &h2.address, h2.port, h2.version);
                }
            }))
            .width(w)
            .pad_bottom(7.0)
            .pad_right(4.0)
            .top()
            .left()
            .grow_y()
            .uniform_y()
            .get();
        *bw.borrow_mut() = Some(Rc::downgrade(&button));

        let inner = Table::create_background(Some(Tex::whiteui()));
        inner.set_color(&Pal::gray);

        button.clear_children();
        button.add(inner.clone()).height(45.0).grow_x();

        inner.add_str(&format!("{}   {}", host.name, version_string)).left().pad_left(10.0).wrap().style_label(&Styles::outline_label()).grow_x();

        let (s2, h2) = (s.clone(), host.clone());
        inner
            .button_icon_style(Icon::add(), Styles::emptyi(), Rc::new(move || {
                let mut data = ServerData::new();
                data.set_ip(&format!("{}:{}", h2.address, h2.port));
                s2.servers.borrow_mut().push(Server::new(data));
                Self::save_servers(&s2);
                Self::setup_remote(&s2);
                Self::refresh_remote(&s2);
            }))
            .margin(3.0)
            .pad(8.0)
            .pad_right(4.0)
            .top()
            .right();

        button.row();

        let content = button.table_cons(|_| {}).grow().get();
        Self::build_server(s, host, &content, false, false);

        if container.get_children().len() as i32 % Self::columns() == 0 {
            container.row();
        }
    }

    /// `finishLocalHosts()`
    fn finish_local_hosts(s: &Rc<State>) {
        if s.total_hosts.get() == 0 {
            s.local.clear();
            s.local.background(Some(Tex::button()));
            s.local.add_str("@hosts.none").pad(10.0);
            s.local.add_empty().grow_x();
            let s2 = s.clone();
            s.local.button_icon_style(Icon::refresh(), Styles::emptyi(), Rc::new(move || Self::refresh_local(&s2))).pad(-12.0).pad_left(0.0).size(70.0);
        } else {
            s.local.background(None);
        }
    }

    /// `addLocalHost(Host host)`
    fn add_local_host(s: &Rc<State>, host: Host) {
        if s.total_hosts.get() == 0 {
            s.local.clear();
        }
        s.local.background(None);
        s.total_hosts.set(s.total_hosts.get() + 1);
        let w = Self::target_width();

        if s.local.get_children().len() as i32 % Self::columns() == 0 {
            s.local.row();
        }

        let (s2, h2, s3) = (s.clone(), host.clone(), s.clone());
        s.local
            .button_cons_style(
                move |b| {
                    Self::build_server(&s3, &host, b, true, true);
                },
                Rc::new(s.style.button.clone()),
                Rc::new(move || {
                    Events::fire(&ClientPreConnectEvent { host: h2.clone() });
                    Self::safe_connect(&s2, &h2.address, h2.port, h2.version);
                }),
            )
            .width(w)
            .top()
            .left()
            .pad(2.0)
            .grow_y();
    }

    /// `connect(String ip, int port)`
    pub fn connect_to(&self, ip: &str, port: i32) {
        Self::connect(&self.s, ip, port);
    }

    fn connect(s: &Rc<State>, ip: &str, port: i32) {
        if Vars::player().name().trim().is_empty() {
            Vars::ui().show_info("@noname");
            return;
        }

        let ui = Vars::ui();
        ui.loadfrag.borrow().as_ref().unwrap().show_text("@connecting");

        ui.loadfrag.borrow().as_ref().unwrap().set_button(Rc::new(|| {
            Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
            Vars::net_client().disconnect_quietly();
        }));

        if let Some(e) = ui.editor.borrow().as_ref() {
            e.hide();
        }

        let (s2, ip, ) = (s.clone(), ip.to_string());
        Time::run_task(2.0, move || {
            Vars::logic().reset();
            Vars::net().reset();
            Vars::net_client().begin_connecting();
            *s2.last_ip.borrow_mut() = ip.clone();
            s2.last_port.set(port);
            let s3 = s2.clone();
            Vars::net().connect(
                &ip,
                port,
                Box::new(move || {
                    if Vars::net().client() {
                        dlg(&s3).hide();
                        s3.add.hide();
                    }
                }),
            );
        });
    }

    /// `reconnect()`
    pub fn reconnect(&self) {
        let s = self.s.clone();
        if s.last_ip.borrow().is_empty() {
            return;
        }
        Vars::ui().loadfrag.borrow().as_ref().unwrap().show_text("@reconnecting");

        let s2 = s.clone();
        let task = Timer::schedule_runnable_interval(
            move || {
                let s3 = s2.clone();
                let (ip, port) = (s2.last_ip.borrow().clone(), s2.last_port.get());
                let ok = arc_core::rt::main_post::remote(move |_h: Host| {
                    let Some(task) = s3.ping.borrow_mut().take() else { return };
                    task.cancel();
                    let (ip, port) = (s3.last_ip.borrow().clone(), s3.last_port.get());
                    Self::connect(&s3, &ip, port);
                });
                Vars::net().ping_host(&ip, port, Box::new(move |h| ok.send(h)), Box::new(|_e| {}));
            },
            1.0,
            1.0,
        );
        *s.ping.borrow_mut() = Some(task);

        let s2 = s.clone();
        Vars::ui().loadfrag.borrow().as_ref().unwrap().set_button(Rc::new(move || {
            Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
            if let Some(task) = s2.ping.borrow_mut().take() {
                task.cancel();
            }
        }));
    }

    /// `safeConnect(String ip, int port, int version)`
    fn safe_connect(s: &Rc<State>, ip: &str, port: i32, version: i32) {
        let build = crate::core::version::Version::get().build;
        if version != build && build != -1 && version != -1 {
            Vars::ui().show_info(&format!(
                "[scarlet]{}\n[]{}",
                (if version > build { KickReason::clientOutdated } else { KickReason::serverOutdated }).to_string_(),
                Core::bundle().format("server.versions", &[FmtArg::Long(build as i64), FmtArg::Long(version as i64)])
            ));
        } else {
            Self::connect(s, ip, port);
        }
    }

    /// `targetWidth()`
    fn target_width() -> f32 {
        (Core::graphics().get_width() as f32 / Scl::scl(1.0) * 0.9).min(550.0)
    }

    /// `loadServers()`
    fn load_servers(s: &Rc<State>) {
        s.sort_ping.set(Core::settings().get_bool_or("sort-servers-ping", true));
        let value = Core::settings().get_json_typed("servers", Some(&reflect::SEQ), Some(<ServerData as HasClass>::class()), || DynList::with_items(&reflect::SEQ, Vec::new()));
        let mut servers = Vec::new();
        if let Value::Obj(o) = &value {
            if let Some(list) = o.borrow().downcast_ref::<DynList>() {
                for v in list.items.iter() {
                    servers.push(Server::new(ServerData::from_value(v)));
                }
            }
        }
        *s.servers.borrow_mut() = servers;

        // load imported legacy data
        if Core::settings().has("server-list") {
            *s.servers.borrow_mut() = crate::io::versions::legacy_io::read_servers().into_iter().map(|(ip, port)| Server::new(ServerData { ip, port })).collect();
            Core::settings().remove("server-list");
        }

        Self::fetch_servers();
    }

    /// `fetchServers()`
    pub fn fetch_servers() {
        let bleeding_edge = crate::core::version::Version::get().type_ == "bleeding-edge";
        let urls: Vec<&'static str> = (if bleeding_edge || Vars::force_be_servers() { Vars::serverJsonBeURLs } else { Vars::serverJsonURLs }).to_vec();

        if Core::settings().get_bool_or("communityservers", true) {
            if !Vars::loaded_server_cache() && Vars::server_cache_file().exists() {
                Vars::set_loaded_server_cache(true);
                match arc_core::rt::throwable::try_catch(|| Self::parse_server_string(&Vars::server_cache_file().read_string())) {
                    Ok(groups) => Vars::cached_servers().extend(groups.into_iter().map(Rc::new)),
                    Err(e) => Log::err_with("Failed to load cached server file", &e),
                }
            }

            Self::fetch_servers_from(urls, 0);
        }
    }

    /// `fetchServers(String[] urls, int index)`
    fn fetch_servers_from(urls: Vec<&'static str>, index: usize) {
        if index >= urls.len() {
            return;
        }

        let urls_err = urls.clone();
        let done = arc_core::rt::main_post::remote(move |(text, groups): (String, Vec<ServerGroup>)| {
            // modify default servers on main thread
            if Vars::fetched_servers() {
                return;
            }

            // cache the server list to a file, so it can be loaded in case of an outage later
            if let Err(e) = arc_core::rt::throwable::try_catch(|| Vars::server_cache_file().write_string(&text)) {
                Log::err_with("Failed to write server cache", &e);
            }
            let count: usize = groups.iter().map(|g| g.addresses.len()).sum();
            Vars::default_servers().extend(groups.into_iter().map(Rc::new));
            Vars::set_fetched_servers(true);
            FETCHED.store(true, std::sync::atomic::Ordering::Relaxed);
            Log::info("Fetched @ community servers.", &[&count]);
        });
        let done = std::sync::Mutex::new(done);
        Http::get(urls[index])
            .error(move |t| {
                if FETCHED.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }

                if index < urls_err.len() - 1 {
                    // attempt fetching from the next URL upon failure
                    let next = urls_err.clone();
                    Core::app_post(Box::new(move || Self::fetch_servers_from(next, index + 1)));
                } else {
                    Log::err(&format!("Failed to fetch community servers: {t:?}"), &[]);
                }
            })
            .submit(move |mut result| {
                let text = result.get_result_as_string();
                let groups = Self::parse_server_string(&text);
                done.lock().unwrap().send((text, groups));
                Ok(())
            });
    }

    /// `parseServerString(String str)`
    fn parse_server_string(str_: &str) -> Vec<ServerGroup> {
        use arc_core::util::serialization::jval::Jval;
        let val = Jval::read(str_);
        let mut servers = Vec::new();
        for child in val.as_array().iter() {
            let name = child.get_string_or("name", "").unwrap_or_default();
            let prioritized = child.get_bool("prioritized", false);
            let addresses: Vec<String> = if child.has("addresses") || (child.has("address") && child.get("address").is_some_and(|a| a.is_array())) {
                let arr = if child.has("addresses") { child.get("addresses") } else { child.get("address") };
                arr.map(|a| a.as_array().iter().map(|v| v.as_string()).collect()).unwrap_or_default()
            } else {
                vec![child.get_string_or("address", "<invalid>").unwrap_or_default()]
            };
            servers.push(ServerGroup::new_prioritized(&name, addresses, prioritized));
        }
        // `servers.shuffle()`
        for i in (0..servers.len() as i32).rev() {
            let ii = arc_core::math::mathf::Mathf::random_int(i);
            servers.swap(i as usize, ii as usize);
        }
        servers
    }

    /// `saveServers()`
    fn save_servers(s: &Rc<State>) {
        let items: Vec<Value> = s.servers.borrow().iter().map(|x| x.data.borrow().to_value()).collect();
        Core::settings().put_json_typed("servers", Some(<ServerData as HasClass>::class()), &DynList::with_items(&reflect::SEQ, items));
    }

    /// `getVersionString(Host host)`
    fn get_version_string(host: &Host) -> String {
        let build = crate::core::version::Version::get().build;
        let vtype = crate::core::version::Version::get().type_.clone();
        if host.version == -1 {
            Core::bundle().format("server.version", &[FmtArg::Str(Core::bundle().get("server.custombuild")), FmtArg::Str(String::new())])
        } else if host.version == 0 {
            Core::bundle().get("server.outdated")
        } else if host.version < build && build != -1 {
            format!("\n{} {}", Core::bundle().format("server.version", &[FmtArg::Long(host.version as i64), FmtArg::Str(host.version_type.clone())]), Core::bundle().get("server.outdated"))
        } else if host.version > build && build != -1 {
            format!("\n{} {}", Core::bundle().format("server.version", &[FmtArg::Long(host.version as i64), FmtArg::Str(host.version_type.clone())]), Core::bundle().get("server.outdated.client"))
        } else if host.version == build && vtype == host.version_type {
            // not important
            String::new()
        } else {
            Core::bundle().format("server.version", &[FmtArg::Long(host.version as i64), FmtArg::Str(if host.version_type == "official" { String::new() } else { host.version_type.clone() })])
        }
    }
}

impl Default for JoinDialog {
    fn default() -> Self {
        Self::new()
    }
}
