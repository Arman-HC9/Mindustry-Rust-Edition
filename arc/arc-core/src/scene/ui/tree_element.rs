// port of: Arc-160.8/arc-core/src/arc/scene/ui/TreeElement.java

//! A tree widget where each node has an icon, element, and child nodes.
//!
//! The preferred size of the tree is determined by the preferred size of the elements for the expanded nodes.
//!
//! `ChangeEvent` is fired when the selected node changes.
//! @author Nathan Sweet
//!
//! Port notes: a node is a cheap handle ([`TreeElementNode`], identity equality) on shared node data; the parent node is
//! held weakly. The node object is a reflected [`Value`] (Java `Object`, compared with `equals`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use crate::core::Core;
use crate::graphics::color::Color;
use crate::graphics::g2d::draw::Draw;
use crate::rt::java::{math_round_f, JavaHash};
use crate::rt::reflect::Value;
use crate::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use crate::scene::event::click_listener::{ClickListener, ClickListenerT};
use crate::scene::event::input_event::InputEvent;
use crate::scene::event::input_listener::InputListener;
use crate::scene::style::drawable::DrawableRef;
use crate::scene::ui::layout::widget_group::WidgetGroup;
use crate::scene::utils::selection::Selection;
use crate::struct_::seq::Seq;

/// The style for a `TreeElement`.
/// @author Nathan Sweet
#[derive(Clone, Default)]
pub struct TreeStyle {
    pub plus: Option<DrawableRef>,
    pub minus: Option<DrawableRef>,
    /// Optional.
    pub over: Option<DrawableRef>,
    pub selection: Option<DrawableRef>,
    pub background: Option<DrawableRef>,
}

impl TreeStyle {
    pub fn new() -> Self {
        Self::default()
    }

    /// `TreeStyle(Drawable plus, Drawable minus, Drawable selection)`
    pub fn new_drawables(plus: Option<DrawableRef>, minus: Option<DrawableRef>, selection: Option<DrawableRef>) -> Self {
        TreeStyle { plus, minus, selection, ..Self::default() }
    }

    /// `TreeStyle(TreeStyle style)` (over and background are not copied)
    pub fn copy(style: &TreeStyle) -> Self {
        TreeStyle { plus: style.plus.clone(), minus: style.minus.clone(), selection: style.selection.clone(), ..Self::default() }
    }
}

/// `Cons<Cons<TreeElementNode>>`: a child node provider.
pub type ChildProvider = Rc<dyn Fn(&dyn Fn(TreeElementNode))>;

pub struct NodeData {
    children: RefCell<Seq<TreeElementNode>>,
    child_provider: RefCell<Option<ChildProvider>>,
    element: ElementRef,
    parent: RefCell<Option<Weak<NodeData>>>,
    selectable: Cell<bool>,
    hoverable: Cell<bool>,
    expanded: Cell<bool>,
    icon: RefCell<Option<DrawableRef>>,
    height: Cell<f32>,
    object: RefCell<Option<Value>>,
}

/// A tree node (`TreeElement.TreeElementNode`).
#[derive(Clone)]
pub struct TreeElementNode(Rc<NodeData>);

impl PartialEq for TreeElementNode {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl JavaHash for TreeElementNode {
    /// Identity hash (Java `Object.hashCode`): only the table layout depends on it, not the iteration order.
    fn java_hash(&self) -> i32 {
        let p = Rc::as_ptr(&self.0) as usize as u64;
        (p ^ (p >> 32)) as i32
    }
}

impl TreeElementNode {
    pub fn new(element: ElementRef) -> TreeElementNode {
        TreeElementNode(Rc::new(NodeData {
            children: RefCell::new(Seq::with_capacity(0)),
            child_provider: RefCell::new(None),
            element,
            parent: RefCell::new(None),
            selectable: Cell::new(true),
            hoverable: Cell::new(true),
            expanded: Cell::new(false),
            icon: RefCell::new(None),
            height: Cell::new(0.0),
            object: RefCell::new(None),
        }))
    }

    pub fn element(&self) -> ElementRef {
        self.0.element.clone()
    }

    fn children_vec(&self) -> Vec<TreeElementNode> {
        self.0.children.borrow().iter().cloned().collect()
    }

    /// Adds a child node provider that only gets called on-demand.
    /// @return this
    pub fn children(&self, provider: ChildProvider) -> &Self {
        *self.0.child_provider.borrow_mut() = Some(provider);
        self
    }

