// port of: Mindustry-160.8/core/src/mindustry/editor/MapLocalesDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::rt::locale::Locale;
use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::button::{Button, ButtonStyle};
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_button::TextButtonStyle;
use arc_core::scene::ui::text_field::TextField;
use arc_core::struct_::string_map::StringMap;
use arc_core::util::strings::Strings;

use crate::ctype::content_type::ContentType;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::team::Team;
use crate::gen_::{Icon, Iconc, Tex};
use crate::graphics::pal::Pal;
use crate::type_::map_locales::MapLocales;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// Width of UI property card.
const CARD_WIDTH: f32 = 400.0;

/// `PropertyStatus`
#[derive(Clone, Copy, PartialEq, Eq)]
enum PropertyStatus {
    Correct,
    Missing,
    Same,
}

/// Icons for use in map locales dialog.
const CONTENT_ICONS: [ContentType; 5] = [ContentType::item, ContentType::block, ContentType::liquid, ContentType::status, ContentType::unit];

/// Style for filter options buttons.
fn filter_style() -> Rc<TextButtonStyle> {
    let mut s = TextButtonStyle::default();
    let wp = Tex::whitePane();
    s.button = ButtonStyle { up: Some(wp.clone()), down: Some(wp.clone()), checked: Some(wp.clone()), over: Some(wp), disabled: Some(Styles::black()), ..ButtonStyle::default() };
    s.font = Some(Fonts::outline());
    s.font_color = Some(Color::lightGray);
    s.over_font_color = Some(Pal::accent);
    s.disabled_font_color = Some(Color::gray);
    Rc::new(s)
}

struct State {
    locales: RefCell<MapLocales>,
    last_saved: RefCell<MapLocales>,
    saved: Cell<bool>,
    langs: Rc<Table>,
    main: Rc<Table>,
    prop_view: Rc<Table>,
    selected_locale: RefCell<String>,

    applytoall: Cell<bool>,
    collapsed: Cell<bool>,
    search_string: RefCell<String>,
    search_by_value: Cell<bool>,
    show_correct: Cell<bool>,
    show_missing: Cell<bool>,
    show_same: Cell<bool>,
}

/// `loc.getDisplayName(Core.bundle.getLocale())`
fn display_name(name: &str) -> String {
    let locale = match name.split_once('_') {
        Some((language, country)) => Locale::with_country(language, country),
        None => Locale::new(name),
    };
    locale.get_display_name(&Core::bundle().get_locale())
}

/// `MapLocalesDialog`
pub struct MapLocalesDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl MapLocalesDialog {
    /// `new MapLocalesDialog()`
    pub fn new() -> Rc<MapLocalesDialog> {
        let dialog = BaseDialog::new("@editor.locales");

        let s = Rc::new(State {
            locales: RefCell::new(MapLocales::new()),
            last_saved: RefCell::new(MapLocales::new()),
            saved: Cell::new(true),
            langs: Table::create_background(Some(Tex::button())),
            main: Table::create(),
            prop_view: Table::create(),
            selected_locale: RefCell::new(MapLocales::current_locale()),
            applytoall: Cell::new(true),
            collapsed: Cell::new(false),
            search_string: RefCell::new(String::new()),
            search_by_value: Cell::new(false),
            show_correct: Cell::new(true),
            show_missing: Cell::new(true),
            show_same: Cell::new(true),
        });

        dialog.buttons.add_str("").uniform();

        let (s2, d2) = (s.clone(), dialog.clone());
        dialog.buttons.table_cons(move |t| {
            t.defaults().pad(3.0).center();

            let leave = {
                let (s3, d3) = (s2.clone(), d2.clone());
                Rc::new(move || {
                    if !s3.saved.get() {
                        let s4 = s3.clone();
                        Vars::ui().show_confirm("@editor.locales", "@editor.savechanges", Rc::new(move || Self::save(&s4)));
                    }
                    d3.hide();
                })
            };
            {
                let l = leave.clone();
                t.button_image("@back", Icon::left(), Rc::new(move || l())).size_wh(210.0, 64.0);
            }
            {
                let (s3, d3) = (s2.clone(), d2.clone());
                d2.dialog.close_on_back_then(Rc::new(move || {
                    if !s3.saved.get() {
                        let s4 = s3.clone();
                        Vars::ui().show_confirm("@editor.locales", "@editor.savechanges", Rc::new(move || Self::save(&s4)));
                    }
                    let _ = &d3;
                }));
            }

            {
                let s3 = s2.clone();
                let s4 = s2.clone();
                t.button_image(
                    "@editor.apply",
                    Icon::ok(),
                    Rc::new(move || {
                        Self::save(&s3);
                        *s3.last_saved.borrow_mut() = s3.locales.borrow().copy();
                        s3.saved.set(true);
                    }),
                )
                .size_wh(210.0, 64.0)
                .disabled_by(move |_| s4.saved.get());
            }

            {
                let s3 = s2.clone();
                t.button_image("@edit", Icon::edit(), Rc::new(move || Self::edit_dialog(&s3))).size_wh(210.0, 64.0);
            }
        })
        .grow_x();

        {
            let s2 = s.clone();
            dialog.dialog.resized(Rc::new(move || Self::build_main(&s2)));
        }

        dialog.buttons.button("?", Some(Rc::new(|| Vars::ui().show_info("@locales.info")))).size_wh(60.0, 64.0).uniform();

        {
            let (s2, d2) = (s.clone(), dialog.clone());
            dialog.shown(Rc::new(move || Self::setup(&d2, &s2)));
        }

        Rc::new(MapLocalesDialog { dialog, s })
    }

    /// `editor.tags.put("locales", JsonIO.write(locales)); state.mapLocales = locales;`
    fn save(s: &Rc<State>) {
        Vars::editor().tags.borrow_mut().put("locales".to_string(), s.locales.borrow().to_json());
        Vars::state().map_locales = s.locales.borrow().clone();
    }

