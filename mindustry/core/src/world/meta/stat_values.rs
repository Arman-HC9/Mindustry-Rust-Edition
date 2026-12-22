// port of: Mindustry-160.8/core/src/mindustry/world/meta/StatValues.java


//! Utilities for displaying certain stats in a table.
//!
//! Port notes: a `StatValue` is an `Rc<dyn StatValue>` (Java lambdas).

use std::fmt::Display;
use std::rc::Rc;

use arc_core::scene::ui::layout::table::Table;
use arc_core::math::mathf::Mathf;
use arc_core::util::strings::Strings;

use crate::world::meta::stat_unit::StatUnit;
use crate::world::meta::stat_value::StatValue;

pub type StatValueRef = Rc<dyn StatValue>;

pub struct StatValues;

impl StatValues {
    /// `string(String value, Object... args)`
    pub fn string(value: &str, args: &[&dyn Display]) -> StatValueRef {
        let result = Strings::format(value, args);
        Rc::new(move |table: &Rc<Table>| {
            table.add_str(&result);
        })
    }

    pub fn bool(value: bool) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.add_str(if !value { "@no" } else { "@yes" });
        })
    }

    pub fn fix_value(value: f32) -> String {
        Strings::auto_fixed(value, 3)
    }

    pub fn squared(value: f32, unit: &'static StatUnit) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            let fixed = Self::fix_value(value);
            table.add_str(&format!("{fixed}x{fixed}"));
            table.add_str(&format!("{}{}", if unit.space { " " } else { "" }, unit.localized()));
        })
    }

    /// `number(float value, StatUnit unit, boolean merge)`
    pub fn number_merge(value: f32, unit: &'static StatUnit, merge: bool) -> StatValueRef {
        Self::labels(unit, Self::fix_value(value), merge)
    }

    /// `number(float value, StatUnit unit)`
    pub fn number(value: f32, unit: &'static StatUnit) -> StatValueRef {
        Self::number_merge(value, unit, false)
    }

    /// `multiplierModifier(float value, StatUnit unit, boolean merge)`
    pub fn multiplier_modifier_merge(value: f32, unit: &'static StatUnit, merge: bool) -> StatValueRef {
        Self::labels(unit, mult_stat(value), merge)
    }

    /// `multiplierModifier(float value, StatUnit unit)`
    pub fn multiplier_modifier_unit(value: f32, unit: &'static StatUnit) -> StatValueRef {
        Self::multiplier_modifier_merge(value, unit, true)
    }

    /// `multiplierModifier(float value)`
    pub fn multiplier_modifier(value: f32) -> StatValueRef {
        Self::multiplier_modifier_unit(value, StatUnit::multiplier())
    }

    /// `percentModifier(float value, StatUnit unit, boolean merge)`
    pub fn percent_modifier_merge(value: f32, unit: &'static StatUnit, merge: bool) -> StatValueRef {
        Self::labels(unit, ammo_stat((value - 1.0) * 100.0), merge)
    }

    /// `percentModifier(float value, StatUnit unit)`
    pub fn percent_modifier_unit(value: f32, unit: &'static StatUnit) -> StatValueRef {
        Self::percent_modifier_merge(value, unit, true)
    }

    /// `percentModifier(float value)`
    pub fn percent_modifier(value: f32) -> StatValueRef {
        Self::percent_modifier_unit(value, StatUnit::percent())
    }

    /// The shared body of number/multiplierModifier/percentModifier: icon + value, then the unit.
    fn labels(unit: &'static StatUnit, value: String, merge: bool) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            let l1 = format!("{}{value}", unit.icon.borrow().as_ref().map(|i| format!("{i} ")).unwrap_or_default());
            let l2 = format!("{}{}", if unit.space { " " } else { "" }, unit.localized());
            if merge {
                table.add_str(&format!("{l1}{l2}")).left();
            } else {
                table.add_str(&l1).left();
                table.add_str(&l2).left();
            }
        })
    }
}

fn ammo_stat(val: f32) -> String {
    format!("{}{}", if val > 0.0 { "[stat]+" } else { "[negstat]" }, Strings::auto_fixed(val, 1))
}

fn mult_stat(val: f32) -> String {
    format!("{}{}", if val >= 1.0 { "[stat]" } else { "[negstat]" }, Strings::auto_fixed(val, 2))
}

// ---- content values ----

use std::cell::{Cell as StdCell, RefCell};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::scene::element::{Element, ElementExt, ElementRef};
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::cell::Cell;
use arc_core::scene::ui::layout::stack::Stack;
use arc_core::util::scaling::Scaling;

use crate::core::ui::UI;
use crate::ctype::unlockable_content::{UnlockableExt, UnlockableT};
use crate::gen_::Icon;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::liquid::LiquidT;
use crate::type_::liquid_stack::LiquidStack;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::block::BlockT;