    pub fn hoverable(&self, hover: bool) -> &Self {
        self.0.hoverable.set(hover);
        self
    }

    pub fn has_children(&self) -> bool {
        self.0.child_provider.borrow().is_some() || self.0.children.borrow().size() > 0
    }

    fn run_child_provider(&self) {
        let provider = self.0.child_provider.borrow().clone();
        if let Some(provider) = provider {
            let me = self.clone();
            provider(&move |n| {
                me.add(n);
            });
            *self.0.child_provider.borrow_mut() = None;
        }
    }

    /// Called to add the element to the tree when the node's parent is expanded.
    pub fn add_to_tree(&self, tree: &TreeElement) {
        tree.self_ref().add_child(self.0.element.clone());
        if !self.0.expanded.get() {
            return;
        }
        self.run_child_provider();
        for c in self.children_vec() {
            c.add_to_tree(tree);
        }
    }

    /// Called to remove the element from the tree when the node's parent is collapsed.
    pub fn remove_from_tree(&self, tree: &TreeElement) {
        tree.self_ref().remove_child(&self.0.element);
        if !self.0.expanded.get() {
            return;
        }
        for c in self.children_vec() {
            c.remove_from_tree(tree);
        }
    }

    pub fn add(&self, node: TreeElementNode) -> &Self {
        let size = self.0.children.borrow().size();
        self.insert(size, node);
        self
    }

    pub fn add_all(&self, nodes: &Seq<TreeElementNode>) -> &Self {
        for n in nodes.iter() {
            let size = self.0.children.borrow().size();
            self.insert(size, n.clone());
        }
        self
    }

    pub fn insert(&self, index: i32, node: TreeElementNode) {
        *node.0.parent.borrow_mut() = Some(Rc::downgrade(&self.0));
        self.0.children.borrow_mut().insert(index, node);
        self.update_children();
    }

    /// `remove()`: removes this node from its tree or parent.
    pub fn remove_self(&self) {
        if let Some(tree) = self.get_tree() {
            TreeElement::t(&*tree).remove(self);
        } else if let Some(parent) = self.get_parent() {
            parent.remove(self);
        }
    }

    /// `remove(TreeElementNode node)`
    pub fn remove(&self, node: &TreeElementNode) {
        self.0.children.borrow_mut().remove_value_identity(node, true);
        if !self.0.expanded.get() {
            return;
        }
        let Some(tree) = self.get_tree() else { return };
        node.remove_from_tree(TreeElement::t(&*tree));
        if self.0.children.borrow().size() == 0 {
            self.0.expanded.set(false);
        }
    }

    pub fn remove_all(&self) {
        if let Some(tree) = self.get_tree() {
            for c in self.children_vec() {
                c.remove_from_tree(TreeElement::t(&*tree));
            }
        }
        self.0.children.borrow_mut().clear();
    }

    /// Returns the tree this node is currently in, or null.
    pub fn get_tree(&self) -> Option<ElementRef> {
        let parent = self.0.element.parent()?;
        if parent.find_class::<TreeElement>().is_some() {
            Some(parent)
        } else {
            None
        }
    }

    pub fn is_expanded(&self) -> bool {
        self.0.expanded.get()
    }

    pub fn set_expanded(&self, expanded: bool) {
        if expanded == self.0.expanded.get() {
            return;
        }

        if expanded {
            self.run_child_provider();
        }

        self.0.expanded.set(expanded);
        if self.0.children.borrow().size() == 0 {
            return;
        }
        let Some(tree) = self.get_tree() else { return };
        let t = TreeElement::t(&*tree);
        if expanded {
            for c in self.children_vec() {
                c.add_to_tree(t);
            }
        } else {
            for c in self.children_vec() {
                c.remove_from_tree(t);
            }
        }
        tree.invalidate_hierarchy();
    }

    /// If the children order is changed, `updateChildren()` must be called.
    pub fn get_children(&self) -> std::cell::RefMut<'_, Seq<TreeElementNode>> {
        self.0.children.borrow_mut()
    }

    pub fn update_children(&self) {
        if !self.0.expanded.get() {
            return;
        }
        let Some(tree) = self.get_tree() else { return };
        for c in self.children_vec() {
            c.add_to_tree(TreeElement::t(&*tree));
        }
    }

    /// @return May be null.
    pub fn get_parent(&self) -> Option<TreeElementNode> {
        self.0.parent.borrow().as_ref().and_then(|w| w.upgrade()).map(TreeElementNode)
    }

