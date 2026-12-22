// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/MapListDialog.java

//! Port notes: `MapListDialog` is abstract (`showMap`); the subclass is composition: [`MapListDialog::new`] takes the `showMap` callback.
//! `MapViewSettings` is a `#[derive(Reflect)]` struct persisted as JSON under `editormapviewsettings` (shared with the editor's map dialog).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::rt::reflect::{Class, ClassOf, FromValue, HasClass, ToValue, Value};
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::click_listener::ClickListener;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_button::TextButton;
use arc_core::scene::ui::text_field::TextField;
use arc_core::struct_::seq::Seq;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;
use mindustry_attrs::Reflect;

use crate::content::planets::Planets;
use crate::game::gamemode::Gamemode;
use crate::game::rules::Rules;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::maps::map::Map;
use crate::ui::border_image::BorderImage;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `MapListDialog.MapPriority`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MapPriority {
    name,
    custom,
    builtin,
    recent,
}

impl MapPriority {
    pub const all: [MapPriority; 4] = [MapPriority::name, MapPriority::custom, MapPriority::builtin, MapPriority::recent];
    const NAMES: &'static [&'static str] = &["name", "custom", "builtin", "recent"];

    pub fn name_(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// `comparator`
    pub fn compare(self, a: &Map, b: &Map) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        // `Structs.comparingLong(m -> -m.file.lastModified())`
        let by_modified = || (-b.file.last_modified()).cmp(&-a.file.last_modified()).reverse().then(Ordering::Equal);
        let _ = by_modified;
        let modified = |m: &Map| -m.file.last_modified();
        match self {
            MapPriority::name => a.name().cmp(&b.name()),
            // `comparingBool(m -> !m.custom)`: custom maps first
            MapPriority::custom => (!a.custom).cmp(&!b.custom).then(modified(a).cmp(&modified(b))),
            MapPriority::builtin => a.custom.cmp(&b.custom).then(modified(a).cmp(&modified(b))),
            MapPriority::recent => modified(a).cmp(&modified(b)).then(a.name().cmp(&b.name())),
        }
    }
}

pub static MAP_PRIORITY_CLASS: Class = Class::enumeration("mindustry.ui.dialogs.MapListDialog$MapPriority", MapPriority::NAMES);

impl ClassOf for MapPriority {
    const CLASS: &'static Class = &MAP_PRIORITY_CLASS;
}

impl ToValue for MapPriority {
    fn to_value(&self) -> Value {
        Value::Enum(&MAP_PRIORITY_CLASS, *self as i32)
    }
}

impl FromValue for MapPriority {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Enum(_, o) => Self::all[*o as usize],
            _ => panic!("IllegalArgumentException: expected MapPriority"),
        }
    }
}

/// `MapListDialog.MapViewSettings`
#[derive(Clone, Reflect)]
#[java(class = "mindustry.ui.dialogs.MapListDialog$MapViewSettings")]
pub struct MapViewSettings {
    pub show_built_in: bool,
    pub show_custom: bool,
    pub show_modded: bool,
    pub search_author: bool,
    pub search_description: bool,
    pub search_modname: bool,
    pub priority: MapPriority,
    pub planets: Seq<String>,
}

impl Default for MapViewSettings {
    fn default() -> Self {
        MapViewSettings { show_built_in: true, show_custom: true, show_modded: true, search_author: false, search_description: false, search_modname: false, priority: MapPriority::recent, planets: Seq::new() }
    }
}

impl MapViewSettings {
    /// `save()`
    pub fn save(&self) {
        Core::settings().put_json("editormapviewsettings", &self.to_value());
    }

    /// `Core.settings.getJson("editormapviewsettings", MapViewSettings.class, MapViewSettings::new)`
    pub fn load() -> MapViewSettings {
        MapViewSettings::from_value(&Core::settings().get_json("editormapviewsettings", Some(<MapViewSettings as HasClass>::class()), || MapViewSettings::default().to_value()))
    }
}

thread_local! {
    /// `private static MapViewSettings settings` (shared across map dialogs)
    static SETTINGS: RefCell<Option<MapViewSettings>> = const { RefCell::new(None) };
}