type ItemFilter = Rc<dyn Fn(&'static Item) -> bool>;
type LiquidFilter = Rc<dyn Fn(&'static dyn LiquidT) -> bool>;

fn region_of(c: &dyn UnlockableT) -> TextureRegion {
    c.unlockable_part().ui_icon.borrow().clone().unwrap_or_default()
}

fn name_of(c: &dyn UnlockableT) -> String {
    c.unlockable_part().localized_name.borrow().clone()
}

impl StatValues {
    /// `liquid(Liquid liquid, float amount, boolean perSecond)`
    pub fn liquid(liquid: &'static dyn LiquidT, amount: f32, per_second: bool) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.add(Self::display_liquid(liquid, amount, per_second)).left();
        })
    }

    /// `liquids(Boolf<Liquid> filter, float amount, boolean perSecond)`
    pub fn liquids_filter(filter: LiquidFilter, amount: f32, per_second: bool) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            let list: Vec<_> = Vars::content().liquids().into_iter().filter(|i| filter(*i) && i.unlocked_now() && !i.is_hidden()).collect();

            for i in 0..list.len() {
                table.add(Self::display_liquid(list[i], amount, per_second)).pad_right(5.0);

                if i != list.len() - 1 {
                    table.add_str("/");
                }
            }
        })
    }

    /// `liquids(float timePeriod, LiquidStack... stacks)`
    pub fn liquids(time_period: f32, stacks: Vec<LiquidStack>) -> StatValueRef {
        Self::liquids_per_second(time_period, true, stacks)
    }

    /// `liquids(float timePeriod, boolean perSecond, LiquidStack... stacks)`
    pub fn liquids_per_second(time_period: f32, per_second: bool, stacks: Vec<LiquidStack>) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            for stack in &stacks {
                table.add(Self::display_liquid(stack.liquid, stack.amount * (60.0 / time_period), per_second)).pad_right(5.0);
            }
        })
    }

    /// `items(ItemStack... stacks)`
    pub fn items_stacks(stacks: Vec<ItemStack>) -> StatValueRef {
        Self::items(true, stacks)
    }

    /// `items(boolean displayName, ItemStack... stacks)`
    pub fn items(display_name: bool, stacks: Vec<ItemStack>) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            for stack in &stacks {
                table.add(Self::display_item_name(stack.item, stack.amount, display_name)).pad_right(5.0);
            }
        })
    }

    /// `items(float timePeriod, ItemStack... stacks)`
    pub fn items_period(time_period: f32, stacks: Vec<ItemStack>) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            for stack in &stacks {
                table.add(Self::display_item_period(stack.item, stack.amount, time_period, true)).pad_right(5.0);
            }
        })
    }

    /// `items(Boolf<Item> filter)`
    pub fn items_filter(filter: ItemFilter) -> StatValueRef {
        Self::items_period_filter(-1.0, filter)
    }

    /// `items(float timePeriod, Boolf<Item> filter)`
    pub fn items_period_filter(time_period: f32, filter: ItemFilter) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            let list: Vec<_> = Vars::content().items().into_iter().filter(|i| filter(i) && i.unlocked_now() && !i.is_hidden()).collect();

            for i in 0..list.len() {
                let item = list[i];

                table.add(if time_period <= 0.0 { Self::display_item(item) } else { Self::display_item_period(item, 1, time_period, true) }).pad_right(5.0);

                if i != list.len() - 1 {
                    table.add_str("/");
                }
            }
        })
    }

    /// `displayLiquid(Liquid liquid, float amount, boolean perSecond)`
    pub fn display_liquid(liquid: &'static dyn LiquidT, amount: f32, per_second: bool) -> Rc<Table> {
        let t = Table::create();

        let img = Image::new_region(&region_of(liquid));
        img.set_scaling(Scaling::fit);
        let mut elems: Vec<ElementRef> = vec![img];
        if amount != 0.0 {
            let t2 = Table::create();
            t2.left().bottom();
            t2.add_str(&Strings::auto_fixed(amount, 3)).style(Some(&*Styles::outline_label() as &dyn std::any::Any));
            elems.push(t2);
        }
        let stack = Stack::new(elems);
        let pad = 3.0 + if amount != 0.0 { (Strings::auto_fixed(amount, 3).len() as f32 - 1.0) * 10.0 } else { 0.0 };
        t.add(stack).size(Vars::iconMed).pad_right(pad).with(|s| {
            Self::with_tooltip(&(s.clone() as ElementRef), Some(liquid), false);
        });

        if per_second && amount != 0.0 {
            t.add_str(&StatUnit::perSecond().localized()).pad_left(2.0).pad_right(5.0).color(&Color::lightGray).style(Some(&*Styles::outline_label() as &dyn std::any::Any));
        }

        t.add_str(&name_of(liquid));

        t
    }

    /// `withTooltip(T element, UnlockableContent content, boolean tooltip)`
    pub fn with_tooltip(element: &ElementRef, content: Option<&'static dyn UnlockableT>, tooltip: bool) {
        if let Some(content) = content {
            if !Vars::mobile() {
                if tooltip {
                    element.add_listener(arc_core::scene::ui::tooltip::Tooltips::get_instance().create_mobile(&name_of(content), Vars::mobile()));
                }
                element.add_listener(Rc::new(arc_core::scene::event::hand_cursor_listener::HandCursorListener::new_enabled(Rc::new(move || !content.is_hidden()), true)));
            }
            element.clicked(Rc::new(move || {
                if !content.is_hidden() {
                    if let Some(c) = Vars::ui().content.borrow().as_ref() {
                        c.show(content);
                    }
                }
            }));
        }
    }

    /// `withTooltip(T element, UnlockableContent content)`
    pub fn with_tooltip_default(element: &ElementRef, content: Option<&'static dyn UnlockableT>) {
        Self::with_tooltip(element, content, false);
    }

    /// Displays the chance for status effects
    /// `statusText(StatusEffect status, float duration, float chance)`
    pub fn status_text(status: &'static crate::type_::status_effect::StatusEffect, duration: f32, chance: f32) -> String {
        let u: &dyn UnlockableT = status;
        format!(
            "{}{}[stat]{}{}",
            if chance < 1.0 { Core::bundle().format("stat.chance", &[arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(chance * 100.0, 4))]) } else { String::new() },
            if u.has_emoji() { format!("{} ", u.emoji()) } else { String::new() },
            name_of(u),
            if status.reactive.get() {
                String::new()
            } else {
                format!("[lightgray] ~ [stat]{}[lightgray] {}", Strings::auto_fixed(duration / 60.0, 1), Core::bundle().get("unit.seconds"))
            }
        )
    }

    /// Displays an item with a specified amount.
    /// `stack(TextureRegion region, float amount, UnlockableContent content, boolean tooltip)`
    fn stack_region(region: &TextureRegion, amount: f32, content: Option<&'static dyn UnlockableT>, tooltip: bool) -> Rc<Stack> {
        let stack = Stack::new(vec![]);

        let region2 = region.clone();
        stack.add(Table::create_cons(move |o| {
            o.left();
            o.add(Image::new_region(&region2)).size(32.0).scaling(Scaling::fit);
        }));

        if amount != 0.0 {
            stack.add(Table::create_cons(move |t| {
                t.left().bottom();
                let text = if amount >= 1000.0 || Mathf::equal(amount, amount as i32 as f32) { UI::format_amount(amount as i32 as i64) } else { arc_core::rt::java::float_to_string(amount) };
                t.add_str(&text).name("stack amount").style(Some(&*Styles::outline_label() as &dyn std::any::Any));
                t.pack();
            }));
        }

        Self::with_tooltip(&(stack.clone() as ElementRef), content, tooltip);

        stack
    }

    /// `stack(ItemStack stack)`
    pub fn stack(stack: &ItemStack) -> Rc<Stack> {
        Self::stack_region(&region_of(stack.item), stack.amount as f32, Some(stack.item), true)
    }

    /// `stack(UnlockableContent item, int amount)`
    pub fn stack_content(item: &'static dyn UnlockableT, amount: i32) -> Rc<Stack> {
        Self::stack_region(&region_of(item), amount as f32, Some(item), true)
    }

    /// `stack(UnlockableContent item, int amount, boolean tooltip)`
    pub fn stack_content_tooltip(item: &'static dyn UnlockableT, amount: i32, tooltip: bool) -> Rc<Stack> {
        Self::stack_region(&region_of(item), amount as f32, Some(item), tooltip)
    }

    /// `stack(UnlockableContent item, float amount, boolean tooltip)`
    pub fn stack_content_float(item: &'static dyn UnlockableT, amount: f32, tooltip: bool) -> Rc<Stack> {
        Self::stack_region(&region_of(item), amount, Some(item), tooltip)
    }

    /// `stack(Item item)`
    pub fn stack_item(item: &'static Item) -> Rc<Stack> {
        Self::stack_region(&region_of(item), 0.0, Some(item), true)
    }

    /// `displayItem(Item item)`
    pub fn display_item(item: &'static Item) -> Rc<Table> {
        Self::display_item_amount(item, 0)
    }

    /// `displayItem(Item item, int amount, boolean showName)`
    pub fn display_item_name(item: &'static Item, amount: i32, show_name: bool) -> Rc<Table> {
        let t = Table::create();
        t.add(Self::stack_content_tooltip(item, amount, !show_name));
        if show_name {
            t.add_str(&name_of(item)).pad_left(if 4 + amount > 99 { 4.0 } else { 0.0 });
        }
        t
    }

    /// `displayItem(Item item, int amount)`
    pub fn display_item_amount(item: &'static Item, amount: i32) -> Rc<Table> {
        Self::display_item_name(item, amount, true)
    }

    /// Displays the item with a "/sec" qualifier based on the time period, in ticks.
    /// `displayItem(Item item, int amount, float timePeriod, boolean showName)`
    pub fn display_item_period(item: &'static Item, amount: i32, time_period: f32, show_name: bool) -> Rc<Table> {
        let t = Table::create();
        t.add(Self::stack_content_tooltip(item, amount, !show_name));
        t.add_str(&format!(
            "{}[lightgray]{}{}",
            if show_name { format!("{}\n", name_of(item)) } else { String::new() },
            Strings::auto_fixed(amount as f32 / (time_period / 60.0), 3),
            StatUnit::perSecond().localized()
        ))
        .pad_left(2.0)
        .pad_right(5.0)
        .style(Some(&*Styles::outline_label() as &dyn std::any::Any));
        t
    }

    /// `displayItem(Item item, float amount, float timePeriod, boolean showName)`
    pub fn display_item_float(item: &'static Item, amount: f32, time_period: f32, show_name: bool) -> Rc<Table> {
        let t = Table::create();
        t.add(Self::stack_content_float(item, amount, !show_name));
        t.add_str(&format!(
            "{}[lightgray]{}{}",
            if show_name { format!("{}\n", name_of(item)) } else { String::new() },
            Strings::auto_fixed(amount / (time_period / 60.0), 3),
            StatUnit::perSecond().localized()
        ))
        .pad_left(8.0)
        .pad_right(5.0)
        .style(Some(&*Styles::outline_label() as &dyn std::any::Any));
        t
    }

    /// `displayItemPercent(Item item, int percent, boolean showName)`
    pub fn display_item_percent(item: &'static Item, percent: i32, show_name: bool) -> Rc<Table> {
        let t = Table::create();
        t.add(Self::stack_content_tooltip(item, 0, !show_name));
        t.add_str(&format!("{}[lightgray]{}%", if show_name { format!("{}\n", name_of(item)) } else { String::new() }, percent))
            .pad_left(2.0)
            .pad_right(5.0)
            .style(Some(&*Styles::outline_label() as &dyn std::any::Any));
        t
    }

    /// `content(UnlockableContent content)`
    pub fn content(content: &'static dyn UnlockableT) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.add(Image::new_region(&region_of(content))).size(Vars::iconSmall).pad_right(3.0);
            table.add_str(&name_of(content)).pad_right(3.0);
        })
    }

    /// `blockEfficiency(Block floor, float multiplier, boolean startZero)`
    pub fn block_efficiency(floor: &'static dyn BlockT, multiplier: f32, start_zero: bool) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            let img = Image::new_region(&region_of(floor));
            img.set_scaling(Scaling::fit);
            let t = Table::create_cons(|t| {
                t.top().right();
                t.add_str(&format!("{}{}%", if multiplier < 0.0 { "[scarlet]" } else if start_zero { "[accent]" } else { "[accent]+" }, (multiplier * 100.0) as i32))
                    .style(Some(&*Styles::outline_label() as &dyn std::any::Any));
            });
            table.stack(vec![img, t]).max_size(64.0);
        })
    }

    /// `content(Seq<T> list, Boolf<T> check, String noneText)`
    pub fn content_list(list: Vec<&'static dyn UnlockableT>, check: Rc<dyn Fn(&'static dyn UnlockableT) -> bool>, none_text: &str) -> StatValueRef {
        let none_text = none_text.to_string();
        Rc::new(move |table: &Rc<Table>| {
            table.table_cons(|l| {
                l.left();

                let mut any = false;
                for i in 0..list.len() {
                    let item = list[i];

                    if !check(item) {
                        continue;
                    }
                    any = true;

                    let icon = region_of(item);
                    if icon.found() {
                        l.image_region(&icon).size(Vars::iconSmall).scaling(Scaling::fit).pad_right(2.0).pad_left(2.0).pad_top(3.0).pad_bottom(3.0).with(|img| {
                            Self::with_tooltip(&(img.clone() as ElementRef), Some(item), false);
                        });
                    }
                    l.add_str(&name_of(item)).left().pad_left(1.0).pad_right(4.0).colspan(if icon.found() { 1 } else { 2 });
                    if i % 5 == 4 {
                        l.row();
                    }
                }

                if !any {
                    l.add_str(&none_text);
                }
            });
        })
    }

    /// `content(Seq<UnlockableContent> list)`
    pub fn content_all(list: Vec<&'static dyn UnlockableT>) -> StatValueRef {
        Self::content_list(list, Rc::new(|_| true), "@none.inmap")
    }

    /// `blocks(Boolf<Block> pred)`
    pub fn blocks_pred(pred: Rc<dyn Fn(&'static dyn BlockT) -> bool>) -> StatValueRef {
        let list: Vec<&'static dyn UnlockableT> = Vars::content().blocks().into_iter().map(|b| b as &dyn UnlockableT).collect();
        Self::content_list(list, Rc::new(move |c| {
            let b: &'static dyn BlockT = Vars::content().blocks().into_iter().find(|b| std::ptr::addr_eq(*b as *const dyn BlockT, c as *const dyn UnlockableT)).expect("block");
            pred(b)
        }), "@none.inmap")
    }

    /// `blocks(Seq<Block> list)`
    pub fn blocks_list(list: Vec<&'static dyn BlockT>) -> StatValueRef {
        Self::content_all(list.into_iter().map(|b| b as &dyn UnlockableT).collect())
    }

    /// `statusEffects(Seq<StatusEffect> list)`
    pub fn status_effects(list: Vec<&'static crate::type_::status_effect::StatusEffect>) -> StatValueRef {
        Self::content_list(list.into_iter().map(|s| s as &dyn UnlockableT).collect(), Rc::new(|_| true), "@none")
    }
}

