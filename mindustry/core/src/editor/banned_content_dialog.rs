// port of: Mindustry-160.8/core/src/mindustry/editor/BannedContentDialog.java

//! Port notes: the Java class is generic over `T extends UnlockableContent` and edits an `ObjectSet<T>` of the rules; here the content type
//! is a [`BannedKind`] (blocks or units) and the set is the one of the shared rules (`bannedBlocks` / `bannedUnits`, stored as content ids).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::scene::element::ElementExt;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::struct_::int_set::IntSet;
use arc_core::util::align::Align;

use crate::ctype::content::ContentT;
use crate::ctype::content_type::ContentType;
use crate::game::rules::Rules;
use crate::gen_::{Icon, Tex};
use crate::type_::category::Category;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// Which set of the rules is edited: `BannedContentDialog<Block>` or `BannedContentDialog<UnitType>`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BannedKind {
    Blocks,
    Units,
}

impl BannedKind {
    fn content_type(self) -> ContentType {
        match self {
            BannedKind::Blocks => ContentType::block,
            BannedKind::Units => ContentType::unit,
        }
    }
}

pub struct State {
    kind: BannedKind,
    selected_table: RefCell<Rc<Table>>,
    deselected_table: RefCell<Rc<Table>>,
    rules: RefCell<Option<Rc<RefCell<Rules>>>>,
    pred: Rc<dyn Fn(&'static dyn ContentT) -> bool>,
    content_search: RefCell<String>,
    selected_category: Cell<Option<Category>>,
    filtered_content: RefCell<Vec<&'static dyn ContentT>>,
}

/// `BannedContentDialog`
pub struct BannedContentDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl State {
    /// the edited set (`contentSet`), read
    fn set(&self) -> IntSet {
        let r = self.rules.borrow().clone().expect("NullPointerException: contentSet");
        let r = r.borrow();
        match self.kind {
            BannedKind::Blocks => r.banned_blocks.0.clone(),
            BannedKind::Units => r.banned_units.0.clone(),
        }
    }

    /// the edited set, modified
    fn modify(&self, f: impl FnOnce(&mut IntSet)) {
        let r = self.rules.borrow().clone().expect("NullPointerException: contentSet");
        let mut r = r.borrow_mut();
        match self.kind {
            BannedKind::Blocks => f(&mut r.banned_blocks.0),
            BannedKind::Units => f(&mut r.banned_units.0),
        }
    }

    /// `content.<T>getBy(type)`
    fn all(&self) -> Vec<&'static dyn ContentT> {
        Vars::content().get_by(self.kind.content_type()).clone()
    }
}

fn id_of(c: &'static dyn ContentT) -> i32 {
    c.find_class::<crate::ctype::content::Content>().expect("Content").id.get() as i32
}

fn localized(c: &'static dyn ContentT) -> String {
    c.find_class::<crate::ctype::unlockable_content::UnlockableContent>().map(|u| u.localized_name.borrow().clone()).unwrap_or_default()
}

