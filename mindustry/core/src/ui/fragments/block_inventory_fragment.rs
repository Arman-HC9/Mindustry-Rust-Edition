// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/BlockInventoryFragment.java

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::event::click_listener::{ClickListener, ClickListenerT};
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::time::Time;

use crate::core::ui::UI;
use crate::game::event_type::{WithdrawEvent, WorldLoadEvent};
use crate::gen_::{Buildingc, Call, Tex};
use crate::type_::item::Item;
use crate::vars::Vars;

const HOLD_WITHDRAW: f32 = 20.0;
const HOLD_SHRINK: f32 = 120.0;

/// `BlockInventoryFragment`
pub struct BlockInventoryFragment {
    table: Rc<Table>,
    build: RefCell<Option<Rc<dyn Buildingc>>>,
    hold_time: Cell<f32>,
    empty_time: Cell<f32>,
    holding: Cell<bool>,
    held: Cell<bool>,
    shrink_hold_times: RefCell<Vec<f32>>,
    last_item: Cell<Option<&'static Item>>,
}

/// The click listener of an item image (anonymous `ClickListener` subclass).
struct ItemClickListener {
    click: ClickListener,
    frag: Weak<BlockInventoryFragment>,
    item: &'static Item,
}

impl InputListener for ItemClickListener {
    arc_core::click_listener_input!(all);
}

impl ItemClickListener {
    fn valid_click(&self, f: &BlockInventoryFragment) -> bool {
        f.can_pick(self.item) && f.build.borrow().as_ref().is_some_and(|b| b.is_valid() && b.items().as_ref().is_some_and(|i| i.has(self.item)))
    }
}

impl ClickListenerT for ItemClickListener {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &InputEvent, _x: f32, _y: f32) {
        let Some(f) = self.frag.upgrade() else { return };
        if !self.valid_click(&f) || f.held.get() {
            return;
        }

        // take all
        f.last_item.set(Some(self.item));
        let amount = f.build.borrow().as_ref().and_then(|b| b.items().as_ref().map(|i| i.get(self.item))).unwrap_or(0);
        f.take_item(amount);
    }
}

impl BlockInventoryFragment {
    /// `new BlockInventoryFragment()`
    pub fn new() -> Rc<BlockInventoryFragment> {
        let f = Rc::new(BlockInventoryFragment {
            table: Table::create(),
            build: RefCell::new(None),
            hold_time: Cell::new(0.0),
            empty_time: Cell::new(0.0),
            holding: Cell::new(false),
            held: Cell::new(false),
            shrink_hold_times: RefCell::new(vec![0.0; Vars::content().items().len()]),
            last_item: Cell::new(None),
        });
        let w = Rc::downgrade(&f);
        std::mem::forget(Events::on(move |_: &WorldLoadEvent| {
            if let Some(f) = w.upgrade() {
                f.hide();
            }
        }));
        f
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        self.table.set_name(Some("inventory"));
        self.table.set_transform(true);
        parent.set_transform(true);
        parent.add_child(self.table.clone());
    }

    /// `showFor(Building t)`
    pub fn show_for(this: &Rc<BlockInventoryFragment>, t: Rc<dyn Buildingc>) {
        if this.build.borrow().as_ref().is_some_and(|b| Rc::ptr_eq(b, &t)) {
            this.hide();
            return;
        }
        *this.build.borrow_mut() = Some(t.clone());
        Call::request_block_snapshot(t.pos());
        if !t.block().is_accessible() || t.items().as_ref().is_none_or(|i| i.total() == 0) {
            return;
        }
        Self::rebuild(this, true);
    }

    /// The building whose items are shown.
    pub fn current(&self) -> Option<Rc<dyn Buildingc>> {
        self.build.borrow().clone()
    }

    /// `hide()`
    pub fn hide(&self) {
        let t = self.table.clone();
        self.table.actions(vec![
            Actions::scale_to_interp(0.0, 1.0, 0.06, Some(&arc_core::math::interp::pow3Out)) as _,
            Actions::run(Rc::new(move || {
                t.clear_children();
                t.clear_listeners();
                t.update_none();
            })) as _,
            Actions::visible(false) as _,
        ]);
        self.table.set_touchable(Touchable::disabled);
        *self.build.borrow_mut() = None;
    }

    fn can_pick(&self, item: &'static Item) -> bool {
        let player = Vars::player();
        let Some(build) = self.build.borrow().clone() else { return false };
        !player.dead() && player.unit().is_some_and(|u| u.accepts_item(item)) && !Vars::state().is_paused() && player.within_pos(&*build, Vars::itemTransferRange)
    }

    /// `takeItem(int requested)`
    fn take_item(&self, requested: i32) {
        let Some(build) = self.build.borrow().clone() else { return };
        let Some(last) = self.last_item.get() else { return };
        if !build.can_withdraw() {
            return;
        }

        // take everything
        let player = Vars::player();
        let Some(unit) = player.unit() else { return };
        let amount = requested.min(unit.max_accepted(last));

        if amount > 0 {
            Call::request_item(Some(player.clone()), Some(build.clone()), Some(last), amount);
            self.holding.set(false);
            self.hold_time.set(0.0);
            self.held.set(true);

            if Vars::net().client() {
                Events::fire(&WithdrawEvent { tile: build, player, item: last, amount });
            }
        }
    }

