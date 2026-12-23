// port of: Mindustry-160.8/core/src/mindustry/editor/WaveInfoDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::math::geom::point2::Point2;
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::{digits_only, floats_only};
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;

use crate::content::status_effects::StatusEffects;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::editor::wave_graph::WaveGraph;
use crate::game::spawn_group::SpawnGroup;
use crate::game::waves::Waves;
use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::type_::status_effect::StatusEffect;
use crate::type_::unit_type::UnitTypeT;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// `WaveInfoDialog.Sort`
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Begin,
    Health,
    Type,
}

impl Sort {
    const ALL: [Sort; 3] = [Sort::Begin, Sort::Health, Sort::Type];

    fn name(self) -> &'static str {
        match self {
            Sort::Begin => "begin",
            Sort::Health => "health",
            Sort::Type => "type",
        }
    }

    /// `sort`
    fn sort(self, g: &SpawnGroup) -> f32 {
        match self {
            Sort::Begin => g.begin as f32,
            Sort::Health => g.unit_type().health.get(),
            Sort::Type => g.unit_type().id.get() as f32,
        }
    }

    /// `secondary`
    fn secondary(self, g: &SpawnGroup) -> f32 {
        match self {
            Sort::Begin => g.unit_type().id.get() as f32,
            Sort::Health | Sort::Type => g.begin as f32,
        }
    }
}

struct State {
    groups: RefCell<Vec<SpawnGroup>>,
    /// `expandedGroup` (an index into `groups`)
    expanded: Cell<Option<usize>>,

    table: RefCell<Option<Rc<Table>>>,
    search: Cell<i32>,
    filter_type: RefCell<Option<&'static dyn UnitTypeT>>,
    sort: Cell<Sort>,
    reverse_sort: Cell<bool>,
    checked_spawns: Cell<bool>,
    graph: RefCell<Option<Rc<WaveGraph>>>,
}

fn same(a: &dyn UnitTypeT, b: &dyn UnitTypeT) -> bool {
    std::ptr::addr_eq(a as *const dyn UnitTypeT, b as *const dyn UnitTypeT)
}