fn with_settings<R>(f: impl FnOnce(&mut MapViewSettings) -> R) -> R {
    SETTINGS.with(|s| {
        let mut s = s.borrow_mut();
        f(s.get_or_insert_with(MapViewSettings::load))
    })
}

struct State {
    active_dialog: RefCell<Option<Rc<BaseDialog>>>,
    search_string: RefCell<Option<String>>,
    modes: RefCell<Vec<Gamemode>>,
    available_planets: RefCell<Vec<String>>,
    map_table: Rc<Table>,
    search_field: RefCell<Option<Rc<TextField>>>,
    rules_cache: RefCell<Vec<(Rc<Map>, Rules)>>,
    display_type: bool,
    show_map: Rc<dyn Fn(Rc<Map>)>,
    build_buttons: RefCell<Option<Rc<dyn Fn(&Rc<Table>)>>>,
    _unused: Cell<()>,
}

/// `MapListDialog`
pub struct MapListDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl MapListDialog {
    /// `new MapListDialog(String title, boolean displayType)` with the abstract `showMap`
    pub fn new(title: &str, display_type: bool, show_map: Rc<dyn Fn(Rc<Map>)>) -> MapListDialog {
        let dialog = BaseDialog::new(title);
        let s = Rc::new(State {
            active_dialog: RefCell::new(None),
            search_string: RefCell::new(None),
            modes: RefCell::new(Vec::new()),
            available_planets: RefCell::new(Vec::new()),
            map_table: Table::create(),
            search_field: RefCell::new(None),
            rules_cache: RefCell::new(Vec::new()),
            display_type,
            show_map,
            build_buttons: RefCell::new(None),
            _unused: Cell::new(()),
        });

        dialog.buttons.remove();

        dialog.add_close_listener();

        {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || s2.rules_cache.borrow_mut().clear()));
        }
        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::setup(&d, &s2);
                }
            }));
        }
        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    let active = s2.active_dialog.borrow().clone();
                    if let Some(a) = active {
                        a.hide();
                    }
                    if let Some(d) = dw.upgrade() {
                        Self::setup(&d, &s2);
                    }
                }),
            );
        }

        MapListDialog { dialog, s }
    }

    /// `buildButtons()` (overridden by the editor's map dialog)
    pub fn set_build_buttons(&self, f: Rc<dyn Fn(&Rc<Table>)>) {
        *self.s.build_buttons.borrow_mut() = Some(f);
    }

    /// `setup()`
    pub fn refresh(&self) {
        Self::setup(&self.dialog, &self.s);
    }

    /// `activeDialog = dialog`
    pub fn set_active_dialog(&self, d: Option<Rc<BaseDialog>>) {
        *self.s.active_dialog.borrow_mut() = d;
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();

        if Core::app().is_desktop() {
            let f = self.s.search_field.borrow().clone();
            if let Some(f) = f {
                Core::scene().set_keyboard_focus(Some(f));
            }
        }
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.dialog.is_shown()
    }

    /// `hide()`
    pub fn hide(&self) {
        self.dialog.hide();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        *s.available_planets.borrow_mut() = Vars::content().planets().into_iter().filter(|p| p.accessible.get()).map(|p| p.name.clone()).collect();
        s.available_planets.borrow_mut().push(Planets::sun().name.clone());

        dialog.make_button_overlay();

        dialog.buttons.clear_children();

        *s.search_string.borrow_mut() = None;

        let dw = Rc::downgrade(dialog);
        let back: Rc<dyn Fn()> = Rc::new(move || {
            if let Some(d) = dw.upgrade() {
                d.hide();
            }
        });
        if Core::graphics().is_portrait() && s.display_type {
            let b = back.clone();
            dialog.buttons.button_image("@back", Icon::left(), b).size_wh(210.0 * 2.0, 64.0).colspan(2);
            dialog.buttons.row();
        } else {
            dialog.buttons.button_image("@back", Icon::left(), back).size_wh(210.0, 64.0);
        }

        let build = s.build_buttons.borrow().clone();
        if let Some(b) = build {
            b(&dialog.buttons);
        }

        dialog.cont.clear();

        Self::rebuild_maps(s);

        let pane = ScrollPane::new(Some(s.map_table.clone()));
        pane.set_fade_scroll_bars(false);
        pane.set_scrolling_disabled_x(true);

        let search = Table::create();
        search.image(Some(Icon::zoom()));
        let s2 = s.clone();
        let field = search
            .field(
                Some(""),
                Some(Rc::new(move |t: String| {
                    *s2.search_string.borrow_mut() = if !t.is_empty() { Some(t.to_lowercase()) } else { None };
                    Self::rebuild_maps(&s2);
                })),
            )
            .max_text_length(50)
            .grow_x()
            .get();
        field.set_message_text(Some("@editor.search"));
        *s.search_field.borrow_mut() = Some(field);
        let (s2, dw) = (s.clone(), Rc::downgrade(dialog));
        search
            .button_icon_style(
                Icon::filter(),
                Styles::emptyi(),
                Rc::new(move || {
                    if dw.upgrade().is_some() {
                        Self::show_map_filters(&s2);
                    }
                }),
            )
            .tooltip("@editor.filters");

        dialog.cont.add(search).grow_x();
        dialog.cont.row();
        dialog.cont.add(pane).pad_left(28.0).uniform_x().grow().pad_bottom(64.0);
    }

    /// `rebuildMaps()`
    fn rebuild_maps(s: &Rc<State>) {
        let map_table = s.map_table.clone();
        map_table.clear();

        map_table.margin_right(12.0);

        let maxwidth = ((Core::graphics().get_width() as f32 / Scl::scl(230.0)) as i32).max(1);
        let mapsize = 200.0;
        let mut no_maps_shown = true;

        let mut i = 0;

        let (settings, active_planet_filters) = with_settings(|st| {
            let avail = s.available_planets.borrow();
            let active: Vec<String> = st.planets.iter().filter(|p| avail.contains(*p)).cloned().collect();
            (st.clone(), active)
        });

        let mut map_list: Vec<Rc<Map>> = Vec::new();

        if settings.show_custom {
            map_list.extend(Vars::maps().custom_maps());
        }
        if settings.show_built_in {
            map_list.extend(Vars::maps().default_maps());
        }
        if settings.show_modded {
            map_list.extend(Vars::maps().modded_maps());
        }

        // `mapList.distinct()`
        let mut unique: Vec<Rc<Map>> = Vec::new();
        for m in map_list {
            if !unique.iter().any(|u| Rc::ptr_eq(u, &m)) {
                unique.push(m);
            }
        }
        let mut map_list = unique;
        map_list.sort_by(|a, b| settings.priority.compare(a, b));

        for map in map_list {
            let mut invalid = false;
            for mode in s.modes.borrow().iter() {
                invalid |= !mode.valid(&map);
            }

            // Only filter through active planets.
            if !active_planet_filters.is_empty() {
                let planet_name = {
                    let mut cache = s.rules_cache.borrow_mut();
                    let idx = cache.iter().position(|(m, _)| Rc::ptr_eq(m, &map));
                    let idx = match idx {
                        Some(i) => i,
                        None => {
                            cache.push((map.clone(), map.rules()));
                            cache.len() - 1
                        }
                    };
                    cache[idx].1.planet.map(|p| p.name.clone()).unwrap_or_default()
                };
                if !active_planet_filters.contains(&planet_name) {
                    continue;
                }
            }

            let search = s.search_string.borrow().clone();
            if invalid
                || search.as_ref().is_some_and(|q| {
                    !map.plain_name().to_lowercase().contains(q.as_str())
                        && (!settings.search_author || !map.plain_author().to_lowercase().contains(q.as_str()))
                        && (!settings.search_description || !map.plain_description().to_lowercase().contains(q.as_str()))
                        && (!settings.search_modname || !map.mod_.borrow().as_ref().map_or(String::new(), |m| arc_core::util::strings::Strings::strip_colors(&m.meta.display_name.clone().unwrap_or_default())).to_lowercase().contains(q.as_str()))
                })
            {
                continue;
            }

            no_maps_shown = false;

            if i % maxwidth == 0 {
                map_table.row();
            }

            let (s2, m2) = (s.clone(), map.clone());
            let button = map_table
                .button_style("", Styles::grayt(), Some(Rc::new(move || (s2.show_map)(m2.clone()))))
                .width(mapsize)
                .bottom()
                .pad(8.0)
                .get();
            button.clear_children();
            button.margin(9.0);
            button.bottom();

            // TODO hide in editor?
            let m2 = map.clone();
            button
                .table_cons(move |t| {
                    t.left();
                    for mode in Gamemode::all.iter().copied() {
                        let icon = Vars::ui().get_icon(&format!("mode{}Small", Strings::capitalize(mode.name())));
                        let found = icon.as_texture_region_drawable().and_then(|d| d.get_region()).is_some_and(|r| Core::atlas().is_found(&r));
                        if mode.valid(&m2) && found {
                            t.image(Some(icon)).size(16.0).pad(4.0);
                        }
                    }
                    if t.get_children().is_empty() {
                        t.add_empty().size(16.0).pad(4.0);
                    }
                })
                .left()
                .row();

            button.add_str(&map.name()).width(mapsize - 18.0).center().get().set_ellipsis(true);
            button.row();
            button.image_empty().grow_x().pad(4.0).color(&Pal::gray);
            button.row();
            let img = Image::new_texture(&map.safe_texture());
            img.set_scaling(Scaling::fit);
            let border = BorderImage::new_texture(&map.safe_texture());
            border.set_scaling(Scaling::fit);
            button.stack(vec![img as _, border as _]).size(mapsize - 20.0);

            if s.display_type {
                button.row();
                let text = if map.custom {
                    "@custom".to_string()
                } else if map.workshop.get() {
                    "@workshop".to_string()
                } else if let Some(m) = map.mod_.borrow().clone() {
                    format!("[lightgray]{}", m.meta.display_name.clone().unwrap_or_default())
                } else {
                    "@builtin".to_string()
                };
                button.add_str(&text).color(&Color::gray).pad_top(3.0);
            }

            i += 1;
        }

        if no_maps_shown {
            map_table.add_str("@maps.none");
        }
    }

    /// `showMapFilters()`
    fn show_map_filters(s: &Rc<State>) {
        let active = BaseDialog::new("@editor.filters");
        *s.active_dialog.borrow_mut() = Some(active.clone());
        active.add_close_button();
        active.hidden(Rc::new(|| with_settings(|st| st.save())));
        let s2 = s.clone();
        active.cont.table_cons(move |menu| {
            let s3 = s2.clone();
            menu.table_cons(move |tab| {
                // Gamemodes
                let s4 = s3.clone();
                tab.table_cons(move |t| {
                    t.add_str("@editor.filters.mode").pad_bottom(6.0).row();
                    let s5 = s4.clone();
                    t.table_background_cons(Some(Tex::button()), move |left| {
                        for mode in Gamemode::all.iter().copied() {
                            let icon = Vars::ui().get_icon(&format!("mode{}", Strings::capitalize(mode.name())));
                            let found = icon.as_texture_region_drawable().and_then(|d| d.get_region()).is_some_and(|r| Core::atlas().is_found(&r));
                            if found {
                                let (s6, s7) = (s5.clone(), s5.clone());
                                left.button_icon_style(
                                    icon,
                                    Styles::empty_togglei(),
                                    Rc::new(move || {
                                        {
                                            let mut m = s6.modes.borrow_mut();
                                            if let Some(i) = m.iter().position(|x| *x == mode) {
                                                m.remove(i);
                                            } else {
                                                m.push(mode);
                                            }
                                        }
                                        Self::rebuild_maps(&s6);
                                    }),
                                )
                                .left()
                                .size(60.0)
                                .checked(s5.modes.borrow().contains(&mode))
                                .checked_by(move |_| s7.modes.borrow().contains(&mode))
                                .tooltip(&format!("@mode.{}.name", mode.name()));
                            }
                        }
                    });
                })
                .expand_x()
                .pad(5.0);
                // Priorities
                let s4 = s3.clone();
                tab.table_cons(move |t| {
                    t.add_str("@editor.filters.priorities").pad_bottom(6.0).row();
                    let s5 = s4.clone();
                    t.table_background_cons(Some(Tex::button()), move |right| {
                        let icons = [Icon::fileText(), Icon::players(), Icon::hammer(), Icon::play()];

                        for (i, prio) in MapPriority::all.iter().copied().enumerate() {
                            let s6 = s5.clone();
                            right
                                .button_icon_style(
                                    icons[i].clone(),
                                    Styles::empty_togglei(),
                                    Rc::new(move || {
                                        with_settings(|st| st.priority = prio);
                                        Self::rebuild_maps(&s6);
                                    }),
                                )
                                .size(60.0)
                                .checked_by(move |_| with_settings(|st| st.priority == prio))
                                .tooltip_mobile(&format!("@editor.filters.prioritize.{}", prio.name_()), true);
                        }
                    });
                })
                .expand_x()
                .pad(5.0);
                // Planet selection dialog similar to the tech tree selection menu
                let s4 = s3.clone();
                tab.table_cons(move |t| {
                    t.add_str("").pad_bottom(6.0).row();
                    let s5 = s4.clone();
                    t.table_background_cons(Some(Tex::button()), move |but| {
                        let s6 = s5.clone();
                        let s7 = s5.clone();
                        let p_button = but
                            .button_icon_style(
                                Icon::planet(),
                                Styles::empty_togglei(),
                                Rc::new(move || Self::planet_select_dialog(&s6)),
                            )
                            .size(60.0)
                            .tooltip("@editor.filters.planetselect")
                            .checked_by(move |_| {
                                let avail = s7.available_planets.borrow();
                                with_settings(|st| st.planets.iter().any(|p| avail.contains(p)))
                            })
                            .get();
                        let s6 = s5.clone();
                        p_button.add_listener(Rc::new(RightClick {
                            click: ClickListener::new_button(Some(KeyCode::mouseRight)),
                            run: Box::new(move || {
                                if Vars::mobile() {
                                    return;
                                }
                                Self::clear_planet_filters(&s6);
                            }),
                        }));
                        // `ElementGestureListener.longPress`: clears the planet filters on mobile
                        let s6 = s5.clone();
                        p_button.add_listener(LongPress::new(Box::new(move || {
                            if !Vars::mobile() {
                                return false;
                            }
                            Self::clear_planet_filters(&s6);
                            true
                        })));
                    });
                })
                .expand_x()
                .pad(5.0);
            })
            .pad_bottom(10.0);
            menu.row();

            let s3 = s2.clone();
            menu.add_str("@editor.filters.type").width(120.0).left().row();
            menu.table_background_cons(Some(Tex::button()), move |t| {
                macro_rules! toggle {
                    ($label:expr, $field:ident) => {{
                        let s4 = s3.clone();
                        t.button_style(
                            $label,
                            Styles::flat_togglet(),
                            Some(Rc::new(move || {
                                with_settings(|st| st.$field = !st.$field);
                                Self::rebuild_maps(&s4);
                            })),
                        )
                        .size_wh(150.0, 60.0)
                        .checked(with_settings(|st| st.$field));
                    }};
                }
                toggle!("@custom", show_custom);
                toggle!("@builtin", show_built_in);
                toggle!("@modded", show_modded);
            })
            .pad_bottom(10.0);
            menu.row();
            menu.add_str("@editor.filters.search").width(120.0).left().row();
            let s3 = s2.clone();
            menu.table_background_cons(Some(Tex::button()), move |t| {
                macro_rules! toggle {
                    ($label:expr, $field:ident) => {{
                        let s4 = s3.clone();
                        t.button_style(
                            $label,
                            Styles::flat_togglet(),
                            Some(Rc::new(move || {
                                with_settings(|st| st.$field = !st.$field);
                                Self::rebuild_maps(&s4);
                            })),
                        )
                        .size_wh(150.0, 60.0)
                        .checked(with_settings(|st| st.$field));
                    }};
                }
                toggle!("@editor.filters.author", search_author);
                toggle!("@editor.filters.description", search_description);
                toggle!("@editor.filters.modname", search_modname);
            });
        });

        active.show();
    }

    /// `settings.planets.removeAll(p -> availablePlanets.contains(p)); rebuildMaps();`
    fn clear_planet_filters(s: &Rc<State>) {
        let avail = s.available_planets.borrow().clone();
        with_settings(|st| {
            st.planets.remove_all_by(|p| avail.contains(p));
        });
        Self::rebuild_maps(s);
    }

    /// The "planet select" dialog of the filters (an anonymous `BaseDialog` in Java).
    fn planet_select_dialog(s: &Rc<State>) {
        let d = BaseDialog::new("@editor.filters.planetselect");
        let s2 = s.clone();
        d.cont.pane_cons(move |t| {
            let s3 = s2.clone();
            t.table_background_cons(Some(Tex::button()), move |inn| {
                inn.defaults().width(300.0).height(60.0);

                let toggle = |name: String, s: Rc<State>| {
                    with_settings(|st| {
                        if st.planets.contains(&name) {
                            st.planets.remove_value(&name);
                        } else {
                            st.planets.add(name);
                        }
                    });
                    Self::rebuild_maps(&s);
                };

                let sun = Planets::sun().name.clone();
                let (s4, sun2, sun3) = (s3.clone(), sun.clone(), sun.clone());
                inn.button_image_style_size(
                    "@rules.anyenv",
                    Icon::planet(),
                    Styles::flat_togglet(),
                    Vars::iconMed,
                    Rc::new(move || toggle(sun2.clone(), s4.clone())),
                )
                .margin_left(12.0)
                .checked(with_settings(|st| st.planets.contains(&sun3)))
                .row();

                for planet in Vars::content().planets().into_iter().filter(|p| p.accessible.get()) {
                    // Get the planet's custom icon. Defaults to the default colored planet icon
                    let found_icon = Core::atlas().find_or(&format!("{}-ui", planet.name), &Core::atlas().find(&planet.name));
                    let picon: arc_core::scene::style::drawable::DrawableRef = if Core::atlas().is_found(&found_icon) {
                        Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&found_icon))
                    } else {
                        Icon::planet().as_texture_region_drawable().map(|d| d.tint(&planet.icon_color.get())).unwrap_or_else(Icon::planet)
                    };

                    let (s4, name, name2) = (s3.clone(), planet.name.clone(), planet.name.clone());
                    inn.button_image_style_size(
                        &planet.localized_name.borrow().clone(),
                        picon,
                        Styles::flat_togglet(),
                        Vars::iconMed,
                        Rc::new(move || toggle(name.clone(), s4.clone())),
                    )
                    .margin_left(12.0)
                    .checked(with_settings(|st| st.planets.contains(&name2)))
                    .row();
                }
            });
        });
        d.add_close_button();
        d.show();
    }
}