#[allow(dead_code)]
fn _unused(_: &StdCell<i32>, _: &RefCell<i32>, _: Option<Cell<Table>>, _: &dyn Element, _: &Icon) {}

// ---- boosters, efficiency lists, ammo ----

use arc_core::struct_::object_float_map::ObjectFloatMap;
use crate::entities::abilities::ability::AbilityT;
use crate::type_::unit_type::UnitTypeT;
use crate::type_::weapon::WeaponT;

fn outline_style() -> Rc<arc_core::scene::ui::label::LabelStyle> {
    Styles::outline_label()
}

fn gray_panel_table(c: &Rc<Table>, f: impl FnOnce(&Rc<Table>)) -> Cell<Table> {
    c.table_background_cons(Some(Styles::gray_panel()), f)
}

impl StatValues {
    /// `blocks(Attribute attr, boolean floating, float scale, boolean startZero)`
    pub fn blocks_attr(attr: &'static crate::world::meta::attribute::Attribute, floating: bool, scale: f32, start_zero: bool) -> StatValueRef {
        Self::blocks_attr_floors(attr, floating, scale, start_zero, true)
    }

    /// `blocks(Attribute attr, boolean floating, float scale, boolean startZero, boolean checkFloors)`
    pub fn blocks_attr_floors(attr: &'static crate::world::meta::attribute::Attribute, floating: bool, scale: f32, start_zero: bool, check_floors: bool) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.table_cons(|c| {
                let rebuild: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
                let last_map: Rc<RefCell<Option<Rc<crate::maps::map::Map>>>> = Rc::new(RefCell::new(None));

                let cw = Rc::downgrade(c);
                let f: Rc<dyn Fn()> = Rc::new(move || {
                    let Some(c) = cw.upgrade() else { return };
                    c.clear_children();
                    c.left();

                    if Vars::state().is_game() {
                        let mut blocks: Vec<&'static dyn BlockT> = Vars::content()
                            .blocks()
                            .into_iter()
                            .filter(|block| {
                                let is_floor = block.is_floor();
                                (!check_floors || is_floor)
                                    && Vars::indexer().is_block_present(*block)
                                    && block.block().attributes.borrow_mut().get(attr) != 0.0
                                    && !((is_floor && crate::world::blocks::environment::floor::Floor::of(*block).is_deep()) && !floating)
                            })
                            .collect();
                        blocks.sort_by(|a, b| arc_core::rt::java::float_compare(a.block().attributes.borrow_mut().get(attr), b.block().attributes.borrow_mut().get(attr)).cmp(&0));

                        if !blocks.is_empty() {
                            let mut i = 0;
                            for block in blocks {
                                let v = block.block().attributes.borrow_mut().get(attr) * scale;
                                Self::block_efficiency(block, v, start_zero).display(&c);
                                i += 1;
                                if i % 5 == 0 {
                                    c.row();
                                }
                            }
                        } else {
                            c.add_str("@none.inmap");
                        }
                    } else {
                        c.add_str("@stat.showinmap");
                    }
                });
                *rebuild.borrow_mut() = Some(f.clone());
                f();

                // rebuild when map changes.
                c.update(Rc::new(move || {
                    let current = if Vars::state().is_game() { Vars::state().map.clone() } else { None };
                    let changed = match (&current, &*last_map.borrow()) {
                        (None, None) => false,
                        (Some(a), Some(b)) => !Rc::ptr_eq(a, b),
                        _ => true,
                    };
                    if changed {
                        f();
                        *last_map.borrow_mut() = current;
                    }
                }));
            });
        })
    }

    /// `blocks(Attribute attr, boolean floating, float scaleEff, float scaleAmount, Seq<ItemStack> outputs, float timePeriod, boolean startZero, boolean checkFloors)`
    #[allow(clippy::too_many_arguments)]
    pub fn blocks_attr_outputs(
        attr: &'static crate::world::meta::attribute::Attribute,
        floating: bool,
        scale_eff: f32,
        scale_amount: f32,
        outputs: Option<Vec<ItemStack>>,
        time_period: f32,
        _start_zero: bool,
        check_floors: bool,
    ) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            {
                let cells = table.get_cells();
                if cells.size() > 0 {
                    Cell::<Table>::from_data(cells.peek().clone()).grow_x();
                }
            }
            table.row();

            let outputs = outputs.clone();
            let cols = table.get_columns();
            table
                .table_cons(|c| {
                    let last_map: Rc<RefCell<Option<Rc<crate::maps::map::Map>>>> = Rc::new(RefCell::new(None));
                    let cw = Rc::downgrade(c);
                    let f: Rc<dyn Fn()> = Rc::new(move || {
                        let Some(c) = cw.upgrade() else { return };
                        c.clear_children();
                        c.left();

                        if Vars::state().is_game() {
                            let mut blocks: Vec<&'static dyn BlockT> = Vars::content()
                                .blocks()
                                .into_iter()
                                .filter(|block| {
                                    let is_floor = block.is_floor();
                                    (!check_floors || is_floor)
                                        && Vars::indexer().is_block_present(*block)
                                        && block.block().attributes.borrow_mut().get(attr) != 0.0
                                        && !((is_floor && crate::world::blocks::environment::floor::Floor::of(*block).is_deep()) && !floating)
                                })
                                .collect();
                            blocks.sort_by(|a, b| arc_core::rt::java::float_compare(a.block().attributes.borrow_mut().get(attr), b.block().attributes.borrow_mut().get(attr)).cmp(&0));

                            if !blocks.is_empty() {
                                for block in blocks {
                                    let battr = block.block().attributes.borrow_mut().get(attr);
                                    let outputs = outputs.clone();
                                    gray_panel_table(&c, |b| {
                                        let efficiency = 1.0 + battr * scale_eff;

                                        b.image_region(&region_of(block)).size(40.0).pad(10.0).left().scaling(Scaling::fit);
                                        b.table_cons(|center| {
                                            center.left();

                                            if let Some(outs) = outputs.as_ref().filter(|o| !o.is_empty()) {
                                                for output in outs {
                                                    let scaled = output.amount as f32 * (1.0 + battr * scale_amount);

                                                    center
                                                        .table_cons(|it| {
                                                            it.left();
                                                            it.add(Self::display_item_float(output.item, scaled, time_period / efficiency, true)).left().pad_left(6.0);
                                                        })
                                                        .pad_right(8.0);
                                                }
                                            } else {
                                                center.add_str("@none");
                                            }
                                        })
                                        .left()
                                        .grow();
                                        b.add_str(&format!(
                                            "{}{}",
                                            if efficiency < 1.0 { "[negstat]" } else { "[stat]" },
                                            Core::bundle().format("stat.efficiency", &[arc_core::rt::message_format::FmtArg::Str(Self::fix_value(efficiency * 100.0))])
                                        ))
                                        .right()
                                        .pad(10.0)
                                        .pad_right(15.0);
                                    })
                                    .grow_x()
                                    .pad(5.0)
                                    .row();
                                }
                            } else {
                                c.add_str("@none.inmap");
                            }
                        } else {
                            c.add_str("@stat.showinmap");
                        }
                    });
                    f();

                    // rebuild when map changes.
                    c.update(Rc::new(move || {
                        let current = if Vars::state().is_game() { Vars::state().map.clone() } else { None };
                        let changed = match (&current, &*last_map.borrow()) {
                            (None, None) => false,
                            (Some(a), Some(b)) => !Rc::ptr_eq(a, b),
                            _ => true,
                        };
                        if changed {
                            f();
                            *last_map.borrow_mut() = current;
                        }
                    }));
                })
                .grow_x()
                .colspan(cols)
                .row();
        })
    }

    /// `drillables(float drillTime, float drillMultiplier, float size, ObjectFloatMap<Item> multipliers, Boolf<Block> filter)`
    pub fn drillables(drill_time: f32, drill_multiplier: f32, size: f32, multipliers: Option<ObjectFloatMap<&'static Item>>, filter: Rc<dyn Fn(&'static dyn BlockT) -> bool>) -> StatValueRef {
        let multipliers = multipliers.map(Rc::new);
        Rc::new(move |table: &Rc<Table>| {
            table.row();
            let multipliers = multipliers.clone();
            let filter = filter.clone();
            table
                .table_cons(move |c| {
                    let mut i = 0;
                    for block in Vars::content().blocks() {
                        if !filter(block) {
                            continue;
                        }
                        let item = block.block().item_drop.get().expect("itemDrop");
                        let multipliers = multipliers.clone();

                        gray_panel_table(c, |b| {
                            b.image_region(&region_of(block)).size(40.0).pad(10.0).left().scaling(Scaling::fit);
                            b.table_cons(|info| {
                                info.left();
                                info.add_str(&name_of(block)).left().row();
                                info.add_str(&UnlockableExt::emoji(item)).with(|l| Self::with_tooltip_default(&(l.clone() as ElementRef), Some(item))).left();
                            })
                            .grow();
                            if let Some(m) = &multipliers {
                                b.add_str(&format!(
                                    "{}{}",
                                    Strings::auto_fixed(60.0 / ((drill_time + drill_multiplier * item.hardness.get() as f32).max(drill_time) / m.get_or(&item, 1.0)) * size, 2),
                                    StatUnit::perSecond().localized()
                                ))
                                .right()
                                .pad(10.0)
                                .pad_right(15.0)
                                .color(&Color::lightGray);
                            }
                        })
                        .grow_x()
                        .pad(5.0);
                        i += 1;
                        if i % 2 == 0 {
                            c.row();
                        }
                    }
                })
                .grow_x()
                .colspan(table.get_columns());
        })
    }

    /// `boosters(float reload, float maxUsed, float multiplier, boolean baseReload, Boolf<Liquid> filter)`
    pub fn boosters(reload: f32, max_used: f32, multiplier: f32, base_reload: bool, filter: LiquidFilter) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.row();
            let filter = filter.clone();
            let cols = table.get_columns();
            table
                .table_cons(move |c| {
                    for liquid in Vars::content().liquids() {
                        if !filter(liquid) {
                            continue;
                        }

                        gray_panel_table(c, |b| {
                            b.image_region(&region_of(liquid)).size(40.0).pad(10.0).left().scaling(Scaling::fit).with(|i| Self::with_tooltip(&(i.clone() as ElementRef), Some(liquid), false));
                            b.table_cons(|info| {
                                info.add_str(&name_of(liquid)).left().row();
                                info.add_str(&format!("{}{}", Strings::auto_fixed(max_used * 60.0, 2), StatUnit::perSecond().localized())).left().color(&Color::lightGray);
                            });

                            b.table_cons(|bt| {
                                bt.right().defaults().pad_right(3.0).left();

                                let heat = liquid.liquid().heat_capacity.get();
                                let reload_rate = (if base_reload { 1.0 } else { 0.0 }) + max_used * multiplier * heat;
                                let standard_reload = if base_reload { reload } else { reload / (max_used * multiplier * 0.4) };
                                let result = standard_reload / (reload / reload_rate);
                                bt.add_str(&Core::bundle().format("bullet.reload", &[arc_core::rt::message_format::FmtArg::Str(Strings::auto_fixed(result * 100.0, 2))])).pad(5.0);
                            })
                            .right()
                            .grow()
                            .pad(10.0)
                            .pad_right(15.0);
                        })
                        .grow_x()
                        .pad(5.0)
                        .row();
                    }
                })
                .grow_x()
                .colspan(cols);
            table.row();
        })
    }

    /// `itemEffMultiplier(Floatf<Item> efficiency, float timePeriod, Boolf<Item> filter)`
    pub fn item_eff_multiplier(efficiency: Rc<dyn Fn(&'static Item) -> f32>, time_period: f32, filter: ItemFilter) -> StatValueRef {
        Self::item_eff_multiplier_durations(efficiency, time_period, filter, None)
    }

    /// `itemEffMultiplier(Floatf<Item> efficiency, float timePeriod, Boolf<Item> filter, ObjectFloatMap<Item> itemDurationMultipliers)`
    pub fn item_eff_multiplier_durations(efficiency: Rc<dyn Fn(&'static Item) -> f32>, time_period: f32, filter: ItemFilter, item_duration_multipliers: Option<ObjectFloatMap<&'static Item>>) -> StatValueRef {
        let durations = item_duration_multipliers.map(Rc::new);
        Rc::new(move |table: &Rc<Table>| {
            {
                let cells = table.get_cells();
                if cells.size() > 0 {
                    Cell::<Table>::from_data(cells.peek().clone()).grow_x(); // Expand the spacer on the row above to push everything to the left
                }
            }
            table.row();
            let (efficiency, filter, durations) = (efficiency.clone(), filter.clone(), durations.clone());
            let cols = table.get_columns();
            table
                .table_cons(move |c| {
                    for item in Vars::content().items().into_iter().filter(|i| filter(i) && i.unlocked_now() && !i.is_hidden()) {
                        let time_multiplier = durations.as_ref().map_or(1.0, |d| d.get_or(&item, 1.0));
                        let time = 1.0 / (time_period * time_multiplier / 60.0);

                        let efficiency = efficiency.clone();
                        gray_panel_table(c, |b| {
                            b.image_region(&region_of(item)).size(40.0).pad(10.0).left().scaling(Scaling::fit);
                            b.add_str(&format!(
                                "{}{}",
                                name_of(item),
                                if time_period > 0.0 { format!("\n[lightgray]{}{}", Strings::auto_fixed(time, if time < 0.01 { 4 } else { 2 }), StatUnit::perSecond().localized()) } else { String::new() }
                            ))
                            .left()
                            .grow();
                            b.add_str(&format!("[stat]{}", Core::bundle().format("stat.efficiency", &[arc_core::rt::message_format::FmtArg::Str(Self::fix_value(efficiency(item) * 100.0))]))).right().pad(10.0).pad_right(15.0);
                        })
                        .grow_x()
                        .pad(5.0)
                        .row();
                    }
                })
                .grow_x()
                .colspan(cols)
                .row();
        })
    }

    /// `liquidEffMultiplier(Floatf<Liquid> efficiency, float amount, Boolf<Liquid> filter)`
    pub fn liquid_eff_multiplier(efficiency: Rc<dyn Fn(&'static dyn LiquidT) -> f32>, amount: f32, filter: LiquidFilter) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            {
                let cells = table.get_cells();
                if cells.size() > 0 {
                    Cell::<Table>::from_data(cells.peek().clone()).grow_x(); // Expand the spacer on the row above to push everything to the left
                }
            }
            table.row();
            let (efficiency, filter) = (efficiency.clone(), filter.clone());
            let cols = table.get_columns();
            table
                .table_cons(move |c| {
                    for liquid in Vars::content().liquids().into_iter().filter(|l| filter(*l) && l.unlocked_now() && !l.is_hidden()) {
                        let efficiency = efficiency.clone();
                        gray_panel_table(c, |b| {
                            b.add(Self::display_liquid(liquid, amount, true)).pad(10.0).left().grow();
                            b.add_str(&format!("[stat]{}", Core::bundle().format("stat.efficiency", &[arc_core::rt::message_format::FmtArg::Str(Self::fix_value(efficiency(liquid) * 100.0))]))).right().pad(10.0).pad_right(15.0);
                        })
                        .grow_x()
                        .pad(5.0)
                        .row();
                    }
                })
                .grow_x()
                .colspan(cols)
                .row();
        })
    }

    /// `speedBoosters(String unit, float amount, float speed, boolean strength, Boolf<Liquid> filter)`
    pub fn speed_boosters(unit: &str, amount: f32, speed: f32, strength: bool, filter: LiquidFilter) -> StatValueRef {
        let unit = unit.to_string();
        Rc::new(move |table: &Rc<Table>| {
            table.row();
            let (unit, filter) = (unit.clone(), filter.clone());
            let cols = table.get_columns();
            table
                .table_cons(move |c| {
                    for liquid in Vars::content().liquids() {
                        if !filter(liquid) {
                            continue;
                        }

                        let unit = unit.clone();
                        gray_panel_table(c, |b| {
                            b.image_region(&region_of(liquid)).size(40.0).pad(10.0).left().scaling(Scaling::fit).with(|i| Self::with_tooltip(&(i.clone() as ElementRef), Some(liquid), false));
                            b.table_cons(|info| {
                                info.add_str(&name_of(liquid)).left().row();
                                info.add_str(&format!("{}{}", Strings::auto_fixed(amount * 60.0, 2), StatUnit::perSecond().localized())).left().color(&Color::lightGray);
                            });

                            b.table_cons(|bt| {
                                bt.right().defaults().pad_right(3.0).left();
                                if speed != f32::MAX {
                                    let v = speed * (if strength { liquid.liquid().heat_capacity.get() } else { 1.0 }) + (if strength { 1.0 } else { 0.0 });
                                    bt.add_str(&unit.replace("{0}", &format!("[stat]{}[lightgray]", Strings::auto_fixed(v, 2)))).pad(5.0);
                                }
                            })
                            .right()
                            .grow()
                            .pad(10.0)
                            .pad_right(15.0);
                        })
                        .grow_x()
                        .pad(5.0)
                        .row();
                    }
                })
                .grow_x()
                .colspan(cols);
            table.row();
        })
    }

    /// `itemBoosters(String unit, float timePeriod, float speedBoost, float rangeBoost, ItemStack[] items)`
    pub fn item_boosters(unit: &str, time_period: f32, speed_boost: f32, range_boost: f32, items: Vec<ItemStack>) -> StatValueRef {
        let unit = unit.to_string();
        Rc::new(move |table: &Rc<Table>| {
            table.row();
            let (unit, items) = (unit.clone(), items.clone());
            let cols = table.get_columns();
            table
                .table_cons(move |c| {
                    gray_panel_table(c, |b| {
                        b.table_cons(|it| {
                            for stack in &items {
                                if time_period < 0.0 {
                                    it.add(Self::display_item_name(stack.item, stack.amount, true)).pad(10.0).pad_left(15.0).left();
                                } else {
                                    it.add(Self::display_item_period(stack.item, stack.amount, time_period, true)).pad(10.0).pad_left(15.0).left();
                                }
                                it.row();
                            }
                        })
                        .left();

                        b.table_cons(|bt| {
                            bt.right().defaults().pad_right(3.0).left();
                            if range_boost != 0.0 {
                                bt.add_str(&format!("[lightgray]+[stat]{}[lightgray] {}", Strings::auto_fixed(range_boost / Vars::tilesize as f32, 2), StatUnit::blocks().localized())).row();
                            }
                            if speed_boost != 0.0 {
                                bt.add_str(&format!("[lightgray]{}", unit.replace("{0}", &format!("[stat]{}[lightgray]", Strings::auto_fixed(speed_boost, 2)))));
                            }
                        })
                        .right()
                        .top()
                        .grow()
                        .pad(10.0)
                        .pad_right(15.0);
                    })
                    .grow_x()
                    .pad(5.0)
                    .pad_bottom(-5.0)
                    .row();
                })
                .grow_x()
                .colspan(cols);
            table.row();
        })
    }

    /// `weapons(UnitType unit, Seq<Weapon> weapons)`
    pub fn weapons(unit: &'static dyn UnitTypeT, weapons: Vec<&'static dyn WeaponT>) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.row();
            for i in 0..weapons.len() {
                let index = i;
                let weapon = weapons[i];

                if weapon.weapon().flip_sprite.get() || !weapon.has_stats(unit) {
                    // flipped weapons are not given stats
                    continue;
                }

                let wname = weapon.weapon().name.borrow().clone();
                let region = if !wname.is_empty() { Some(Core::atlas().find_or(&format!("{wname}-preview"), &weapon.weapon().region.borrow())) } else { None };

                let uname = unit.unit_type().name.clone();
                table
                    .table_background_cons(Some(Styles::gray_panel()), |w| {
                        w.left().top().defaults().pad_right(3.0).left();
                        if let Some(region) = &region {
                            if region.found() && weapon.weapon().show_stat_sprite.get() {
                                w.image_region(region).size(60.0).scaling(Scaling::bounded).left().top();
                            }
                        }
                        w.row();
                        Self::table_info(w, &format!("unit.{uname}.weapon.{index}.info"));

                        weapon.add_stats(unit, w);
                    })
                    .grow_x()
                    .pad(5.0)
                    .margin(10.0);
                table.row();
            }
        })
    }

    /// `abilities(Seq<Ability> abilities)`
    pub fn abilities(abilities: Vec<&'static dyn AbilityT>) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.row();
            table.table_cons(|t| {
                let mut count = 0;
                for ability in &abilities {
                    if ability.ability().display.get() {
                        ability.display(t);

                        count += 1;
                        if count == 2 {
                            count = 0;
                            t.row();
                        }
                    }
                }
            });
        })
    }

    /// Adds an info table with an icon and description key from the bundle
    /// `tableInfo(Table table, String key)`
    pub fn table_info(table: &Rc<Table>, key: &str) -> Option<Cell<Table>> {
        if !Core::bundle().has(key) {
            return None;
        }
        let key = key.to_string();
        Some(table.table_cons(move |t| {
            if !Vars::headless() {
                t.image_region(&Icon::info().as_texture_region_drawable().and_then(|t| t.get_region()).unwrap_or_default()).size(20.0).color(&Color::lightGray).scaling(Scaling::fit).pad_right(8.0).pad_left(12.0);
            }
            t.add_str(&format!("[lightgray]{}", Core::bundle().get(&key))).pad_bottom(10.0);
        }))
    }

    /// Adds a note under a value
    /// `note(Table table, String text)`
    pub fn note(table: &Rc<Table>, text: &str) -> Cell<Table> {
        table.row();
        let text = text.to_string();
        table.table_cons(move |t| {
            if !Vars::headless() {
                t.image_region(&Icon::arrowNoteSmall().as_texture_region_drawable().and_then(|t| t.get_region()).unwrap_or_default()).size(15.0).color(&crate::graphics::pal::Pal::stat).scaling(Scaling::fit).pad_right(6.0).pad_left(12.0);
            }
            t.add_str(&text);
        })
    }

    /// for AmmoListValue
    /// `sep(Table table, String text)`
    pub fn sep(table: &Rc<Table>, text: &str) -> Cell<Label> {
        table.row();
        table.add_str(text)
    }
}