    /// `rebuild(boolean actions)`
    fn rebuild(this: &Rc<BlockInventoryFragment>, actions: bool) {
        let container: Rc<RefCell<HashSet<usize>>> = Rc::new(RefCell::new(HashSet::new()));
        let items = Vars::content().items();

        this.shrink_hold_times.borrow_mut().iter_mut().for_each(|t| *t = 0.0);
        this.hold_time.set(0.0);
        this.empty_time.set(0.0);

        let table = &this.table;
        table.clear_children();
        table.clear_actions();
        table.background(Some(Tex::inventory()));
        table.set_touchable(Touchable::enabled);
        {
            let (w, container) = (Rc::downgrade(this), container.clone());
            table.update(Rc::new(move || {
                let Some(this) = w.upgrade() else { return };
                let build = this.build.borrow().clone();
                match build {
                    Some(build) if !Vars::state().is_menu() && build.is_valid() && build.block().is_accessible() && this.empty_time.get() < HOLD_SHRINK => {
                        if build.items().as_ref().is_some_and(|i| i.total() == 0) {
                            this.empty_time.set(this.empty_time.get() + Time::get().delta);
                        } else {
                            this.empty_time.set(0.0);
                        }

                        if this.holding.get() && this.last_item.get().is_some() {
                            this.hold_time.set(this.hold_time.get() + Time::get().delta);
                            if this.hold_time.get() >= HOLD_WITHDRAW {
                                this.hold_time.set(0.0);

                                // take one when held
                                this.take_item(1);
                            }
                        }

                        this.update_table_position();
                        if build.block().has_items.get() {
                            let mut dirty = false;
                            let items = Vars::content().items();
                            let mut sht = this.shrink_hold_times.borrow_mut();
                            if sht.len() != items.len() {
                                *sht = vec![0.0; items.len()];
                            }

                            for (i, item) in items.iter().enumerate() {
                                let has = build.items().as_ref().is_some_and(|m| m.has(item));
                                let had = container.borrow().contains(&i);
                                if has {
                                    sht[i] = 0.0;
                                    dirty |= !had;
                                } else if had {
                                    sht[i] += Time::get().delta;
                                    dirty |= sht[i] >= HOLD_SHRINK;
                                }
                            }
                            drop(sht);
                            if dirty {
                                Self::rebuild(&this, false);
                            }
                        }

                        if this.table.get_children().is_empty() {
                            this.hide();
                        }
                    }
                    _ => this.hide(),
                }
            }));
        }

        let (cols, mut row) = (3, 0);

        table.margin(4.0);
        table.defaults().size(8.0 * 5.0).pad(4.0);

        let build = this.build.borrow().clone().expect("build");
        if build.block().has_items.get() {
            for (i, item) in items.iter().enumerate() {
                let item: &'static Item = item;
                if !build.items().as_ref().is_some_and(|m| m.has(item)) {
                    continue;
                }

                container.borrow_mut().insert(i);

                let w = Rc::downgrade(this);
                let w_can = w.clone();
                let b2 = Rc::downgrade(&build);
                let image = Self::item_image(
                    crate::ctype::unlockable_content::UnlockableExt::unlockable_part(item).ui_icon.borrow().clone().unwrap_or_default(),
                    Rc::new(move || match b2.upgrade() {
                        Some(b) if b.is_valid() => Self::round(b.items().as_ref().map_or(0, |m| m.get(item)) as f32),
                        _ => String::new(),
                    }),
                );
                image.add_listener(Rc::new(HandCursorListener::new_enabled(
                    Rc::new(move || w_can.upgrade().is_some_and(|f| f.can_pick(item))),
                    true,
                )));

                let listener = Rc::new(ItemClickListener { click: ClickListener::new(), frag: w, item });
                image.add_listener(listener);
                table.add_ref(image);

                row += 1;
                if (row - 1) % cols == cols - 1 {
                    table.row();
                }
            }
        }

        if row == 0 {
            table.set_size(0.0, 0.0);
        }

        this.update_table_position();

        table.set_visible(true);

        if actions {
            table.set_scale(0.0, 1.0);
            table.actions(vec![Actions::scale_to_interp(1.0, 1.0, 0.07, Some(&arc_core::math::interp::pow3Out)) as _]);
        } else {
            table.set_scale(1.0, 1.0);
        }
    }

    /// `round(float f)`
    fn round(f: f32) -> String {
        let f = f as i32 as f32;
        if f >= 1000000.0 {
            format!("{}[gray]{}", (f / 1000000.0) as i32, UI::millions())
        } else if f >= 1000.0 {
            format!("{}{}", (f / 1000.0) as i32, UI::thousands())
        } else {
            format!("{}", f as i32)
        }
    }

    /// `updateTablePosition()`
    fn update_table_position(&self) {
        let Some(build) = self.build.borrow().clone() else { return };
        let ts = Vars::tilesize as f32;
        let half = build.block().size.get() as f32 * ts / 2.0;
        let v = Core::input().mouse_screen(build.x() + half, build.y() + half);
        self.table.pack();
        let scene = Core::scene();
        self.table.set_position_align(v.x - scene.margin_left.get(), v.y - scene.margin_bottom.get(), if build.block().diagonal_config_inventory.get() { Align::bottomLeft } else { Align::topLeft });
    }

    /// `itemImage(TextureRegion region, Prov<CharSequence> text)`
    fn item_image(region: arc_core::graphics::g2d::texture_region::TextureRegion, text: Rc<dyn Fn() -> String>) -> ElementRef {
        let t = Table::create();
        t.left().bottom();
        t.label(text);

        let stack = Stack::new(vec![Image::new_region(&region) as ElementRef, t as ElementRef]);
        stack as ElementRef
    }
}
