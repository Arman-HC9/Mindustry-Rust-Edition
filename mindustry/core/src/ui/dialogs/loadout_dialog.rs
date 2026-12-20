// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/LoadoutDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::input::key_code::KeyCode;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::strings::Strings;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::type_::item_seq::ItemSeq;
use crate::gen_::{Icon, Tex};
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::styles::Styles;
use crate::vars::Vars;

type Runnable = Rc<dyn Fn()>;

pub struct State {
    hider: RefCell<Option<Runnable>>,
    resetter: RefCell<Runnable>,
    updater: RefCell<Runnable>,
    stacks: RefCell<Vec<Rc<RefCell<ItemStack>>>>,
    /// the stacks given to `show` (shared with the caller)
    original_stacks: RefCell<Rc<RefCell<Vec<ItemStack>>>>,
    validator: RefCell<Rc<dyn Fn(&'static Item) -> bool>>,
    items: RefCell<Option<Rc<Table>>>,
    capacity: Cell<i32>,
    total: RefCell<Option<ItemSeq>>,
}

/// `LoadoutDialog`
pub struct LoadoutDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl LoadoutDialog {
    /// `new LoadoutDialog()`
    pub fn new() -> LoadoutDialog {
        let dialog = BaseDialog::new("@configure");
        dialog.set_fill_parent(true);
        let s = Rc::new(State {
            hider: RefCell::new(None),
            resetter: RefCell::new(Rc::new(|| {})),
            updater: RefCell::new(Rc::new(|| {})),
            stacks: RefCell::new(Vec::new()),
            original_stacks: RefCell::new(Rc::new(RefCell::new(Vec::new()))),
            validator: RefCell::new(Rc::new(|_| true)),
            items: RefCell::new(None),
            capacity: Cell::new(0),
            total: RefCell::new(None),
        });

        {
            let dw = Rc::downgrade(&dialog);
            dialog.key_down(move |key: KeyCode| {
                if key == KeyCode::escape || key == KeyCode::back {
                    let dw = dw.clone();
                    arc_core::rt::main_post::post(move || {
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                    });
                }
            });
        }

        {
            let s2 = s.clone();
            dialog
                .cont
                .pane_cons(move |t| {
                    *s2.items.borrow_mut() = Some(t.clone());
                    t.margin(10.0);
                })
                .left();
        }

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::setup(&d, &s2);
                }
            }));
        }
        {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || {
                {
                    // `originalStacks.selectFrom(stacks, s -> s.amount > 0)`
                    let orig = s2.original_stacks.borrow().clone();
                    let mut o = orig.borrow_mut();
                    o.clear();
                    o.extend(s2.stacks.borrow().iter().map(|st| st.borrow().clone()).filter(|st| st.amount > 0));
                }
                (s2.updater.borrow().clone())();
                let hider = s2.hider.borrow().clone();
                if let Some(h) = hider {
                    h();
                }
            }));
        }

        {
            let dw = Rc::downgrade(&dialog);
            dialog
                .buttons
                .button_image("@back", Icon::left(), Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                }))
                .size_wh(210.0, 64.0);
        }

        {
            let s2 = s.clone();
            dialog.buttons.button_image("@max", Icon::export(), Rc::new(move || Self::max_items(&s2))).size_wh(210.0, 64.0);
        }

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog
                .buttons
                .button_image(
                    "@settings.reset",
                    Icon::refresh(),
                    Rc::new(move || {
                        (s2.resetter.borrow().clone())();
                        Self::reseed(&s2);
                        (s2.updater.borrow().clone())();
                        if let Some(d) = dw.upgrade() {
                            Self::setup(&d, &s2);
                        }
                    }),
                )
                .size_wh(210.0, 64.0);
        }

        LoadoutDialog { dialog, s }
    }

    /// `maxItems()`
    pub fn max_items(s: &Rc<State>) {
        for stack in s.stacks.borrow().iter() {
            let mut st = stack.borrow_mut();
            st.amount = match s.total.borrow().as_ref() {
                None => s.capacity.get(),
                Some(t) => s.capacity.get().min(t.get(st.item)).max(0),
            };
        }
    }

    /// `show(int capacity, Seq<ItemStack> stacks, Boolf<Item> validator, Runnable reseter, Runnable updater, Runnable hider)`
    pub fn show(&self, capacity: i32, stacks: Rc<RefCell<Vec<ItemStack>>>, validator: Rc<dyn Fn(&'static Item) -> bool>, reseter: Runnable, updater: Runnable, hider: Runnable) {
        self.show_total(capacity, None, stacks, validator, reseter, updater, hider);
    }

    /// `show(int capacity, ItemSeq total, Seq<ItemStack> stacks, Boolf<Item> validator, Runnable reseter, Runnable updater, Runnable hider)`
    #[allow(clippy::too_many_arguments)]
    pub fn show_total(&self, capacity: i32, total: Option<ItemSeq>, stacks: Rc<RefCell<Vec<ItemStack>>>, validator: Rc<dyn Fn(&'static Item) -> bool>, reseter: Runnable, updater: Runnable, hider: Runnable) {
        let s = &self.s;
        *s.original_stacks.borrow_mut() = stacks;
        *s.validator.borrow_mut() = validator;
        *s.resetter.borrow_mut() = reseter;
        *s.updater.borrow_mut() = updater;
        s.capacity.set(capacity);
        *s.total.borrow_mut() = total;
        *s.hider.borrow_mut() = Some(hider);
        Self::reseed(s);
        self.dialog.show();
    }

    /// `setup()`
    fn setup(_dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        let Some(items) = s.items.borrow().clone() else { return };
        items.clear_children();
        items.left();
        let bsize = 40.0;

        let mut i = 0;

        let stacks = s.stacks.borrow().clone();
        for stack in stacks {
            let s2 = s.clone();
            items
                .table_background_cons(Some(Tex::pane()), move |t| {
                    t.margin(4.0).margin_right(8.0).left();
                    {
                        let (st, s3) = (stack.clone(), s2.clone());
                        t.button_style(
                            "-",
                            Styles::flatt(),
                            Some(Rc::new(move || {
                                {
                                    let mut x = st.borrow_mut();
                                    x.amount = (x.amount - Self::step(x.amount)).max(0);
                                }
                                (s3.updater.borrow().clone())();
                            })),
                        )
                        .size(bsize);
                    }

                    {
                        let (st, s3) = (stack.clone(), s2.clone());
                        t.button_style(
                            "+",
                            Styles::flatt(),
                            Some(Rc::new(move || {
                                {
                                    let mut x = st.borrow_mut();
                                    x.amount = (x.amount + Self::step(x.amount)).min(s3.capacity.get());
                                }
                                (s3.updater.borrow().clone())();
                            })),
                        )
                        .size(bsize);
                    }

                    {
                        let (st, s3) = (stack.clone(), s2.clone());
                        t.button_icon_style(
                            Icon::pencil(),
                            Styles::flati(),
                            Rc::new(move || {
                                let (st, s4) = (st.clone(), s3.clone());
                                let (name, amount) = {
                                    let x = st.borrow();
                                    (x.item.localized_name.borrow().clone(), x.amount)
                                };
                                Vars::ui().show_text_input_numeric(
                                    "@configure",
                                    &name,
                                    10,
                                    &amount.to_string(),
                                    true,
                                    Rc::new(move |str_: String| {
                                        if Strings::can_parse_positive_int(&str_) {
                                            let amount = Strings::parse_int(&str_);
                                            if amount >= 0 && amount <= s4.capacity.get() {
                                                st.borrow_mut().amount = amount;
                                                (s4.updater.borrow().clone())();
                                                return;
                                            }
                                        }
                                        Vars::ui().show_info(&Core::bundle().format("configure.invalid", &[arc_core::rt::message_format::FmtArg::Long(s4.capacity.get() as i64)]));
                                    }),
                                );
                            }),
                        )
                        .size(bsize);
                    }

                    let icon = stack.borrow().item.ui_icon.borrow().clone();
                    if let Some(icon) = icon {
                        t.image_region(&icon).size(8.0 * 3.0).pad_right(4.0).pad_left(4.0);
                    }
                    let st = stack.clone();
                    t.label(Rc::new(move || st.borrow().amount.to_string())).left().width(90.0);
                })
                .pad(2.0)
                .left()
                .fill_x();

            i += 1;
            if i % 2 == 0 || (Vars::mobile() && Core::graphics().is_portrait()) {
                items.row();
            }
        }
    }

    /// `reseed()`
    fn reseed(s: &Rc<State>) {
        let original = s.original_stacks.borrow().clone();
        let mut stacks: Vec<ItemStack> = original.borrow().clone();
        let validator = s.validator.borrow().clone();
        let present: Vec<i32> = stacks.iter().map(|st| st.item.id.get() as i32).collect();
        for c in Vars::content().items() {
            if validator(c) && !c.is_hidden() && !present.contains(&(c.id.get() as i32)) {
                stacks.push(ItemStack::new(c, 0));
            }
        }
        stacks.sort_by_key(|st| st.item.id.get());
        *s.stacks.borrow_mut() = stacks.into_iter().map(|st| Rc::new(RefCell::new(st))).collect();
    }

    /// `step(int amount)`
    fn step(amount: i32) -> i32 {
        if amount < 1000 {
            100
        } else if amount < 2000 {
            200
        } else if amount < 5000 {
            500
        } else {
            1000
        }
    }
}

impl Default for LoadoutDialog {
    fn default() -> Self {
        Self::new()
    }
}
