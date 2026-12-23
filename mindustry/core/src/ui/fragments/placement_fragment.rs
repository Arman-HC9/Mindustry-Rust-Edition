// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/PlacementFragment.java


//! Port notes: composition; the state is an `Rc<PState>`, the Java closures hold it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::scene::event::click_listener::ClickListener;
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::tooltip::Tooltips;
use arc_core::input::key_code::KeyCode;
use arc_core::scene::element::{Element, ElementExt, ElementRef, ElementVt, new_element};
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::time::Time;

use crate::core::ui::UI;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::entities::units_class::Units;
use crate::game::event_type::{BlockInfoEvent, ResetEvent, Trigger, UnlockEvent, WorldLoadEvent};
use crate::gen_::{Buildingc, Icon, Tex, Unitc};
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::input::input_handler::InputHandler;
use crate::type_::category::Category;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::meta::stat_values::StatValues;
use crate::world::block::BlockT;
use crate::world::tile::Tile;

const ROW_WIDTH: i32 = 4;

/// The thing being hovered over (`Displayable`: a unit, a building or a tile).
#[derive(Clone)]
pub enum Hovered {
    Unit(Rc<dyn Unitc>),
    Building(Rc<dyn Buildingc>),
    Tile(Rc<Tile>),
}

struct PState {
    current_category: Cell<Category>,
    category_empty: RefCell<Vec<bool>>,
    selected_blocks: RefCell<Vec<(Category, &'static dyn BlockT)>>,
    scroll_positions: RefCell<Vec<(Category, f32)>>,
    menu_hover_block: Cell<Option<&'static dyn BlockT>>,
    hover: RefCell<Option<Hovered>>,
    last_flow_build: RefCell<Option<Rc<dyn Buildingc>>>,
    next_flow_build: RefCell<Option<Rc<dyn Buildingc>>>,
    last_display_state: RefCell<Option<usize>>,
    last_team: Cell<Option<&'static crate::game::team::Team>>,
    was_hovered: Cell<bool>,
    block_table: RefCell<Option<Rc<Table>>>,
    toggler: RefCell<Option<Rc<Table>>>,
    top_table: RefCell<Option<Rc<Table>>>,
    block_cat_table: RefCell<Option<Rc<Table>>>,
    command_table: RefCell<Option<Rc<Table>>>,
    main_stack: RefCell<Option<Rc<arc_core::scene::ui::layout::stack::Stack>>>,
    block_pane: RefCell<Option<Rc<ScrollPane>>>,
    rebuild_command: RefCell<Option<Rc<dyn Fn()>>>,
    block_select_end: Cell<bool>,
    was_command_mode: Cell<bool>,
    block_select_seq: Cell<i32>,
    block_select_seq_millis: Cell<i64>,
}

/// the background above the categories (an anonymous `Image` a bit lower than its cell)
struct CategoryBackground {
    image: Image,
}

arc_core::impl_element!(CategoryBackground, image, CategoryBackground::VT);

impl CategoryBackground {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.fragments.PlacementFragment$2", draw: Self::draw, ..Image::VT };

    /// `new Image(Styles.black6)`
    fn create() -> Rc<CategoryBackground> {
        let this = new_element(CategoryBackground { image: Image::new_part() });
        Image::init(&*this, Some(Styles::black6()), Scaling::stretch, Align::center);
        this
    }

    fn draw(this: &dyn Element) {
        let (b, height) = (this.base(), this.get_height());
        if height <= Scl::scl(3.0) {
            return;
        }
        if let Some(drawable) = this.find_class::<Image>().unwrap().get_drawable() {
            drawable.draw(b.x.get(), b.y.get(), this.get_width(), height - Scl::scl(3.0));
        }
    }
}

/// `PlacementFragment`
pub struct PlacementFragment {
    s: Rc<PState>,
}

impl Default for PlacementFragment {
    fn default() -> Self {
        Self::new()
    }
}

fn block_select() -> [Rc<arc_core::input::key_bind::KeyBind>; 14] {
    [
        Binding::block_select01(),
        Binding::block_select02(),
        Binding::block_select03(),
        Binding::block_select04(),
        Binding::block_select05(),
        Binding::block_select06(),
        Binding::block_select07(),
        Binding::block_select08(),
        Binding::block_select09(),
        Binding::block_select10(),
        Binding::block_select_left(),
        Binding::block_select_right(),
        Binding::block_select_up(),
        Binding::block_select_down(),
    ]
}

fn same_block(a: &dyn BlockT, b: &dyn BlockT) -> bool {
    std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT)
}