/// `new ClickListener(KeyCode.mouseRight){ clicked(...) }`
struct RightClick {
    click: ClickListener,
    run: Box<dyn Fn()>,
}

impl arc_core::scene::event::input_listener::InputListener for RightClick {
    arc_core::click_listener_input!(all);
}

impl arc_core::scene::event::click_listener::ClickListenerT for RightClick {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &arc_core::scene::event::input_event::InputEvent, _x: f32, _y: f32) {
        (self.run)();
    }
}

/// `new ElementGestureListener(){ longPress(...) }`
struct LongPress {
    gesture: arc_core::scene::event::element_gesture_listener::ElementGestureListener,
    run: Box<dyn Fn() -> bool>,
}

impl LongPress {
    fn new(run: Box<dyn Fn() -> bool>) -> Rc<LongPress> {
        use arc_core::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
        Rc::new_cyclic(|w: &Weak<LongPress>| LongPress { gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>), run })
    }
}

impl arc_core::scene::event::element_gesture_listener::ElementGestureListenerT for LongPress {
    fn gesture(&self) -> &arc_core::scene::event::element_gesture_listener::ElementGestureListener {
        &self.gesture
    }

    fn long_press(&self, _actor: &arc_core::scene::element::ElementRef, _x: f32, _y: f32) -> bool {
        (self.run)()
    }
}

arc_core::element_gesture_listener_impl!(LongPress);

#[allow(dead_code)]
fn _unused(_: &Weak<()>, _: &ButtonGroup<TextButton>) {}
