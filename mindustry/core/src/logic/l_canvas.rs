// port of: Mindustry-160.8/core/src/mindustry/logic/LCanvas.java

//! The logic editor canvas: a scrolling list of draggable statement elements with jump curves between them.
//!
//! Port notes: a statement shown in the editor lives in a shared cell ([`StatementRef`]); the UI closures of a
//! statement capture it and mutate it through `borrow_mut`. `LCanvas.canvas` (a static) is [`LCanvas::canvas`].
//! The Java inner classes are separate structs that embed their superclass: [`DragLayout`] (a `WidgetGroup`),
//! [`StatementElem`] (a `Table`), [`JumpButton`] (an `ImageButton`) and [`JumpCurve`] (an `Element`).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::fill::Fill;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::intersector::Intersector;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::event::hand_cursor_listener::HandCursorListener;
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::input_listener::InputListener;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::group::Group;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::cell::Cell as UiCell;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::layout::widget_group::WidgetGroup;
use arc_core::scene::ui::layout::wrap_table::WrapTable;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::tooltip::Tooltip;
use arc_core::struct_::bits::Bits;
use arc_core::util::align::Align;
use arc_core::util::time::Time;

use crate::gen_::{Icon, Tex};
use crate::graphics::pal::Pal;
use crate::logic::l_assembler::LAssembler;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_statement::LStatement;
use crate::logic::l_statements::JumpStatement;
use crate::ui::styles::Styles;
use crate::vars::Vars;

/// a statement held by the editor
pub type StatementRef = Rc<RefCell<Box<dyn LStatement>>>;

/// What a statement receives when it builds its UI: its own cell and its element.
#[derive(Clone)]
pub struct StatementCtx {
    pub st: StatementRef,
    pub elem: Weak<StatementElem>,
}

impl StatementCtx {
    /// runs `f` on the concrete statement (the setters of the UI closures)
    pub fn with<T: 'static, R>(&self, f: impl FnOnce(&mut T) -> R) -> Option<R> {
        let mut b = self.st.borrow_mut();
        b.as_any_mut().downcast_mut::<T>().map(f)
    }

    /// runs `f` on the concrete statement as soon as no borrow of the statement is held (a UI build holds a shared one)
    pub fn defer_with<T: 'static>(&self, f: impl FnOnce(&mut T) + 'static) {
        let ctx = self.clone();
        arc_core::rt::main_post::post(move || {
            ctx.with::<T, _>(f);
        });
    }

    /// reads the concrete statement
    pub fn read<T: 'static, R>(&self, f: impl FnOnce(&T) -> R) -> Option<R> {
        let b = self.st.borrow();
        b.as_any().downcast_ref::<T>().map(f)
    }
}

const INVALID_JUMP: i32 = i32::MAX; // terrible hack
const DYNAMIC_JUMP_HEIGHTS: bool = true;

thread_local! {
    /// `Vars.ui.logic.showAddDialog` (the logic dialog installs it)
    static ADD_DIALOG: RefCell<Option<Rc<dyn Fn(i32)>>> = const { RefCell::new(None) };
    /// `LCanvas.canvas`
    static CANVAS: RefCell<Weak<LCanvas>> = const { RefCell::new(Weak::new()) };
}

/// `LCanvas`
pub struct LCanvas {
    pub table: Table,
    pub statements: RefCell<Option<Rc<DragLayout>>>,
    pub pane: RefCell<Option<Rc<ScrollPane>>>,
    pub dragging: RefCell<Option<Rc<StatementElem>>>,
    pub hovered: RefCell<Option<Rc<StatementElem>>>,
    pub target_width: Cell<f32>,
    pub privileged: Cell<bool>,
    pub tooltips: RefCell<Vec<Rc<Tooltip>>>,
}

impl std::ops::Deref for LCanvas {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(LCanvas, table, LCanvas::VT);

/// the touch listener that hides the open tooltips (`Core.scene.addListener`)
struct HideTooltips;

impl InputListener for HideTooltips {
    fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) -> bool {
        // hide tooltips on tap
        let Some(canvas) = LCanvas::canvas() else { return false };
        for t in canvas.tooltips.borrow().iter() {
            t.get_container().to_front();
        }
        arc_core::rt::main_post::post(move || {
            if let Some(canvas) = LCanvas::canvas() {
                let tips: Vec<_> = canvas.tooltips.borrow_mut().drain(..).collect();
                for t in tips {
                    t.hide();
                }
            }
        });
        false
    }
}


impl LCanvas {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.logic.LCanvas", act: Self::act, ..Table::VT };

    /// `new LCanvas()`
    pub fn new() -> Rc<LCanvas> {
        let c = new_element(LCanvas {
            table: Table::new(),
            statements: RefCell::new(None),
            pane: RefCell::new(None),
            dragging: RefCell::new(None),
            hovered: RefCell::new(None),
            target_width: Cell::new(0.0),
            privileged: Cell::new(false),
            tooltips: RefCell::new(Vec::new()),
        });
        Table::init(&*c);
        CANVAS.with(|x| *x.borrow_mut() = Rc::downgrade(&c));

        Core::scene().add_listener(Rc::new(HideTooltips));

        Self::rebuild(&c);
        c
    }

    /// installs `ui.logic.showAddDialog`
    pub fn set_add_dialog(f: Rc<dyn Fn(i32)>) {
        ADD_DIALOG.with(|a| *a.borrow_mut() = Some(f));
    }

    /// `ui.logic.showAddDialog(int index)`
    pub fn show_add_dialog(index: i32) {
        if let Some(f) = ADD_DIALOG.with(|a| a.borrow().clone()) {
            f(index);
        }
    }