    pub fn get_object(&self) -> Option<Value> {
        self.0.object.borrow().clone()
    }

    /// Sets an application specific object for this node.
    pub fn set_object(&self, object: Option<Value>) {
        *self.0.object.borrow_mut() = object;
    }

    pub fn get_icon(&self) -> Option<DrawableRef> {
        self.0.icon.borrow().clone()
    }

    /// Sets an icon that will be drawn to the left of the element.
    pub fn set_icon(&self, icon: Option<DrawableRef>) {
        *self.0.icon.borrow_mut() = icon;
    }

    pub fn get_level(&self) -> i32 {
        let mut level = 0;
        let mut current = Some(self.clone());
        loop {
            level += 1;
            current = current.and_then(|c| c.get_parent());
            if current.is_none() {
                break;
            }
        }
        level
    }

    /// Returns this node or the child node with the specified object, or null.
    pub fn find_node(&self, object: &Value) -> Option<TreeElementNode> {
        if self.0.object.borrow().as_ref().is_some_and(|o| object.java_equals(o)) {
            return Some(self.clone());
        }
        TreeElement::find_node_in(&self.children_vec(), object)
    }

    /// Collapses all nodes under and including this node.
    pub fn collapse_all(&self) {
        self.set_expanded(false);
        TreeElement::collapse_all_in(&self.children_vec());
    }

    /// Expands all nodes under and including this node.
    pub fn expand_all(&self) {
        self.set_expanded(true);
        let children = self.children_vec();
        if !children.is_empty() {
            TreeElement::expand_all_in(&children);
        }
    }

    /// Expands all parent nodes of this node.
    pub fn expand_to(&self) {
        let mut node = self.get_parent();
        while let Some(n) = node {
            n.set_expanded(true);
            node = n.get_parent();
        }
    }

    pub fn is_selectable(&self) -> bool {
        self.0.selectable.get()
    }

    pub fn set_selectable(&self, selectable: bool) {
        self.0.selectable.set(selectable);
    }

    pub fn find_expanded_objects(&self, objects: &mut Seq<Option<Value>>) {
        if self.0.expanded.get() && !TreeElement::find_expanded_objects_in(&self.children_vec(), objects) {
            objects.add(self.get_object());
        }
    }

    pub fn restore_expanded_objects(&self, objects: &Seq<Value>) {
        for o in objects.iter() {
            if let Some(node) = self.find_node(o) {
                node.set_expanded(true);
                node.expand_to();
            }
        }
    }

    /// Returns the height of the node as calculated for layout. A subclass may override and increase the returned height to
    /// create a blank space in the tree above the node, eg for a separator.
    pub fn get_height(&self) -> f32 {
        self.0.height.get()
    }
}

pub struct TreeElement {
    pub widget: WidgetGroup,
    root_nodes: RefCell<Seq<TreeElementNode>>,
    selection: Selection<TreeElementNode>,
    style: RefCell<Option<Rc<TreeStyle>>>,
    y_spacing: Cell<f32>,
    icon_spacing_left: Cell<f32>,
    icon_spacing_right: Cell<f32>,
    padding: Cell<f32>,
    indent_spacing: Cell<f32>,
    over_node: RefCell<Option<TreeElementNode>>,
    range_start: Rc<RefCell<Option<TreeElementNode>>>,
    left_column_width: Cell<f32>,
    pref_width: Cell<f32>,
    pref_height: Cell<f32>,
    size_invalid: Cell<bool>,
    found_node: RefCell<Option<TreeElementNode>>,
    click_listener: RefCell<Option<Rc<TreeClickListener>>>,
}

/// The click listener of the tree.
pub struct TreeClickListener {
    pub click: ClickListener,
    tree: Weak<dyn Element>,
}

impl ClickListenerT for TreeClickListener {
    fn click(&self) -> &ClickListener {
        &self.click
    }