use arc_core::scene::ui::label::Label;

// ---- ammo ----

use crate::content::status_effects::StatusEffects;
use crate::ctype::content::ContentT;
use crate::entities::bullet::bullet_type::BulletTypeT;
use crate::world::blocks::defense::turrets::turret::Turret;

/// A key/bullet map of `ammo(ObjectMap<T, BulletType> map, ...)` (an ordered list: the Java code sorts the keys).
pub type AmmoMap = Vec<(&'static dyn UnlockableT, &'static dyn BulletTypeT)>;

fn icon_toggle(coll: &Rc<arc_core::scene::ui::layout::collapser::Collapser>) -> Rc<dyn Fn(&arc_core::scene::ui::image_button::ImageButton)> {
    let coll = Rc::downgrade(coll);
    Rc::new(move |b: &arc_core::scene::ui::image_button::ImageButton| {
        if let Some(coll) = coll.upgrade() {
            let style = b.get_style();
            let mut st = (*style).clone();
            st.image_up = Some(if !coll.is_collapsed() { Icon::upOpen() } else { Icon::downOpen() });
            b.set_style(Rc::new(st));
        }
    })
}

impl StatValues {
    /// `ammo(ObjectMap<T, BulletType> map)`
    pub fn ammo_map(map: AmmoMap) -> StatValueRef {
        Self::ammo(map, false, false, None)
    }