impl PlacementFragment {
    /// `new PlacementFragment()`
    pub fn new() -> PlacementFragment {
        let s = Rc::new(PState {
            current_category: Cell::new(Category::distribution),
            category_empty: RefCell::new(vec![false; Category::all.len()]),
            selected_blocks: RefCell::new(Vec::new()),
            scroll_positions: RefCell::new(Vec::new()),
            menu_hover_block: Cell::new(None),
            hover: RefCell::new(None),
            last_flow_build: RefCell::new(None),
            next_flow_build: RefCell::new(None),
            last_display_state: RefCell::new(None),
            last_team: Cell::new(None),
            was_hovered: Cell::new(false),
            block_table: RefCell::new(None),
            toggler: RefCell::new(None),
            top_table: RefCell::new(None),
            block_cat_table: RefCell::new(None),
            command_table: RefCell::new(None),
            main_stack: RefCell::new(None),
            block_pane: RefCell::new(None),
            rebuild_command: RefCell::new(None),
            block_select_end: Cell::new(false),
            was_command_mode: Cell::new(false),
            block_select_seq: Cell::new(0),
            block_select_seq_millis: Cell::new(0),
        });

        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |_: &WorldLoadEvent| {
                let s3 = s2.clone();
                arc_core::rt::main_post::post(move || {
                    s3.current_category.set(Category::distribution);
                    InputHandler::set_block(None);
                    Self::rebuild(&s3);
                });
            }));
        }

        {
            let s2 = s.clone();
            std::mem::forget(Events::run(Trigger::unitCommandChange, move || {
                let r = s2.rebuild_command.borrow().clone();
                if let Some(r) = r {
                    r();
                }
            }));
        }

        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |e: &UnlockEvent| {
                if crate::ctype::content::ContentExt::get_content_type(e.content) == crate::ctype::content_type::ContentType::block {
                    Self::rebuild(&s2);
                }
            }));
        }

        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |_: &ResetEvent| s2.selected_blocks.borrow_mut().clear()));
        }

        {
            let s2 = s.clone();
            std::mem::forget(Events::run(Trigger::update, move || {
                // disable flow updating on previous building so it doesn't waste CPU
                let last = s2.last_flow_build.borrow().clone();
                let next = s2.next_flow_build.borrow().clone();
                if let Some(last) = &last {
                    if !next.as_ref().is_some_and(|n| Rc::ptr_eq(n, last)) {
                        if let Some(fi) = last.flow_items() {
                            fi.stop_flow();
                        }
                        if let Some(l) = last.liquids().as_mut() {
                            l.stop_flow();
                        }
                    }
                }

                *s2.last_flow_build.borrow_mut() = next.clone();

                if let Some(next) = &next {
                    if let Some(fi) = next.flow_items() {
                        fi.update_flow();
                    }
                    if let Some(l) = next.liquids().as_mut() {
                        l.update_flow();
                    }
                }
            }));
        }

        PlacementFragment { s }
    }

    /// `hover()`
    pub fn hover(&self) -> Option<Hovered> {
        self.s.hover.borrow().clone()
    }

    /// `rebuild()`
    pub fn rebuild_blocks(&self) {
        Self::rebuild(&self.s);
    }

    /// `rebuild()`
    fn rebuild(s: &Rc<PState>) {
        // category does not change on rebuild anymore, only on new world load
        let Some(toggler) = s.toggler.borrow().clone() else { return };
        let Some(group) = toggler.parent() else { return };
        let index = toggler.get_z_index();
        toggler.remove();
        Self::build_in(s, &*group);
        if let Some(t) = s.toggler.borrow().as_ref() {
            t.set_z_index(index);
        }
        *s.last_display_state.borrow_mut() = None;
    }

    /// `updatePick(InputHandler input)`
    fn update_pick(s: &Rc<PState>, _input: &InputHandler) -> bool {
        let input = Core::input();
        let player = Vars::player();
        let tile = Vars::world().tile_world(input.mouse_world_x(), input.mouse_world_y());
        if let Some(tile) = tile {
            // mouse eyedropper select
            if input.key_tap_bind(&Binding::pick()) && player.is_builder() && !Core::scene().has_dialog() {
                let mut build = tile.build();

                // can't middle click buildings in fog
                if build.as_ref().is_some_and(|b| b.in_fog_to(player.team())) {
                    build = None;
                }

                let mut try_block: Option<&'static dyn BlockT> = build.as_ref().map(|b| match b.find_class::<crate::world::blocks::construct_block::ConstructBuild>() {
                    Some(c) => c.current.get(),
                    None => b.block(),
                });
                let mut try_config: Option<crate::io::type_io::JObj> = match &build {
                    Some(b) if b.block().copy_config.get() => b.config(),
                    _ => None,
                };

                if let Some(unit) = player.unit() {
                    for req in unit.plans().iter() {
                        if !req.breaking.get() {
                            let b = req.block();
                            let mut r = arc_core::math::geom::rect::Rect::new(0.0, 0.0, 0.0, 0.0);
                            b.bounds(req.x.get(), req.y.get(), &mut r);
                            if arc_core::math::geom::rect::Rect::contains_point_static(r.x, r.y, r.width, r.height, input.mouse_world().x, input.mouse_world().y) {
                                try_block = Some(b);
                                try_config = req.config.borrow().clone();
                                break;
                            }
                        }
                    }
                }

                if try_block.is_none() && Vars::state().rules.editor {
                    let air = crate::content::blocks::Blocks::air();
                    try_block = if !same_block(tile.block(), air) {
                        Some(tile.block())
                    } else if !same_block(tile.overlay.get(), air) {
                        Some(tile.overlay.get())
                    } else if !same_block(tile.floor.get(), air) {
                        Some(tile.floor.get())
                    } else {
                        None
                    };
                }

                if let Some(tb) = try_block {
                    if build.is_none() && try_config.is_none() {
                        try_config = tb.get_config(&tile);
                    }
                }

                if let Some(tb) = try_block {
                    if (tb.is_visible() && Self::unlocked(tb)) || Vars::state().rules.editor {
                        InputHandler::set_block(Some(tb));
                        *tb.last_config.borrow_mut() = try_config;
                        if tb.is_visible() {
                            s.current_category.set(tb.category.get());
                        }
                        tb.on_picked(&tile);
                        return true;
                    }
                }
            }
        }
        false
    }

    fn selected_block_for(s: &PState, cat: Category) -> Option<&'static dyn BlockT> {
        s.selected_blocks.borrow().iter().find(|(c, _)| *c == cat).map(|(_, b)| *b).or_else(|| Self::get_by_category(cat).into_iter().find(|b| Self::unlocked(*b)))
    }

    fn put_selected(s: &PState, cat: Category, block: Option<&'static dyn BlockT>) {
        let mut v = s.selected_blocks.borrow_mut();
        v.retain(|(c, _)| *c != cat);
        if let Some(b) = block {
            v.push((cat, b));
        }
    }

    /// `gridUpdate(InputHandler input)`
    fn grid_update(s: &Rc<PState>, input: &InputHandler) -> bool {
        let scroll_y = s.block_pane.borrow().as_ref().map(|p| p.get_scroll_y()).unwrap_or(0.0);
        {
            let mut v = s.scroll_positions.borrow_mut();
            v.retain(|(c, _)| *c != s.current_category.get());
            v.push((s.current_category.get(), scroll_y));
        }

        if Self::update_pick(s, input) {
            return true;
        }

        if Vars::ui().chatfrag.borrow().as_ref().is_some_and(|c| c.shown()) || Vars::ui().console_shown() || Core::scene().has_keyboard() {
            return false;
        }

        let cin = Core::input();
        let selects = block_select();
        for (i, key) in selects.iter().enumerate() {
            let mut i = i as i32;
            if cin.key_tap_bind(key) {
                if i > 9 {
                    // select block directionally
                    let blocks = Self::get_unlocked_by_category(s.current_category.get());
                    let current = Self::selected_block_for(s, s.current_category.get());
                    for j0 in 0..blocks.len() {
                        if current.is_some_and(|c| same_block(blocks[j0], c)) {
                            let n = blocks.len() as i32;
                            let mut j = j0 as i32;
                            match i {
                                // left
                                10 => j = (j - 1 + n) % n,
                                // right
                                11 => j = (j + 1) % n,
                                // up
                                12 => {
                                    j = if j > 3 { j - 4 } else { n - n % 4 + j };
                                    j -= if j < n { 0 } else { 4 };
                                }
                                // down
                                13 => j = if j < n - 4 { j + 4 } else { j % 4 },
                                _ => {}
                            }
                            let b = blocks[j as usize];
                            InputHandler::set_block(Some(b));
                            Self::put_selected(s, s.current_category.get(), Some(b));
                            break;
                        }
                    }
                } else if s.block_select_end.get() || Time::time_since_millis(s.block_select_seq_millis.get()) > 400 {
                    // 1st number of combo, select category
                    // select only visible categories
                    if !Self::get_unlocked_by_category(Category::all[i as usize]).is_empty() {
                        s.current_category.set(Category::all[i as usize]);
                        if InputHandler::block().is_some() {
                            InputHandler::set_block(Self::selected_block_for(s, s.current_category.get()));
                        }
                        s.block_select_end.set(false);
                        s.block_select_seq.set(0);
                        s.block_select_seq_millis.set(Time::millis());
                    }
                } else {
                    // select block
                    if s.block_select_seq.get() == 0 {
                        // 2nd number of combo
                        s.block_select_seq.set(i + 1);
                    } else {
                        // 3rd number of combo
                        // entering "X,1,0" selects the same block as "X,0"
                        i += (s.block_select_seq.get() - if i != 9 { 0 } else { 1 }) * 10;
                        s.block_select_end.set(true);
                    }
                    let blocks = Self::get_by_category(s.current_category.get());
                    if i as usize >= blocks.len() || !Self::unlocked(blocks[i as usize]) {
                        return true;
                    }
                    let b = blocks.get(i as usize).copied();
                    InputHandler::set_block(b);
                    Self::put_selected(s, s.current_category.get(), b);
                    s.block_select_seq_millis.set(Time::millis());
                }
                return true;
            }
        }

        if cin.key_tap_bind(&Binding::category_prev()) {
            let mut i = 0;
            loop {
                s.current_category.set(s.current_category.get().prev());
                i += 1;
                if !(s.category_empty.borrow()[s.current_category.get() as usize] && i < s.category_empty.borrow().len()) {
                    break;
                }
            }
            InputHandler::set_block(Self::selected_block_for(s, s.current_category.get()));
            return true;
        }

        if cin.key_tap_bind(&Binding::category_next()) {
            let mut i = 0;
            loop {
                s.current_category.set(s.current_category.get().next());
                i += 1;
                if !(s.category_empty.borrow()[s.current_category.get() as usize] && i < s.category_empty.borrow().len()) {
                    break;
                }
            }
            InputHandler::set_block(Self::selected_block_for(s, s.current_category.get()));
            return true;
        }

        if cin.key_tap_bind(&Binding::block_info()) {
            let hovered = Self::hovered(s);
            if let Some(Hovered::Unit(unit)) = hovered.as_ref().filter(|h| matches!(h, Hovered::Unit(u) if u.type_().unlocked_now())) {
                if let Some(c) = Vars::ui().content.borrow().as_ref() {
                    c.show(unit.type_());
                }
            } else {
                let build = Vars::world().build_world(cin.mouse_world().x, cin.mouse_world().y);
                let hovering: Option<&'static dyn BlockT> = build.as_ref().map(|b| match b.find_class::<crate::world::blocks::construct_block::ConstructBuild>() {
                    Some(c) => c.current.get(),
                    None => b.block(),
                });
                let display_block = s.menu_hover_block.get().or_else(InputHandler::block).or(hovering);
                if let Some(b) = display_block.filter(|b| b.unlocked_now()) {
                    if let Some(c) = Vars::ui().content.borrow().as_ref() {
                        c.show(b);
                    }
                    Events::fire(&BlockInfoEvent);
                }
            }
        }

        false
    }

    /// `build(Group parent)`
    pub fn build(&self, parent: &dyn Element) {
        Self::build_in(&self.s, parent);
    }

    fn build_in(s: &Rc<PState>, parent: &dyn Element) {
        let s0 = s.clone();
        Table::fill_group_table(parent, None, move |full| {
            let s = s0.clone();
            *s.toggler.borrow_mut() = Some(full.clone());
            full.bottom().right().visible_by(Rc::new(|| Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown())));

            let s1 = s.clone();
            full.table_cons(move |frame| {
                let s = s1.clone();
                // rebuilds the category table with the correct recipes
                let s_cat = s.clone();
                let rebuild_category: Rc<dyn Fn()> = Rc::new(move || {
                    let s = s_cat.clone();
                    let Some(block_table) = s.block_table.borrow().clone() else { return };
                    block_table.clear();
                    block_table.top().margin(5.0);

                    let mut index = 0;

                    let group = ButtonGroup::<ImageButton>::new();
                    group.set_min_check_count(0);

                    for block in Self::get_unlocked_by_category(s.current_category.get()) {
                        if !Self::unlocked(block) {
                            continue;
                        }
                        if index % ROW_WIDTH == 0 {
                            block_table.row();
                        }
                        index += 1;

                        let Some(icon) = block.ui_icon.borrow().clone() else { continue };
                        let s2 = s.clone();
                        let button = block_table
                            .button_icon_style(
                                Rc::new(TextureRegionDrawable::new_region(&icon)),
                                Styles::selecti(),
                                Rc::new(move || {
                                    if Self::unlocked(block) {
                                        let input = Core::input();
                                        let icon = crate::ui::fonts::Fonts::get_unicode(&block.name);
                                        if (input.key_down(KeyCode::shiftLeft) || input.key_down(KeyCode::controlLeft)) && icon != 0 {
                                            Core::app().set_clipboard_text(&char::from_u32(icon as u32).map(String::from).unwrap_or_default());
                                            Vars::ui().show_info_fade("@copied");
                                            return;
                                        }
                                        let cur = InputHandler::block();
                                        let next = if cur.is_some_and(|c| same_block(c, block)) { None } else { Some(block) };
                                        InputHandler::set_block(next);
                                        Self::put_selected(&s2, s2.current_category.get(), next);
                                    }
                                }),
                            )
                            .size(46.0)
                            .group(&group)
                            .name(&format!("block-{}", block.name))
                            .get();
                        button.resize_image(Vars::iconMed);

                        let bw = Rc::downgrade(&button);
                        button.update(Rc::new(move || {
                            // color unplacable things gray
                            let Some(button) = bw.upgrade() else { return };
                            let player = Vars::player();
                            let core = player.core();
                            let state = Vars::state();
                            let reqs = block.requirements.borrow().clone();
                            let placeable = (state.rules.is_infinite_resources(player.team())
                                || (core.as_ref().is_some_and(|c| c.items().as_ref().is_some_and(|i| i.has_stacks_mult(&reqs, state.rules.build_cost_multiplier))) || state.rules.infinite_resources))
                                && player.is_builder();
                            let color = if placeable { Color::white } else { Color::gray };
                            button.for_each(&mut |e: &ElementRef| e.set_color(&color));
                            button.set_checked(InputHandler::block().is_some_and(|b| same_block(b, block)));

                            if !block.is_placeable() {
                                button.for_each(&mut |e: &ElementRef| e.set_color(&Color::darkGray));
                            }
                        }));

                        let s2 = s.clone();
                        button.hovered(Rc::new(move || s2.menu_hover_block.set(Some(block))));
                        let s2 = s.clone();
                        button.exited(Rc::new(move || {
                            if s2.menu_hover_block.get().is_some_and(|b| same_block(b, block)) {
                                s2.menu_hover_block.set(None);
                            }
                        }));
                    }
                    // add missing elements to even out table size
                    if index < 4 {
                        for _ in 0..(4 - index) {
                            block_table.add_empty().size(46.0);
                        }
                    }
                    block_table.act(0.0);
                    let saved = s.scroll_positions.borrow().iter().find(|(c, _)| *c == s.current_category.get()).map(|(_, v)| *v).unwrap_or(0.0);
                    if let Some(p) = s.block_pane.borrow().as_ref() {
                        p.set_scroll_y_force(saved);
                    }
                    let s2 = s.clone();
                    arc_core::rt::main_post::post(move || {
                        let saved = s2.scroll_positions.borrow().iter().find(|(c, _)| *c == s2.current_category.get()).map(|(_, v)| *v).unwrap_or(0.0);
                        if let Some(p) = s2.block_pane.borrow().clone() {
                            p.set_scroll_y_force(saved);
                            p.act(0.0);
                            p.layout();
                        }
                    });
                });

                // top table with hover info
                let s2 = s.clone();
                frame
                    .table_background_cons(Some(Tex::buttonEdge2()), move |top| {
                        *s2.top_table.borrow_mut() = Some(top.clone());
                        let s3 = s2.clone();
                        let inner = Table::create();
                        let weak = Rc::downgrade(&inner);
                        top.add(inner).grow_x().update(move |_| {
                            if let Some(t) = weak.upgrade() {
                                Self::update_top_table(&s3, &t);
                            }
                        });
                    })
                    .colspan(3)
                    .fill_x()
                    .visible_by({
                        let s2 = s.clone();
                        Rc::new(move || Self::has_info_box(&s2))
                    })
                    .touchable(Touchable::enabled)
                    .row();

                frame.image_empty().color(&Pal::gray).colspan(3).height(4.0).grow_x().row();

                let block_cat_table = Table::create();
                let command_table = Table::create_background(Some(Tex::pane2()));
                let main_stack = arc_core::scene::ui::layout::stack::Stack::new(vec![]);
                *s.block_cat_table.borrow_mut() = Some(block_cat_table.clone());
                *s.command_table.borrow_mut() = Some(command_table.clone());
                *s.main_stack.borrow_mut() = Some(main_stack.clone());

                {
                    let (s2, ms, bct, ct) = (s.clone(), Rc::downgrade(&main_stack), block_cat_table.clone(), command_table.clone());
                    main_stack.update(Rc::new(move || {
                        let Some(ms) = ms.upgrade() else { return };
                        let command_mode = Vars::control().input().command_mode.get();
                        if command_mode != s2.was_command_mode.get() {
                            ms.clear_children();
                            ms.add_child(if command_mode { ct.clone() as ElementRef } else { bct.clone() as ElementRef });

                            // hacky, but forces command table to be same width as blocks
                            if command_mode {
                                let w = bct.get_width() / Scl::scl1();
                                let last = ct.get_cells().iter().last().cloned();
                                if let Some(c) = last {
                                    arc_core::scene::ui::layout::cell::Cell::<dyn Element>::from_data(c).width(w);
                                }
                            }

                            s2.was_command_mode.set(command_mode);
                        }
                    }));
                }

                frame.add(main_stack.clone()).colspan(3).fill();

                frame.row();

                // for better inset visuals at the bottom
                frame
                    .rect(Rc::new(|x, y, w, _h| {
                        if Core::scene().margin_bottom.get() > 0.0 {
                            Tex::paneLeft().draw(x, 0.0, w, y);
                        }
                    }))
                    .colspan(3)
                    .fill_x()
                    .row();

                // commandTable: commanded units
                Self::build_command_table(&s, &command_table);

                // blockCatTable: all blocks | all categories
                {
                    let s2 = s.clone();
                    block_cat_table
                        .table_background_cons(Some(Tex::pane2()), move |blocks_select| {
                            blocks_select.margin(4.0).margin_top(0.0);
                            let s3 = s2.clone();
                            let pane_cell = blocks_select.pane_cons(move |blocks| {
                                *s3.block_table.borrow_mut() = Some(blocks.clone());
                            });
                            let pane = pane_cell
                                .height(194.0)
                                .update(|pane| {
                                    if pane.has_scroll() {
                                        let result = Core::scene().get_hover_element();
                                        if result.is_none_or(|r| !r.is_descendant_of(pane)) {
                                            Core::scene().set_scroll_focus(None);
                                        }
                                    }
                                })
                                .grow()
                                .get();
                            pane.set_style(Styles::small_pane());
                            *s2.block_pane.borrow_mut() = Some(pane);
                            blocks_select.row();
                            blocks_select
                                .table_cons(|t| {
                                    t.image_empty().color(&Pal::gray).height(4.0).colspan(4).grow_x();
                                    t.row();
                                    let input = Vars::control().input();
                                    (input.vt.get().build_placement_ui)(&input, t);
                                })
                                .name("inputTable")
                                .grow_x();
                        })
                        .grow_x()
                        .fill_y()
                        .bottom()
                        .touchable(Touchable::enabled);

                    let (s2, rc) = (s.clone(), rebuild_category.clone());
                    block_cat_table
                        .table_cons(move |categories| {
                            categories.bottom();
                            categories.add(CategoryBackground::create()).colspan(2).grow_x().grow_y().pad_top(-3.0).row();
                            categories.defaults().size(50.0);

                            let group = ButtonGroup::<ImageButton>::new();

                            // update category empty values
                            for cat in Category::all.iter().copied() {
                                let blocks = Self::get_unlocked_by_category(cat);
                                s2.category_empty.borrow_mut()[cat as usize] = blocks.is_empty();
                            }

                            let mut needs_assign = s2.category_empty.borrow()[s2.current_category.get() as usize];

                            for (f, cat) in Self::get_categories(&s2).into_iter().enumerate() {
                                if f % 2 == 0 {
                                    categories.row();
                                }

                                if s2.category_empty.borrow()[cat as usize] {
                                    categories.image(Some(Styles::black6()));
                                    continue;
                                }

                                if needs_assign {
                                    s2.current_category.set(cat);
                                    needs_assign = false;
                                }

                                let (s3, rc2, s4) = (s2.clone(), rc.clone(), s2.clone());
                                categories
                                    .button_icon_style(
                                        Vars::ui().get_icon(cat.name()),
                                        Styles::clear_togglei(),
                                        Rc::new(move || {
                                            s3.current_category.set(cat);
                                            if InputHandler::block().is_some() {
                                                InputHandler::set_block(Self::selected_block_for(&s3, s3.current_category.get()));
                                            }
                                            rc2();
                                        }),
                                    )
                                    .group(&group)
                                    .update(move |i| i.set_checked(s4.current_category.get() == cat))
                                    .name(&format!("category-{}", cat.name()));
                            }
                        })
                        .fill_y()
                        .bottom()
                        .touchable(Touchable::enabled);
                }

                main_stack.add_child(block_cat_table.clone() as ElementRef);

                rebuild_category();
                let (s2, rc) = (s.clone(), rebuild_category.clone());
                frame.update(Rc::new(move || {
                    let input = Vars::control().input();
                    if !input.command_mode.get() && Self::grid_update(&s2, &input) {
                        rc();
                    }
                }));
            });
        });
    }

    /// the `update` of the top (hover info) table
    fn update_top_table(s: &Rc<PState>, top_table: &Rc<Table>) {
        // find current hovered thing
        let hovered = s.hover.borrow().clone();
        let display_block = s.menu_hover_block.get().or_else(InputHandler::block);
        let display_state: Option<usize> = match (&display_block, &hovered) {
            (Some(b), _) => Some(b.id.get() as usize),
            (None, Some(h)) => Some(match h {
                Hovered::Unit(u) => Rc::as_ptr(u) as *const () as usize,
                Hovered::Building(b) => Rc::as_ptr(b) as *const () as usize,
                Hovered::Tile(t) => Rc::as_ptr(t) as *const () as usize,
            }),
            (None, None) => None,
        };
        let is_hovered = display_block.is_none(); // use hovered thing if displayblock is null

        // don't refresh unnecessarily
        // refresh only when the hover state changes, or the displayed block changes
        let player = Vars::player();
        if s.was_hovered.get() == is_hovered && *s.last_display_state.borrow() == display_state && s.last_team.get().is_some_and(|t| std::ptr::eq(t, player.team())) {
            return;
        }

        top_table.clear();
        top_table.top().left().margin(5.0);

        *s.last_display_state.borrow_mut() = display_state;
        s.was_hovered.set(is_hovered);
        s.last_team.set(Some(player.team()));

        // show details of selected block, with costs
        if let Some(display_block) = display_block {
            let s2 = s.clone();
            top_table
                .table_cons(move |header| {
                    let mut key_combo = String::new();
                    if !Vars::mobile() {
                        let blocks = Self::get_by_category(s2.current_category.get());
                        let selects = block_select();
                        for (i, b) in blocks.iter().enumerate() {
                            let i = i as i32;
                            if same_block(*b, display_block) && (i + 1) / 10 - 1 < selects.len() as i32 {
                                let key = |k: &Rc<arc_core::input::key_bind::KeyBind>| k.value.get().key.map(|code| code.get_name()).unwrap_or_default();
                                key_combo = format!(
                                    "{}{}{}]",
                                    Core::bundle().format("placement.blockselectkeys", &[arc_core::rt::message_format::FmtArg::Str(key(&selects[s2.current_category.get() as usize]))]),
                                    if i < 10 { String::new() } else { format!("{},", key(&selects[((i + 1) / 10 - 1) as usize])) },
                                    key(&selects[(i % 10) as usize])
                                );
                                break;
                            }
                        }
                    }
                    header.left();
                    if let Some(icon) = display_block.ui_icon.borrow().clone() {
                        header.add(Image::new_region(&icon)).scaling(Scaling::fit).size(8.0 * 4.0);
                    }
                    header
                        .label_wrap_prov(Rc::new(move || if !Self::unlocked(display_block) { Core::bundle().get("block.unknown") } else { format!("{}{}", display_block.localized_name.borrow(), key_combo) }))
                        .left()
                        .width(190.0)
                        .pad_left(5.0);
                    header.add_empty().grow_x();
                    if Self::unlocked(display_block) {
                        header
                            .button_style(
                                "?",
                                Styles::flat_bordert(),
                                Some(Rc::new(move || {
                                    if let Some(c) = Vars::ui().content.borrow().as_ref() {
                                        c.show(display_block);
                                    }
                                    Events::fire(&BlockInfoEvent);
                                })),
                            )
                            .size(8.0 * 5.0)
                            .pad_top(-5.0)
                            .pad_right(-5.0)
                            .right()
                            .grow()
                            .name("blockinfo");
                    }
                })
                .grow_x()
                .left();
            top_table.row();
            // add requirement table
            top_table
                .table_cons(move |req| {
                    req.top().left();

                    for stack in display_block.requirements.borrow().iter() {
                        let stack = stack.clone();
                        req.table_cons(move |line| {
                            line.left();
                            if let Some(icon) = stack.item.ui_icon.borrow().clone() {
                                line.image_region(&icon).size(8.0 * 2.0);
                            }
                            line.add_str(&stack.item.localized_name.borrow().clone()).max_width(140.0).fill_x().color(&Color::lightGray).pad_left(2.0).left().get().set_ellipsis(true);
                            let st = stack.clone();
                            line.label(Rc::new(move || {
                                let player = Vars::player();
                                let core = player.core();
                                let state = Vars::state();
                                let stackamount = Mathf_round(st.amount as f32 * state.rules.build_cost_multiplier);
                                if core.is_none() || state.rules.is_infinite_resources(player.team()) {
                                    return format!("*/{stackamount}");
                                }

                                let amount = core.unwrap().items().as_ref().map(|i| i.get(st.item)).unwrap_or(0);
                                let color = if (amount as f32) < stackamount as f32 / 2.0 {
                                    "[scarlet]"
                                } else if amount < stackamount {
                                    "[accent]"
                                } else {
                                    "[white]"
                                };

                                format!("{}{}[white]/{}", color, UI::format_amount(amount as i64), stackamount)
                            }))
                            .pad_left(5.0)
                            .wrap_fit(true); // TODO: in practice wrapping does nothing and items will go offscreen, is this fine?
                        })
                        .left();
                        req.row();
                    }
                })
                .grow_x()
                .left()
                .margin(3.0);

            top_table.row();
            top_table
                .collapser_cons(
                    move |b| {
                        b.left();
                        b.margin_top(2.0);
                        b.image(Some(Icon::cancel())).pad_right(2.0).color(&Color::scarlet);
                        b.label(Rc::new(move || Self::get_unplaceable_reason(Some(display_block)).unwrap_or_default())).width(190.0).wrap();
                    },
                    Rc::new(move || Self::get_unplaceable_reason(Some(display_block)).is_some()),
                )
                .left();
        } else if hovered.is_some() {
            // show hovered item, whatever that may be
            if let Some(h) = &hovered {
                Self::display_hovered(h, top_table);
            }
        }
    }

    /// `Displayable.display(Table)` of the hovered thing
    fn display_hovered(h: &Hovered, table: &Rc<Table>) {
        match h {
            Hovered::Unit(u) => u.type_().display(u, table),
            Hovered::Building(b) => b.display(table),
            Hovered::Tile(t) => t.display(table),
        }
    }

    /// the commands table of the command mode
    fn build_command_table(s: &Rc<PState>, command_table: &Rc<Table>) {
        use crate::ai::unit_command::UnitCommand;
        use crate::ai::unit_stance::UnitStance;

        command_table.set_touchable(Touchable::enabled);
        command_table.add_str(&Core::bundle().get("commandmode.name")).fill().center().label_align(Align::center).row();
        command_table.image_empty().color(&Pal::accent).grow_x().pad(20.0).pad_top(0.0).pad_bottom(4.0).row();
        let s2 = s.clone();
        command_table
            .table_cons(move |u| {
                let n_commands = Vars::content().unit_commands().len();
                let n_stances = Vars::content().unit_stances().len();
                let n_units = Vars::content().units().len();
                let active_commands = Rc::new(RefCell::new(vec![false; n_commands]));
                let active_stances = Rc::new(RefCell::new(vec![false; n_stances]));
                let available_commands = Rc::new(RefCell::new(vec![false; n_commands]));
                let available_stances = Rc::new(RefCell::new(vec![false; n_stances]));
                let active_types = Rc::new(RefCell::new(vec![false; n_units]));
                let prev_active_types = Rc::new(RefCell::new(vec![false; n_units]));

                u.left();
                let used_commands = Rc::new(RefCell::new(vec![false; n_commands]));
                let commands: Rc<RefCell<Vec<&'static UnitCommand>>> = Rc::new(RefCell::new(Vec::new()));

                let used_stances = Rc::new(RefCell::new(vec![false; n_stances]));
                let stances: Rc<RefCell<Vec<&'static UnitStance>>> = Rc::new(RefCell::new(Vec::new()));

                let counts = Rc::new(RefCell::new(vec![0i32; n_units]));

                let (uw, uc, us, cm, st, ac, ast, cn) = (Rc::downgrade(u), used_commands.clone(), used_stances.clone(), commands.clone(), stances.clone(), active_commands.clone(), active_stances.clone(), counts.clone());
                let rebuild_command: Rc<dyn Fn()> = Rc::new(move || {
                    let Some(u) = uw.upgrade() else { return };
                    {
                        let mut c = cn.borrow_mut();
                        let n = Vars::content().units().len();
                        if c.len() != n {
                            *c = vec![0; n];
                        }
                        for x in c.iter_mut() {
                            *x = 0;
                        }
                    }

                    u.clear_children();
                    let input = Vars::control().input();
                    let units: Vec<Rc<dyn Unitc>> = input.selected_units.borrow().clone();
                    if !units.is_empty() {
                        uc.borrow_mut().iter_mut().for_each(|x| *x = false);
                        us.borrow_mut().iter_mut().for_each(|x| *x = false);
                        cm.borrow_mut().clear();
                        st.borrow_mut().clear();

                        for unit in &units {
                            cn.borrow_mut()[unit.type_().id.get() as usize] += 1;

                            let mut stances_out: Vec<&'static UnitStance> = Vec::new();
                            unit.type_().get_unit_stances(&**unit, &mut stances_out);

                            for stance in stances_out {
                                if !us.borrow()[stance.id.get() as usize] {
                                    st.borrow_mut().push(stance);
                                    us.borrow_mut()[stance.id.get() as usize] = true;
                                }
                            }
                        }

                        let unitlist = u.table().grow_x().left().get();
                        unitlist.left();

                        let mut col = 0;
                        let counts_now: Vec<i32> = cn.borrow().clone();
                        for (i, count) in counts_now.iter().enumerate() {
                            if *count > 0 {
                                let Some(type_) = Vars::content().unit(i as i32) else { continue };
                                let (ty_a, ty_b) = (type_, type_);
                                let b = unitlist.add(StatValues::stack_content(type_, *count)).pad(4.0).get();
                                b.clear_listeners();
                                b.add_listener(Tooltips::get_instance().create_mobile(&type_.localized_name.borrow(), false));

                                if let Some(amount_label) = b.find("stack amount") {
                                    if let Some(l) = amount_label.find_class::<Label>() {
                                        let cn = cn.clone();
                                        l.set_text_prov(Rc::new(move || cn.borrow().get(i).copied().unwrap_or_default().to_string()));
                                    }
                                }

                                let listener = Rc::new(ClickListener::new());

                                // left click -> select
                                b.clicked_button(
                                    KeyCode::mouseLeft,
                                    Rc::new(move || {
                                        Vars::control().input().selected_units.borrow_mut().retain(|unit| std::ptr::addr_eq(unit.type_() as *const dyn crate::type_::unit_type::UnitTypeT, ty_a as *const dyn crate::type_::unit_type::UnitTypeT));
                                        Events::fire_enum(Trigger::unitCommandChange);
                                    }),
                                );
                                // right click -> remove
                                b.clicked_button(
                                    KeyCode::mouseRight,
                                    Rc::new(move || {
                                        Vars::control().input().selected_units.borrow_mut().retain(|unit| !std::ptr::addr_eq(unit.type_() as *const dyn crate::type_::unit_type::UnitTypeT, ty_b as *const dyn crate::type_::unit_type::UnitTypeT));
                                        Events::fire_enum(Trigger::unitCommandChange);
                                    }),
                                );

                                b.add_listener(listener.clone());
                                b.add_listener(Rc::new(HandCursorListener::new()));
                                // gray on hover
                                let icon_table = b.get_children().first().cloned();
                                if let Some(image) = icon_table.and_then(|t| t.get_children().first().cloned()) {
                                    b.update(Rc::new(move || image.set_color(&if listener.is_over() { Color::lightGray } else { Color::white })));
                                }

                                col += 1;
                                if col % 7 == 0 {
                                    unitlist.row();
                                }

                                for command in type_.commands.borrow().iter() {
                                    if !uc.borrow()[command.id.get() as usize] {
                                        cm.borrow_mut().push(*command);
                                        uc.borrow_mut()[command.id.get() as usize] = true;
                                    }
                                }
                            }
                        }

                        // list commands
                        if cm.borrow().len() > 1 {
                            u.row();

                            let (cm2, ac2, units2) = (cm.clone(), ac.clone(), units.clone());
                            u.table_cons(move |coms| {
                                coms.left();
                                let mut scol = 0;
                                for command in cm2.borrow().iter().copied() {
                                    let (units3, ac3) = (units2.clone(), ac2.clone());
                                    coms.button_icon_style(
                                        crate::gen_::Icon::icons().get(&command.icon.clone()).cloned().unwrap_or_else(Icon::cancel),
                                        Styles::clear_none_togglei(),
                                        Rc::new(move || {
                                            let ids: Vec<i32> = units3.iter().filter(|un| un.type_().allow_command(&***un, command)).map(|un| un.id()).collect();
                                            InputHandler::set_unit_command_chunked(&ids, command);
                                        }),
                                    )
                                    .checked_by(move |_| ac3.borrow()[command.id.get() as usize])
                                    .size(50.0)
                                    .tooltip_mobile(&command.localized(), true);

                                    scol += 1;
                                    if scol % 6 == 0 {
                                        coms.row();
                                    }
                                }
                            })
                            .fill_x()
                            .pad_top(4.0)
                            .left();
                        }

                        // list stances
                        if st.borrow().len() > 1 {
                            u.row();

                            if cm.borrow().len() > 1 {
                                u.add(Image::new_drawable(Some(Tex::whiteui()))).height(3.0).color(&Pal::gray).pad(7.0).grow_x().row();
                            }

                            let (st2, ast2, units2) = (st.clone(), ast.clone(), units.clone());
                            u.table_cons(move |coms| {
                                coms.left();
                                let mut scol = 0;
                                for stance in st2.borrow().iter().copied() {
                                    let (units3, ast3, ast4) = (units2.clone(), ast2.clone(), ast2.clone());
                                    coms.button_icon_style(
                                        crate::ai::unit_stance::UnitStance::get_icon(stance),
                                        Styles::clear_none_togglei(),
                                        Rc::new(move || {
                                            let ids: Vec<i32> = units3.iter().filter(|un| un.type_().allow_stance(&***un, stance)).map(|un| un.id()).collect();
                                            InputHandler::set_unit_stance_chunked(&ids, stance, !ast3.borrow()[stance.id.get() as usize]);
                                        }),
                                    )
                                    .checked_by(move |_| ast4.borrow()[stance.id.get() as usize])
                                    .size(50.0)
                                    .tooltip_mobile(&crate::ai::unit_stance::UnitStance::localized(stance), true);

                                    scol += 1;
                                    if scol % 6 == 0 {
                                        coms.row();
                                    }
                                }
                            })
                            .fill_x()
                            .pad_top(4.0)
                            .left();
                        }
                    } else {
                        u.add_str(&Core::bundle().get("commandmode.nounits")).color(&Color::lightGray).grow_x().center().label_align(Align::center).pad(6.0);
                    }
                });
                *s2.rebuild_command.borrow_mut() = Some(rebuild_command.clone());

                let (rc, ac, ast, avc, avs, at, pat, uc, us, cm, st) = (rebuild_command.clone(), active_commands, active_stances, available_commands, available_stances, active_types, prev_active_types, used_commands, used_stances, commands, stances);
                u.update(Rc::new(move || {
                    let input = Vars::control().input();
                    for v in [&ac, &ast, &avc, &avs, &at] {
                        v.borrow_mut().iter_mut().for_each(|x| *x = false);
                    }

                    // find the command that all units have, or null if they do not share one
                    for unit in input.selected_units.borrow().iter() {
                        if let Some(cmd) = unit.controller_ref().and_then(|c| c.controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>().map(|_| c.clone())).and_then(|c| c.controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>().map(|x| (x.command.get(), x.stances.borrow().clone()))) {
                            let (cmd_command, cmd_stances) = cmd;
                            if let Some(c) = cmd_command {
                                ac.borrow_mut()[c.id.get() as usize] = true;
                            }
                            let bits = cmd_stances;
                            for (i, b) in ast.borrow_mut().iter_mut().enumerate() {
                                *b |= bits.get(i as i32);
                            }
                        }

                        at.borrow_mut()[unit.type_().id.get() as usize] = true;

                        let mut stances_out: Vec<&'static UnitStance> = Vec::new();
                        unit.type_().get_unit_stances(&**unit, &mut stances_out);

                        for stance in stances_out {
                            avs.borrow_mut()[stance.id.get() as usize] = true;
                        }

                        for command in unit.type_().commands.borrow().iter() {
                            avc.borrow_mut()[command.id.get() as usize] = true;
                        }
                    }

                    if *uc.borrow() != *avc.borrow() || *us.borrow() != *avs.borrow() || *pat.borrow() != *at.borrow() {
                        rc();
                        *pat.borrow_mut() = at.borrow().clone();
                    }

                    // not a huge fan of running input logic here, but it's convenient as the stance arrays are all here...
                    for stance in st.borrow().iter().copied() {
                        // first stance must always be the stop stance
                        if let Some(kb) = stance.keybind.borrow().clone() {
                            if Core::input().key_tap_bind(&kb) {
                                let ids: Vec<i32> = input.selected_units.borrow().iter().filter(|un| un.type_().allow_stance(&***un, stance)).map(|un| un.id()).collect();
                                InputHandler::set_unit_stance_chunked(&ids, stance, !ast.borrow()[stance.id.get() as usize]);
                            }
                        }
                    }

                    for command in cm.borrow().iter().copied() {
                        // first stance must always be the stop stance
                        if let Some(kb) = command.keybind.borrow().clone() {
                            if Core::input().key_tap_bind(&kb) {
                                let ids: Vec<i32> = input.selected_units.borrow().iter().filter(|un| un.type_().allow_command(&***un, command)).map(|un| un.id()).collect();
                                InputHandler::set_unit_command_chunked(&ids, command);
                            }
                        }
                    }
                }));
                rebuild_command();
            })
            .grow();
    }

    /// `getUnplaceableReason(Block block)`
    fn get_unplaceable_reason(block: Option<&'static dyn BlockT>) -> Option<String> {
        let block = block?;
        let player = Vars::player();
        if !player.is_builder() {
            return Some("@unit.nobuild".into());
        }
        let state = Vars::state();
        if state.is_editor() {
            return None; // always placeable in editor as long as there's a builder
        }
        if !block.supports_env(state.rules.env) {
            return Some("@unsupported.environment".into());
        }
        if state.rules.is_banned_block(block) {
            return Some("@banned".into());
        }
        if block.is_over_placement_limit(player.team()) {
            return Some(Core::bundle().format("block.limit", &[arc_core::rt::message_format::FmtArg::Long(state.rules.block_limits.get(block.id.get() as i32) as i64)]));
        }
        None
    }

    /// `getCategories()`
    fn get_categories(s: &PState) -> Vec<Category> {
        let mut v: Vec<Category> = Category::all.to_vec();
        let empty = s.category_empty.borrow();
        v.sort_by_key(|c| empty[*c as usize]);
        v
    }

    /// `getByCategory(Category cat)`
    fn get_by_category(cat: Category) -> Vec<&'static dyn BlockT> {
        Vars::content().blocks().into_iter().filter(|b| b.category.get() == cat && b.is_visible() && b.environment_buildable()).collect()
    }

    /// `getUnlockedByCategory(Category cat)`
    fn get_unlocked_by_category(cat: Category) -> Vec<&'static dyn BlockT> {
        let mut v: Vec<&'static dyn BlockT> = Vars::content().blocks().into_iter().filter(|b| b.category.get() == cat && b.is_visible() && Self::unlocked(*b)).collect();
        v.sort_by_key(|b| !b.is_placeable());
        v
    }

    /// `unlocked(Block block)`
    fn unlocked(block: &dyn BlockT) -> bool {
        block.unlocked_now_host() && block.placeable_player.get() && block.environment_buildable() && block.supports_env(Vars::state().rules.env)
    }

    /// `hasInfoBox()`
    fn has_info_box(s: &Rc<PState>) -> bool {
        *s.hover.borrow_mut() = Self::hovered(s);
        InputHandler::block().is_some() || s.menu_hover_block.get().is_some() || s.hover.borrow().is_some()
    }

    /// @return the thing being hovered over.
    /// `hovered()`
    fn hovered(s: &Rc<PState>) -> Option<Hovered> {
        let input = Core::input();
        let top = s.top_table.borrow().clone()?;
        let mut v = arc_core::math::geom::vec2::Vec2::new(input.mouse_x() as f32, input.mouse_y() as f32);
        top.stage_to_local_coordinates(&mut v);

        // if the mouse intersects the table or the UI has the mouse, no hovering can occur
        if Core::scene().has_mouse_at(input.mouse_x() as f32, input.mouse_y() as f32) || top.hit(v.x, v.y, false).is_some() {
            return None;
        }

        let player = Vars::player();
        // check for a unit
        let unit = Units::closest_overlap(player.team(), input.mouse_world_x(), input.mouse_world_y(), 5.0, |u| !crate::gen_::Entityc::is_local(&**u) && u.displayable());
        // if cursor has a unit, display it
        if let Some(unit) = unit {
            return Some(Hovered::Unit(unit));
        }

        // check tile being hovered over
        let hover_tile = Vars::world().tile_world(input.mouse_world().x, input.mouse_world().y);
        if let Some(hover_tile) = hover_tile {
            if hover_tile.in_map_area() {
                // if the tile has a building, display it
                if let Some(b) = hover_tile.build() {
                    if b.displayable() && !b.in_fog_to(player.team()) && b.in_map_area() {
                        *s.next_flow_build.borrow_mut() = Some(b.clone());
                        return Some(Hovered::Building(b));
                    }
                }

                // if the tile has a drop, display the drop
                if hover_tile.displayable() {
                    return Some(Hovered::Tile(hover_tile));
                }
            }
        }

        None
    }
}

#[allow(non_snake_case)]
fn Mathf_round(f: f32) -> i32 {
    arc_core::math::mathf::Mathf::round(f)
}