    fn clicked(&self, _event: &InputEvent, x: f32, y: f32) {
        let Some(e) = self.tree.upgrade() else { return };
        let t = TreeElement::t(&*e);
        let Some(node) = t.get_node_at(y) else { return };
        if t.get_node_at(self.click.get_touch_down_y()).as_ref() != Some(&node) {
            return;
        }
        let selection = &t.selection;
        if selection.get_multiple() && selection.has_items() && Core::input().shift() {
            // Select range (shift).
            if t.range_start.borrow().is_none() {
                *t.range_start.borrow_mut() = Some(node.clone());
            }
            let range_start = t.range_start.borrow().clone().unwrap();
            if !Core::input().ctrl() {
                selection.clear();
            }
            let start = range_start.0.element.y();
            let end = node.0.element.y();
            let roots = t.root_nodes_vec();
            if start > end {
                t.select_nodes(&roots, end, start);
            } else {
                t.select_nodes(&roots, start, end);
                selection.items_mut().ordered_items_mut().reverse();
            }

            selection.fire_change_event();
            *t.range_start.borrow_mut() = Some(range_start);
            return;
        }
        if node.has_children() && (!selection.get_multiple() || !Core::input().ctrl()) {
            // Toggle expanded.
            let mut row_x = node.0.element.x();
            if let Some(icon) = node.get_icon() {
                row_x -= t.icon_spacing_right.get() + icon.get_min_width();
            }
            if x < row_x {
                node.set_expanded(!node.is_expanded());
                return;
            }
        }
        if !node.is_selectable() {
            return;
        }
        selection.choose(node.clone());
        if !selection.is_empty() {
            *t.range_start.borrow_mut() = Some(node);
        }
    }
}

impl InputListener for TreeClickListener {
    crate::click_listener_input!(touch_down, touch_up, touch_dragged, enter, as_click);

    fn mouse_moved(&self, _event: &InputEvent, _x: f32, y: f32) -> bool {
        if let Some(e) = self.tree.upgrade() {
            let t = TreeElement::t(&*e);
            t.set_over_node(t.get_node_at(y));
        }
        false
    }

    fn exit(&self, event: &InputEvent, x: f32, y: f32, pointer: i32, to_actor: Option<&ElementRef>) {
        ClickListener::exit_(self, event, x, y, pointer, to_actor);
        if let Some(e) = self.tree.upgrade() {
            if to_actor.is_none_or(|a| !a.is_descendant_of(&*e)) {
                TreeElement::t(&*e).set_over_node(None);
            }
        }
    }
}