impl BannedContentDialog {
    /// `new BannedContentDialog(String title, ContentType type, Boolf<T> pred)`
    pub fn new(title: &str, kind: BannedKind, pred: Rc<dyn Fn(&'static dyn ContentT) -> bool>) -> BannedContentDialog {
        let dialog = BaseDialog::new(title);
        let s = Rc::new(State {
            kind,
            selected_table: RefCell::new(Table::create()),
            deselected_table: RefCell::new(Table::create()),
            rules: RefCell::new(None),
            pred,
            content_search: RefCell::new(String::new()),
            selected_category: Cell::new(None),
            filtered_content: RefCell::new(Vec::new()),
        });

        dialog.add_close_button();

        {
            let (dw, s2) = (Rc::downgrade(&dialog), s.clone());
            let build: Rc<dyn Fn()> = Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::build(&d, &s2);
                }
            });
            dialog.shown(build.clone());
            dialog.resized(build);
        }

        BannedContentDialog { dialog, s }
    }

    /// `show(ObjectSet<T> contentSet)`: the set is the banned blocks / units of `rules`.
    pub fn show(&self, rules: Rc<RefCell<Rules>>) {
        *self.s.rules.borrow_mut() = Some(rules);
        self.dialog.show();
    }

    /// `build()`
    pub fn build(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        dialog.cont.clear();

        let s2 = s.clone();
        let cell = dialog.cont.table_cons(move |t| {
            let s3 = s2.clone();
            t.table_cons(move |sr| {
                sr.label(Rc::new(|| "@search".to_string())).pad_right(10.0);
                let s4 = s3.clone();
                let field = sr
                    .field(
                        Some(&s3.content_search.borrow().clone()),
                        Some(Rc::new(move |value: String| {
                            *s4.content_search.borrow_mut() = collapse_spaces(value.trim()).to_lowercase();
                            Self::rebuild_tables(&s4);
                        })),
                    )
                    .get();
                let (s4, f) = (s3.clone(), field.clone());
                sr.button_icon_style(
                    Icon::cancel(),
                    Styles::emptyi(),
                    Rc::new(move || {
                        s4.content_search.borrow_mut().clear();
                        f.set_text(Some(""));
                        Self::rebuild_tables(&s4);
                    }),
                )
                .pad_left(10.0)
                .size(35.0);
            });
            if s2.kind == BannedKind::Blocks {
                t.row();
                let s3 = s2.clone();
                t.table_cons(move |c| {
                    c.margin_top(8.0);
                    c.defaults().margin_right(4.0);
                    for category in Category::values().iter().copied() {
                        let s4 = s3.clone();
                        let s5 = s3.clone();
                        c.button_icon_style(
                            Vars::ui().get_icon(category.name()),
                            Styles::square_togglei(),
                            Rc::new(move || {
                                if s4.selected_category.get() == Some(category) {
                                    s4.selected_category.set(None);
                                } else {
                                    s4.selected_category.set(Some(category));
                                }
                                Self::rebuild_tables(&s4);
                            }),
                        )
                        .size(45.0)
                        .update(move |i| i.set_checked(s5.selected_category.get() == Some(category)))
                        .pad_left(4.0);
                    }
                    c.add_str("").pad_right(4.0);
                })
                .center();
            }
        });
        dialog.cont.row();
        if !Core::graphics().is_portrait() {
            cell.colspan(2);
        }

        {
            let search = s.content_search.borrow().clone();
            let mut f: Vec<_> = s.all().into_iter().filter(|c| (s.pred)(*c)).collect();
            if !search.is_empty() {
                f.retain(|c| localized(*c).to_lowercase().contains(&search));
            }
            *s.filtered_content.borrow_mut() = f;
        }

        let red = Color::value_of("f25555");
        {
            let (s2, red) = (s.clone(), red);
            dialog
                .cont
                .table_cons(move |table| {
                    table.add_str(if s2.kind == BannedKind::Blocks { "@bannedblocks" } else { "@bannedunits" }).color(&red).pad_bottom(-1.0).top().row();

                    table.image_empty().color(&red).height(3.0).pad_bottom(5.0).fill_x().expand_x().top().row();
                    let s3 = s2.clone();
                    table
                        .pane_cons(move |t2| {
                            *s3.selected_table.borrow_mut() = t2.clone();
                        })
                        .fill()
                        .expand()
                        .row();
                    let (s3, s4) = (s2.clone(), s2.clone());
                    table
                        .button_image(
                            "@addall",
                            Icon::add(),
                            Rc::new(move || {
                                let add: Vec<i32> = s3.filtered_content.borrow().iter().map(|c| id_of(*c)).collect();
                                s3.modify(|set| {
                                    for id in add {
                                        set.add(id);
                                    }
                                });
                                Self::rebuild_tables(&s3);
                            }),
                        )
                        .disabled_by(move |_| {
                            let set = s4.set();
                            s4.filtered_content.borrow().iter().all(|c| set.contains(id_of(*c)))
                        })
                        .pad_top(10.0)
                        .bottom()
                        .fill_x();
                })
                .fill()
                .expand_y()
                .uniform();
        }

        if Core::graphics().is_portrait() {
            dialog.cont.row();
        }

        let s2 = s.clone();
        let cell2 = dialog
            .cont
            .table_cons(move |table| {
                table.add_str(if s2.kind == BannedKind::Blocks { "@unbannedblocks" } else { "@unbannedunits" }).color(&crate::graphics::pal::Pal::accent).pad_bottom(-1.0).top().row();

                table.image_empty().color(&crate::graphics::pal::Pal::accent).height(3.0).pad_bottom(5.0).fill_x().top().row();
                let s3 = s2.clone();
                table
                    .pane_cons(move |t2| {
                        *s3.deselected_table.borrow_mut() = t2.clone();
                    })
                    .fill()
                    .expand()
                    .row();
                let (s3, s4) = (s2.clone(), s2.clone());
                table
                    .button_image(
                        "@addall",
                        Icon::add(),
                        Rc::new(move || {
                            let rm: Vec<i32> = s3.filtered_content.borrow().iter().map(|c| id_of(*c)).collect();
                            s3.modify(|set| {
                                for id in rm {
                                    set.remove(id);
                                }
                            });
                            Self::rebuild_tables(&s3);
                        }),
                    )
                    .disabled_by(move |_| {
                        // every filtered content is banned already
                        let set = s4.set();
                        s4.all().iter().filter(|c| !set.contains(id_of(**c))).all(|c| !s4.filtered_content.borrow().iter().any(|f| id_of(*f) == id_of(*c)))
                            && s4.filtered_content.borrow().iter().all(|f| set.contains(id_of(*f)))
                    })
                    .pad_top(10.0)
                    .bottom()
                    .fill_x();
            })
            .fill()
            .expand_y()
            .uniform();
        if Core::graphics().is_portrait() {
            cell2.pad_top(10.0);
        } else {
            cell2.pad_left(10.0);
        }

        Self::rebuild_tables(s);
    }

    /// `rebuildTables()`
    fn rebuild_tables(s: &Rc<State>) {
        {
            let search = s.content_search.borrow().clone();
            let mut f: Vec<_> = s.all().into_iter().filter(|c| (s.pred)(*c)).collect();

            if !search.is_empty() {
                f.retain(|c| localized(*c).to_lowercase().contains(&search));
            }
            if s.kind == BannedKind::Blocks {
                if let Some(cat) = s.selected_category.get() {
                    f.retain(|c| c.find_class::<crate::world::block::Block>().is_some_and(|b| b.category.get() == cat));
                }
            }
            *s.filtered_content.borrow_mut() = f;
        }

        let (sel, desel) = (s.selected_table.borrow().clone(), s.deselected_table.borrow().clone());
        Self::rebuild_table(s, &sel, true);
        Self::rebuild_table(s, &desel, false);
    }

    /// `rebuildTable(Table table, boolean isSelected)`
    fn rebuild_table(s: &Rc<State>, table: &Rc<Table>, is_selected: bool) {
        table.clear();

        let cols = if Core::graphics().is_portrait() {
            (((Core::graphics().get_width() as f32 / Scl::scl1() - 100.0) / 50.0) as i32).max(4)
        } else {
            (((Core::graphics().get_width() as f32 / Scl::scl1() - 300.0) / 50.0 / 2.0) as i32).max(4)
        };

        let set = s.set();
        let all = s.all();
        let pred_count = all.iter().filter(|c| (s.pred)(**c)).count() as i32;
        if (is_selected && set.is_empty()) || (!is_selected && set.size() == pred_count) {
            table.add_str("@empty").width(50.0 * cols as f32).pad_bottom(5.0).get().set_alignment(Align::center);
        } else {
            let mut array: Vec<&'static dyn ContentT> = if !is_selected {
                all.iter().copied().filter(|c| !set.contains(id_of(*c))).collect()
            } else {
                set.iter().filter_map(|id| Vars::content().get_by_id(s.kind.content_type(), id)).collect()
            };
            array.sort_by_key(|c| id_of(*c));
            let filtered: Vec<i32> = s.filtered_content.borrow().iter().map(|c| id_of(*c)).collect();
            array.retain(|c| filtered.contains(&id_of(*c)));

            if array.is_empty() {
                table.add_str("@empty").width(50.0 * cols as f32).pad_bottom(5.0).get().set_alignment(Align::center);
                return;
            }
            let mut i = 0;
            let mut requires_pad = true;

            for content in array {
                let region = content.find_class::<crate::ctype::unlockable_content::UnlockableContent>().and_then(|u| u.ui_icon.borrow().clone());

                let mut style = (*Styles::clear_nonei()).clone();
                style.image_up = region.as_ref().map(|r| Rc::new(TextureRegionDrawable::new_region(r)) as DrawableRef);
                let button = ImageButton::new_icon_style(Some(Tex::whiteui()), Rc::new(style));
                button.resize_image(8.0 * 4.0);
                let s2 = s.clone();
                let id = id_of(content);
                button.clicked(Rc::new(move || {
                    if is_selected {
                        s2.modify(|set| {
                            set.remove(id);
                        });
                    } else {
                        s2.modify(|set| {
                            set.add(id);
                        });
                    }
                    Self::rebuild_tables(&s2);
                }));
                table.add(button).size(50.0).tooltip(&localized(content));

                i += 1;
                if i % cols == 0 {
                    table.row();
                    requires_pad = false;
                }
            }

            if requires_pad {
                table.add_str("").pad_right(50.0 * (cols - i) as f32);
            }
        }
    }
}

/// `replaceAll(" +", " ")`
fn collapse_spaces(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    for c in s.chars() {
        if c == ' ' {
            if !prev_space {
                out.push(c);
            }
            prev_space = true;
        } else {
            out.push(c);
            prev_space = false;
        }
    }
    out
}
