// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/PlayerListFragment.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::rt::message_format::FmtArg;
use arc_core::scene::element::{Element, ElementExt, ElementVt, new_element};
use arc_core::scene::event::click_listener::ClickListener;
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::image_button::ImageButtonStyle;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::interval::Interval;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;

use crate::game::team::Team;
use crate::gen_::{Call, Groups, Icon, Playerc, Tex};
use crate::graphics::pal::Pal;
use crate::net::packets::AdminAction;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

struct State {
    content: Rc<Table>,
    visible: Cell<bool>,
    timer: RefCell<Interval>,
    search: RefCell<Option<Rc<TextField>>>,
}

/// the icon of a player, with an outline of the color of the team (an anonymous `Table`)
struct IconTable {
    table: Table,
    user: Rc<dyn Playerc>,
    listener: Rc<ClickListener>,
}

impl std::ops::Deref for IconTable {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(IconTable, table, IconTable::VT);

impl IconTable {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.fragments.PlayerListFragment$1", draw: Self::draw, ..Table::VT };

    fn draw(this: &dyn Element) {
        let (t, b) = (this.find_class::<IconTable>().unwrap(), this.base());
        (Table::VT.draw)(this);
        Draw::color_mul(&t.user.team().color.get(), if t.listener.is_over() { 1.3 } else { 1.0 });
        Draw::alpha(this.parent_alpha());
        Lines::stroke(Scl::scl(4.0));
        Lines::rect(b.x.get(), b.y.get(), this.get_width(), this.get_height());
        Draw::reset();
    }
}

/// `PlayerListFragment`
pub struct PlayerListFragment {
    s: Rc<State>,
}

impl Default for PlayerListFragment {
    fn default() -> Self {
        Self::new()
    }
}

impl PlayerListFragment {
    /// `new PlayerListFragment()`
    pub fn new() -> PlayerListFragment {
        let content = Table::create();
        content.margin_right(13.0).margin_left(13.0);
        PlayerListFragment { s: Rc::new(State { content, visible: Cell::new(false), timer: RefCell::new(Interval::new()), search: RefCell::new(None) }) }
    }

    /// `content`
    pub fn content(&self) -> &Rc<Table> {
        &self.s.content
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let s = self.s.clone();
        s.content.set_name(Some("players"));
        let s1 = s.clone();
        Table::fill_group_table(parent, None, move |cont| {
            cont.set_name(Some("playerlist"));
            let s2 = s1.clone();
            cont.visible_by(Rc::new(move || s2.visible.get()));
            let s2 = s1.clone();
            cont.update(Rc::new(move || {
                if !(Vars::net().active() && Vars::state().is_game()) {
                    s2.visible.set(false);
                    return;
                }

                if s2.visible.get() && s2.timer.borrow_mut().get(20.0) {
                    Self::rebuild_of(&s2);
                    s2.content.pack();
                    s2.content.act(Core::graphics().get_delta_time());
                    // hacky
                    Core::scene().act(0.0);
                }
            }));

            let s2 = s1.clone();
            cont.table_background_cons(Some(Tex::buttonTrans()), move |pane| {
                pane.label(Rc::new(|| {
                    let n = Groups::player().size();
                    Core::bundle().format(if n == 1 { "players.single" } else { "players" }, &[FmtArg::Long(n as i64)])
                }));
                pane.row();

                let s3 = s2.clone();
                let search = pane.field(None, Some(Rc::new(move |_text: String| Self::rebuild_of(&s3)))).grow().pad(8.0).name("search").max_text_length(Vars::maxNameLength).get();
                search.set_message_text(Some(&Core::bundle().get("players.search")));
                *s2.search.borrow_mut() = Some(search);

                pane.row();
                pane.pane(s2.content.clone()).grow().scroll_x(false);
                pane.row();

                let s3 = s2.clone();
                pane.table_cons(move |menu| {
                    menu.defaults().grow_x().height(50.0).fill_y();
                    menu.set_name(Some("menu"));

                    menu.button_style("@server.bans", Styles::defaultt(), Some(Rc::new(|| Vars::ui().bans.borrow().as_ref().unwrap().dialog.show()))).disabled_by(|_| Vars::net().client());
                    menu.button_style("@server.admins", Styles::defaultt(), Some(Rc::new(|| Vars::ui().admins.borrow().as_ref().unwrap().dialog.show()))).disabled_by(|_| Vars::net().client());
                    let s4 = s3.clone();
                    menu.button_style("@close", Styles::defaultt(), Some(Rc::new(move || Self::toggle_of(&s4))));
                })
                .margin(0.0)
                .pad(10.0)
                .grow_x();
            })
            .touchable(Touchable::enabled)
            .margin(14.0)
            .min_width(360.0);
        });

        Self::rebuild_of(&s);
    }

