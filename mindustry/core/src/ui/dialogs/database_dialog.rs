// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/DatabaseDialog.java


use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt};
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::scene::event::touchable::Touchable;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;

use crate::content::planets::Planets;
use crate::ctype::content::{ContentExt, ContentT};
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

type Contents = Vec<&'static dyn UnlockableT>;

struct State {
    search: RefCell<Option<Rc<TextField>>>,
    all: Rc<Table>,
    all_tabs: RefCell<Option<Contents>>,
    /// sun means "all content"
    tab: RefCell<&'static dyn UnlockableT>,
    sorted_contents: RefCell<Vec<(String, Vec<(String, Contents)>)>>,
}

fn same(a: &dyn UnlockableT, b: &dyn UnlockableT) -> bool {
    std::ptr::addr_eq(a as *const dyn UnlockableT, b as *const dyn UnlockableT)
}

fn id_of(c: &dyn UnlockableT) -> i32 {
    (c as &dyn ContentT).find_class::<crate::ctype::content::Content>().map(|c| c.id.get() as i32).unwrap_or(0)
}

/// `DatabaseDialog`
pub struct DatabaseDialog {
    pub dialog: Rc<BaseDialog>,
}

impl DatabaseDialog {
    /// `new DatabaseDialog()`
    pub fn new() -> DatabaseDialog {
        let dialog = BaseDialog::new("@database");
        let s = Rc::new(State { search: RefCell::new(None), all: Table::create(), all_tabs: RefCell::new(None), tab: RefCell::new(Planets::sun()), sorted_contents: RefCell::new(Vec::new()) });

        dialog.should_pause.set(true);
        dialog.add_close_button();
        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                Self::check_tab_list(&s2);
                Self::sort_contents(&s2);
                let state = Vars::state();
                let tabs = s2.all_tabs.borrow().clone().unwrap_or_default();
                if let (true, Some(p)) = (state.is_campaign(), state.get_planet()) {
                    if tabs.iter().any(|t| same(*t, p)) {
                        *s2.tab.borrow_mut() = p;
                    }
                } else if let (true, Some(p)) = (state.is_game(), state.rules.planet) {
                    if tabs.iter().any(|t| same(*t, p)) {
                        *s2.tab.borrow_mut() = p;
                    }
                }

                Self::rebuild(&s2);
            }));
        }
        {
            let s2 = s.clone();
            BaseDialog::on_resize(&dialog.dialog.self_ref(), Rc::new(move || Self::rebuild(&s2)));
        }

        s.all.margin(20.0).margin_top(0.0).margin_right(30.0);

        dialog.cont.top();
        {
            let s2 = s.clone();
            dialog
                .cont
                .table_cons(move |st| {
                    st.image(Some(Icon::zoom())).pad_right(8.0);
                    let s3 = s2.clone();
                    let search = st.field(None, Some(Rc::new(move |_text: String| Self::rebuild(&s3)))).grow_x().get();
                    search.set_message_text(Some("@players.search"));
                    *s2.search.borrow_mut() = Some(search);
                })
                .fill_x()
                .pad_bottom(4.0)
                .row();
        }
        dialog.cont.add(arc_core::scene::ui::scroll_pane::ScrollPane::new(Some(s.all.clone()))).scroll_x(false);

        DatabaseDialog { dialog }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `checkTabList()`
    fn check_tab_list(s: &Rc<State>) {
        if s.all_tabs.borrow().is_none() {
            let mut all: Contents = Vec::new();
            for contents in Vars::content().get_content_map().iter() {
                for content in contents {
                    if let Some(u) = content.as_unlockable() {
                        for t in u.database_tabs.borrow().iter() {
                            if !all.iter().any(|x| same(*x, *t)) {
                                all.push(*t);
                            }
                        }
                    }
                }
            }
            all.sort_by_key(|c| id_of(*c));
            all.insert(0, Planets::sun());
            *s.all_tabs.borrow_mut() = Some(all);
        }
    }

    /// `sortContents()`
    fn sort_contents(s: &Rc<State>) {
        let mut sorted: Vec<(String, Vec<(String, Contents)>)> = Vec::new();
        for contents in Vars::content().get_content_map().iter() {
            for content in contents {
                if let Some(u) = content.as_unlockable() {
                    // some mods don't initialize these properly
                    let cat = u.database_category.borrow().clone().unwrap_or_else(|| content.get_content_type().name().to_string());
                    let tag = u.database_tag.borrow().clone().unwrap_or_else(|| "default".to_string());

                    let ci = match sorted.iter().position(|(c, _)| *c == cat) {
                        Some(i) => i,
                        None => {
                            sorted.push((cat.clone(), Vec::new()));
                            sorted.len() - 1
                        }
                    };
                    let tags = &mut sorted[ci].1;
                    let ti = match tags.iter().position(|(t, _)| *t == tag) {
                        Some(i) => i,
                        None => {
                            tags.push((tag.clone(), Vec::new()));
                            tags.len() - 1
                        }
                    };
                    tags[ti].1.push(u);
                }
            }
        }
        *s.sorted_contents.borrow_mut() = sorted;
    }

    /// `rebuild()`
    fn rebuild(s: &Rc<State>) {
        Self::check_tab_list(s);

        let all = s.all.clone();
        all.clear();
        let text = s.search.borrow().as_ref().map(|f| f.get_text()).unwrap_or_default().to_lowercase();

        {
            let s2 = s.clone();
            all.table_cons(move |t| {
                let tabs = s2.all_tabs.borrow().clone().unwrap_or_default();
                for (i, content) in tabs.into_iter().enumerate() {
                    let is_sun = same(content, Planets::sun());
                    let planet = (content as &dyn ContentT).find_class::<crate::type_::planet::Planet>();
                    let icon: DrawableRef = if is_sun {
                        Icon::eyeSmall()
                    } else if let Some(p) = planet {
                        Icon::icons().get(&p.icon.borrow().clone()).cloned().unwrap_or_else(Icon::commandRally)
                    } else {
                        match content.ui_icon.borrow().clone() {
                            Some(r) => Rc::new(TextureRegionDrawable::new_region(&r)),
                            None => Icon::commandRally(),
                        }
                    };
                    let (s3, s4) = (s2.clone(), s2.clone());
                    let button = t
                        .button_icon_style_size(
                            Some(icon),
                            Styles::clear_none_togglei(),
                            Vars::iconMed,
                            Rc::new(move || {
                                *s3.tab.borrow_mut() = content;
                                Self::rebuild(&s3);
                            }),
                        )
                        .size(50.0)
                        .checked_by(move |_| same(*s4.tab.borrow(), content))
                        .tooltip(&if is_sun { "@all".to_string() } else { content.localized_name.borrow().clone() })
                        .get();
                    let mut st = (*button.get_style()).clone();
                    st.image_up_color = Some(planet.map(|p| p.icon_color.get()).unwrap_or(Color::white));
                    button.set_style(Rc::new(st));

                    if (i + 1) % 10 == 0 {
                        t.row();
                    }
                }
            })
            .row();
        }

        let mut has_result = false;
        let tab = *s.tab.borrow();
        let state = Vars::state();
        let sorted = s.sorted_contents.borrow().clone();

        for (category_name, category_contents) in sorted {
            let mut tmp_category: Vec<(String, Contents)> = Vec::new();
            let mut category_has_result = false;

            for (tag_name, contents) in category_contents {
                let mut array: Contents = contents
                    .into_iter()
                    .filter(|u| !u.is_hidden() && !u.hide_database.get() && (same(tab, Planets::sun()) || u.all_database_tabs.get() || u.database_tabs.borrow().iter().any(|t| same(*t, tab))) && (text.is_empty() || u.localized_name.borrow().to_lowercase().contains(&text)))
                    .collect();
                if array.is_empty() {
                    continue;
                }

                has_result = true;
                category_has_result = true;

                // sorting only makes sense when in-game; otherwise, banned blocks can't exist
                if state.is_game() {
                    array.sort_by_key(|u| (u.is_banned(), id_of(*u)));
                }

                tmp_category.push((tag_name, array));
            }

            if tmp_category.is_empty() || !category_has_result {
                continue;
            }

            all.add_str(&format!("@database-category.{category_name}")).grow_x().left().color(&Pal::accent);
            all.row();
            all.image_empty().pad(5.0).pad_left(0.0).pad_right(0.0).height(3.0).color(&Pal::accent).grow_x();
            all.row();

            all.table_cons(move |sub| {
                for (tag_name, array) in &tmp_category {
                    if array.is_empty() {
                        continue;
                    }

                    if tag_name != "default" {
                        let tn = tag_name.clone();
                        sub.table_cons(move |tag| {
                            tag.add_str(&format!("@database-tag.{tn}")).left().color(&Pal::gray);
                            tag.image_empty().grow_x().pad(5.0).height(3.0).color(&Pal::gray);
                        })
                        .pad4(4.0, 8.0, 4.0, 8.0)
                        .grow_x();
                        sub.row();
                    }

                    let array = array.clone();
                    sub.table_cons(move |list| {
                        list.left();

                        let cols = Mathf::clamp((Core::graphics().get_width() as f32 - Scl::scl(30.0)) / Scl::scl(32.0 + 12.0), 1.0, 22.0) as i32;
                        let mut count = 0;

                        for unlock in array.iter().copied() {
                            let unlocked = Self::unlocked(unlock);
                            let image = if unlocked {
                                let region = unlock.ui_icon.borrow().clone();
                                let img = Image::new_drawable_color(region.map(|r| Rc::new(TextureRegionDrawable::new_region(&r)) as DrawableRef), &if Vars::mobile() { Color::white } else { Color::lightGray });
                                img.set_scaling(Scaling::fit);
                                img
                            } else {
                                Image::new_drawable_color(Some(Icon::lock()), &Pal::gray)
                            };

                            // banned cross and patched icon
                            let overlay = Stack::new(vec![]);
                            if Vars::state().is_game() && Vars::state().data.is_patched(unlock) {
                                let patched = Table::create();
                                patched.right().bottom().set_touchable(Touchable::disabled);
                                let mut c = Color::white;
                                c.a = 0.5;
                                patched.image(Some(Icon::fileSmall())).size(12.0).color(&c);
                                overlay.add_child(patched);
                            }
                            if Vars::state().is_game() && unlock.is_banned() {
                                let cross = Image::new_drawable_color(Some(Icon::cancel()), &{
                                    let mut c = Color::scarlet;
                                    c.a = 0.6;
                                    c
                                });
                                cross.set_touchable(Touchable::disabled);
                                overlay.add_child(cross);
                            }
                            list.stack(vec![image.clone() as _, overlay as _]).size(Vars::iconMed).pad(3.0);

                            let listener = Rc::new(arc_core::scene::event::click_listener::ClickListener::new());
                            image.add_listener(listener.clone());
                            if !Vars::mobile() && unlocked {
                                image.add_listener(Rc::new(arc_core::scene::event::hand_cursor_listener::HandCursorListener::new()));
                                let iw = Rc::downgrade(&image);
                                image.update(Rc::new(move || {
                                    if let Some(i) = iw.upgrade() {
                                        let over = listener.is_over();
                                        let mut c = i.base().color.get();
                                        c.lerp(&if !over { Color::lightGray } else { Color::white }, Mathf::clamp(0.4 * Time::get().delta, 0.0, 1.0));
                                        i.base().color.set(c);
                                    }
                                }));
                            }

                            if unlocked {
                                image.clicked(Rc::new(move || {
                                    if Core::input().key_down(KeyCode::shiftLeft) && crate::ui::fonts::Fonts::get_unicode(&unlock.name) != 0 {
                                        let ch = char::from_u32(crate::ui::fonts::Fonts::get_unicode(&unlock.name) as u32).map(|c| c.to_string()).unwrap_or_default();
                                        Core::app().set_clipboard_text(&ch);
                                        Vars::ui().show_info_fade("@copied");
                                    } else if let Some(c) = Vars::ui().content.borrow().as_ref() {
                                        c.show(unlock);
                                    }
                                }));
                                let name = unlock.localized_name.borrow().clone();
                                let text = if Core::settings().get_bool("console") { format!("{name}\n[gray]{}", unlock.name) } else { name };
                                image.add_listener(arc_core::scene::ui::tooltip::Tooltip::new(move |t| {
                                    t.background(Some(crate::gen_::Tex::button()));
                                    t.add_str(&text);
                                }));
                            }

                            count += 1;
                            if count % cols == 0 {
                                list.row();
                            }
                        }

                        for _ in 0..(cols - count).max(0) {
                            let image = Image::new();
                            image.set_color(&Color::clear);
                            list.add(image).size(Vars::iconMed).pad(3.0);
                        }
                    });
                    sub.row();
                }
            })
            .grow_x()
            .left()
            .pad_bottom(10.0);

            all.row();
        }

        if !has_result {
            all.add_str("@none.found");
        }
    }

    /// `unlocked(UnlockableContent content)`
    fn unlocked(content: &dyn UnlockableT) -> bool {
        let state = Vars::state();
        (!state.is_campaign() && !state.is_menu()) || content.unlocked()
    }
}

impl Default for DatabaseDialog {
    fn default() -> Self {
        Self::new()
    }
}

#[allow(dead_code)]
fn _unused(_: &dyn ContentT, _: &Tex) {}