    /// `LCanvas.canvas`
    pub fn canvas() -> Option<Rc<LCanvas>> {
        CANVAS.with(|c| c.borrow().upgrade())
    }

    /// @return if statement elements should have rows.
    /// `isCompact()`
    pub fn is_compact() -> bool {
        (Core::graphics().get_width() as f32) < Scl::scl(900.0) * 1.2
    }

    /// `getTargetWidth()`
    pub fn get_target_width() -> f32 {
        if Self::is_compact() {
            410.0
        } else {
            Mathf::clamp(Core::graphics().get_width() as f32 / Scl::scl(1.0) * 0.95 - Scl::scl(80.0), 400.0, 1200.0)
        }
    }

    /// `tooltip(Cell<?> cell, String key)`
    pub fn tooltip<T: Element + 'static>(cell: &UiCell<T>, key: &str) {
        let lkey = key.to_lowercase().replace(' ', "");
        if Core::bundle().has(&lkey) {
            let text = Core::bundle().get(&lkey);
            let tip = Tooltip::new(move |t| {
                t.set_background(Some(Styles::black8()));
                t.margin(4.0);
                t.add_str(&format!("[lightgray]{text}")).style_label(&Styles::outline_label());
            });

            // mobile devices need long-press tooltips
            if Vars::mobile() {
                let tip = tip.clone();
                cell.get().add_listener(Rc::new_cyclic(|w: &Weak<LongPressTip>| LongPressTip {
                    gesture: arc_core::scene::event::element_gesture_listener::ElementGestureListener::new_params(w.clone() as Weak<dyn arc_core::scene::event::element_gesture_listener::ElementGestureListenerT>, 20.0, 0.4, 0.43, 0.15),
                    tip,
                }));
            } else {
                cell.get().add_listener(tip);
            }
        }
    }

    /// `tooltip(Cell<?> cell, Enum<?> key)`: `class_simple_name` is `key.getClass().getSimpleName()`
    pub fn tooltip_enum<T: Element + 'static>(cell: &UiCell<T>, class_simple_name: &str, name: &str) {
        let cl = format!("{}.{}", class_simple_name.to_lowercase(), name.to_lowercase());
        if Core::bundle().has(&cl) {
            Self::tooltip(cell, &cl);
        } else {
            Self::tooltip(cell, &format!("lenum.{name}"));
        }
    }

    /// `rebuild()`
    pub fn rebuild(this: &Rc<LCanvas>) {
        this.target_width.set(Self::get_target_width());
        let s = this.pane.borrow().as_ref().map_or(0.0, |p| p.get_visual_scroll_y());
        let to_load = if this.statements.borrow().is_some() { Some(this.save()) } else { None };

        this.table.clear();

        let statements = DragLayout::new(this);
        *this.statements.borrow_mut() = Some(statements.clone());

        let st2 = statements.clone();
        let pane = this
            .table
            .pane_cons(move |t| {
                t.center();
                t.add(st2.clone()).pad(2.0).center().width(Self::get_target_width());
                t.add_child(st2.jumps.clone());

                st2.jumps.set_touchable(Touchable::disabled);
                let (j, tw) = (st2.jumps.clone(), Rc::downgrade(t));
                st2.jumps.update(Rc::new(move || {
                    if let Some(t) = tw.upgrade() {
                        j.set_culling_area(t.get_culling_area());
                    }
                }));
                st2.jumps.base().cullable.set(false);
            })
            .grow()
            .get();
        pane.set_flick_scroll(false);
        pane.set_scroll_y_force(s);
        *this.pane.borrow_mut() = Some(pane);

        if let Some(to_load) = to_load {
            this.load(&to_load);
        }
    }

    pub fn statements(&self) -> Rc<DragLayout> {
        self.statements.borrow().clone().expect("statements")
    }

    /// `add(LStatement statement)`
    pub fn add_statement(this: &Rc<LCanvas>, statement: Box<dyn LStatement>) -> Rc<StatementElem> {
        let e = StatementElem::new(this, statement);
        this.statements().add_child(e.clone());
        e
    }

    /// `addAt(int at, LStatement statement)`
    pub fn add_at(this: &Rc<LCanvas>, at: i32, statement: Box<dyn LStatement>) {
        let e = StatementElem::new(this, statement);
        this.statements().add_child_at(at, e);
    }

    /// the statement elements, in order
    pub fn elems(&self) -> Vec<Rc<StatementElem>> {
        self.statements().get_children().iter().filter_map(|c| c.find_class::<StatementElem>().and_then(|e| e.me.borrow().upgrade())).collect()
    }

    /// `save()`
    pub fn save(&self) -> String {
        let elems = self.elems();
        for e in &elems {
            e.st.borrow_mut().save_ui(e);
        }
        let borrowed: Vec<_> = elems.iter().map(|e| e.st.borrow()).collect();
        let refs: Vec<&dyn LStatement> = borrowed.iter().map(|b| &***b).collect();
        LAssembler::write_refs(&refs)
    }

    /// `load(String asm)`
    pub fn load(&self, asm: &str) {
        let statements = self.statements();
        statements.jumps.clear();

        let mut read = LAssembler::read(asm, self.privileged.get());
        read.truncate(LExecutor::max_instructions() as usize);
        statements.clear_children();
        let me = Self::canvas().expect("canvas");
        let mut elems = Vec::new();
        for st in read {
            elems.push(Self::add_statement(&me, st));
        }

        for e in &elems {
            e.st.borrow_mut().setup_ui(e);
        }

        statements.update_jump_heights.set(true);
    }

    /// `clearStatements()`
    pub fn clear_statements(&self) {
        let s = self.statements();
        s.jumps.clear();
        s.clear_children();
    }

    /// `checkHovered()`
    fn check_hovered(&self) -> Option<Rc<StatementElem>> {
        let mut e = Core::scene().get_hover_element();
        while let Some(el) = e.clone() {
            if el.find_class::<StatementElem>().is_some() {
                break;
            }
            e = el.parent();
        }
        let e = e?;
        if self.is_descendant_of(&*e) {
            return None;
        }
        e.find_class::<StatementElem>().and_then(|x| x.me.borrow().upgrade())
    }

    /// `act(float delta)`
    fn act(this: &dyn Element, delta: f32) {
        (Table::VT.act)(this, delta);
        let me = this.find_class::<LCanvas>().expect("LCanvas");

        *me.hovered.borrow_mut() = me.check_hovered();

        if Core::input().is_touched() {
            let y = Core::input().mouse_y() as f32;
            let dst = (y - this.y()).min(Core::graphics().get_height() as f32 - y);
            if dst < Scl::scl(100.0) {
                // scroll margin
                let sign = Mathf::sign(Core::graphics().get_height() as f32 / 2.0 - y);
                if let Some(p) = me.pane.borrow().as_ref() {
                    p.set_scroll_y(p.get_scroll_y() + sign as f32 * Scl::scl(15.0) * Time::get().delta);
                }
            }
        }
    }
}