    /// `show(MapLocales locales)`
    pub fn show(&self, locales: MapLocales) {
        *self.s.last_saved.borrow_mut() = locales.copy();
        *self.s.locales.borrow_mut() = locales;
        self.s.saved.set(true);
        self.dialog.show();
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        dialog.cont.clear();

        Self::build_tables(s);

        dialog.cont.add(s.langs.clone()).left();

        {
            let s2 = s.clone();
            dialog
                .cont
                .table_cons(move |t| {
                    // search/collapse all/filter
                    let s3 = s2.clone();
                    t.table_cons(move |a| {
                        {
                            let (s4, s5) = (s3.clone(), s3.clone());
                            a.button_icon_style(
                                Icon::downOpen(),
                                Styles::empty_togglei(),
                                Rc::new(move || {
                                    s4.collapsed.set(!s4.collapsed.get());
                                    Self::build_main(&s4);
                                }),
                            )
                            .update(move |b| {
                                b.replace_image(Image::new_drawable(Some(if s5.collapsed.get() { Icon::upOpen() } else { Icon::downOpen() })) as _);
                                b.set_checked(s5.collapsed.get());
                            })
                            .size(35.0);
                        }

                        {
                            let s4 = s3.clone();
                            a.button_icon_style(Icon::filter(), Styles::emptyi(), Rc::new(move || {
                                let s5 = s4.clone();
                                Self::filter_dialog(&s4, Rc::new(move || Self::build_main(&s5)));
                            }))
                            .pad_left(10.0)
                            .size(35.0);
                        }

                        let (s4, s5, s6) = (s3.clone(), s3.clone(), s3.clone());
                        let field = a
                            .field(
                                Some(""),
                                Some(Rc::new(move |v: String| {
                                    *s4.search_string.borrow_mut() = v;
                                    Self::build_main(&s4);
                                })),
                            )
                            .update(move |f| f.set_text(Some(&s5.search_string.borrow())))
                            .max_text_length(64)
                            .pad_left(10.0)
                            .width(250.0)
                            .update(move |f| f.set_message_text(Some(if s6.search_by_value.get() { "@locales.searchvalue" } else { "@locales.searchname" })))
                            .get();

                        let s4 = s3.clone();
                        a.button_icon_style(
                            Icon::cancel(),
                            Styles::emptyi(),
                            Rc::new(move || {
                                s4.search_string.borrow_mut().clear();
                                field.set_text(Some(""));
                                Self::build_main(&s4);
                            }),
                        )
                        .pad_left(10.0)
                        .size(35.0);
                    })
                    .row();

                    let s3 = s2.clone();
                    t.check_checked("@locales.applytoall", s2.applytoall.get(), Some(Rc::new(move |b| s3.applytoall.set(b)))).pad(10.0).row();

                    t.add(s2.main.clone()).center().grow().row();
                })
                .pad(10.0)
                .grow();
        }

        // property addition
        {
            let s2 = s.clone();
            dialog
                .cont
                .table_background_cons(Some(Tex::button()), move |t| {
                    let name = t.field(Some(&Core::bundle().get("locales.property.name")), Some(Rc::new(|_| {}))).max_text_length(64).fill_x().pad_top(10.0).get();
                    t.row();
                    let value = t.area(Some(&Core::bundle().get("locales.property.text")), Rc::new(|_| {})).max_text_length(1000).fill_x().height(140.0).get();
                    t.row();

                    let s3 = s2.clone();
                    t.button_image(
                        "@add",
                        Icon::add(),
                        Rc::new(move || {
                            let (n, v) = (name.get_text(), value.get_text());
                            if s3.applytoall.get() {
                                for locale in s3.locales.borrow_mut().map.values_mut() {
                                    locale.put(n.clone(), v.clone());
                                }
                            } else {
                                let sel = s3.selected_locale.borrow().clone();
                                if let Some(l) = s3.locales.borrow_mut().map.get_mut(&sel) {
                                    l.put(n.clone(), v.clone());
                                }
                            }

                            s3.saved.set(false);
                            Self::build_main(&s3);
                        }),
                    )
                    .pad_top(10.0)
                    .size_wh(CARD_WIDTH, 50.0)
                    .fill_x()
                    .row();
                })
                .right();
        }
    }

    /// `buildTables()`
    fn build_tables(s: &Rc<State>) {
        {
            let sel = s.selected_locale.borrow().clone();
            let mut l = s.locales.borrow_mut();
            if !l.map.contains_key(&sel) {
                l.map.put(sel, StringMap::new());
            }
        }

        Self::build_locales_table(s);
        Self::build_main(s);
    }

    /// `buildLocalesTable()`
    fn build_locales_table(s: &Rc<State>) {
        let langs = s.langs.clone();
        langs.clear();

        let s2 = s.clone();
        langs
            .pane_cons(move |p| {
                for name in Vars::locales() {
                    if s2.locales.borrow().map.contains_key(&name) {
                        let (s3, n3, s4, n4) = (s2.clone(), name.clone(), s2.clone(), name.clone());
                        p.button_style(
                            &display_name(&name),
                            Styles::flat_togglet(),
                            Some(Rc::new(move || {
                                if *s3.selected_locale.borrow() == n3 {
                                    return;
                                }
                                *s3.selected_locale.borrow_mut() = n3.clone();
                                Self::build_tables(&s3);
                            })),
                        )
                        .update(move |b| b.set_checked(*s4.selected_locale.borrow() == n4))
                        .width(200.0)
                        .min_height(50.0);

                        let (s3, n3) = (s2.clone(), name.clone());
                        p.button_icon_style(Icon::edit(), Styles::flati(), Rc::new(move || Self::locale_edit_dialog(&s3, &n3))).size(50.0);

                        let (s3, n3) = (s2.clone(), name.clone());
                        p.button_icon_style(
                            Icon::trash(),
                            Styles::flati(),
                            Rc::new(move || {
                                let (s4, n4) = (s3.clone(), n3.clone());
                                Vars::ui().show_confirm(
                                    "@confirm",
                                    "@locales.deletelocale",
                                    Rc::new(move || {
                                        s4.locales.borrow_mut().map.remove(&n4);

                                        let next = s4.locales.borrow().map.keys().next().cloned();
                                        *s4.selected_locale.borrow_mut() = next.unwrap_or_else(|| Core::settings().get_string("locale").unwrap_or_default());
                                        s4.saved.set(false);
                                        Self::build_tables(&s4);
                                    }),
                                );
                            }),
                        )
                        .size(50.0)
                        .row();
                    }
                }
            })
            .row();
        let s3 = s.clone();
        langs.button_image("@add", Icon::add(), Rc::new(move || Self::add_locale_dialog(&s3))).pad_top(10.0).width(250.0);
    }