    /// `rebuild()`
    fn rebuild_of(s: &Rc<State>) {
        let state = Vars::state();
        let allow_team_switch = !state.is_campaign() && (state.rules.pvp || state.rules.infinite_resources);

        let content = s.content.clone();
        content.clear();

        let h = 50.0;
        let mut found = false;

        let mut players: Vec<Rc<dyn Playerc>> = Groups::player().copy().iter().cloned().collect();

        players.sort_by(|a, b| a.team().id.cmp(&b.team().id).then((!a.admin()).cmp(&!b.admin())));
        let search_text = s.search.borrow().as_ref().map(|f| f.get_text()).unwrap_or_default();
        if !search_text.is_empty() {
            players.retain(|p| Strings::strip_colors(&p.name().to_lowercase()).contains(&search_text.to_lowercase()));
        }

        for user in players {
            found = true;
            let connection_none = user.con().is_none();

            if connection_none && Vars::net().server() && !user.is_local() {
                return;
            }

            let button = Table::create();
            button.left();
            button.margin(5.0).margin_bottom(10.0);

            let listener = Rc::new(ClickListener::new());

            let icon_table = new_element(IconTable { table: Table::new(), user: user.clone(), listener: listener.clone() });
            Table::init(&*icon_table);

            let clickable = !(state.rules.fog && state.rules.pvp && !std::ptr::eq(user.team(), Vars::player().team()));

            if clickable {
                icon_table.add_listener(listener.clone());
                icon_table.add_listener(Rc::new(HandCursorListener::new()));
            }
            icon_table.margin(8.0);
            let icon_image = match user.icon() {
                Some(r) => Image::new_region(&r),
                None => Image::new(),
            };
            icon_image.set_scaling(Scaling::bounded);
            icon_table.add(icon_image).grow();
            icon_table.set_name(Some(&user.name()));
            icon_table.set_touchable(Touchable::enabled);

            let u2 = user.clone();
            icon_table.tapped(Rc::new(move || {
                if !u2.dead() && clickable {
                    if let Some(unit) = u2.unit_ref() {
                        Vars::control().input().spectate(unit);
                    }
                    Vars::ui().show_info_fade_duration(&Core::bundle().format("viewplayer", &[FmtArg::Str(u2.name())]), 1.0);
                }
            }));

            button.add(icon_table).size(h);
            button
                .add_str(&format!("[#{}]{}", user.color().to_string().to_uppercase(), user.name()))
                .style_label(&Styles::outline_label())
                .grow_x()
                .wrap_fit(true)
                .pad(10.0);

            button.background(Some(Tex::underline()));

            let u2 = user.clone();
            let admin_icon = button.image(Some(Icon::admin())).visible_by(Rc::new(move || u2.admin() && !(!u2.is_local() && Vars::net().server()))).pad_right(5.0).get();
            admin_icon.update_visibility();

            #[allow(clippy::field_reassign_with_default)]
            let ustyle = {
            let mut ustyle = ImageButtonStyle::default();
            ustyle.down = Some(Styles::none());
            ustyle.up = Some(Styles::none());
            ustyle.image_down_color = Some(Pal::accent);
            ustyle.image_up_color = Some(Color::white);
            ustyle.image_over_color = Some(Color::lightGray);
            Rc::new(ustyle)
            };

            let player = Vars::player();
            if Vars::net().server() || (player.admin() && (!user.admin() || Rc::ptr_eq(&user, &player))) {
                button.add_empty().grow_y();

                if allow_team_switch || !Rc::ptr_eq(&user, &player) {
                    let u2 = user.clone();
                    button
                        .button_icon_style(
                            Icon::menu(),
                            ustyle.clone(),
                            Rc::new(move || Self::show_admin_dialog(&u2, allow_team_switch)),
                        )
                        .size(h);
                }
            } else if !user.is_local() && !user.admin() && Vars::net().client() && Groups::player().size() >= 3 && std::ptr::eq(player.team(), user.team()) {
                // votekick
                button.add_empty().grow_y();

                let u2 = user.clone();
                button
                    .button_icon_style(
                        Icon::hammer(),
                        ustyle.clone(),
                        Rc::new(move || {
                            let u3 = u2.clone();
                            Vars::ui().show_text_input(
                                "@votekick.reason",
                                &Core::bundle().format("votekick.reason.message", &[FmtArg::Str(u2.name())]),
                                "",
                                Rc::new(move |reason: String| Call::send_chat_message(Some(format!("/votekick #{} {}", u3.id(), reason)))),
                            );
                        }),
                    )
                    .size(h);
            }

            content.add(button).width(if Vars::mobile() { 350.0 } else { 470.0 }).height(h + 14.0);
            content.row();
        }

        if !found {
            content.add_str(&Core::bundle().format("players.notfound", &[])).pad_bottom(6.0).width(350.0).max_height(h + 14.0);
        }

        content.margin_bottom(5.0);
    }