impl TreeElement {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.ui.TreeElement",
        clear_children: Self::clear_children,
        invalidate: Self::invalidate,
        layout: Self::layout,
        draw: Self::draw,
        get_pref_width: Self::get_pref_width,
        get_pref_height: Self::get_pref_height,
        ..WidgetGroup::VT
    };

    /// `new TreeElement()` (the scene's default `TreeStyle`)
    pub fn new() -> Rc<TreeElement> {
        Self::new_style(Core::scene().get_style::<TreeStyle>())
    }

    /// `new TreeElement(TreeStyle style)`
    pub fn new_style(style: Rc<TreeStyle>) -> Rc<TreeElement> {
        let range_start: Rc<RefCell<Option<TreeElementNode>>> = Rc::new(RefCell::new(None));
        let selection = Selection::new();
        {
            let range_start = range_start.clone();
            *selection.on_changed.borrow_mut() = Some(Rc::new(move |s: &Selection<TreeElementNode>| match s.size() {
                0 => *range_start.borrow_mut() = None,
                1 => *range_start.borrow_mut() = s.first(),
                _ => {}
            }));
        }
        let t = new_element(TreeElement {
            widget: WidgetGroup::new(),
            root_nodes: RefCell::new(Seq::new()),
            selection,
            style: RefCell::new(None),
            y_spacing: Cell::new(4.0),
            icon_spacing_left: Cell::new(2.0),
            icon_spacing_right: Cell::new(2.0),
            padding: Cell::new(0.0),
            indent_spacing: Cell::new(0.0),
            over_node: RefCell::new(None),
            range_start,
            left_column_width: Cell::new(0.0),
            pref_width: Cell::new(0.0),
            pref_height: Cell::new(0.0),
            size_invalid: Cell::new(true),
            found_node: RefCell::new(None),
            click_listener: RefCell::new(None),
        });
        let as_element: ElementRef = t.clone();
        t.selection.set_actor(Some(&as_element));
        t.selection.set_multiple(true);
        t.set_style(style);
        t.initialize();
        t
    }

    pub(crate) fn t(this: &dyn Element) -> &TreeElement {
        this.find_class::<TreeElement>().unwrap()
    }

    fn style(&self) -> Rc<TreeStyle> {
        self.style.borrow().clone().unwrap()
    }

    fn root_nodes_vec(&self) -> Vec<TreeElementNode> {
        self.root_nodes.borrow().iter().cloned().collect()
    }

    fn find_expanded_objects_in(nodes: &[TreeElementNode], objects: &mut Seq<Option<Value>>) -> bool {
        let expanded = false;
        for node in nodes {
            if node.is_expanded() && !Self::find_expanded_objects_in(&node.children_vec(), objects) {
                objects.add(node.get_object());
            }
        }
        expanded
    }

    fn find_node_in(nodes: &[TreeElementNode], object: &Value) -> Option<TreeElementNode> {
        for node in nodes {
            if node.0.object.borrow().as_ref().is_some_and(|o| object.java_equals(o)) {
                return Some(node.clone());
            }
        }
        for node in nodes {
            if let Some(found) = Self::find_node_in(&node.children_vec(), object) {
                return Some(found);
            }
        }
        None
    }

    fn collapse_all_in(nodes: &[TreeElementNode]) {
        for node in nodes {
            node.set_expanded(false);
            Self::collapse_all_in(&node.children_vec());
        }
    }

    fn expand_all_in(nodes: &[TreeElementNode]) {
        for node in nodes {
            node.expand_all();
        }
    }

    fn initialize(&self) {
        let listener = Rc::new(TreeClickListener { click: ClickListener::new(), tree: Rc::downgrade(&self.self_ref()) });
        *self.click_listener.borrow_mut() = Some(listener.clone());
        self.self_ref().add_listener(listener);
    }

    pub fn add(&self, node: TreeElementNode) {
        let size = self.root_nodes.borrow().size();
        self.insert(size, node);
    }

    pub fn insert(&self, index: i32, node: TreeElementNode) {
        self.remove(&node);
        *node.0.parent.borrow_mut() = None;
        self.root_nodes.borrow_mut().insert(index, node.clone());
        node.add_to_tree(self);
        self.self_ref().invalidate_hierarchy();
    }

    pub fn remove(&self, node: &TreeElementNode) {
        if let Some(parent) = node.get_parent() {
            parent.remove(node);
            return;
        }
        self.root_nodes.borrow_mut().remove_value_identity(node, true);
        node.remove_from_tree(self);
        self.self_ref().invalidate_hierarchy();
    }

    /// Removes all tree nodes.
    pub fn clear_children(this: &dyn Element) {
        (WidgetGroup::VT.clear_children)(this);
        let t = Self::t(this);
        t.set_over_node(None);
        t.root_nodes.borrow_mut().clear();
        t.selection.clear();
    }

    pub fn get_nodes(&self) -> std::cell::Ref<'_, Seq<TreeElementNode>> {
        self.root_nodes.borrow()
    }

    pub fn invalidate(this: &dyn Element) {
        (WidgetGroup::VT.invalidate)(this);
        Self::t(this).size_invalid.set(true);
    }

    fn compute_size(&self) {
        self.size_invalid.set(false);
        let style = self.style();
        let this = self.self_ref();
        self.pref_width.set(style.plus.as_ref().unwrap().get_min_width());
        self.pref_width.set(self.pref_width.get().max(style.minus.as_ref().unwrap().get_min_width()));
        self.pref_height.set(this.get_height());
        self.left_column_width.set(0.0);
        self.compute_size_nodes(&self.root_nodes_vec(), self.indent_spacing.get());
        self.left_column_width.set(self.left_column_width.get() + self.icon_spacing_left.get() + self.padding.get());
        self.pref_width.set(self.pref_width.get() + self.left_column_width.get() + self.padding.get());
        self.pref_height.set(this.get_height() - self.pref_height.get());
    }

    fn compute_size_nodes(&self, nodes: &[TreeElementNode], indent: f32) {
        let y_spacing = self.y_spacing.get();
        let spacing = self.icon_spacing_left.get() + self.icon_spacing_right.get();
        for node in nodes {
            let mut row_width = indent + self.icon_spacing_right.get();
            let element = &node.0.element;
            row_width += element.get_pref_width();
            node.0.height.set(element.get_pref_height());
            element.pack();
            if let Some(icon) = node.get_icon() {
                row_width += spacing + icon.get_min_width();
                node.0.height.set(node.0.height.get().max(icon.get_min_height()));
            }
            self.pref_width.set(self.pref_width.get().max(row_width));
            self.pref_height.set(self.pref_height.get() - (node.0.height.get() + y_spacing));
            if node.is_expanded() {
                self.compute_size_nodes(&node.children_vec(), indent + self.indent_spacing.get());
            }
        }
    }

    pub fn layout(this: &dyn Element) {
        let t = Self::t(this);
        if t.size_invalid.get() {
            t.compute_size();
        }
        t.layout_nodes(&t.root_nodes_vec(), t.left_column_width.get() + t.indent_spacing.get() + t.icon_spacing_right.get(), this.get_height() - t.y_spacing.get() / 2.0);
    }

    fn layout_nodes(&self, nodes: &[TreeElementNode], indent: f32, mut y: f32) -> f32 {
        let y_spacing = self.y_spacing.get();
        for node in nodes {
            let mut x = indent;
            if let Some(icon) = node.get_icon() {
                x += icon.get_min_width();
            }
            y -= node.get_height();
            node.0.element.set_position(x, y);
            y -= y_spacing;
            if node.is_expanded() {
                y = self.layout_nodes(&node.children_vec(), indent + self.indent_spacing.get(), y);
            }
        }
        y
    }

    pub fn draw(this: &dyn Element) {
        let t = Self::t(this);
        t.draw_background();
        let b = this.base();
        let color = b.color.get();
        Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get());
        t.draw_nodes(&t.root_nodes_vec(), t.left_column_width.get());
        (WidgetGroup::VT.draw)(this); // Draw elements.
    }

    /// Called to draw the background. Default implementation draws the style background drawable.
    pub fn draw_background(&self) {
        if let Some(bg) = &self.style().background {
            let this = self.self_ref();
            let b = this.base();
            let color = b.color.get();
            Draw::color_rgba(color.r, color.g, color.b, color.a * b.parent_alpha.get());
            bg.draw(b.x.get(), b.y.get(), this.get_width(), this.get_height());
        }
    }

    /// Draws selection, icons, and expand icons.
    fn draw_nodes(&self, nodes: &[TreeElementNode], indent: f32) {
        let style = self.style();
        let plus = style.plus.clone().unwrap();
        let minus = style.minus.clone().unwrap();
        let this = self.self_ref();
        let (x, y) = (this.x(), this.y());
        let y_spacing = self.y_spacing.get();
        let over = self.over_node.borrow().clone();
        for node in nodes {
            let element = &node.0.element;
            match (&style.selection, &style.over) {
                (Some(sel), _) if self.selection.contains(Some(node)) => {
                    sel.draw(x, y + element.y() - y_spacing / 2.0, this.get_width(), node.0.height.get() + y_spacing);
                }
                (_, Some(over_d)) if !(self.selection.contains(Some(node)) && style.selection.is_some()) && over.as_ref() == Some(node) && node.0.hoverable.get() => {
                    over_d.draw(x, y + element.y() - y_spacing / 2.0, this.get_width(), node.0.height.get() + y_spacing);
                }
                _ => {}
            }

            if let Some(icon) = node.get_icon() {
                let icon_y = element.y() + math_round_f((node.0.height.get() - icon.get_min_height()) / 2.0) as f32;
                Draw::color_c(&element.base().color.get());
                icon.draw(x + element.x() - self.icon_spacing_right.get() - icon.get_min_width(), y + icon_y, icon.get_min_width(), icon.get_min_height());
                Draw::color_c(&Color::white);
            }

            if !node.has_children() {
                continue;
            }

            Draw::color_c(&this.base().color.get());
            let expand_icon = if node.is_expanded() { &minus } else { &plus };
            let icon_y = element.y() + math_round_f((node.0.height.get() - expand_icon.get_min_height()) / 2.0) as f32;
            expand_icon.draw(x + indent - self.icon_spacing_left.get(), y + icon_y, expand_icon.get_min_width(), expand_icon.get_min_height());
            if node.is_expanded() {
                self.draw_nodes(&node.children_vec(), indent + self.indent_spacing.get());
            }
        }
    }

    /// @return May be null.
    pub fn get_node_at(&self, y: f32) -> Option<TreeElementNode> {
        *self.found_node.borrow_mut() = None;
        self.get_node_at_nodes(&self.root_nodes_vec(), y, self.self_ref().get_height());
        self.found_node.borrow().clone()
    }

    fn get_node_at_nodes(&self, nodes: &[TreeElementNode], y: f32, mut row_y: f32) -> f32 {
        let y_spacing = self.y_spacing.get();
        for node in nodes {
            let height = node.0.height.get();
            row_y -= node.get_height() - height; // Node subclass may increase getHeight.
            if y >= row_y - height - y_spacing && y < row_y {
                *self.found_node.borrow_mut() = Some(node.clone());
                return -1.0;
            }
            row_y -= height + y_spacing;
            if node.is_expanded() {
                row_y = self.get_node_at_nodes(&node.children_vec(), y, row_y);
                if row_y == -1.0 {
                    return -1.0;
                }
            }
        }
        row_y
    }

    fn select_nodes(&self, nodes: &[TreeElementNode], low: f32, high: f32) {
        for node in nodes {
            if node.0.element.y() < low {
                break;
            }
            if !node.is_selectable() {
                continue;
            }
            if node.0.element.y() <= high {
                self.selection.add(node.clone());
            }
            if node.is_expanded() {
                self.select_nodes(&node.children_vec(), low, high);
            }
        }
    }

    pub fn get_selection(&self) -> &Selection<TreeElementNode> {
        &self.selection
    }

    pub fn get_style(&self) -> Rc<TreeStyle> {
        self.style()
    }

    pub fn set_style(&self, style: Rc<TreeStyle>) {
        let indent = style.plus.as_ref().unwrap().get_min_width().max(style.minus.as_ref().unwrap().get_min_width()) + self.icon_spacing_left.get();
        *self.style.borrow_mut() = Some(style);
        self.indent_spacing.set(indent);
    }

    pub fn get_root_nodes(&self) -> std::cell::Ref<'_, Seq<TreeElementNode>> {
        self.root_nodes.borrow()
    }

    /// @return May be null.
    pub fn get_over_node(&self) -> Option<TreeElementNode> {
        self.over_node.borrow().clone()
    }

    /// @param overNode May be null.
    pub fn set_over_node(&self, over_node: Option<TreeElementNode>) {
        *self.over_node.borrow_mut() = over_node;
    }

    /// @return May be null.
    pub fn get_over_object(&self) -> Option<Value> {
        self.over_node.borrow().as_ref().and_then(|n| n.get_object())
    }

    /// Sets the amount of horizontal space between the nodes and the left/right edges of the tree.
    pub fn set_padding(&self, padding: f32) {
        self.padding.set(padding);
    }

    /// Returns the amount of horizontal space for indentation level.
    pub fn get_indent_spacing(&self) -> f32 {
        self.indent_spacing.get()
    }

    pub fn get_y_spacing(&self) -> f32 {
        self.y_spacing.get()
    }

    /// Sets the amount of vertical space between nodes.
    pub fn set_y_spacing(&self, y_spacing: f32) {
        self.y_spacing.set(y_spacing);
    }

    /// Sets the amount of horizontal space between the node elements and icons.
    pub fn set_icon_spacing(&self, left: f32, right: f32) {
        self.icon_spacing_left.set(left);
        self.icon_spacing_right.set(right);
    }

    pub fn get_pref_width(this: &dyn Element) -> f32 {
        let t = Self::t(this);
        if t.size_invalid.get() {
            t.compute_size();
        }
        t.pref_width.get()
    }

    pub fn get_pref_height(this: &dyn Element) -> f32 {
        let t = Self::t(this);
        if t.size_invalid.get() {
            t.compute_size();
        }
        t.pref_height.get()
    }

    pub fn find_expanded_objects(&self, objects: &mut Seq<Option<Value>>) {
        Self::find_expanded_objects_in(&self.root_nodes_vec(), objects);
    }

    pub fn restore_expanded_objects(&self, objects: &Seq<Value>) {
        for o in objects.iter() {
            if let Some(node) = self.find_node(o) {
                node.set_expanded(true);
                node.expand_to();
            }
        }
    }

    /// Returns the node with the specified object, or null.
    pub fn find_node(&self, object: &Value) -> Option<TreeElementNode> {
        Self::find_node_in(&self.root_nodes_vec(), object)
    }

    pub fn collapse_all(&self) {
        Self::collapse_all_in(&self.root_nodes_vec());
    }

    pub fn expand_all(&self) {
        Self::expand_all_in(&self.root_nodes_vec());
    }

    /// Returns the click listener the tree uses for clicking on nodes and the over node.
    pub fn get_click_listener(&self) -> Rc<TreeClickListener> {
        self.click_listener.borrow().clone().unwrap()
    }
}

crate::impl_element!(TreeElement, widget, TreeElement::VT);