    /// `buildMain()`
    fn build_main(s: &Rc<State>) {
        let main = s.main.clone();
        main.clear();

        let sel = s.selected_locale.borrow().clone();
        let props: StringMap = s.locales.borrow().map.get(&sel).cloned().unwrap_or_default();
        // `props` is a live reference in Java: edits go through `locales`, so cards re-read it through `with_props`

        main.image_empty().color(&Pal::gray).height(3.0).grow_x().expand_y().top().row();
        let (s2, main2) = (s.clone(), main.clone());
        main.pane_cons(move |p| {
            let cols = (((Core::graphics().get_width() as f32 / Scl::scl(1.0) - 410.0) / CARD_WIDTH) as i32 - 1).max(1);
            if props.size() == 0 {
                main2.add_str("@empty").center().row();
                return;
            }
            p.defaults().top();

            let col_tables: Vec<Rc<Table>> = (0..cols).map(|_| Table::create()).collect();
            let mut i = 0usize;

            // To sort properties in alphabetic order
            let mut keys: Vec<String> = props.keys().cloned().collect();
            keys.sort();

            for key in keys {
                let value = props.get(&key).cloned().unwrap_or_default();
                let comparison = if s2.search_by_value.get() { value.to_lowercase() } else { key.to_lowercase() };
                let search = s2.search_string.borrow().clone();
                if !search.is_empty() && !comparison.contains(&search.to_lowercase()) {
                    continue;
                }

                let status = Self::get_property_status(&s2, &key, Some(&value), &sel, false);
                if status == PropertyStatus::Correct && !s2.show_correct.get() {
                    continue;
                }
                if status == PropertyStatus::Missing && !s2.show_missing.get() {
                    continue;
                }
                if status == PropertyStatus::Same && !s2.show_same.get() {
                    continue;
                }

                let (s3, key3, value3) = (s2.clone(), key.clone(), value.clone());
                col_tables[i]
                    .table_background_cons(Some(Tex::whitePane()), move |t| Self::build_card(&s3, t, key3, value3))
                    .top()
                    .width(CARD_WIDTH)
                    .pad(5.0)
                    .row();

                i = (i + 1) % cols as usize;
            }

            if !col_tables[0].has_children() {
                main2.add_str("@empty").center().row();
            } else {
                p.add_all(col_tables.into_iter().map(|t| t as ElementRef).collect());
            }
        })
        .grow_x()
        .row();
        main.image_empty().color(&Pal::gray).height(3.0).grow_x().expand_y().bottom().row();
    }

    /// the card of one property in `buildMain()`
    fn build_card(s: &Rc<State>, t: &Rc<Table>, key: String, value: String) {
        let shown = Rc::new(Cell::new(!s.collapsed.get()));
        let prop_key = Rc::new(RefCell::new(key));
        let prop_value = Rc::new(RefCell::new(value));

        // collapse button
        {
            let (sh, sh2) = (shown.clone(), shown.clone());
            t.button_icon_style(Icon::downOpen(), Styles::empty_togglei(), Rc::new(move || sh.set(!sh.get())))
                .update(move |b| {
                    b.replace_image(Image::new_drawable(Some(if sh2.get() { Icon::upOpen() } else { Icon::downOpen() })) as _);
                    b.set_checked(sh2.get());
                })
                .size(35.0);
        }

        // property name field
        {
            let (s2, pk, pv, tw) = (s.clone(), prop_key.clone(), prop_value.clone(), Rc::downgrade(t));
            let filter: arc_core::scene::ui::text_field::TextFieldFilter = Rc::new(|_f: &TextField, c: u16| c != '=' as u16 && c != ':' as u16);
            t.field_filter(
                Some(&prop_key.borrow()),
                Some(filter),
                Some(Rc::new(move |v: String| {
                    let Some(t) = tw.upgrade() else { return };
                    let sel = s2.selected_locale.borrow().clone();
                    if s2.locales.borrow().map.get(&sel).is_some_and(|p| p.contains_key(&v)) {
                        t.set_color(&Color::value_of("f25555"));
                        return;
                    }

                    if s2.applytoall.get() {
                        for bundle in s2.locales.borrow_mut().map.values_mut() {
                            if !bundle.contains_key(&v) {
                                let Some(value) = bundle.get(&pk.borrow()).cloned() else { continue };

                                bundle.remove(&pk.borrow());
                                bundle.put(v.clone(), value);
                            }
                        }
                    } else if let Some(props) = s2.locales.borrow_mut().map.get_mut(&sel) {
                        if !props.contains_key(&v) {
                            props.remove(&pk.borrow());
                            props.put(v.clone(), pv.borrow().clone());
                        }
                    }

                    *pk.borrow_mut() = v.clone();
                    Self::update_card(&s2, &*t, &v, &pv.borrow());
                    s2.saved.set(false);
                })),
            )
            .max_text_length(64)
            .width(CARD_WIDTH - 125.0);
        }

        // remove button
        {
            let (s2, pk) = (s.clone(), prop_key.clone());
            t.button_icon_style(
                Icon::trash(),
                Styles::emptyi(),
                Rc::new(move || {
                    if s2.applytoall.get() {
                        for bundle in s2.locales.borrow_mut().map.values_mut() {
                            bundle.remove(&pk.borrow());
                        }
                    } else {
                        let sel = s2.selected_locale.borrow().clone();
                        if let Some(p) = s2.locales.borrow_mut().map.get_mut(&sel) {
                            p.remove(&pk.borrow());
                        }
                    }
                    s2.saved.set(false);
                    Self::build_main(&s2);
                }),
            )
            .size(35.0);
        }

        // more actions
        {
            let (s2, pk, pv, tw) = (s.clone(), prop_key.clone(), prop_value.clone(), Rc::downgrade(t));
            t.button_icon_style(
                Icon::edit(),
                Styles::emptyi(),
                Rc::new(move || {
                    if let Some(t) = tw.upgrade() {
                        Self::prop_edit_dialog(&s2, &t, &pk.borrow(), &pv.borrow());
                    }
                }),
            )
            .size(35.0)
            .row();
        }

        // property value area
        {
            let (s2, pk, pv, tw) = (s.clone(), prop_key.clone(), prop_value.clone(), Rc::downgrade(t));
            let sh = shown.clone();
            t.collapser_cons(
                move |c| {
                    let (s3, pk2, _pv2, tw2) = (s2.clone(), pk.clone(), pv.clone(), tw.clone());
                    let (s4, pk3, pv3) = (s2.clone(), pk.clone(), pv.clone());
                    c.area(
                        Some(&pv.borrow()),
                        Rc::new(move |v: String| {
                            let sel = s3.selected_locale.borrow().clone();
                            if let Some(p) = s3.locales.borrow_mut().map.get_mut(&sel) {
                                p.put(pk2.borrow().clone(), v.clone());
                            }
                            if let Some(t) = tw2.upgrade() {
                                Self::update_card(&s3, &*t, &pk2.borrow(), &v);
                            }
                            s3.saved.set(false);
                        }),
                    )
                    .max_text_length(1000)
                    .height(140.0)
                    .update(move |a| {
                        let sel = s4.selected_locale.borrow().clone();
                        let cur = s4.locales.borrow().map.get(&sel).and_then(|p| p.get(&pk3.borrow()).cloned());
                        if let Some(cur) = cur {
                            *pv3.borrow_mut() = cur.clone();
                            a.set_text(Some(&cur));
                        }
                    })
                    .grow_x();
                },
                Rc::new(move || sh.get()),
            )
            .colspan(4)
            .grow_x();
        }

        Self::update_card(s, &**t, &prop_key.borrow(), &prop_value.borrow());
    }