/// the mobile long-press listener of [`LCanvas::tooltip`]
struct LongPressTip {
    gesture: arc_core::scene::event::element_gesture_listener::ElementGestureListener,
    tip: Rc<Tooltip>,
}

impl arc_core::scene::event::element_gesture_listener::ElementGestureListenerT for LongPressTip {
    fn gesture(&self) -> &arc_core::scene::event::element_gesture_listener::ElementGestureListener {
        &self.gesture
    }

    fn long_press(&self, element: &ElementRef, x: f32, y: f32) -> bool {
        self.tip.show(element, x, y);
        if let Some(c) = LCanvas::canvas() {
            c.tooltips.borrow_mut().push(self.tip.clone());
        }
        // prevent touch down for other listeners
        let listeners: Vec<_> = element.get_listeners().iter().cloned().collect();
        for l in listeners {
            if let Some(cl) = l.as_click_listener() {
                cl.click().cancel();
            }
        }
        true
    }
}

arc_core::element_gesture_listener_impl!(LongPressTip);

// ---------------------------------------------------------------------------------------------------------------

/// `LCanvas.DragLayout`
pub struct DragLayout {
    pub widget: WidgetGroup,
    canvas: Weak<LCanvas>,
    space: Cell<f32>,
    pref_width: Cell<f32>,
    pref_height: Cell<f32>,
    seq: RefCell<Vec<ElementRef>>,
    insert_position: Cell<i32>,
    invalidated: Cell<bool>,
    pub jumps: Rc<Group>,
    processed_jumps: RefCell<Vec<Rc<JumpCurve>>>,
    repr_before: RefCell<BTreeMap<i32, Rc<JumpCurve>>>,
    repr_after: RefCell<BTreeMap<i32, Rc<JumpCurve>>>,
    pub update_jump_heights: Cell<bool>,
}

impl std::ops::Deref for DragLayout {
    type Target = WidgetGroup;

    fn deref(&self) -> &WidgetGroup {
        &self.widget
    }
}

arc_core::impl_element!(DragLayout, widget, DragLayout::VT);

thread_local! {
    static TMP_OCCUPIERS_1: RefCell<Vec<Rc<JumpCurve>>> = const { RefCell::new(Vec::new()) };
    static TMP_OCCUPIERS_2: RefCell<Vec<Rc<JumpCurve>>> = const { RefCell::new(Vec::new()) };
    static TMP_BITS_1: RefCell<Bits> = RefCell::new(Bits::new());
    static TMP_BITS_2: RefCell<Bits> = RefCell::new(Bits::new());
}

impl DragLayout {
    pub const VT: ElementVt = ElementVt {
        class_name: "mindustry.logic.LCanvas$DragLayout",
        layout: Self::layout,
        get_pref_width: |this| Self::d(this).pref_width.get(),
        get_pref_height: |this| Self::d(this).pref_height.get(),
        draw: Self::draw,
        ..WidgetGroup::VT
    };

    fn new(canvas: &Rc<LCanvas>) -> Rc<DragLayout> {
        let d = new_element(DragLayout {
            widget: WidgetGroup::new(),
            canvas: Rc::downgrade(canvas),
            space: Cell::new(Scl::scl(10.0)),
            pref_width: Cell::new(0.0),
            pref_height: Cell::new(0.0),
            seq: RefCell::new(Vec::new()),
            insert_position: Cell::new(0),
            invalidated: Cell::new(false),
            jumps: new_element(Group::new()),
            processed_jumps: RefCell::new(Vec::new()),
            repr_before: RefCell::new(BTreeMap::new()),
            repr_after: RefCell::new(BTreeMap::new()),
            update_jump_heights: Cell::new(true),
        });
        d.set_transform(true);
        d
    }

    fn d(this: &dyn Element) -> &DragLayout {
        this.find_class::<DragLayout>().expect("DragLayout")
    }

    fn canvas(&self) -> Rc<LCanvas> {
        self.canvas.upgrade().expect("LCanvas")
    }

    fn elem_of(e: &ElementRef) -> Rc<StatementElem> {
        StatementElem::from_ref(e).expect("StatementElem")
    }

