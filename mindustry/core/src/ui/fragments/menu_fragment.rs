// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/MenuFragment.java

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::math::interp;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::ui::text_button::TextButton;
use arc_core::scene::ui::image_button::ImageButtonStyle;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;
use arc_core::scene::ui::text_button::TextButtonStyle;
use arc_core::util::align::Align;

use crate::core::version::Version;
use crate::game::event_type::ResizeEvent;
use crate::gen_::{Icon, Tex};
use crate::graphics::menu_renderer::MenuRenderer;
use crate::ui::fonts::Fonts;
use crate::ui::mobile_button::MobileButton;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MenuFragment.MenuButton`: a menu button definition.
#[derive(Clone)]
pub struct MenuButton {
    pub icon: DrawableRef,
    pub text: String,
    /// Runnable ran when the button is clicked. Ignored on desktop if `submenu` is not null.
    pub runnable: Rc<dyn Fn()>,
    /// Submenu shown when this button is clicked. Used instead of `runnable` on desktop.
    pub submenu: Option<Vec<MenuButton>>,
}

impl MenuButton {
    /// Constructs a simple menu button, which behaves the same way on desktop and mobile.
    pub fn new(text: &str, icon: DrawableRef, runnable: Rc<dyn Fn()>) -> MenuButton {
        MenuButton { icon, text: text.to_string(), runnable, submenu: None }
    }

    /// Constructs a button that runs the runnable when clicked on mobile or shows the submenu on desktop.
    pub fn with_submenu(text: &str, icon: DrawableRef, runnable: Rc<dyn Fn()>, submenu: Vec<MenuButton>) -> MenuButton {
        MenuButton { icon, text: text.to_string(), runnable, submenu: Some(submenu) }
    }

    /// Constructs a desktop-only button; used internally.
    fn desktop(text: &str, icon: DrawableRef, submenu: Vec<MenuButton>) -> MenuButton {
        MenuButton { icon, text: text.to_string(), runnable: Rc::new(|| {}), submenu: Some(submenu) }
    }
}

struct State {
    container: RefCell<Option<Rc<Table>>>,
    submenu: RefCell<Option<Rc<Table>>>,
    current_menu: RefCell<Option<Weak<TextButton>>>,
    renderer: RefCell<Option<Rc<RefCell<MenuRenderer>>>>,
    custom_buttons: RefCell<Vec<MenuButton>>,
    desktop_buttons: RefCell<Option<Vec<MenuButton>>>,
}

/// `MenuFragment`
pub struct MenuFragment {
    s: Rc<State>,
}

impl Default for MenuFragment {
    fn default() -> Self {
        Self::new()
    }
}

/// `checkPlay(Runnable run)`
fn check_play(run: Rc<dyn Fn()>) -> Rc<dyn Fn()> {
    Rc::new(move || {
        if !Vars::mods().has_content_errors() {
            run();
        } else {
            Vars::ui().show_error_message("@mod.noerrorplay");
        }
    })
}

impl MenuFragment {
    /// `new MenuFragment()`
    pub fn new() -> MenuFragment {
        MenuFragment {
            s: Rc::new(State {
                container: RefCell::new(None),
                submenu: RefCell::new(None),
                current_menu: RefCell::new(None),
                renderer: RefCell::new(None),
                custom_buttons: RefCell::new(Vec::new()),
                desktop_buttons: RefCell::new(None),
            }),
        }
    }

    /// Generates another background (for the scripted comparisons, see `ui_tour`).
    pub(crate) fn new_background(&self) {
        *self.s.renderer.borrow_mut() = Some(Rc::new(RefCell::new(MenuRenderer::new())));
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        let s = self.s.clone();
        *s.renderer.borrow_mut() = Some(Rc::new(RefCell::new(MenuRenderer::new())));

        let group = WidgetGroup::create(vec![]);
        group.set_fill_parent(true);
        group.visible_by(Rc::new(|| !crate::core::control::editor_shown()));
        parent.add_child(group.clone());

        let parent: &dyn Element = &*group;

        {
            let s2 = s.clone();
            Table::fill_group(
                parent,
                Rc::new(move |_x, _y, _w, _h| {
                    if let Some(r) = s2.renderer.borrow().as_ref() {
                        r.borrow_mut().render();
                    }
                }),
            );
        }

        {
            let s2 = s.clone();
            Table::fill_group_table(parent, None, move |c| {
                let s3 = s2.clone();
                let c2 = c.clone();
                c.pane_style_cons(Styles::no_bar_pane(), move |cont| {
                    *s3.container.borrow_mut() = Some(cont.clone());
                    *cont.base().name.borrow_mut() = Some("menu container".to_string());

                    if !Vars::mobile() {
                        c2.left();
                        Self::build_desktop(&s3);
                        let s4 = s3.clone();
                        std::mem::forget(Events::on(move |_: &ResizeEvent| Self::build_desktop(&s4)));
                    } else {
                        Self::build_mobile(&s3);
                        let s4 = s3.clone();
                        std::mem::forget(Events::on(move |_: &ResizeEvent| Self::build_mobile(&s4)));
                    }
                })
                .with(|pane| pane.set_overscroll(false, false))
                .grow();
            });
        }

        Table::fill_group_table(parent, None, |c| {
            let mut style = ImageButtonStyle::default();
            style.button.up = Some(Tex::discordBanner());
            c.bottom()
                .right()
                .button_icon_style(Icon::discord(), Rc::new(style), Rc::new(|| Vars::ui().discord.borrow().as_ref().unwrap().dialog.show()))
                .visible_by(Rc::new(|| !Vars::ui().console_shown()))
                .margin_top(9.0)
                .margin_left(10.0)
                .tooltip("@discord")
                .size_wh(84.0, 45.0)
                .name("discord");
        });

        // info icon
        if Vars::mobile() {
            // left/right gutter areas
            Table::fill_group(
                parent,
                Rc::new(|_x, _y, _w, _h| {
                    let (x, y) = (0.0, 0.0);
                    let (w, h) = (Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);
                    let scene = Core::scene();
                    if scene.margin_left.get() > 0.0 {
                        Tex::paneRight().draw(x, y, scene.margin_left.get(), h);
                    }

                    if scene.margin_right.get() > 0.0 {
                        Tex::paneLeft().draw(x + w - scene.margin_right.get(), y, scene.margin_right.get(), h);
                    }

                    if scene.margin_bottom.get() > 0.0 {
                        Tex::paneTop().draw(scene.margin_left.get(), 0.0, Core::graphics().get_width() as f32 - scene.margin_right.get() - scene.margin_left.get(), scene.margin_bottom.get());
                    }
                }),
            );

            Table::fill_group_table(parent, None, |c| {
                c.bottom().left();
                c.button_icon_style_size(Some(Icon::terminal()), Styles::flati(), 0.0, Rc::new(|| Vars::ui().consolefrag.borrow().as_ref().unwrap().toggle_mobile()))
                    .visible_by(Rc::new(|| !Vars::ui().console_shown() && Core::settings().get_bool("console")))
                    .pad(4.0)
                    .size(60.0)
                    .left()
                    .row();

                let mut style = TextButtonStyle { font: Some(Fonts::def()), font_color: Some(Color::white), ..Default::default() };
                style.button.up = Some(Tex::infoBanner());
                c.button_style("", Rc::new(style), Some(Rc::new(|| Vars::ui().about.borrow().as_ref().unwrap().dialog.show()))).size_wh(84.0, 45.0).visible_by(Rc::new(|| !Vars::ui().console_shown())).name("info");
            });
        } else if Vars::becontrol().active() {
            Table::fill_group_table(parent, None, |c| {
                c.bottom().right();
                let b = c
                    .button_image("@be.check", Icon::refresh(), Rc::new(|| {
                        let lf = Vars::ui().loadfrag.borrow().clone().unwrap();
                        lf.show();
                        Vars::becontrol().check_update(Rc::new(|result| {
                            Vars::ui().loadfrag.borrow().as_ref().unwrap().hide();
                            if !result {
                                Vars::ui().show_info("@be.noupdates");
                            }
                        }));
                    }))
                    .size_wh(200.0, 60.0)
                    .name("becheck")
                    .get();
                let bw = Rc::downgrade(&b);
                b.update(Rc::new(move || {
                    if let Some(b) = bw.upgrade() {
                        let mut col = Color::white;
                        if Vars::becontrol().is_update_available() {
                            col.lerp(&crate::graphics::pal::Pal::accent, arc_core::math::mathf::Mathf::absin_time(5.0, 1.0));
                        }
                        b.get_label().set_color(&col);
                    }
                }));
            });
        }

        let version_text = format!("{}{}", if Version::get().build == -1 { "[#fc8140aa]" } else { "[#ffffffba]" }, Version::combined());
        let e = Table::fill_group(
            parent,
            Rc::new(move |_x, _y, _w, _h| {
                let logo = Core::atlas().find("logo");
                let width = Core::graphics().get_width() as f32;
                let height = Core::graphics().get_height() as f32 - Core::scene().margin_top.get();
                let logoscl = Scl::scl1() * logo.scale;
                let logow = (logo.width as f32 * logoscl).min(Core::graphics().get_width() as f32 - Scl::scl(20.0));
                let logoh = logow * logo.height as f32 / logo.width as f32;

                let fx = (width / 2.0) as i32 as f32;
                let mut fy = (height - 6.0 - logoh) as i32 as f32 + logoh / 2.0 - if Core::graphics().is_portrait() { Scl::scl(30.0) } else { 0.0 };
                if Core::settings().get_bool("macnotch") {
                    fy -= Scl::scl(Vars::mac_notch_height());
                }

                Draw::color();
                Draw::rect_wh(&logo, fx, fy, logow, logoh);

                let outline = Fonts::outline();
                outline.set_color(&Color::white);
                outline.draw_align(&version_text, fx, fy - logoh / 2.0 - Scl::scl(2.0), Align::center);
            }),
        );
        e.set_touchable(Touchable::disabled);
    }

    /// `buildMobile()`
    fn build_mobile(s: &Rc<State>) {
        let Some(container) = s.container.borrow().clone() else { return };
        container.clear();
        *container.base().name.borrow_mut() = Some("buttons".to_string());
        container.set_size(Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

        let size = 120.0;
        container.defaults().size(size).pad(5.0).pad_top(4.0);

        let play = MobileButton::new(Icon::play(), "@campaign", Rc::new(|| { let p = Vars::ui().planet.borrow().clone(); if let Some(p) = p { p.show(); } }));
        let custom = MobileButton::new(Icon::rightOpenOut(), "@customgame", check_play(Rc::new(|| Vars::ui().custom.borrow().as_ref().unwrap().show())));
        let maps = MobileButton::new(Icon::download(), "@loadgame", Rc::new(|| check_play(Rc::new(|| Vars::ui().load.borrow().as_ref().unwrap().show()))()));
        let join = MobileButton::new(Icon::add(), "@joingame", Rc::new(|| Vars::ui().join.borrow().as_ref().unwrap().show()));
        let editor = MobileButton::new(Icon::terrain(), "@editor", check_play(Rc::new(|| Vars::ui().maps.borrow().as_ref().unwrap().show())));
        let tools = MobileButton::new(Icon::settings(), "@settings", Rc::new(|| Vars::ui().settings.borrow().as_ref().unwrap().show()));
        let mods = MobileButton::new(Icon::book(), "@mods", Rc::new(|| Vars::ui().mods.borrow().as_ref().unwrap().show()));
        let exit = MobileButton::new(Icon::exit(), "@quit", Rc::new(|| Core::app().exit()));
        let about = MobileButton::new(Icon::info(), "@about.button", Rc::new(|| Vars::ui().about.borrow().as_ref().unwrap().dialog.show()));

        let customs: Vec<Rc<MobileButton>> = s.custom_buttons.borrow().iter().map(|b| MobileButton::new(b.icon.clone(), &b.text, b.runnable.clone())).collect();

        if !Core::graphics().is_portrait() {
            container.margin_top(60.0);
            container.add(play);
            container.add(join);
            container.add(custom);
            container.add(maps);
            // add odd custom buttons
            for i in (1..customs.len()).step_by(2) {
                container.add(customs[i].clone());
            }
            container.row();

            container.add(editor);
            container.add(tools);
            container.add(mods);
            // add even custom buttons (before the exit button)
            for i in (0..customs.len()).step_by(2) {
                container.add(customs[i].clone());
            }
            container.add(if Vars::ios() { about } else { exit });
        } else {
            container.margin_top(0.0);
            container.add(play);
            container.add(maps);
            container.row();
            container.add(custom);
            container.add(join);
            container.row();
            container.add(editor);
            container.add(tools);
            container.row();
            container.add(mods);
            // add custom buttons
            for (i, b) in customs.iter().enumerate() {
                container.add(b.clone());
                if i % 2 == 0 {
                    container.row();
                }
            }
            container.add(if Vars::ios() { about } else { exit });
        }
    }

    /// `buildDesktop()`
    fn build_desktop(s: &Rc<State>) {
        let Some(container) = s.container.borrow().clone() else { return };
        container.clear();
        container.set_size(Core::graphics().get_width() as f32, Core::graphics().get_height() as f32);

        let width = 230.0f32;
        let background = Styles::black6();

        container.left();
        container.add_empty().width(Core::graphics().get_width() as f32 / 10.0);
        let s2 = s.clone();
        container
            .table_background_cons(Some(background.clone()), move |t| {
                t.defaults().width(width).height(70.0);
                *t.base().name.borrow_mut() = Some("buttons".to_string());

                if s2.desktop_buttons.borrow().is_none() {
                    let play = Icon::play();
                    *s2.desktop_buttons.borrow_mut() = Some(vec![
                        MenuButton::desktop(
                            "@play",
                            play.clone(),
                            vec![
                                MenuButton::new("@campaign", Icon::play(), Rc::new(|| { let p = Vars::ui().planet.borrow().clone(); if let Some(p) = p { p.show(); } })),
                                MenuButton::new("@joingame", Icon::add(), Rc::new(|| Vars::ui().join.borrow().as_ref().unwrap().show())),
                                MenuButton::new("@customgame", Icon::terrain(), check_play(Rc::new(|| Vars::ui().custom.borrow().as_ref().unwrap().show()))),
                                MenuButton::new("@loadgame", Icon::download(), check_play(Rc::new(|| Vars::ui().load.borrow().as_ref().unwrap().show()))),
                            ],
                        ),
                        MenuButton::desktop(
                            "@database.button",
                            Icon::menu(),
                            vec![
                                MenuButton::new("@schematics", Icon::paste(), Rc::new(|| Vars::ui().schematics.borrow().as_ref().unwrap().show())),
                                MenuButton::new("@database", Icon::book(), Rc::new(|| Vars::ui().database.borrow().as_ref().unwrap().show())),
                                MenuButton::new("@about.button", Icon::info(), Rc::new(|| Vars::ui().about.borrow().as_ref().unwrap().dialog.show())),
                            ],
                        ),
                        MenuButton::new("@editor", Icon::terrain(), check_play(Rc::new(|| Vars::ui().maps.borrow().as_ref().unwrap().show()))),
                        MenuButton::new("@mods", Icon::book(), Rc::new(|| Vars::ui().mods.borrow().as_ref().unwrap().show())),
                        MenuButton::new("@settings", Icon::settings(), Rc::new(|| Vars::ui().settings.borrow().as_ref().unwrap().show())),
                    ]);
                }

                let desktop = s2.desktop_buttons.borrow().clone().unwrap();
                Self::buttons(&s2, t, &desktop);
                let customs = s2.custom_buttons.borrow().clone();
                Self::buttons(&s2, t, &customs);
                Self::buttons(&s2, t, &[MenuButton::new("@quit", Icon::exit(), Rc::new(|| Core::app().exit()))]);
            })
            .width(width)
            .grow_y();

        let s2 = s.clone();
        container
            .table_background_cons(Some(background), move |t| {
                *s2.submenu.borrow_mut() = Some(t.clone());
                *t.base().name.borrow_mut() = Some("submenu".to_string());
                {
                    let mut c = t.base().color.get();
                    c.a = 0.0;
                    t.base().color.set(c);
                }
                t.top();
                t.defaults().width(width).height(70.0);
                let tw = Rc::downgrade(t);
                t.visible_by(Rc::new(move || tw.upgrade().is_some_and(|t| !t.get_children().is_empty())));
            })
            .width(width)
            .grow_y();
    }

    fn fade_in_menu(s: &Rc<State>) {
        let Some(submenu) = s.submenu.borrow().clone() else { return };
        submenu.clear_actions();
        submenu.actions(vec![Actions::alpha_interp(1.0, 0.15, Some(&interp::fade)) as _]);
    }

    fn fade_out_menu(s: &Rc<State>) {
        let Some(submenu) = s.submenu.borrow().clone() else { return };
        // nothing to fade out
        if submenu.get_children().is_empty() {
            return;
        }

        submenu.clear_actions();
        let sm = Rc::downgrade(&submenu);
        submenu.actions(vec![
            Actions::alpha(1.0) as _,
            Actions::alpha_interp(0.0, 0.2, Some(&interp::fade)) as _,
            Actions::run(Rc::new(move || {
                if let Some(t) = sm.upgrade() {
                    t.clear_children();
                }
            })) as _,
        ]);
    }

    /// `buttons(Table t, MenuButton... buttons)`
    fn buttons(s: &Rc<State>, t: &Rc<Table>, buttons: &[MenuButton]) {
        for b in buttons {
            let out: Rc<RefCell<Option<Weak<TextButton>>>> = Rc::new(RefCell::new(None));
            let (s2, b2, out2) = (s.clone(), b.clone(), out.clone());
            let cell = t
                .button_image_style(
                    &b.text,
                    b.icon.clone(),
                    Styles::flat_toggle_menut(),
                    Rc::new(move || {
                        let me: Option<Rc<TextButton>> = out2.borrow().as_ref().and_then(|w| w.upgrade());
                        let is_current = {
                            let cur = s2.current_menu.borrow().as_ref().and_then(|w| w.upgrade());
                            match (&cur, &me) {
                                (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                                _ => false,
                            }
                        };
                        if is_current {
                            *s2.current_menu.borrow_mut() = None;
                            Self::fade_out_menu(&s2);
                        } else if let (Some(sub), Some(me)) = (b2.submenu.as_ref().filter(|m| !m.is_empty()), me) {
                            *s2.current_menu.borrow_mut() = Some(Rc::downgrade(&me));
                            let submenu = s2.submenu.borrow().clone().unwrap();
                            submenu.clear_children();
                            Self::fade_in_menu(&s2);
                            // correctly offset the button
                            let scene = Core::scene();
                            submenu.add_empty().height((Core::graphics().get_height() as f32 - scene.margin_top.get() - scene.margin_bottom.get() - me.get_y_align(Align::topLeft)) / Scl::scl1());
                            submenu.row();
                            Self::buttons(&s2, &submenu, sub);
                        } else {
                            *s2.current_menu.borrow_mut() = None;
                            Self::fade_out_menu(&s2);
                            (b2.runnable)();
                        }
                    }),
                )
                .margin_left(11.0);
            let btn = cell.get();
            *out.borrow_mut() = Some(Rc::downgrade(&btn));
            let (s2, bw) = (s.clone(), Rc::downgrade(&btn));
            btn.update(Rc::new(move || {
                if let Some(b) = bw.upgrade() {
                    let cur = s2.current_menu.borrow().as_ref().and_then(|w| w.upgrade());
                    b.set_checked(cur.is_some_and(|c| std::ptr::addr_eq(Rc::as_ptr(&c), Rc::as_ptr(&b))));
                }
            }));
            t.row();
        }
    }

    /// Adds a custom button to the menu.
    /// `addButton(String text, Drawable icon, Runnable callback)`
    pub fn add_button(&self, text: &str, icon: DrawableRef, callback: Rc<dyn Fn()>) {
        self.add_button_def(MenuButton::new(text, icon, callback));
    }

    /// Adds a custom button to the menu.
    /// If `MenuButton.submenu` is null or the player is on mobile, `MenuButton.runnable` is invoked on click.
    /// Otherwise, `MenuButton.submenu` is shown.
    /// `addButton(MenuButton button)`
    pub fn add_button_def(&self, button: MenuButton) {
        self.s.custom_buttons.borrow_mut().push(button);
    }
}

#[allow(dead_code)]
fn _t(_: &ElementRef) {}