    /// `updateCard(Table table, String propKey, String propValue)`
    fn update_card(s: &Rc<State>, table: &dyn Element, prop_key: &str, prop_value: &str) {
        let sel = s.selected_locale.borrow().clone();
        Self::update_card_locale(s, table, prop_key, Some(prop_value), &sel, false);
    }

    /// `updateCard(Table table, String propKey, String propValue, String locale, boolean viewCard)`
    fn update_card_locale(s: &Rc<State>, table: &dyn Element, prop_key: &str, prop_value: Option<&str>, locale: &str, view_card: bool) {
        match Self::get_property_status(s, prop_key, prop_value, locale, view_card) {
            PropertyStatus::Missing => table.set_color(&Pal::accent),
            PropertyStatus::Same => table.set_color(&Pal::techBlue),
            PropertyStatus::Correct => table.set_color(&Pal::gray),
        }
    }

    /// Property statuses for main dialog and property view dialog are a bit different
    /// `getPropertyStatus(String propKey, String propValue, String locale, boolean forView)`
    fn get_property_status(s: &Rc<State>, prop_key: &str, prop_value: Option<&str>, locale: &str, for_view: bool) -> PropertyStatus {
        if for_view && prop_value.is_none() {
            return PropertyStatus::Missing;
        }

        let selected = s.selected_locale.borrow().clone();
        for (key, props) in s.locales.borrow().map.entries() {
            if !for_view && *key == selected {
                continue;
            }
            if for_view && key == locale {
                continue;
            }

            match props.get(&prop_key.to_string()) {
                None => {
                    if !for_view {
                        return PropertyStatus::Missing;
                    }
                }
                Some(v) => {
                    if Some(v.as_str()) == prop_value {
                        return PropertyStatus::Same;
                    }
                }
            }
        }

        PropertyStatus::Correct
    }