    /// `layout()`
    fn layout(this: &dyn Element) {
        let d = Self::d(this);
        let canvas = d.canvas();
        d.invalidated.set(true);
        let mut cy = 0.0;
        d.seq.borrow_mut().clear();

        let children = this.get_children();
        let total_height: f32 = children.iter().map(|e| e.get_pref_height() + d.space.get()).sum();
        if !Mathf::equal_tol(this.get_height(), total_height, 1.0) || !Mathf::equal_tol(this.get_width(), Scl::scl(canvas.target_width.get()), 1.0) {
            d.pref_height.set(total_height);
            d.pref_width.set(Scl::scl(canvas.target_width.get()));
            this.set_size(Scl::scl(canvas.target_width.get()), total_height);
            this.invalidate_hierarchy();
        }

        let dragging = canvas.dragging.borrow().clone();
        // layout everything normally
        for (i, e) in children.iter().enumerate() {
            // ignore the dragged element
            if dragging.as_ref().is_some_and(|dg| std::ptr::addr_eq(Rc::as_ptr(e), &**dg as *const StatementElem as *const dyn Element)) {
                continue;
            }

            e.set_size(this.get_width(), e.get_pref_height());
            e.set_position_align(0.0, total_height - cy, Align::topLeft);
            Self::elem_of(e).update_address(i as i32);

            cy += e.get_pref_height() + d.space.get();
            d.seq.borrow_mut().push(e.clone());
        }

        // insert the dragged element if necessary
        if let Some(dragging) = &dragging {
            // find real position of dragged element top
            let real_y = dragging.get_y_align(Align::top) + dragging.base().translation.get().y;

            d.insert_position.set(0);

            let seq = d.seq.borrow().clone();
            for i in 0..seq.len() {
                let cur = &seq[i];
                // find fit point
                if real_y < cur.y() && (i == seq.len() - 1 || real_y > seq[i + 1].y()) {
                    d.insert_position.set(i as i32 + 1);
                    break;
                }
            }

            let shift_amount = dragging.get_height() + d.space.get();

            // shift elements below insertion point down
            for e in seq.iter().skip(d.insert_position.get() as usize) {
                e.set_y(e.y() - shift_amount);
            }
        }

        if DYNAMIC_JUMP_HEIGHTS {
            if d.update_jump_heights.get() {
                d.set_jump_heights();
            }
            d.update_jump_heights.set(false);
        }

        if let Some(parent) = this.parent() {
            if parent.find_class::<Table>().is_some() {
                this.set_culling_area(parent.find_class::<Group>().and_then(|g| g.get_culling_area()));
            }
        }
    }

    fn jump_curves(&self) -> Vec<Rc<JumpCurve>> {
        self.jumps.get_children().iter().filter_map(|e| e.find_class::<JumpCurve>().and_then(|c| c.me.borrow().upgrade())).collect()
    }

    /// `setJumpHeights()`
    fn set_jump_heights(&self) {
        let jumps = self.jump_curves();
        self.processed_jumps.borrow_mut().clear();
        self.repr_before.borrow_mut().clear();
        self.repr_after.borrow_mut().clear();
        for e2 in &jumps {
            e2.prepare_height();
            if e2.jump_ui_begin.get() == INVALID_JUMP {
                continue;
            }
            if e2.flipped.get() {
                if let Some(prev) = self.repr_after.borrow().get(&e2.jump_ui_begin.get()) {
                    if prev.jump_ui_end.get() >= e2.jump_ui_end.get() {
                        continue;
                    }
                }
                self.repr_after.borrow_mut().insert(e2.jump_ui_begin.get(), e2.clone());
            } else {
                if let Some(prev) = self.repr_before.borrow().get(&e2.jump_ui_end.get()) {
                    if prev.jump_ui_begin.get() <= e2.jump_ui_begin.get() {
                        continue;
                    }
                }
                self.repr_before.borrow_mut().insert(e2.jump_ui_end.get(), e2.clone());
            }
        }
        {
            let mut p = self.processed_jumps.borrow_mut();
            p.extend(self.repr_before.borrow().values().cloned());
            p.extend(self.repr_after.borrow().values().cloned());
            p.sort_by_key(|j| j.jump_ui_begin.get());
        }

        let mut occupiers: Vec<Rc<JumpCurve>> = Vec::new();
        let mut occupied = Bits::new();
        let n = self.processed_jumps.borrow().len();
        for i in 0..n {
            let cur = self.processed_jumps.borrow()[i].clone();
            occupiers.retain(|e| {
                if e.jump_ui_end.get() > cur.jump_ui_begin.get() {
                    return true;
                }
                occupied.clear_bit(e.pred_height.get());
                false
            });
            let h = self.get_jump_height(i, &occupiers, &occupied);
            occupiers.push(cur);
            occupied.set(h);
        }

        for e2 in &jumps {
            if e2.jump_ui_begin.get() == INVALID_JUMP {
                continue;
            }
            let h = if e2.flipped.get() { self.repr_after.borrow()[&e2.jump_ui_begin.get()].pred_height.get() } else { self.repr_before.borrow()[&e2.jump_ui_end.get()].pred_height.get() };
            e2.pred_height.set(h);
            e2.marked_done.set(true);
        }
    }