    /// the player options dialog of `rebuild()`
    fn show_admin_dialog(user: &Rc<dyn Playerc>, allow_team_switch: bool) {
        let dialog = BaseDialog::new(&user.colored_name());

        dialog.title.set_color(&Color::white);
        dialog.title_table.remove();

        dialog.close_on_back();

        let bstyle = Styles::defaultt();

        dialog.cont.add_str(&user.colored_name()).row();
        dialog.cont.image(Some(Tex::whiteui())).color(&Pal::accent).fill_x().height(3.0).pad(4.0).row();

        let player = Vars::player();
        let (user2, dialog2) = (user.clone(), dialog.clone());
        dialog.cont.pane_cons(move |t| {
            t.defaults().size_wh(220.0, 55.0).pad(3.0);
            let user = user2;
            let dialog = dialog2;

            if !Rc::ptr_eq(&user, &Vars::player()) {
                let (u, d) = (user.clone(), dialog.clone());
                t.button_image_style("@player.ban", Icon::hammer(), bstyle.clone(), Rc::new(move || {
                    let u2 = u.clone();
                    Vars::ui().show_confirm("@confirm", &Core::bundle().format("confirmban", &[FmtArg::Str(u.name())]), Rc::new(move || Call::admin_request(Some(u2.clone()), AdminAction::ban, None)));
                    d.hide();
                }))
                .row();

                let (u, d) = (user.clone(), dialog.clone());
                t.button_image_style("@player.kick", Icon::cancel(), bstyle.clone(), Rc::new(move || {
                    let u2 = u.clone();
                    Vars::ui().show_confirm("@confirm", &Core::bundle().format("confirmkick", &[FmtArg::Str(u.name())]), Rc::new(move || Call::admin_request(Some(u2.clone()), AdminAction::kick, None)));
                    d.hide();
                }))
                .row();

                let (u, d) = (user.clone(), dialog.clone());
                t.button_image_style("@player.trace", Icon::zoom(), bstyle.clone(), Rc::new(move || {
                    Call::admin_request(Some(u.clone()), AdminAction::trace, None);
                    d.hide();
                }))
                .row();
            }

            // there's generally no reason to team switch outside PvP or sandbox, and it's basically an easy way to cheat
            if allow_team_switch {
                let (u, d) = (user.clone(), dialog.clone());
                t.button_image_style("@player.team", Icon::redo(), bstyle.clone(), Rc::new(move || {
                    let team_select = BaseDialog::new(&format!("{}: {}", Core::bundle().get("player.team"), u.name()));
                    team_select.set_fill_parent(false);

                    for (i, team) in Team::base_teams().iter().flatten().copied().enumerate() {
                        let b = arc_core::scene::ui::image_button::ImageButton::new_icon_style(Some(Tex::whiteui()), Styles::clear_none_togglei());
                        b.margin(4.0);
                        b.get_image_cell().grow();
                        b.change_style(|st| st.image_up_color = Some(team.color.get()));
                        let (u2, ts) = (u.clone(), team_select.clone());
                        b.clicked(Rc::new(move || {
                            Call::admin_request(Some(u2.clone()), AdminAction::switchTeam, Some(crate::io::type_io::JObj::Team(team)));
                            ts.hide();
                        }));
                        let u3 = u.clone();
                        team_select.cont.add(b).size(50.0).checked_by(move |_| std::ptr::eq(u3.team(), team));

                        if i % 3 == 2 {
                            team_select.cont.row();
                        }
                    }

                    team_select.add_close_button();
                    team_select.show();

                    d.hide();
                }))
                .row();
            }

            if !Vars::net().client() && !user.is_local() {
                let (u, d) = (user.clone(), dialog.clone());
                let u2 = user.clone();
                t.button_image_style("@player.admin", Icon::admin(), Styles::togglet(), Rc::new(move || {
                    d.hide();
                    let id = u.uuid();

                    if u.admin() {
                        let u3 = u.clone();
                        Vars::ui().show_confirm("@confirm", &Core::bundle().format("confirmunadmin", &[FmtArg::Str(u.name())]), Rc::new(move || {
                            Vars::net_server().admins().un_admin_player(&id);
                            u3.set_admin(false);
                        }));
                    } else {
                        let u3 = u.clone();
                        Vars::ui().show_confirm("@confirm", &Core::bundle().format("confirmadmin", &[FmtArg::Str(u.name())]), Rc::new(move || {
                            Vars::net_server().admins().admin_player(&id, &u3.usid());
                            u3.set_admin(true);
                        }));
                    }
                }))
                .checked_by(move |_| u2.admin())
                .row();
            }
        })
        .row();
        let _ = player;

        let d = dialog.clone();
        dialog.cont.button_image("@back", Icon::left(), Rc::new(move || d.hide())).pad_top(-1.0).size_wh(220.0, 55.0);

        dialog.show();
    }

    fn toggle_of(s: &Rc<State>) {
        s.visible.set(!s.visible.get());
        if s.visible.get() {
            Self::rebuild_of(s);
        } else {
            Core::scene().set_keyboard_focus(None);
            if let Some(f) = s.search.borrow().as_ref() {
                f.clear_text();
            }
        }
    }

    /// `rebuild()`
    pub fn rebuild(&self) {
        Self::rebuild_of(&self.s);
    }

    /// `toggle()`
    pub fn toggle(&self) {
        Self::toggle_of(&self.s);
    }
}