/// `WaveInfoDialog`
pub struct WaveInfoDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl WaveInfoDialog {
    /// `new WaveInfoDialog()`
    pub fn new() -> Rc<WaveInfoDialog> {
        let dialog = BaseDialog::new("@waves.title");
        let s = Rc::new(State {
            groups: RefCell::new(Vec::new()),
            expanded: Cell::new(None),
            table: RefCell::new(None),
            search: Cell::new(-1),
            filter_type: RefCell::new(None),
            sort: Cell::new(Sort::Begin),
            reverse_sort: Cell::new(false),
            checked_spawns: Cell::new(false),
            graph: RefCell::new(Some(WaveGraph::new())),
        });
        let this = Rc::new(WaveInfoDialog { dialog: dialog.clone(), s: s.clone() });

        {
            let (d, s) = (dialog.clone(), s.clone());
            dialog.shown(Rc::new(move || {
                s.checked_spawns.set(false);
                Self::setup(&d, &s);
            }));
        }
        {
            let s = s.clone();
            dialog.hidden(Rc::new(move || {
                Vars::state().rules.spawns = arc_core::struct_::seq::Seq::from(s.groups.borrow().clone());
            }));
        }

        dialog.add_close_button();

        {
            let s = s.clone();
            dialog
                .buttons
                .button_image(
                    "@edit.menu",
                    Icon::edit(),
                    Rc::new(move || {
                        let dlg = BaseDialog::new("@edit.menu");
                        dlg.add_close_button();
                        dlg.dialog.set_fill_parent(false);
                        let (s1, dlg1) = (s.clone(), dlg.clone());
                        dlg.cont.table_cons(move |t| {
                            t.set_background(Some(Tex::button()));
                            let style = Styles::cleart();
                            t.defaults().size_wh(280.0, 64.0).pad(2.0);

                            {
                                let (s, dlg) = (s1.clone(), dlg1.clone());
                                t.button_image_style(
                                    "@copy.clipboard",
                                    Icon::copy(),
                                    style.clone(),
                                    Rc::new(move || {
                                        Vars::ui().show_info_fade("@waves.copied");
                                        let text = Vars::maps().write_waves(Some(&s.groups.borrow()));
                                        Core::app().set_clipboard_text(&text);
                                        dlg.hide();
                                    }),
                                )
                                .disabled_by({
                                    let s = s1.clone();
                                    move |_| s.groups.borrow().is_empty()
                                })
                                .margin_left(12.0)
                                .row();
                            }

                            {
                                let (s, dlg) = (s1.clone(), dlg1.clone());
                                let clip = Core::app().get_clipboard_text();
                                t.button_image_style(
                                    "@load.clipboard",
                                    Icon::download(),
                                    style.clone(),
                                    Rc::new(move || {
                                        let text = Core::app().get_clipboard_text();
                                        let res = arc_core::rt::throwable::try_catch(|| {
                                            // (new groups: none of them is the expanded one)
                                            *s.groups.borrow_mut() = Vars::maps().read_waves(text.as_deref()).expect("NullPointerException: groups");
                                            s.expanded.set(None);
                                            Self::build_groups(&s);
                                        });
                                        if let Err(e) = res {
                                            Log::err_throwable(&e);
                                            Vars::ui().show_error_message("@waves.invalid");
                                        }
                                        dlg.hide();
                                    }),
                                )
                                .disabled(clip.as_deref().is_none_or(|c| !c.starts_with('[')))
                                .margin_left(12.0)
                                .row();
                            }

                            {
                                let (s, dlg) = (s1.clone(), dlg1.clone());
                                t.button_image_style(
                                    "@clear",
                                    Icon::none(),
                                    style.clone(),
                                    Rc::new(move || {
                                        let (s, dlg) = (s.clone(), dlg.clone());
                                        Vars::ui().show_confirm(
                                            "@confirm",
                                            "@settings.clear.confirm",
                                            Rc::new(move || {
                                                s.groups.borrow_mut().clear();
                                                s.expanded.set(None);
                                                Self::build_groups(&s);
                                                dlg.hide();
                                            }),
                                        );
                                    }),
                                )
                                .margin_left(12.0)
                                .row();
                            }

                            {
                                let (s, dlg) = (s1.clone(), dlg1.clone());
                                t.button_image_style(
                                    "@settings.reset",
                                    Icon::refresh(),
                                    style.clone(),
                                    Rc::new(move || {
                                        let (s, dlg) = (s.clone(), dlg.clone());
                                        Vars::ui().show_confirm(
                                            "@confirm",
                                            "@settings.clear.confirm",
                                            Rc::new(move || {
                                                *s.groups.borrow_mut() = Vars::waves().get().iter().cloned().collect();
                                                s.expanded.set(None);
                                                Self::build_groups(&s);
                                                dlg.hide();
                                            }),
                                        );
                                    }),
                                )
                                .margin_left(12.0);
                            }
                        });

                        dlg.show();
                    }),
                )
                .size_wh(250.0, 64.0);
        }

        {
            let s = s.clone();
            dialog
                .buttons
                .button_image(
                    &Core::bundle().get("waves.random"),
                    Icon::refresh(),
                    Rc::new(move || {
                        s.groups.borrow_mut().clear();
                        *s.groups.borrow_mut() = Waves::generate(1.0 / 10.0).iter().cloned().collect();
                        s.expanded.set(None);
                        Self::build_groups(&s);
                    }),
                )
                .width(200.0);
        }

        this
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    /// `setup()`
    fn setup(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        {
            let rules_spawns = Vars::state().rules.spawns.clone();
            let src = if rules_spawns.is_empty() { Vars::waves().get().clone() } else { rules_spawns };
            *s.groups.borrow_mut() = src.iter().cloned().collect();
            // (the groups are copies: none of them is the expanded one)
            s.expanded.set(None);
        }

        dialog.cont.clear();

        let main = Table::create_background(Some(Tex::clear()));
        {
            let s1 = s.clone();
            main.table_cons(move |sb| {
                sb.image(Some(Icon::zoom())).pad_right(8.0);
                let s2 = s1.clone();
                sb.field_filter(
                    Some(&if s1.search.get() < 0 { String::new() } else { (s1.search.get() + 1).to_string() }),
                    Some(digits_only()),
                    Some(Rc::new(move |text: String| {
                        s2.search.set(if s2.groups.borrow().is_empty() { -1 } else { Strings::parse_int_or(&text, 0) - 1 });
                        Self::build_groups(&s2);
                    })),
                )
                .grow_x()
                .max_text_length(8)
                .get()
                .set_message_text(Some("@waves.search"));
                let (s3, s4) = (s1.clone(), s1.clone());
                sb.button_icon_style(
                    Icon::units(),
                    Styles::emptyi(),
                    Rc::new(move || {
                        let s = s3.clone();
                        Self::show_units(&s3, Rc::new(move |t| *s.filter_type.borrow_mut() = t), true);
                    }),
                )
                .size(46.0)
                .tooltip("@waves.filter")
                .update(move |b| {
                    let ft = *s4.filter_type.borrow();
                    b.change_style(|st| {
                        st.image_up = Some(match ft.and_then(|t| t.ui_icon.borrow().clone()) {
                            Some(region) => Rc::new(TextureRegionDrawable::new_region(&region)) as _,
                            None => Icon::filter(),
                        });
                    });
                });
            })
            .grow_x()
            .pad(6.0)
            .row();

            let s2 = s.clone();
            main.pane_cons(move |t| *s2.table.borrow_mut() = Some(t.clone())).grow().pad_right(8.0).scroll_x(false).row();

            let s3 = s.clone();
            main.table_cons(move |t| {
                let s4 = s3.clone();
                t.button(
                    "@add",
                    Some(Rc::new(move || {
                        let s = s4.clone();
                        Self::show_units(
                            &s4,
                            Rc::new(move |ty| {
                                if let Some(ty) = ty {
                                    let mut g = s.groups.borrow_mut();
                                    g.push(SpawnGroup::new(ty));
                                    s.expanded.set(Some(g.len() - 1));
                                }
                            }),
                            false,
                        );
                        Self::build_groups(&s4);
                    })),
                )
                .grow_x()
                .height(70.0);

                let s5 = s3.clone();
                t.button_icon(
                    Some(Icon::filter()),
                    Some(Rc::new(move || {
                        let dlg = BaseDialog::new("@waves.sort");
                        dlg.dialog.set_fill_parent(false);
                        let (s6, dlg2) = (s5.clone(), dlg.clone());
                        dlg.cont
                            .table_cons(move |f| {
                                f.set_background(Some(Tex::button()));
                                for so in Sort::ALL {
                                    let (s7, d3) = (s6.clone(), dlg2.clone());
                                    f.button_style(
                                        &format!("@waves.sort.{}", so.name()),
                                        Styles::flat_togglet(),
                                        Some(Rc::new(move || {
                                            s7.sort.set(so);
                                            d3.hide();
                                            Self::build_groups(&s7);
                                        })),
                                    )
                                    .size_wh(150.0, 60.0)
                                    .checked(so == s6.sort.get());
                                }
                            })
                            .row();
                        let s8 = s5.clone();
                        dlg.cont
                            .check(
                                "@waves.sort.reverse",
                                Some(Rc::new(move |b| {
                                    s8.reverse_sort.set(b);
                                    Self::build_groups(&s8);
                                })),
                            )
                            .pad_top(4.0)
                            .checked(s5.reverse_sort.get())
                            .pad_bottom(8.0);
                        dlg.add_close_button();
                        dlg.show();
                    })),
                )
                .size_wh(64.0, 70.0)
                .pad_left(6.0);
            })
            .grow_x();
        }

        let none_label = Label::new("@waves.none");
        {
            let s2 = s.clone();
            none_label.visible_by(Rc::new(move || s2.groups.borrow().is_empty()));
        }
        none_label.set_touchable(Touchable::disabled);
        none_label.set_wrap(true);
        none_label.set_alignment2(Align::center, Align::center);

        dialog.cont.stack(vec![main as _, none_label as _]).width(390.0).grow_y();

        let graph = WaveGraph::new();
        *s.graph.borrow_mut() = Some(graph.clone());
        dialog.cont.add(graph).grow();

        Self::build_groups(s);
    }

    /// `buildGroups()`
    fn build_groups(s: &Rc<State>) {
        let Some(table) = s.table.borrow().clone() else { return };
        table.clear();
        table.top();
        table.margin(10.0);

        {
            let sort = s.sort.get();
            let expanded = s.expanded.get();
            let mut g = s.groups.borrow_mut();
            let mut idx: Vec<usize> = (0..g.len()).collect();
            // Structs.comps(Structs.comparingFloat(sort.sort), Structs.comparingFloat(sort.secondary)): a stable sort
            idx.sort_by(|a, b| sort.sort(&g[*a]).total_cmp(&sort.sort(&g[*b])).then(sort.secondary(&g[*a]).total_cmp(&sort.secondary(&g[*b]))));
            if s.reverse_sort.get() {
                idx.reverse();
            }
            let new_expanded = expanded.and_then(|e| idx.iter().position(|i| *i == e));
            let sorted: Vec<SpawnGroup> = idx.iter().map(|i| g[*i].clone()).collect();
            *g = sorted;
            s.expanded.set(new_expanded);
        }

        let n = s.groups.borrow().len();
        let mut any = false;
        for gi in 0..n {
            {
                let mut g = s.groups.borrow_mut();
                if g[gi].effect.is_some_and(|e| std::ptr::eq(e, StatusEffects::none())) {
                    g[gi].effect = None;
                }
                let search = s.search.get();
                let skip = (search >= 0 && g[gi].get_spawned(search) <= 0) || s.filter_type.borrow().is_some_and(|ft| !same(g[gi].unit_type(), ft));
                if skip {
                    continue;
                }
            }
            any = true;

            let s1 = s.clone();
            let cell_table = table.clone();
            table
                .table_cons(move |t| {
                    t.set_background(Some(Tex::button()));
                    t.margin(0.0).defaults().pad(3.0).pad_left(5.0).grow_x().left();
                    let s2 = s1.clone();
                    let tw = Rc::downgrade(t);
                    let ct = cell_table.clone();
                    t.button_cons(
                        {
                            let s3 = s1.clone();
                            move |b| {
                                let (ty, effect, _begin) = {
                                    let g = s3.groups.borrow();
                                    (g[gi].unit_type(), g[gi].effect, g[gi].begin)
                                };
                                b.left();
                                if let Some(icon) = ty.ui_icon.borrow().clone() {
                                    b.image_region(&icon).size(32.0).pad_right(3.0).scaling(Scaling::fit);
                                }
                                b.add_str(&ty.localized_name.borrow()).ellipsis(true).width(110.0).left().color(&Pal::accent);

                                b.add_empty().grow_x();

                                let s4 = s3.clone();
                                b.label(Rc::new(move || (s4.groups.borrow().get(gi).map_or(0, |g| g.begin) + 1).to_string())).color(&Color::lightGray).min_width(45.0).label_align(Align::left).left();

                                let s4 = s3.clone();
                                b.button_icon_style(
                                    Icon::copySmall(),
                                    Styles::emptyi(),
                                    Rc::new(move || {
                                        {
                                            let mut g = s4.groups.borrow_mut();
                                            let c = g[gi].copy();
                                            g.insert(gi + 1, c);
                                        }
                                        s4.expanded.set(Some(gi + 1));
                                        Self::build_groups(&s4);
                                    }),
                                )
                                .pad(-6.0)
                                .size(46.0)
                                .tooltip("@editor.copy");

                                let s4 = s3.clone();
                                let effect_icon: arc_core::scene::style::drawable::DrawableRef = match effect.and_then(|e| e.ui_icon.borrow().clone()) {
                                    Some(r) => Rc::new(TextureRegionDrawable::new_region(&r)),
                                    None => Icon::logicSmall(),
                                };
                                b.button_icon_style(effect_icon, Styles::emptyi(), Rc::new(move || Self::show_effects(&s4, gi)))
                                    .pad(-6.0)
                                    .size(46.0)
                                    .scaling(Scaling::fit)
                                    .tooltip(&effect.map_or("@none".to_string(), |e| e.localized_name.borrow().clone()));

                                let s4 = s3.clone();
                                b.button_icon_style(
                                    Icon::unitsSmall(),
                                    Styles::emptyi(),
                                    Rc::new(move || {
                                        let s = s4.clone();
                                        Self::show_units(
                                            &s4,
                                            Rc::new(move |ty| {
                                                if let Some(ty) = ty {
                                                    s.groups.borrow_mut()[gi].type_ = Some(ty);
                                                }
                                            }),
                                            false,
                                        );
                                    }),
                                )
                                .pad(-6.0)
                                .size(46.0)
                                .tooltip("@stat.unittype");

                                let s4 = s3.clone();
                                let (tw2, ct2) = (tw.clone(), ct.clone());
                                b.button_icon_style(
                                    Icon::cancel(),
                                    Styles::emptyi(),
                                    Rc::new(move || {
                                        s4.groups.borrow_mut().remove(gi);
                                        match s4.expanded.get() {
                                            Some(e) if e == gi => s4.expanded.set(None),
                                            Some(e) if e > gi => s4.expanded.set(Some(e - 1)),
                                            _ => {}
                                        }
                                        if let Some(t) = tw2.upgrade() {
                                            t.remove();
                                        }
                                        let _ = &ct2;
                                        Self::build_groups(&s4);
                                    }),
                                )
                                .pad(-6.0)
                                .size(46.0)
                                .pad_right(-12.0)
                                .tooltip("@waves.remove");

                                let s4 = s3.clone();
                                b.clicked_button(
                                    KeyCode::mouseMiddle,
                                    Rc::new(move || {
                                        {
                                            let mut g = s4.groups.borrow_mut();
                                            let c = g[gi].copy();
                                            g.insert(gi + 1, c);
                                        }
                                        s4.expanded.set(Some(gi + 1));
                                        Self::build_groups(&s4);
                                    }),
                                );
                            }
                        },
                        Rc::new(move || {
                            s2.expanded.set(if s2.expanded.get() == Some(gi) { None } else { Some(gi) });
                            Self::build_groups(&s2);
                        }),
                    )
                    .height(46.0)
                    .pad(-6.0)
                    .pad_bottom(0.0)
                    .row();

                    if s1.expanded.get() == Some(gi) {
                        Self::build_expanded(&s1, t, gi);
                    }
                })
                .width(340.0)
                .pad(8.0);

            table.row();
        }

        if !any && !s.groups.borrow().is_empty() {
            table.add_str("@none.found");
        }

        Self::update_waves(s);
    }

    /// the expanded part of a group's entry
    fn build_expanded(s: &Rc<State>, t: &Rc<Table>, gi: usize) {
        let upd = |s: &Rc<State>| Self::update_waves(s);
        {
            let s1 = s.clone();
            t.table_cons(move |spawns| {
                let (g_begin, g_end) = {
                    let g = s1.groups.borrow();
                    (g[gi].begin, g[gi].end)
                };
                let s2 = s1.clone();
                spawns
                    .field_filter(
                        Some(&(g_begin + 1).to_string()),
                        Some(digits_only()),
                        Some(Rc::new(move |text: String| {
                            if Strings::can_parse_positive_int(&text) {
                                s2.groups.borrow_mut()[gi].begin = Strings::parse_int(&text) - 1;
                                upd(&s2);
                            }
                        })),
                    )
                    .width(100.0);
                spawns.add_str("@waves.to").pad_left(4.0).pad_right(4.0);
                let s2 = s1.clone();
                spawns
                    .field_filter(
                        Some(&if g_end == SpawnGroup::never { String::new() } else { (g_end + 1).to_string() }),
                        Some(digits_only()),
                        Some(Rc::new(move |text: String| {
                            if Strings::can_parse_positive_int(&text) {
                                s2.groups.borrow_mut()[gi].end = Strings::parse_int(&text) - 1;
                                upd(&s2);
                            } else if text.is_empty() {
                                s2.groups.borrow_mut()[gi].end = SpawnGroup::never;
                                upd(&s2);
                            }
                        })),
                    )
                    .width(100.0)
                    .get()
                    .set_message_text(Some("∞"));
            })
            .row();
        }

        {
            let s1 = s.clone();
            t.table_cons(move |p| {
                p.add_str("@waves.every").pad_right(4.0);
                let spacing = s1.groups.borrow()[gi].spacing;
                let s2 = s1.clone();
                p.field_filter(
                    Some(&spacing.to_string()),
                    Some(digits_only()),
                    Some(Rc::new(move |text: String| {
                        if Strings::can_parse_positive_int(&text) && Strings::parse_int(&text) > 0 {
                            s2.groups.borrow_mut()[gi].spacing = Strings::parse_int(&text);
                            upd(&s2);
                        }
                    })),
                )
                .width(100.0);
                p.add_str("@waves.waves").pad_left(4.0);
            })
            .row();
        }

        {
            let s1 = s.clone();
            t.table_cons(move |a| {
                let (amount, scaling) = {
                    let g = s1.groups.borrow();
                    (g[gi].unit_amount, g[gi].unit_scaling)
                };
                let s2 = s1.clone();
                a.field_filter(
                    Some(&amount.to_string()),
                    Some(digits_only()),
                    Some(Rc::new(move |text: String| {
                        if Strings::can_parse_positive_int(&text) {
                            s2.groups.borrow_mut()[gi].unit_amount = Strings::parse_int(&text);
                            upd(&s2);
                        }
                    })),
                )
                .width(80.0);

                a.add_str(" + ");
                let s2 = s1.clone();
                a.field_filter(
                    Some(&Strings::fixed(if Mathf::zero(scaling) { 0.0 } else { 1.0 / scaling }.max(0.0), 2)),
                    Some(floats_only()),
                    Some(Rc::new(move |text: String| {
                        if Strings::can_parse_positive_float(&text) {
                            s2.groups.borrow_mut()[gi].unit_scaling = 1.0 / Strings::parse_float(&text);
                            upd(&s2);
                        }
                    })),
                )
                .width(80.0);
                a.add_str("@waves.perspawn").pad_left(4.0);
            })
            .row();
        }

        {
            let s1 = s.clone();
            t.table_cons(move |a| {
                let max = s1.groups.borrow()[gi].max;
                let s2 = s1.clone();
                a.field_filter(
                    Some(&max.to_string()),
                    Some(digits_only()),
                    Some(Rc::new(move |text: String| {
                        if Strings::can_parse_positive_int(&text) {
                            s2.groups.borrow_mut()[gi].max = Strings::parse_int(&text);
                            upd(&s2);
                        }
                    })),
                )
                .width(80.0);

                a.add_str("@waves.max").pad_left(5.0);
            })
            .row();
        }

        {
            let s1 = s.clone();
            t.table_cons(move |a| {
                let (shields, shield_scaling) = {
                    let g = s1.groups.borrow();
                    (g[gi].shields, g[gi].shield_scaling)
                };
                let s2 = s1.clone();
                a.field_filter(
                    Some(&(shields as i32).to_string()),
                    Some(digits_only()),
                    Some(Rc::new(move |text: String| {
                        if Strings::can_parse_positive_int(&text) {
                            s2.groups.borrow_mut()[gi].shields = Strings::parse_int(&text) as f32;
                            upd(&s2);
                        }
                    })),
                )
                .width(80.0);

                a.add_str(" + ");
                let s2 = s1.clone();
                a.field_filter(
                    Some(&(shield_scaling as i32).to_string()),
                    Some(digits_only()),
                    Some(Rc::new(move |text: String| {
                        if Strings::can_parse_positive_int(&text) {
                            s2.groups.borrow_mut()[gi].shield_scaling = Strings::parse_int(&text) as f32;
                            upd(&s2);
                        }
                    })),
                )
                .width(80.0);
                a.add_str("@waves.shields").pad_left(4.0);
            })
            .row();
        }

        {
            let (s1, s2) = (s.clone(), s.clone());
            t.check(
                "@waves.guardian",
                Some(Rc::new(move |b| {
                    s1.groups.borrow_mut()[gi].effect = if b { Some(StatusEffects::boss()) } else { None };
                    Self::build_groups(&s1);
                })),
            )
            .pad_top(4.0)
            .update(move |b| b.set_checked(s2.groups.borrow().get(gi).is_some_and(|g| g.effect.is_some_and(|e| std::ptr::eq(e, StatusEffects::boss())))))
            .pad_bottom(8.0)
            .row();
        }

        {
            let s1 = s.clone();
            t.table_cons(move |a| {
                a.add_str("@waves.team").pad_right(8.0);

                let s2 = s1.clone();
                let s3 = s1.clone();
                a.button_cons_style(
                    move |b| {
                        let s4 = s3.clone();
                        b.image(Some(Tex::whiteui())).size(Vars::iconSmall).update(move |i| i.set_color(&s4.groups.borrow().get(gi).and_then(|g| g.team).map_or(Color::clear, |t| t.color.get())));
                    },
                    Rc::new(Styles::squarei().button.clone()),
                    Rc::new(move || {
                        let s = s2.clone();
                        crate::editor::map_objectives_dialog::MapObjectivesDialog::show_team_select_null(
                            true,
                            Rc::new(move |team| s.groups.borrow_mut()[gi].team = team),
                        );
                    }),
                )
                .size(38.0);
            })
            .pad_top(0.0)
            .row();
        }

        {
            let s1 = s.clone();
            t.table_cons(move |a| {
                a.add_str("@waves.spawn").pad_right(8.0);

                let (s2, s3) = (s1.clone(), s1.clone());
                a.button(
                    "",
                    Some(Rc::new(move || {
                        if !s2.checked_spawns.get() {
                            // recalculate waves when changed
                            Vars::spawner().reset();
                            s2.checked_spawns.set(true);
                        }

                        let dlg = BaseDialog::new("@waves.spawn.select");
                        let (s4, d4) = (s2.clone(), dlg.clone());
                        dlg.cont
                            .pane_cons(move |p| {
                                p.set_background(Some(Tex::button()));
                                p.margin(10.0);
                                let mut i = 0;
                                let cols = 4;
                                let max = 20;

                                let spawns = Vars::spawner().get_spawns();
                                if spawns.size() >= max {
                                    p.add_str(&Core::bundle().format("waves.spawn.first", &[arc_core::rt::message_format::FmtArg::from(max)])).colspan(cols).pad_bottom(4.0).row();
                                }

                                for spawn in spawns.iter() {
                                    let (s5, d5) = (s4.clone(), d4.clone());
                                    let pos = spawn.pos();
                                    p.button_style(
                                        &format!("{}, {}", spawn.xi(), spawn.yi()),
                                        Styles::flat_togglet(),
                                        Some(Rc::new(move || {
                                            s5.groups.borrow_mut()[gi].spawn = pos;
                                            d5.hide();
                                        })),
                                    )
                                    .size_wh(110.0, 45.0)
                                    .checked(pos == s4.groups.borrow()[gi].spawn);

                                    i += 1;
                                    if i % cols == 0 {
                                        p.row();
                                    }

                                    // only display first 20 spawns, you don't need to see more.
                                    if i >= 20 {
                                        break;
                                    }
                                }

                                if spawns.is_empty() {
                                    p.add_str("@waves.spawn.none");
                                } else {
                                    let (s5, d5) = (s4.clone(), d4.clone());
                                    p.button_style(
                                        "@waves.spawn.all",
                                        Styles::flat_togglet(),
                                        Some(Rc::new(move || {
                                            s5.groups.borrow_mut()[gi].spawn = -1;
                                            d5.hide();
                                        })),
                                    )
                                    .size_wh(110.0, 45.0)
                                    .checked(-1 == s4.groups.borrow()[gi].spawn);
                                }
                            })
                            .grow();
                        dlg.dialog.set_fill_parent(false);
                        dlg.add_close_button();
                        dlg.show();
                    })),
                )
                .width(160.0)
                .height(36.0)
                .get()
                .get_label()
                .set_text_prov(Rc::new(move || {
                    let sp = s3.groups.borrow().get(gi).map_or(-1, |g| g.spawn);
                    if sp == -1 { "@waves.spawn.all".to_string() } else { format!("{}, {}", Point2::x_of(sp), Point2::y_of(sp)) }
                }));
            })
            .pad_bottom(8.0)
            .row();
        }
    }

    /// `showUnits(Cons<UnitType> cons, boolean reset)`
    fn show_units(s: &Rc<State>, cons: Rc<dyn Fn(Option<&'static dyn UnitTypeT>)>, reset: bool) {
        let dialog = BaseDialog::new(if reset { "@waves.filter" } else { "" });
        let (s1, d1) = (s.clone(), dialog.clone());
        dialog
            .cont
            .pane_cons(move |p| {
                p.defaults().pad(2.0).fill_x();
                if reset {
                    let (c, d, s2) = (cons.clone(), d1.clone(), s1.clone());
                    p.button_cons(
                        |t| {
                            t.left();
                            t.image(Some(Icon::none())).size(8.0 * 4.0).scaling(Scaling::fit).pad_right(2.0);
                            t.add_str("@settings.resetKey");
                        },
                        Rc::new(move || {
                            c(None);
                            d.hide();
                            Self::build_groups(&s2);
                        }),
                    )
                    .margin(12.0);
                }
                let mut i = if reset { 1 } else { 0 };
                for ty in Vars::content().units() {
                    if ty.is_hidden() {
                        continue;
                    }
                    let (c, d, s2) = (cons.clone(), d1.clone(), s1.clone());
                    p.button_cons(
                        move |t| {
                            t.left();
                            if let Some(icon) = ty.ui_icon.borrow().clone() {
                                t.image_region(&icon).size(8.0 * 4.0).scaling(Scaling::fit).pad_right(2.0);
                            }
                            t.add_str(&ty.localized_name.borrow());
                        },
                        Rc::new(move || {
                            c(Some(ty));
                            d.hide();
                            Self::build_groups(&s2);
                        }),
                    )
                    .margin(12.0);
                    i += 1;
                    if i % 3 == 0 {
                        p.row();
                    }
                }
            })
            .grow_x()
            .scroll_x(false);
        dialog.add_close_button();
        dialog.show();
    }

    /// `showEffects(SpawnGroup group)`
    fn show_effects(s: &Rc<State>, gi: usize) {
        let dialog = BaseDialog::new("");
        let (s1, d1) = (s.clone(), dialog.clone());
        dialog
            .cont
            .pane_cons(move |p| {
                p.defaults().pad(2.0).fill_x();
                {
                    let (s2, d2) = (s1.clone(), d1.clone());
                    p.button_cons(
                        |t| {
                            t.left();
                            t.image(Some(Icon::none())).size(8.0 * 4.0).scaling(Scaling::fit).pad_right(2.0);
                            t.add_str("@settings.resetKey");
                        },
                        Rc::new(move || {
                            s2.groups.borrow_mut()[gi].effect = None;
                            d2.hide();
                            Self::build_groups(&s2);
                        }),
                    )
                    .margin(12.0);
                }
                let mut i = 1;
                for effect in Vars::content().status_effects() {
                    if effect.is_hidden() || effect.reactive.get() {
                        continue;
                    }
                    let (s2, d2) = (s1.clone(), d1.clone());
                    let e: &'static StatusEffect = effect;
                    p.button_cons(
                        move |t| {
                            t.left();
                            if let Some(icon) = e.ui_icon.borrow().clone() {
                                t.image_region(&icon).size(8.0 * 4.0).scaling(Scaling::fit).pad_right(2.0);
                            }
                            t.add_str(&e.localized_name.borrow());
                        },
                        Rc::new(move || {
                            s2.groups.borrow_mut()[gi].effect = Some(e);
                            d2.hide();
                            Self::build_groups(&s2);
                        }),
                    )
                    .margin(12.0);
                    i += 1;
                    if i % 3 == 0 {
                        p.row();
                    }
                }
            })
            .grow_x()
            .scroll_x(false);
        dialog.add_close_button();
        dialog.show();
    }

    /// `updateWaves()`
    fn update_waves(s: &Rc<State>) {
        if let Some(graph) = s.graph.borrow().clone() {
            graph.set_groups(s.groups.borrow().clone());
            WaveGraph::rebuild(&graph);
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &Button) {}