    /// `getJumpHeight(int index, Seq<JumpCurve> occupiers, Bits occupied)`
    fn get_jump_height(&self, index: usize, occupiers: &[Rc<JumpCurve>], occupied: &Bits) -> i32 {
        let jmp = self.processed_jumps.borrow()[index].clone();
        if jmp.marked_done.get() {
            return jmp.pred_height.get();
        }

        let mut tmp_occupiers: Vec<Rc<JumpCurve>> = occupiers.to_vec();
        let mut tmp_occupied = occupied.clone();

        let mut max = -1;
        let n = self.processed_jumps.borrow().len();
        for i in (index + 1)..n {
            let cur = self.processed_jumps.borrow()[i].clone();
            if cur.jump_ui_end.get() > jmp.jump_ui_end.get() {
                continue;
            }
            tmp_occupiers.retain(|e| {
                if e.jump_ui_end.get() > cur.jump_ui_begin.get() {
                    return true;
                }
                tmp_occupied.clear_bit(e.pred_height.get());
                false
            });
            let h = self.get_jump_height(i, &tmp_occupiers, &tmp_occupied);
            tmp_occupiers.push(cur);
            tmp_occupied.set(h);
            max = max.max(h);
        }

        jmp.pred_height.set(occupied.next_clear_bit(max + 1));
        jmp.marked_done.set(true);

        jmp.pred_height.get()
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        let d = Self::d(this);
        let canvas = d.canvas();
        Draw::alpha(this.parent_alpha());

        // draw selection box indicating placement position
        let dragging = canvas.dragging.borrow().clone();
        if let Some(dragging) = &dragging {
            let seq = d.seq.borrow();
            if d.insert_position.get() as usize <= seq.len() {
                let shift_amount = dragging.get_height();
                let last_x = this.x();
                let last_y = if d.insert_position.get() == 0 { this.get_height() + this.y() } else { seq[d.insert_position.get() as usize - 1].y() + this.y() - d.space.get() };

                Tex::pane().draw(last_x, last_y - shift_amount, this.get_width(), dragging.get_height());
            }
        }

        if d.invalidated.get() {
            for c in this.get_children() {
                c.base().cullable.set(false);
            }
        }

        (WidgetGroup::VT.draw)(this);

        if d.invalidated.get() {
            for c in this.get_children() {
                c.base().cullable.set(true);
            }
            d.invalidated.set(false);
        }
    }

    /// `finishLayout()`
    pub fn finish_layout(&self) {
        let canvas = self.canvas();
        let dragging = canvas.dragging.borrow().clone();
        if let Some(dragging) = dragging {
            // reset translation first
            for child in self.get_children() {
                child.set_translation(0.0, 0.0);
            }
            self.clear_children();

            // reorder things
            let seq = self.seq.borrow().clone();
            let ip = self.insert_position.get() as usize;
            for e in seq.iter().take(ip) {
                self.add_child(e.clone());
            }

            self.add_child(dragging.clone());

            for e in seq.iter().skip(ip) {
                self.add_child(e.clone());
            }

            *canvas.dragging.borrow_mut() = None;
            self.invalidate_hierarchy();
        }

        self.update_jump_heights.set(true);
    }
}

// ---------------------------------------------------------------------------------------------------------------

/// `LCanvas.StatementElem`
pub struct StatementElem {
    pub table: Table,
    pub st: StatementRef,
    pub index: Cell<i32>,
    address_label: RefCell<Option<Rc<Label>>>,
    /// the title label (`find("statement-name")`)
    pub title: RefCell<Option<Rc<Label>>>,
    canvas: Weak<LCanvas>,
    me: RefCell<Weak<StatementElem>>,
}

impl std::ops::Deref for StatementElem {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(StatementElem, table, StatementElem::VT);

/// the touch handling of the title bar of a statement (drag to reorder, middle click to copy)
struct DragHandle {
    elem: Weak<StatementElem>,
    canvas: Weak<LCanvas>,
    lastx: Cell<f32>,
    lasty: Cell<f32>,
}

impl InputListener for DragHandle {
    fn touch_down(&self, event: &InputEvent, x: f32, y: f32, _pointer: i32, button: KeyCode) -> bool {
        // don't start dragging when pressing the menu buttons
        if event.base.target_actor.borrow().as_ref().is_some_and(|t| t.find_class::<arc_core::scene::ui::image::Image>().is_some()) {
            return false;
        }
        let (Some(elem), Some(canvas)) = (self.elem.upgrade(), self.canvas.upgrade()) else { return false };

        if button == KeyCode::mouseMiddle {
            elem.copy();
            return false;
        }

        let mut v = Vec2::new(x, y);
        elem.local_to_parent_coordinates(&mut v);
        self.lastx.set(v.x);
        self.lasty.set(v.y);
        *canvas.dragging.borrow_mut() = Some(elem.clone());
        elem.to_front();
        canvas.statements().update_jump_heights.set(true);
        canvas.statements().invalidate();
        true
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        let (Some(elem), Some(canvas)) = (self.elem.upgrade(), self.canvas.upgrade()) else { return };
        let mut v = Vec2::new(x, y);
        elem.local_to_parent_coordinates(&mut v);

        let t = elem.base().translation.get();
        elem.base().translation.set(Vec2::new(t.x + v.x - self.lastx.get(), t.y + v.y - self.lasty.get()));
        self.lastx.set(v.x);
        self.lasty.set(v.y);

        canvas.statements().invalidate();
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        if let Some(canvas) = self.canvas.upgrade() {
            canvas.statements().finish_layout();
        }
    }
}


impl StatementElem {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.logic.LCanvas$StatementElem", draw: Self::draw, ..Table::VT };