    /// `ammo(ObjectMap<T, BulletType> map, boolean nested, boolean showUnit, String blockName)`
    pub fn ammo(map: AmmoMap, nested: bool, show_unit: bool, block_name: Option<String>) -> StatValueRef {
        Rc::new(move |table: &Rc<Table>| {
            table.row();

            let mut ordered = map.clone();
            ordered.sort_by_key(|(k, _)| UnlockableExt::unlockable_part(*k).id.get());

            for (t, type_) in ordered {
                let tc: &dyn ContentT = t;
                let is_unit = tc.find_class::<crate::type_::unit_type::UnitType>().is_some();
                let compact = (is_unit && !show_unit) || nested;

                let bt = type_.bullet_type();
                if let Some(su) = bt.spawn_unit.get() {
                    let weapons = su.unit_type().weapons.borrow();
                    if !weapons.is_empty() {
                        let b = weapons[0].weapon().bullet.get().expect("bullet");
                        Self::ammo(vec![(t, b)], nested, false, block_name.clone()).display(table);
                        continue;
                    }
                }

                let block_name = block_name.clone();
                table
                    .table_background_cons(Some(Styles::gray_panel()), |btab| {
                        btab.left().top().defaults().pad_right(3.0).left();
                        // no point in displaying unit icon twice
                        if !compact && tc.find_class::<Turret>().is_none() {
                            btab.table_cons(|title| {
                                title.image_region(&region_of(t)).size(3.0 * 8.0).pad_right(4.0).right().scaling(Scaling::fit).top().with(|i| Self::with_tooltip(&(i.clone() as ElementRef), Some(t), false));

                                title.add_str(&name_of(t)).pad_right(10.0).left().top();

                                if bt.display_ammo_multiplier.get() && bt.stat_liquid_consumed.get() > 0.0 {
                                    title.add_str(&format!("[stat]{} [lightgray]{}", Self::fix_value(bt.stat_liquid_consumed.get() / bt.ammo_multiplier.get() * 60.0), StatUnit::perSecond().localized()));
                                }
                            });
                            btab.row();
                        }

                        if let Some(bn) = &block_name {
                            Self::table_info(btab, &format!("block.{}.{}.info", bn, UnlockableExt::unlockable_part(t).name));
                            btab.row();
                        }

                        let bundle = Core::bundle();
                        let fm = |k: &str, a: &[arc_core::rt::message_format::FmtArg]| bundle.format(k, a);
                        use arc_core::rt::message_format::FmtArg as F;

                        if bt.damage.get() > 0.0 && (bt.collides.get() || bt.splash_damage.get() <= 0.0) {
                            btab.add_str(&format!(
                                "{}{}",
                                fm("bullet.damage", &[F::Float(bt.damage.get())]),
                                if type_.continuous_damage() > 0.0 {
                                    format!("[lightgray] ~ [stat]{}{}", fm("bullet.damage", &[F::Float(type_.continuous_damage())]), StatUnit::perSecond().localized())
                                } else {
                                    String::new()
                                }
                            ));
                        }

                        if bt.building_damage_multiplier.get() != 1.0 {
                            Self::sep(btab, &fm("bullet.buildingdamage", &[F::Str(ammo_stat((bt.building_damage_multiplier.get() * 100.0 - 100.0) as i32 as f32))]));
                        }

                        if bt.range_change.get() != 0.0 && !compact {
                            Self::sep(btab, &fm("bullet.range", &[F::Str(ammo_stat(bt.range_change.get() / Vars::tilesize as f32))]));
                        }

                        if bt.shield_damage_multiplier.get() != 1.0 {
                            Self::sep(btab, &fm("bullet.shielddamage", &[F::Str(ammo_stat((bt.shield_damage_multiplier.get() * 100.0 - 100.0) as i32 as f32))]));
                        }

                        if bt.splash_damage.get() > 0.0 {
                            Self::sep(btab, &fm("bullet.splashdamage", &[F::Long(bt.splash_damage.get() as i32 as i64), F::Str(Strings::fixed(bt.splash_damage_radius.get() / Vars::tilesize as f32, 1))]));
                        }

                        let turret_mult = tc.find_class::<Turret>().is_none_or(|tu| tu.display_ammo_multiplier.get());
                        if bt.stat_liquid_consumed.get() <= 0.0 && !compact && !Mathf::equal(bt.ammo_multiplier.get(), 1.0) && bt.display_ammo_multiplier.get() && turret_mult {
                            Self::sep(btab, &fm("bullet.multiplier", &[F::Long(bt.ammo_multiplier.get() as i32 as i64)]));
                        }

                        if !compact && !Mathf::equal(bt.reload_multiplier.get(), 1.0) {
                            let val = (bt.reload_multiplier.get() * 100.0 - 100.0) as i32;
                            Self::sep(btab, &fm("bullet.reload", &[F::Str(ammo_stat(val as f32))]));
                        }

                        if bt.knockback.get() > 0.0 {
                            Self::sep(btab, &fm("bullet.knockback", &[F::Str(Strings::auto_fixed(bt.knockback.get(), 2))]));
                        }

                        if bt.heal_percent.get() > 0.0 {
                            Self::sep(btab, &fm("bullet.healpercent", &[F::Str(Strings::auto_fixed(bt.heal_percent.get(), 2))]));
                        }

                        if bt.heal_amount.get() > 0.0 {
                            Self::sep(btab, &fm("bullet.healamount", &[F::Str(Strings::auto_fixed(bt.heal_amount.get(), 2))]));
                        }

                        if bt.pierce.get() || bt.pierce_cap.get() != -1 {
                            Self::sep(btab, &if bt.pierce_cap.get() == -1 { "@bullet.infinitepierce".to_string() } else { fm("bullet.pierce", &[F::Long(bt.pierce_cap.get() as i64)]) });
                        }

                        if bt.incend_amount.get() > 0 {
                            Self::sep(btab, "@bullet.incendiary");
                        }

                        if bt.homing_power.get() > 0.01 {
                            Self::sep(btab, "@bullet.homing");
                        }

                        // Showing the correct value for lightning damage is annoying
                        if bt.lightning.get() > 0 {
                            Self::sep(btab, &fm("bullet.lightning", &[F::Long(bt.lightning.get() as i64), F::Float(if bt.lightning_damage.get() < 0.0 { bt.damage.get() } else { bt.lightning_damage.get() })]));
                        }

                        let btc: &dyn ContentT = type_ as &dyn ContentT;
                        if let Some(b) = btc.find_class::<crate::entities::bullet::laser_bullet_type::LaserBulletType>() {
                            if b.lightning_spacing.get() > 0.0 {
                                let count = (b.length.get() / b.lightning_spacing.get()) as i32 * 2 + 2;
                                let damage = if bt.lightning_damage.get() < 0.0 { bt.damage.get() } else { bt.lightning_damage.get() };
                                Self::sep(btab, &fm("bullet.lightning", &[F::Long(count as i64), F::Float(damage)]));
                                let length = if bt.lightning_length_rand.get() > 0 {
                                    Strings::format("@[]-[stat]@", &[&Strings::auto_fixed(bt.lightning_length.get() as f32, 2), &Strings::auto_fixed((bt.lightning_length.get() + bt.lightning_length_rand.get()) as f32, 2)])
                                } else {
                                    Strings::auto_fixed(bt.lightning_length.get() as f32, 2)
                                };
                                Self::note(btab, &fm("bullet.lightninginterval", &[F::Str(Strings::auto_fixed(b.lightning_spacing.get() / Vars::tilesize as f32, 2)), F::Str(length)])).left();
                            }
                        }

                        if let Some(b) = btc.find_class::<crate::entities::bullet::emp_bullet_type::EmpBulletType>() {
                            if b.radius.get() > 0.0 {
                                Self::sep(btab, &fm("bullet.empradius", &[F::Str(Strings::fixed(b.radius.get() / Vars::tilesize as f32, 1))]));
                                if b.time_duration.get() > 0.0 && b.time_increase.get() > 1.0 {
                                    Self::sep(btab, &format!("{} {}", fm("bullet.empboost", &[F::Str(Strings::auto_fixed(b.time_increase.get() * 100.0, 2)), F::Str(Strings::auto_fixed(b.time_duration.get() / 60.0, 1))]), StatUnit::seconds().localized()));
                                }
                                if b.time_duration.get() > 0.0 && b.power_scl_decrease.get() < 1.0 {
                                    Self::sep(btab, &format!(
                                        "{} {}",
                                        fm("bullet.empslowdown", &[F::Str(format!("{}{}", if b.power_scl_decrease.get() < 1.0 { "[negstat]" } else { "" }, Strings::auto_fixed((b.power_scl_decrease.get() - 1.0) * 100.0, 2))), F::Str(Strings::auto_fixed(b.time_duration.get() / 60.0, 1))]),
                                        StatUnit::seconds().localized()
                                    ));
                                }
                                if !Mathf::equal(b.power_damage_scl.get(), 1.0) {
                                    Self::sep(btab, &fm("bullet.empdamage", &[F::Str(Strings::auto_fixed(b.power_damage_scl.get() * 100.0, 2))]));
                                }
                                if b.hit_units.get() {
                                    Self::sep(btab, &fm("bullet.empunitdamage", &[F::Str(format!("{}{}", if b.unit_damage_scl.get() < 1.0 { "[negstat]" } else { "" }, Strings::auto_fixed(b.unit_damage_scl.get() * 100.0, 2)))]));
                                }
                            }
                        }

                        if bt.pierce_armor.get() {
                            Self::sep(btab, "@bullet.armorpierce");
                        }

                        if !bt.pierce_armor.get() {
                            let am = bt.armor_multiplier.get();
                            if am != 1.0 {
                                if am > 1.0 {
                                    Self::sep(btab, &fm("bullet.armorweakness", &[F::Float(am)]));
                                } else if Mathf::sign(am) == 1 {
                                    Self::sep(btab, &fm("bullet.partialarmorpierce", &[F::Long(((1.0 - am) * 100.0) as i32 as i64)]));
                                } else {
                                    Self::sep(btab, &fm("bullet.antiarmor", &[F::Float(-am)]));
                                }
                            }

                            let bm = bt.block_armor_multiplier.get();
                            if bm != 1.0 {
                                if bm > 1.0 {
                                    Self::sep(btab, &fm("bullet.blockarmorweakness", &[F::Float(bm)]));
                                } else if Mathf::sign(bm) == 1 {
                                    Self::sep(btab, &fm("bullet.blockpartialarmorpierce", &[F::Long(((1.0 - bm) * 100.0) as i32 as i64)]));
                                } else {
                                    Self::sep(btab, &fm("bullet.blockantiarmor", &[F::Float(-bm)]));
                                }
                            }
                        }

                        if bt.max_damage_fraction.get() > 0.0 {
                            Self::sep(btab, &fm("bullet.maxdamagefraction", &[F::Long((bt.max_damage_fraction.get() * 100.0) as i32 as i64)]));
                        }

                        if bt.suppression_range.get() > 0.0 {
                            Self::sep(btab, &fm("bullet.suppression", &[F::Str(Strings::auto_fixed(bt.suppression_duration.get() / 60.0, 2)), F::Str(Strings::fixed(bt.suppression_range.get() / Vars::tilesize as f32, 1))]));
                        }

                        // It is redundant to show the status effect if it can't be applied
                        if let Some(status) = bt.status.get() {
                            if !std::ptr::eq(status, StatusEffects::none()) && bt.status_chance.get() > 0.0 {
                                Self::sep(btab, &Self::status_text(status, bt.status_duration.get(), bt.status_chance.get())).with(|c| Self::with_tooltip_default(&(c.clone() as ElementRef), Some(status)));
                            }
                        }

                        if !bt.target_missiles.get() {
                            Self::sep(btab, "@bullet.notargetsmissiles");
                        }

                        if !bt.target_blocks.get() {
                            Self::sep(btab, "@bullet.notargetsbuildings");
                        }

                        let nested_block = |btab: &Rc<Table>, label: String, inner: Rc<Table>, show_button: bool| {
                            let coll = arc_core::scene::ui::layout::collapser::Collapser::new(inner, true);
                            coll.set_duration(0.1);
                            let c2 = coll.clone();
                            btab.table_cons(move |it| {
                                it.left().defaults().left();

                                it.add_str(&label);
                                if show_button {
                                    let cc = c2.clone();
                                    let upd = icon_toggle(&c2);
                                    it.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || cc.toggle_animated(false)))
                                        .update(move |b| upd(b))
                                        .size(8.0)
                                        .pad_left(16.0)
                                        .expand_x();
                                }
                            });
                            btab.row();
                            btab.add(coll);
                        };

                        if let Some(ib) = bt.interval_bullet.get() {
                            btab.row();

                            let ic = Table::create();
                            Self::ammo(vec![(t, ib)], true, false, None).display(&ic);
                            nested_block(btab, fm("bullet.interval", &[F::Str(Strings::auto_fixed(bt.interval_bullets.get() as f32 / bt.bullet_interval.get() * 60.0, 2))]), ic, true);
                        }

                        if let Some(fb) = bt.frag_bullet.get() {
                            btab.row();

                            let fc = Table::create();
                            Self::ammo(vec![(t, fb)], true, false, None).display(&fc);
                            nested_block(btab, fm("bullet.frags", &[F::Long(bt.frag_bullets.get() as i64)]), fc, true);
                        }

                        let spawn_bullets = bt.spawn_bullets.borrow().clone();
                        if !spawn_bullets.is_empty() {
                            btab.row();

                            let sc = Table::create();
                            for spawn in &spawn_bullets {
                                if spawn.bullet_type().show_stats.get() {
                                    Self::ammo(vec![(t, *spawn)], true, false, None).display(&sc);
                                }
                            }
                            let any_children = !sc.get_children().is_empty();
                            nested_block(btab, fm("bullet.spawnBullets", &[F::Long(spawn_bullets.len() as i64)]), sc, any_children);
                        }
                    })
                    .pad_left(5.0)
                    .pad_top(5.0)
                    .pad_bottom(if compact { 0.0 } else { 5.0 })
                    .grow_x()
                    .margin(if compact { 0.0 } else { 10.0 });
                table.row();
            }
        })
    }
}