    /// `addLocaleDialog()`
    fn add_locale_dialog(s: &Rc<State>) {
        let dialog = BaseDialog::new("@add");

        let (s2, d2) = (s.clone(), dialog.clone());
        dialog.cont.pane_cons(move |t| {
            for name in Vars::locales() {
                if !s2.locales.borrow().map.contains_key(&name) {
                    let (s3, d3, n3, s4, n4) = (s2.clone(), d2.clone(), name.clone(), s2.clone(), name.clone());
                    t.button_style(
                        &display_name(&name),
                        Styles::flat_togglet(),
                        Some(Rc::new(move || {
                            if *s3.selected_locale.borrow() == n3 {
                                return;
                            }

                            s3.locales.borrow_mut().map.put(n3.clone(), StringMap::new());

                            *s3.selected_locale.borrow_mut() = n3.clone();
                            s3.saved.set(false);
                            Self::build_tables(&s3);
                            d3.hide();
                        })),
                    )
                    .update(move |b| b.set_checked(*s4.selected_locale.borrow() == n4))
                    .size_wh(400.0, 50.0)
                    .row();
                }
            }
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// `propEditDialog(Table card, String key, String value)`
    fn prop_edit_dialog(s: &Rc<State>, card: &Rc<Table>, key: &str, value: &str) {
        let dialog = BaseDialog::new("@edit");
        let (key, value) = (key.to_string(), value.to_string());

        let (s2, d2, card) = (s.clone(), dialog.clone(), card.clone());
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            let (s3, d3, card, key, value) = (s2.clone(), d2.clone(), card.clone(), key.clone(), value.clone());
            p.table_background_cons(Some(Tex::button()), move |t| {
                t.defaults().size_wh(450.0, 60.0).left();

                {
                    let (s4, d4, card, key, value) = (s3.clone(), d3.clone(), card.clone(), key.clone(), value.clone());
                    t.button_image_style(
                        "@locales.addtoother",
                        Icon::add(),
                        Styles::flatt(),
                        Rc::new(move || {
                            for bundle in s4.locales.borrow_mut().map.values_mut() {
                                if !bundle.contains_key(&key) {
                                    bundle.put(key.clone(), value.clone());
                                }
                            }

                            s4.saved.set(false);
                            Self::update_card(&s4, &*card, &key, &value);
                            d4.hide();
                        }),
                    )
                    .margin_left(12.0)
                    .row();
                }

                {
                    let (s4, d4, key) = (s3.clone(), d3.clone(), key.clone());
                    t.button_image_style(
                        "@locales.viewproperty",
                        Icon::zoom(),
                        Styles::flatt(),
                        Rc::new(move || {
                            Self::view_property_dialog(&s4, &key);
                            d4.hide();
                        }),
                    )
                    .margin_left(12.0)
                    .row();
                }

                {
                    let (s4, d4, key, value) = (s3.clone(), d3.clone(), key.clone(), value.clone());
                    t.button_image_style(
                        "@locales.addicon",
                        Icon::image(),
                        Styles::flatt(),
                        Rc::new(move || {
                            let (s5, key, value) = (s4.clone(), key.clone(), value.clone());
                            Self::add_icon_dialog(Rc::new(move |res: String| {
                                let sel = s5.selected_locale.borrow().clone();
                                if let Some(p) = s5.locales.borrow_mut().map.get_mut(&sel) {
                                    p.put(key.clone(), format!("{value}{res}"));
                                }
                                s5.saved.set(false);
                            }));
                            d4.hide();
                        }),
                    )
                    .margin_left(12.0)
                    .row();
                }

                {
                    let (s4, d4, key, s5, key5) = (s3.clone(), d3.clone(), key.clone(), s3.clone(), key.clone());
                    t.button_image_style(
                        "@locales.rollback",
                        Icon::undo(),
                        Styles::flatt(),
                        Rc::new(move || {
                            let sel = s4.selected_locale.borrow().clone();
                            let old = s4.last_saved.borrow().map.get(&sel).and_then(|m| m.get(&key).cloned());
                            if let (Some(old), Some(p)) = (old, s4.locales.borrow_mut().map.get_mut(&sel)) {
                                p.put(key.clone(), old);
                            }
                            Self::build_tables(&s4);
                            d4.hide();
                        }),
                    )
                    .disabled_by(move |_| {
                        let sel = s5.selected_locale.borrow().clone();
                        let ls = s5.last_saved.borrow();
                        let Some(saved_map) = ls.map.get(&sel) else { return true };
                        match saved_map.get(&key5) {
                            None => true,
                            Some(v) => s5.locales.borrow().map.get(&sel).and_then(|m| m.get(&key5)).is_some_and(|c| c == v),
                        }
                    })
                    .margin_left(12.0)
                    .row();
                }
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// `localeEditDialog(String locale)`
    fn locale_edit_dialog(s: &Rc<State>, locale: &str) {
        let dialog = BaseDialog::new("@edit");
        let locale = locale.to_string();

        let (s2, d2) = (s.clone(), dialog.clone());
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            let (s3, d3, locale) = (s2.clone(), d2.clone(), locale.clone());
            p.table_background_cons(Some(Tex::button()), move |t| {
                t.defaults().size_wh(350.0, 60.0).left();

                {
                    let (s4, d4, locale) = (s3.clone(), d3.clone(), locale.clone());
                    t.button_image_style(
                        "@copy.clipboard",
                        Icon::copy(),
                        Styles::flatt(),
                        Rc::new(move || {
                            Core::app().set_clipboard_text(&Self::write_locale(&s4, &locale));
                            Vars::ui().show_info_fade("@copied");
                            d4.hide();
                        }),
                    )
                    .margin_left(12.0)
                    .row();
                }
                {
                    let (s4, d4, locale) = (s3.clone(), d3.clone(), locale.clone());
                    t.button_image_style(
                        "@load.clipboard",
                        Icon::download(),
                        Styles::flatt(),
                        Rc::new(move || {
                            let text = Core::app().get_clipboard_text().unwrap_or_default();
                            s4.locales.borrow_mut().map.put(locale.clone(), Self::read_locale(&text));
                            Self::build_tables(&s4);
                            s4.saved.set(false);
                            d4.hide();
                        }),
                    )
                    .disabled(Core::app().get_clipboard_text().is_none())
                    .margin_left(12.0)
                    .row();
                }
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// `editDialog()`
    fn edit_dialog(s: &Rc<State>) {
        let dialog = BaseDialog::new("@edit");

        let (s2, d2) = (s.clone(), dialog.clone());
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            let (s3, d3) = (s2.clone(), d2.clone());
            p.table_background_cons(Some(Tex::button()), move |t| {
                t.defaults().size_wh(450.0, 60.0).left();

                {
                    let (s4, d4) = (s3.clone(), d3.clone());
                    t.button_image_style(
                        "@copy.clipboard",
                        Icon::copy(),
                        Styles::flatt(),
                        Rc::new(move || {
                            Core::app().set_clipboard_text(&Self::write_bundles(&s4));
                            Vars::ui().show_info_fade("@copied");
                            d4.hide();
                        }),
                    )
                    .margin_left(12.0)
                    .row();
                }
                {
                    let (s4, d4) = (s3.clone(), d3.clone());
                    t.button_image_style(
                        "@load.clipboard",
                        Icon::download(),
                        Styles::flatt(),
                        Rc::new(move || {
                            let text = Core::app().get_clipboard_text().unwrap_or_default();
                            *s4.locales.borrow_mut() = Self::read_bundles(&text);
                            Self::build_tables(&s4);
                            s4.saved.set(false);
                            d4.hide();
                        }),
                    )
                    .disabled(Core::app().get_clipboard_text().is_none())
                    .margin_left(12.0)
                    .row();
                }
                {
                    let (s4, d4, s5) = (s3.clone(), d3.clone(), s3.clone());
                    t.button_image_style(
                        "@locales.rollback",
                        Icon::undo(),
                        Styles::flatt(),
                        Rc::new(move || {
                            *s4.locales.borrow_mut() = s4.last_saved.borrow().copy();
                            s4.saved.set(true);
                            Self::build_tables(&s4);
                            d4.hide();
                        }),
                    )
                    .disabled_by(move |_| s5.saved.get())
                    .margin_left(12.0)
                    .row();
                }
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// `viewPropertyDialog(String key)`
    fn view_property_dialog(s: &Rc<State>, key: &str) {
        let dialog = BaseDialog::new(&Core::bundle().format("locales.viewing", &[arc_core::rt::message_format::FmtArg::from(key)]));
        let key = key.to_string();

        let (s2, key2) = (s.clone(), key.clone());
        dialog.cont.table_cons(move |t| {
            {
                let (s3, key3) = (s2.clone(), key2.clone());
                t.button_icon_style(Icon::filter(), Styles::emptyi(), Rc::new(move || {
                    let (s4, key4) = (s3.clone(), key3.clone());
                    Self::filter_dialog(&s3, Rc::new(move || Self::build_prop_view(&s4, &key4)));
                }))
                .size(35.0);
            }

            let (s3, key3, s4, s5) = (s2.clone(), key2.clone(), s2.clone(), s2.clone());
            let field = t
                .field(
                    Some(&s2.search_string.borrow()),
                    Some(Rc::new(move |v: String| {
                        *s3.search_string.borrow_mut() = v;
                        Self::build_prop_view(&s3, &key3);
                    })),
                )
                .update(move |f| f.set_text(Some(&s4.search_string.borrow())))
                .max_text_length(64)
                .pad_left(10.0)
                .width(250.0)
                .update(move |f| f.set_message_text(Some(if s5.search_by_value.get() { "@locales.searchvalue" } else { "@locales.searchlocale" })))
                .get();

            let (s3, key3) = (s2.clone(), key2.clone());
            t.button_icon_style(
                Icon::cancel(),
                Styles::emptyi(),
                Rc::new(move || {
                    s3.search_string.borrow_mut().clear();
                    field.set_text(Some(""));
                    Self::build_prop_view(&s3, &key3);
                }),
            )
            .pad_left(10.0)
            .size(35.0);
        })
        .row();

        Self::build_prop_view(s, &key);
        dialog.cont.add(s.prop_view.clone()).grow().center().row();

        dialog.add_close_button();
        dialog.dialog.close_on_back();
        {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || Self::build_main(&s2)));
        }

        dialog.show();
    }

    /// `buildPropView(String key)`
    fn build_prop_view(s: &Rc<State>, key: &str) {
        let pv = s.prop_view.clone();
        pv.clear();

        pv.image_empty().color(&Pal::gray).height(3.0).fill_x().top().row();
        let (s2, key, pv2) = (s.clone(), key.to_string(), pv.clone());
        pv.pane_cons(move |p| {
            let cols = (((Core::graphics().get_width() as f32 / Scl::scl(1.0) - 100.0) / CARD_WIDTH) as i32).max(1);
            p.defaults().top();

            let col_tables: Vec<Rc<Table>> = (0..cols).map(|_| Table::create()).collect();
            let mut i = 0usize;

            for name in Vars::locales() {
                if !s2.locales.borrow().map.contains_key(&name) {
                    continue;
                }

                let value = s2.locales.borrow().map.get(&name).and_then(|m| m.get(&key).cloned());
                let status = Self::get_property_status(&s2, &key, value.as_deref(), &name, true);
                if status == PropertyStatus::Correct && !s2.show_correct.get() {
                    continue;
                }
                if status == PropertyStatus::Missing && !s2.show_missing.get() {
                    continue;
                }
                if status == PropertyStatus::Same && !s2.show_same.get() {
                    continue;
                }

                if status != PropertyStatus::Missing {
                    let comparison = if s2.search_by_value.get() { value.clone().unwrap_or_default().to_lowercase() } else { display_name(&name).to_lowercase() };
                    let search = s2.search_string.borrow().clone();
                    if !search.is_empty() && !comparison.contains(&search.to_lowercase()) {
                        continue;
                    }
                }

                let (s3, key3, name3, s4, key4, name4) = (s2.clone(), key.clone(), name.clone(), s2.clone(), key.clone(), name.clone());
                col_tables[i]
                    .table_background_cons(Some(Tex::whitePane()), move |t| {
                        t.add_str(&display_name(&name3)).left().color(&Pal::accent).row();
                        t.image_empty().color(&Pal::accent).fill_x().row();

                        let make_area = {
                            let (s5, key5, name5) = (s3.clone(), key3.clone(), name3.clone());
                            move |t: &Rc<Table>| {
                                let cur = s5.locales.borrow().map.get(&name5).and_then(|m| m.get(&key5).cloned()).unwrap_or_default();
                                let (s6, key6, name6) = (s5.clone(), key5.clone(), name5.clone());
                                t.area(
                                    Some(&cur),
                                    Rc::new(move |v: String| {
                                        if let Some(m) = s6.locales.borrow_mut().map.get_mut(&name6) {
                                            m.put(key6.clone(), v);
                                        }
                                        s6.saved.set(false);
                                    }),
                                )
                                .max_text_length(1000)
                                .height(140.0)
                                .grow_x()
                                .row();
                            }
                        };

                        if status == PropertyStatus::Missing {
                            let (s5, key5, name5, tw) = (s3.clone(), key3.clone(), name3.clone(), Rc::downgrade(t));
                            let make = make_area.clone();
                            t.table_cons(move |b| {
                                b.button_image(
                                    "@add",
                                    Icon::add(),
                                    Rc::new(move || {
                                        if let Some(m) = s5.locales.borrow_mut().map.get_mut(&name5) {
                                            m.put(key5.clone(), "moai".to_string());
                                        }

                                        if let Some(t) = tw.upgrade() {
                                            {
                                                let mut cells = t.get_cells();
                                                if cells.size() > 2 {
                                                    cells.get(2).set_element(None);
                                                    cells.remove(2);
                                                }
                                            }
                                            make(&t);
                                        }
                                    }),
                                )
                                .size_wh(160.0, 50.0);
                            })
                            .height(140.0)
                            .grow_x()
                            .row();
                        } else {
                            make_area(t);
                        }
                    })
                    .update({
                        let sw = (s4, key4, name4);
                        move |t| {
                            let v = sw.0.locales.borrow().map.get(&sw.2).and_then(|m| m.get(&sw.1).cloned());
                            Self::update_card_locale(&sw.0, t, &sw.1, v.as_deref(), &sw.2, true);
                        }
                    })
                    .top()
                    .width(CARD_WIDTH)
                    .pad(5.0)
                    .row();

                i = (i + 1) % cols as usize;
            }

            if !col_tables[0].has_children() {
                pv2.add_str("@empty").center().row();
            } else {
                p.add_all(col_tables.into_iter().map(|t| t as ElementRef).collect());
            }
        })
        .grow()
        .row();
        pv.image_empty().color(&Pal::gray).height(3.0).fill_x().bottom().row();
    }

    /// `filterDialog(Runnable hidden)`
    fn filter_dialog(s: &Rc<State>, hidden: Rc<dyn Fn()>) {
        let dialog = BaseDialog::new("@locales.filter");

        let s2 = s.clone();
        dialog
            .cont
            .table_cons(move |t| {
                t.add_str("@search").row();
                let s3 = s2.clone();
                t.table_cons(move |b| {
                    let (s4, s5) = (s3.clone(), s3.clone());
                    b.button_style("@locales.byname", Styles::togglet(), Some(Rc::new(move || s4.search_by_value.set(false)))).size_wh(300.0, 50.0).checked_by(move |_| !s5.search_by_value.get());
                    let (s4, s5) = (s3.clone(), s3.clone());
                    b.button_style("@locales.byvalue", Styles::togglet(), Some(Rc::new(move || s4.search_by_value.set(true)))).pad_left(10.0).size_wh(300.0, 50.0).checked_by(move |_| s5.search_by_value.get());
                })
                .pad_top(5.0);
            })
            .row();

        let flags: [(&str, Rc<Cell<bool>>, Color); 3] = [
            ("@locales.showcorrect", Rc::new(Cell::new(false)), Pal::gray),
            ("@locales.showmissing", Rc::new(Cell::new(false)), Pal::accent),
            ("@locales.showsame", Rc::new(Cell::new(false)), Pal::techBlue),
        ];
        let _ = flags;
        let getters: [(&str, Rc<dyn Fn() -> bool>, Rc<dyn Fn()>, Color); 3] = {
            let (a1, a2, b1, b2, c1, c2) = (s.clone(), s.clone(), s.clone(), s.clone(), s.clone(), s.clone());
            [
                ("@locales.showcorrect", Rc::new(move || a1.show_correct.get()), Rc::new(move || a2.show_correct.set(!a2.show_correct.get())), Pal::gray),
                ("@locales.showmissing", Rc::new(move || b1.show_missing.get()), Rc::new(move || b2.show_missing.set(!b2.show_missing.get())), Pal::accent),
                ("@locales.showsame", Rc::new(move || c1.show_same.get()), Rc::new(move || c2.show_same.set(!c2.show_same.get())), Pal::techBlue),
            ]
        };
        for (i, (name, get, toggle, color)) in getters.into_iter().enumerate() {
            let get2 = get.clone();
            dialog
                .cont
                .button_image_style(name, Icon::ok(), filter_style(), Rc::new(move || toggle()))
                .update(move |b: &arc_core::scene::ui::text_button::TextButton| {
                    {
                        let children = b.get_children();
                        if let Some(i) = children.get(1).and_then(|c| c.find_class::<Image>()) {
                            i.set_drawable(Some(if get2() { Icon::ok() } else { Icon::cancel() }));
                        }
                    }
                    b.set_checked(get2());
                })
                .size_wh(450.0, 100.0)
                .color(&color)
                .pad_top(65.0);
            if i < 2 {
                dialog.cont.row();
            }
        }

        {
            let (h, d) = (hidden.clone(), dialog.clone());
            dialog
                .buttons
                .button_image(
                    "@back",
                    Icon::left(),
                    Rc::new(move || {
                        h();
                        d.hide();
                    }),
                )
                .size_wh(210.0, 64.0);
        }
        dialog.dialog.close_on_back_then(hidden);

        dialog.show();
    }

    /// `addIconDialog(Cons<String> cons)`
    fn add_icon_dialog(cons: Rc<dyn Fn(String)>) {
        let dialog = BaseDialog::new("@locales.addicon");

        let icons = Table::create();
        let (i2, d2, c2) = (icons.clone(), dialog.clone(), cons.clone());
        let search = arc_core::scene::utils::elem::Elem::new_field(
            Some(""),
            Some(Rc::new(move |v: String| Self::icons_table(&i2, &v.replace(' ', "").to_lowercase(), &d2, &c2))),
        );
        search.set_message_text(Some("@search"));

        let (s2, i3, d3, c3) = (search.clone(), icons.clone(), dialog.clone(), cons.clone());
        dialog
            .cont
            .table_cons(move |t| {
                t.add(s2.clone()).max_text_length(64).pad_left(10.0).width(250.0);

                let (s4, i4, d4, c4) = (s2.clone(), i3.clone(), d3.clone(), c3.clone());
                t.button_icon_style(
                    Icon::cancel(),
                    Styles::emptyi(),
                    Rc::new(move || {
                        s4.set_text(Some(""));
                        Self::icons_table(&i4, "", &d4, &c4);
                    }),
                )
                .pad_left(10.0)
                .size(35.0);
            })
            .row();

        dialog.cont.pane(icons.clone()).scroll_x(false);
        {
            let (s2, i3, d3, c3) = (search, icons, dialog.clone(), cons);
            dialog.dialog.resized_invoke(true, Rc::new(move || Self::icons_table(&i3, &s2.get_text().replace(' ', "").to_lowercase(), &d3, &c3)));
        }

        dialog.add_close_button();
        dialog.dialog.close_on_back();
        dialog.dialog.set_fill_parent(true);
        dialog.show();
    }

    /// `iconsTable(Table table, String search, Dialog dialog, Cons<String> cons)`
    fn icons_table(table: &Rc<Table>, search: &str, dialog: &Rc<BaseDialog>, cons: &Rc<dyn Fn(String)>) {
        table.clear();

        table.margin_right(19.0).margin_left(12.0);
        table.defaults().size(48.0);

        let cols = (Core::graphics().get_width() as f32 / Scl::scl(52.0)).min(20.0) as i32;
        let cols = cols.max(1);

        let mut i = 0;

        let mut codes: Vec<(String, i32)> = Iconc::codes().iter().map(|(k, v)| (k.clone(), v)).collect();
        codes.retain(|(name, _)| name.to_lowercase().contains(search));

        if !codes.is_empty() {
            table.image_empty().colspan(cols).grow_x().width(-1.0).height(3.0).color(&Pal::accent).row();
        }

        for (name, code) in codes {
            let res = char::from_u32(code as u32).map(|c| c.to_string()).unwrap_or_default();

            let (c2, d2) = (cons.clone(), dialog.clone());
            let icon = Icon::icons().get(&name).cloned();
            if let Some(icon) = icon {
                table
                    .button_icon_style_size(
                        Some(icon),
                        Styles::flati(),
                        Vars::iconMed,
                        Rc::new(move || {
                            c2(res.clone());
                            d2.hide();
                        }),
                    )
                    .tooltip(&name);
            }

            i += 1;
            if i % cols == 0 {
                table.row();
            }
        }

        for ctype in CONTENT_ICONS {
            let all: Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT> = Vars::content()
                .get_by(ctype)
                .iter()
                .filter_map(|c| c.as_unlockable())
                .filter(|u| u.localized_name.borrow().replace(' ', "").to_lowercase().contains(search) && u.ui_icon.borrow().as_ref().is_some_and(|r| r.found()))
                .collect();

            table.row();
            if !all.is_empty() {
                table.image_empty().colspan(cols).grow_x().width(-1.0).height(3.0).color(&Pal::accent).row();
            }

            i = 0;
            for u in all {
                let (c2, d2) = (cons.clone(), dialog.clone());
                let region = u.ui_icon.borrow().clone().unwrap_or_default();
                table
                    .button_icon_style_size(
                        Some(Rc::new(TextureRegionDrawable::new_region(&region))),
                        Styles::flati(),
                        Vars::iconMed,
                        Rc::new(move || {
                            c2(u.emoji());
                            d2.hide();
                        }),
                    )
                    .tooltip(&u.localized_name.borrow());

                i += 1;
                if i % cols == 0 {
                    table.row();
                }
            }
        }

        let teams: Vec<&'static Team> = Team::base_teams().iter().flatten().copied().filter(|u| u.localized().to_lowercase().contains(search) && Core::atlas().has(&format!("team-{}", u.name.borrow()))).collect();

        table.row();
        if !teams.is_empty() {
            table.image_empty().colspan(cols).grow_x().width(-1.0).height(3.0).color(&Pal::accent).row();
        }

        for team in teams {
            let region = Core::atlas().find(&format!("team-{}", team.name.borrow()));

            let (c2, d2) = (cons.clone(), dialog.clone());
            table
                .button_icon_style_size(
                    Some(Rc::new(TextureRegionDrawable::new_region(&region))),
                    Styles::flati(),
                    Vars::iconMed,
                    Rc::new(move || {
                        c2(team.emoji.borrow().clone());
                        d2.hide();
                    }),
                )
                .tooltip(&team.localized());

            i += 1;
            if i % cols == 0 {
                table.row();
            }
        }
    }

    /// `writeBundles()`
    fn write_bundles(s: &Rc<State>) -> String {
        let mut data = String::new();

        let keys: Vec<String> = s.locales.borrow().map.keys().cloned().collect();
        for locale in keys {
            data.push_str(&locale);
            data.push_str(":\n");
            data.push_str(&Self::write_locale(s, &locale));
        }

        data
    }

    /// `writeLocale(String key)`
    fn write_locale(s: &Rc<State>, key: &str) -> String {
        let mut data = String::new();

        let locales = s.locales.borrow();
        let Some(map) = locales.map.get(&key.to_string()) else { return String::new() };

        for (k, v) in map.entries() {
            // Convert \n in plain text to \\n, then convert newlines to \n
            data.push_str(k);
            data.push_str(" = ");
            data.push_str(&v.replace("\\n", "\\\\n").replace('\n', "\\n"));
            data.push('\n');
        }

        data
    }

    /// `readBundles(String data)`
    fn read_bundles(data: &str) -> MapLocales {
        let mut bundles = MapLocales::new();

        let mut current_locale = String::new();

        for line in Self::split_lines(data) {
            if line.ends_with(':') && !line.contains('=') {
                current_locale = line[..line.len() - 1].to_string();
                bundles.map.put(current_locale.clone(), StringMap::new());
            } else if let Some(sep) = line.find(" = ") {
                if !current_locale.is_empty() {
                    // Convert \n in file to newlines in text, then revert newlines with escape characters
                    if let Some(m) = bundles.map.get_mut(&current_locale) {
                        m.put(line[..sep].to_string(), line[sep + 3..].replace("\\n", "\n").replace("\\\n", "\\n"));
                    }
                }
            }
        }

        bundles
    }

    /// `readLocale(String data)`
    fn read_locale(data: &str) -> StringMap {
        let mut map = StringMap::new();

        for line in Self::split_lines(data) {
            if let Some(sep) = line.find(" = ") {
                // Convert \n in file to newlines in text, then revert newlines with escape characters
                map.put(line[..sep].to_string(), line[sep + 3..].replace("\\n", "\n").replace("\\\n", "\\n"));
            }
        }

        map
    }

    /// `data.split("\\r?\\n|\\r")` (Java drops trailing empty strings)
    fn split_lines(data: &str) -> Vec<String> {
        let mut out: Vec<String> = data.replace("\r\n", "\n").replace('\r', "\n").split('\n').map(|s| s.to_string()).collect();
        while out.last().is_some_and(|l| l.is_empty()) {
            out.pop();
        }
        out
    }
}

#[allow(dead_code)]
fn _unused(_: &Button, _: &str) -> bool {
    Strings::can_parse_int("0")
}