    /// `new StatementElem(LStatement st)`
    pub fn new(canvas: &Rc<LCanvas>, st: Box<dyn LStatement>) -> Rc<StatementElem> {
        let color = st.category().color;
        let use_wrapping = st.use_wrapping();
        let localized = st.localized_name();
        let st: StatementRef = Rc::new(RefCell::new(st));

        let this = new_element(StatementElem {
            table: Table::new(),
            st: st.clone(),
            index: Cell::new(0),
            address_label: RefCell::new(None),
            title: RefCell::new(None),
            canvas: Rc::downgrade(canvas),
            me: RefCell::new(Weak::new()),
        });
        Table::init(&*this);
        *this.me.borrow_mut() = Rc::downgrade(&this);

        this.set_background(Some(Tex::whitePane()));
        this.set_color(&color);
        this.margin(0.0);
        this.set_touchable(Touchable::enabled);

        {
            let (tw, cw) = (Rc::downgrade(&this), Rc::downgrade(canvas));
            this.table_background_cons(Some(Tex::whiteui()), move |t| {
                t.set_color(&color);
                t.add_listener(Rc::new(HandCursorListener::new()));

                t.margin(6.0);
                t.set_touchable(Touchable::enabled);

                let title = t.add_str(&localized).style_label(&Styles::outline_label()).name("statement-name").color(&color).pad_right(8.0).get();
                if let Some(this) = tw.upgrade() {
                    *this.title.borrow_mut() = Some(title);
                }
                t.add_empty().grow_x();

                let label = t.add_str("0").style_label(&Styles::outline_label()).color(&color).pad_right(8.0).get();
                if let Some(this) = tw.upgrade() {
                    *this.address_label.borrow_mut() = Some(label);
                }

                // taken from foo's client
                {
                    let (tw, cw) = (tw.clone(), cw.clone());
                    let cw2 = cw.clone();
                    t.button_icon_style(Icon::add(), Styles::logici(), Rc::new(move || {
                        if let Some(this) = tw.upgrade() {
                            LCanvas::show_add_dialog(this.index.get() + 1);
                        }
                    }))
                    .disabled_by(move |_| cw2.upgrade().is_some_and(|c| c.statements().get_children().len() as i32 >= LExecutor::max_instructions()))
                    .size(24.0)
                    .pad_right(6.0);
                }

                {
                    let (tw, cw) = (tw.clone(), cw.clone());
                    let button = t
                        .button_icon_style(Icon::copy(), Styles::logici(), Rc::new(|| {}))
                        .size(24.0)
                        .pad_right(6.0)
                        .disabled_by(move |_| cw.upgrade().is_some_and(|c| c.statements().get_children().len() as i32 >= LExecutor::max_instructions()))
                        .get();
                    button.tapped(Rc::new(move || {
                        if let Some(this) = tw.upgrade() {
                            this.copy();
                        }
                    }));
                }

                {
                    let (tw, cw) = (tw.clone(), cw.clone());
                    t.button_icon_style(Icon::cancel(), Styles::logici(), Rc::new(move || {
                        if let (Some(this), Some(canvas)) = (tw.upgrade(), cw.upgrade()) {
                            this.remove();
                            *canvas.dragging.borrow_mut() = None;
                            canvas.statements().update_jump_heights.set(true);
                        }
                    }))
                    .size(24.0);
                }

                t.add_listener(Rc::new(DragHandle { elem: tw.clone(), canvas: cw.clone(), lastx: Cell::new(0.0), lasty: Cell::new(0.0) }));
            })
            .grow_x()
            .height(38.0);
        }

        this.row();

        let ctx = StatementCtx { st: st.clone(), elem: Rc::downgrade(&this) };
        let setup = |t: &Table| {
            t.left();
            t.margin_left(4.0);
            t.set_color(&color);
            if use_wrapping {
                t.margin_right(4.0);
            }
            st.borrow().build_ui(&ctx, t);
        };
        if use_wrapping {
            let t = WrapTable::new();
            setup(&t.table);
            this.add(t).pad(4.0).pad_top(2.0).left().grow();
        } else {
            let t = Table::create();
            setup(&t);
            this.add(t).pad(4.0).pad_top(2.0).left().grow();
        }

        this.margin_bottom(7.0);
        this
    }

    /// the `StatementElem` behind an element reference
    pub fn from_ref(e: &ElementRef) -> Option<Rc<StatementElem>> {
        e.find_class::<StatementElem>().and_then(|x| x.me.borrow().upgrade())
    }

    /// `updateAddress(int index)`
    pub fn update_address(&self, index: i32) {
        self.index.set(index);
        if let Some(l) = self.address_label.borrow().as_ref() {
            l.set_text(&index.to_string());
        }
    }

    /// `copy()`
    pub fn copy(self: &Rc<Self>) {
        let Some(canvas) = self.canvas.upgrade() else { return };
        self.st.borrow_mut().save_ui(self);
        let copy = self.st.borrow().copy();

        if let Some(mut copy) = copy {
            if let Some(j) = copy.as_any_mut().downcast_mut::<JumpStatement>() {
                if j.dest_index != -1 {
                    let index = canvas.elems().iter().position(|e| Rc::ptr_eq(e, self)).map_or(-1, |i| i as i32);
                    if index != -1 && index < j.dest_index {
                        j.dest_index += 1;
                    }
                }
            }

            let s = StatementElem::new(&canvas, copy);

            canvas.statements().add_child_after(&(self.clone() as ElementRef), s.clone());
            s.st.borrow_mut().setup_ui(&s);
            canvas.statements().update_jump_heights.set(true);
        }
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        let pad = 5.0;
        Fill::drop_shadow(this.x() + this.get_width() / 2.0, this.y() + this.get_height() / 2.0, this.get_width() + pad, this.get_height() + pad, 10.0, 0.9 * this.parent_alpha());

        Draw::color_rgba(0.0, 0.0, 0.0, 0.3 * this.parent_alpha());
        Fill::crect(this.x(), this.y(), this.get_width(), this.get_height());
        Draw::reset();

        (Table::VT.draw)(this);
    }
}

// ---------------------------------------------------------------------------------------------------------------

/// `LCanvas.JumpButton`
pub struct JumpButton {
    pub button: ImageButton,
    hover_color: Color,
    to: Rc<dyn Fn() -> Option<Rc<StatementElem>>>,
    pub selecting: Cell<bool>,
    pub mx: Cell<f32>,
    pub my: Cell<f32>,
    listener: Rc<arc_core::scene::event::click_listener::ClickListener>,
    pub curve: RefCell<Option<Rc<JumpCurve>>>,
    pub elem: Weak<StatementElem>,
}

impl std::ops::Deref for JumpButton {
    type Target = ImageButton;

    fn deref(&self) -> &ImageButton {
        &self.button
    }
}

arc_core::impl_element!(JumpButton, button, JumpButton::VT);

struct JumpTouch {
    button: Weak<JumpButton>,
    setter: Rc<dyn Fn(Option<Rc<StatementElem>>)>,
}

impl InputListener for JumpTouch {
    fn touch_down(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, _code: KeyCode) -> bool {
        let Some(b) = self.button.upgrade() else { return false };
        b.selecting.set(true);
        (self.setter)(None);
        b.mx.set(x);
        b.my.set(y);
        if let Some(c) = LCanvas::canvas() {
            c.statements().update_jump_heights.set(true);
        }
        true
    }

    fn touch_dragged(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32) {
        if let Some(b) = self.button.upgrade() {
            b.mx.set(x);
            b.my.set(y);
        }
    }

    fn touch_up(&self, _event: &InputEvent, x: f32, y: f32, _pointer: i32, _code: KeyCode) {
        let Some(b) = self.button.upgrade() else { return };
        let mut v = Vec2::new(x, y);
        b.local_to_stage_coordinates(&mut v);
        let Some(canvas) = LCanvas::canvas() else { return };
        let elem = canvas.hovered.borrow().clone();

        match elem {
            Some(elem) if !b.is_descendant_of(&*elem) => (self.setter)(Some(elem)),
            _ => (self.setter)(None),
        }
        b.selecting.set(false);
        canvas.statements().update_jump_heights.set(true);
    }
}


impl JumpButton {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.logic.LCanvas$JumpButton", set_scene: Self::set_scene, ..ImageButton::VT };

    /// `new JumpButton(Prov<StatementElem> getter, Cons<StatementElem> setter, StatementElem elem)`
    pub fn new(getter: Rc<dyn Fn() -> Option<Rc<StatementElem>>>, setter: Rc<dyn Fn(Option<Rc<StatementElem>>)>, elem: Weak<StatementElem>) -> Rc<JumpButton> {
        let mut style = arc_core::scene::ui::image_button::ImageButtonStyle::new();
        style.image_up_color = Some(Color::white);
        let listener = Rc::new(arc_core::scene::event::click_listener::ClickListener::new());
        let button = new_element(JumpButton {
            button: ImageButton::new_part(),
            hover_color: Pal::place,
            to: getter.clone(),
            selecting: Cell::new(false),
            mx: Cell::new(0.0),
            my: Cell::new(0.0),
            listener: listener.clone(),
            curve: RefCell::new(None),
            elem,
        });
        let style = Rc::new(style);
        ImageButton::init(&*button, style.clone());
        {
            let mut st = arc_core::scene::ui::image_button::ImageButtonStyle::copy(&style);
            st.image_up = Some(Tex::logicNode());
            button.set_style(Rc::new(st));
        }

        button.add_listener(listener.clone());
        button.add_listener(Rc::new(JumpTouch { button: Rc::downgrade(&button), setter: setter.clone() }));

        let bw = Rc::downgrade(&button);
        button.update(Rc::new(move || {
            let Some(b) = bw.upgrade() else { return };
            if let Some(to) = (b.to)() {
                if to.parent().is_none() {
                    setter(None);
                }
            }

            b.set_color(&if b.listener.is_over() { b.hover_color } else { Color::white });
            let mut st = arc_core::scene::ui::image_button::ImageButtonStyle::copy(&b.button.get_style());
            st.image_up_color = Some(b.color());
            b.button.set_style(Rc::new(st));
        }));

        *button.curve.borrow_mut() = Some(JumpCurve::new(&button));
        button
    }

    /// `setScene(Scene stage)`
    fn set_scene(this: &dyn Element, stage: Option<&Rc<arc_core::scene::scene::Scene>>) {
        (ImageButton::VT.set_scene)(this, stage);
        let b = this.find_class::<JumpButton>().expect("JumpButton");
        let curve = b.curve.borrow().clone();
        let Some(curve) = curve else { return };

        if stage.is_none() {
            curve.remove();
        } else if let Some(canvas) = LCanvas::canvas() {
            canvas.statements().jumps.add_child(curve);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------

/// `LCanvas.JumpCurve`
pub struct JumpCurve {
    pub base: arc_core::scene::element::BaseElement,
    pub button: Weak<JumpButton>,
    inverted_height: Cell<bool>,
    // for jump prediction; see DragLayout
    pub pred_height: Cell<i32>,
    pub marked_done: Cell<bool>,
    pub jump_ui_begin: Cell<i32>,
    pub jump_ui_end: Cell<i32>,
    pub flipped: Cell<bool>,
    ui_height: Cell<f32>,
    me: RefCell<Weak<JumpCurve>>,
}

arc_core::impl_element!(JumpCurve, base, JumpCurve::VT);

impl JumpCurve {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.logic.LCanvas$JumpCurve", set_size: Self::set_size, act: Self::act, draw: Self::draw, ..arc_core::scene::element::BaseElement::VT };

    fn new(button: &Rc<JumpButton>) -> Rc<JumpCurve> {
        let c = new_element(JumpCurve {
            base: arc_core::scene::element::BaseElement::new(),
            button: Rc::downgrade(button),
            inverted_height: Cell::new(false),
            pred_height: Cell::new(0),
            marked_done: Cell::new(false),
            jump_ui_begin: Cell::new(0),
            jump_ui_end: Cell::new(0),
            flipped: Cell::new(false),
            ui_height: Cell::new(60.0),
            me: RefCell::new(Weak::new()),
        });
        *c.me.borrow_mut() = Rc::downgrade(&c);
        c
    }

    fn c(this: &dyn Element) -> &JumpCurve {
        this.find_class::<JumpCurve>().expect("JumpCurve")
    }

    /// `setSize(float width, float height)`
    fn set_size(this: &dyn Element, width: f32, mut height: f32) {
        let c = Self::c(this);
        if height < 0.0 {
            this.set_y(this.y() + height);
            height = -height;
            c.inverted_height.set(true);
        }
        (arc_core::scene::element::BaseElement::VT.set_size)(this, width, height);
    }

    /// `act(float delta)`
    fn act(this: &dyn Element, delta: f32) {
        (arc_core::scene::element::BaseElement::VT.act)(this, delta);
        let c = Self::c(this);
        let Some(button) = c.button.upgrade() else { return };
        let Some(canvas) = LCanvas::canvas() else { return };

        // MDTX(WayZer, 2024/8/6) Support Cull
        c.inverted_height.set(false);
        let desc = canvas.statements().jumps.parent();
        let mut t = Vec2::new(button.get_width() / 2.0, button.get_height() / 2.0);
        button.local_to_ascendant_coordinates(desc.as_deref(), &mut t);
        this.set_position(t.x, t.y);
        let to = (button.to)();
        let hover = if to.is_none() && button.selecting.get() { canvas.hovered.borrow().clone() } else { to };
        if let Some(hover) = hover {
            let mut t = Vec2::new(hover.get_width(), hover.get_height() / 2.0);
            hover.local_to_ascendant_coordinates(desc.as_deref(), &mut t);
            this.set_size(t.x - this.x(), t.y - this.y());
        } else if button.selecting.get() {
            this.set_size(button.mx.get(), button.my.get());
        } else {
            this.set_size(0.0, 0.0);
        }

        if button.listener.is_over() {
            this.to_front();
        }
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        if this.get_height() == 0.0 {
            return;
        }
        let c = Self::c(this);
        let Some(button) = c.button.upgrade() else { return };
        let Some(canvas) = LCanvas::canvas() else { return };
        let inv = c.inverted_height.get();
        let mut t = Vec2::new(this.get_width(), if !inv { this.get_height() } else { 0.0 });
        let mut r = Vec2::new(0.0, if !inv { 0.0 } else { this.get_height() });

        let desc = canvas.pane.borrow().clone();
        this.local_to_ascendant_coordinates(desc.as_deref().map(|p| p as &dyn Element), &mut r);
        this.local_to_ascendant_coordinates(desc.as_deref().map(|p| p as &dyn Element), &mut t);

        c.draw_curve(&button, r.x, r.y, t.x, t.y, this.parent_alpha());

        let s = button.get_width();
        Draw::color_ca(&button.color(), this.parent_alpha());
        Tex::logicNode().draw(t.x + s * 0.75, t.y - s / 2.0, -s, s);
        Draw::reset();
    }

    /// `drawCurve(float x, float y, float x2, float y2)`
    fn draw_curve(&self, button: &JumpButton, x: f32, y: f32, x2: f32, y2: f32, parent_alpha: f32) {
        Lines::stroke_color(Scl::scl(4.0), &button.color());
        Draw::alpha(parent_alpha);

        // exponential smoothing
        let portrait = Core::graphics().is_portrait();
        self.ui_height.set(Mathf::lerp(
            Scl::scl(if portrait { 20.0 } else { 40.0 }) + Scl::scl(if portrait { 8.0 } else { 10.0 }) * self.pred_height.get() as f32,
            self.ui_height.get(),
            if DYNAMIC_JUMP_HEIGHTS { Mathf::pow(0.9, Time::get().delta) } else { 0.0 },
        ));
        let ui_height = self.ui_height.get();

        // trapezoidal jumps
        let dy = (if y2 == y { 0.0 } else if y2 > y { 1.0 } else { -1.0 }) * ui_height * 0.5;
        // there's absolutely a better way to detect invalid trapezoids, but this probably isn't *that* slow and I don't care to fix it right now
        let mut v3 = Vec2::default();
        if Intersector::intersect_segments_xy(x, y, x + ui_height, y + dy, x2, y2, x + ui_height, y2 - dy, Some(&mut v3)) {
            Lines::begin_line();
            Lines::line_point(x, y);
            Lines::line_point(v3.x, v3.y);
            Lines::line_point(x2, y2);
            Lines::end_line();
        } else {
            Lines::begin_line();
            Lines::line_point(x, y);
            Lines::line_point(x + ui_height, y + dy);
            Lines::line_point(x + ui_height, y2 - dy);
            Lines::line_point(x2, y2);
            Lines::end_line();
        }
    }

    /// `prepareHeight()`
    pub fn prepare_height(&self) {
        let button = self.button.upgrade();
        let to = button.as_ref().and_then(|b| (b.to)());
        match (button, to) {
            (Some(b), Some(to)) => {
                self.marked_done.set(false);
                let i = b.elem.upgrade().map_or(0, |e| e.index.get());
                let j = to.index.get();
                self.flipped.set(i >= j);
                self.jump_ui_begin.set(i.min(j));
                self.jump_ui_end.set(i.max(j));
                // height will be recalculated later
            }
            _ => {
                self.marked_done.set(true);
                self.pred_height.set(0);
                self.flipped.set(false);
                self.jump_ui_begin.set(INVALID_JUMP);
                self.jump_ui_end.set(INVALID_JUMP);
            }
        }
    }
}
