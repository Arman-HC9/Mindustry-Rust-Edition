// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/ResearchDialog.java

//! Port notes: `ResearchDialog` is a `BaseDialog` held by composition. `View` is a `Group` subclass (its `drawChildren` is
//! overridden). The `ItemSeq` subclass of `rebuildItems` (custom removal from the sector storages) is [`ResearchItems`].
//! `nodes` (an `ObjectSet`) is a `Vec` in insertion order. Tree nodes embed a `TreeNode` and keep typed child links.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::input::key_code::KeyCode;
use arc_core::math::geom::rect::Rect;
use arc_core::math::interp;
use arc_core::math::mathf::Mathf;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::event::element_gesture_listener::{ElementGestureListener, ElementGestureListenerT};
use arc_core::scene::event::input_event::InputEvent;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::group::Group;
use arc_core::scene::style::drawable::DrawableRef;
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;

use crate::content::planets::Planets;
use crate::content::tech_tree::{TechNode, TechTree};
use crate::core::ui::UI;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::event_type::{ResearchEvent, ResetEvent, UnlockEvent};
use crate::gen_::{Icon, Sounds, Tex};
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::type_::item::Item;
use crate::type_::item_seq::ItemSeq;
use crate::type_::planet::Planet;
use crate::type_::sector::Sector;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::items_display::ItemsDisplay;
use crate::ui::layout::branch_tree_layout::{BranchTreeLayout, TreeLocation};
use crate::ui::layout::tree_layout::{TreeLayout, TreeNode, TreeNodeRef, TreeNodeT};
use crate::ui::styles::Styles;
use crate::vars::Vars;

thread_local! {
    /// `debugShowRequirements`
    static DEBUG_SHOW_REQUIREMENTS: Cell<bool> = const { Cell::new(false) };
}

fn debug_show_requirements() -> bool {
    DEBUG_SHOW_REQUIREMENTS.with(|c| c.get())
}

/// The `ItemSeq` of `rebuildItems()`: the total of the items of every sector of the tree's planets; removing items takes them
/// out of the sectors' storages.
pub struct ResearchItems {
    pub seq: ItemSeq,
    /// store sector item amounts for modifications
    cache: Vec<(Rc<Sector>, ItemSeq)>,
}

impl ResearchItems {
    fn new(root_planets: &[&'static Planet]) -> ResearchItems {
        let mut seq = ItemSeq::new();
        let mut cache = Vec::new();
        // add global counts of each sector
        for planet in root_planets {
            for sector in planet.sectors.borrow().iter() {
                if sector.has_base() && !sector.is_frozen() {
                    let cached = sector.items();
                    cached.each(|item, amount| {
                        seq.add_amount(item, amount.max(0));
                    });
                    cache.push((sector.clone(), cached));
                }
            }
        }
        ResearchItems { seq, cache }
    }

    pub fn get(&self, item: &Item) -> i32 {
        self.seq.get(item)
    }

    pub fn has(&self, item: &Item) -> bool {
        self.seq.has(item)
    }

    /// `remove(Item item, int amount)` = `add(item, -amount)`
    pub fn remove(&mut self, item: &'static Item, amount: i32) {
        self.add(item, -amount);
    }

    /// this is the only method that actually modifies the sequence itself.
    /// `add(Item item, int amount)`
    pub fn add(&mut self, item: &'static Item, amount: i32) {
        let mut amount = amount;
        // only have custom removal logic for when the sequence gets items taken out of it (e.g. research)
        if amount < 0 {
            let cur_sector = if Vars::state().is_campaign() { Vars::state().rules.sector.0.clone() } else { None };
            // remove items from each sector's storage, one by one

            // negate amount since it's being *removed* - this makes it positive
            amount = -amount;

            // % that gets removed from each sector except the current one
            let cur_amount = cur_sector.as_ref().and_then(|c| self.cache.iter().find(|(s, _)| Rc::ptr_eq(s, c))).map_or(0, |(_, q)| q.get(item));
            let percentage = amount as f64 / (self.get(item) - cur_amount).max(1) as f64;
            let mut counter = amount;

            for (sector, seq) in self.cache.iter_mut() {
                if counter == 0 || cur_sector.as_ref().is_some_and(|c| Rc::ptr_eq(c, sector)) {
                    continue;
                }

                let available = seq.get(item);
                if available <= 0 {
                    continue;
                }

                // amount that will be removed
                let to_remove = counter.min(((percentage * available as f64).ceil() as i32).min(available));

                // actually remove it from the sector
                sector.remove_item(item, to_remove);
                seq.remove_amount(item, to_remove);

                counter -= to_remove;
            }

            // only consume from the active sector last
            if counter > 0 {
                if let Some(cur) = &cur_sector {
                    if let Some((_, seq)) = self.cache.iter_mut().find(|(s, _)| Rc::ptr_eq(s, cur)) {
                        let to_remove = seq.get(item).min(counter);

                        cur.remove_item(item, to_remove);
                        seq.remove_amount(item, to_remove);

                        counter -= to_remove;
                    }
                }
            }
            let _ = counter;

            // negate again to display correct number
            amount = -amount;
        }

        self.seq.add_amount(item, amount);
    }
}

/// `ResearchDialog.LayoutNode`
struct LayoutNode {
    tree: TreeNode,
    node: Rc<TechTreeNode>,
    kids: RefCell<Vec<Rc<LayoutNode>>>,
}

impl TreeNodeT for LayoutNode {
    fn tree_node(&self) -> &TreeNode {
        &self.tree
    }
}

/// `ResearchDialog.TechTreeNode`
pub struct TechTreeNode {
    tree: TreeNode,
    pub node: &'static TechNode,
    pub visible: Cell<bool>,
    pub selectable: Cell<bool>,
    kids: RefCell<Vec<Rc<TechTreeNode>>>,
}

impl TreeNodeT for TechTreeNode {
    fn tree_node(&self) -> &TreeNode {
        &self.tree
    }
}

impl TechTreeNode {
    /// `TechTreeNode(TechNode node, TechTreeNode parent)`
    fn new(nodes: &mut Vec<Rc<TechTreeNode>>, node: &'static TechNode, parent: Option<&Rc<TechTreeNode>>, node_size: f32) -> Rc<TechTreeNode> {
        let t = Rc::new(TechTreeNode { tree: TreeNode::new(), node, visible: Cell::new(true), selectable: Cell::new(true), kids: RefCell::new(Vec::new()) });
        if let Some(p) = parent {
            *t.tree.parent.borrow_mut() = Some(Rc::downgrade(p) as Weak<dyn TreeNodeT>);
        }
        t.tree.width.set(node_size);
        t.tree.height.set(node_size);
        nodes.push(t.clone());
        let children = node.children.borrow().clone();
        for c in children {
            let child = TechTreeNode::new(nodes, c, Some(&t), node_size);
            t.kids.borrow_mut().push(child);
        }
        *t.tree.children.borrow_mut() = Some(t.kids.borrow().iter().map(|k| k.clone() as TreeNodeRef).collect());
        t
    }

    fn x(&self) -> f32 {
        self.tree.x.get()
    }

    fn y(&self) -> f32 {
        self.tree.y.get()
    }
}

/// the shared state of the dialog
struct S {
    dialog: Weak<BaseDialog>,
    node_size: f32,
    nodes: RefCell<Vec<Rc<TechTreeNode>>>,
    root: RefCell<Rc<TechTreeNode>>,
    last_node: Cell<&'static TechNode>,
    bounds: Cell<Rect>,
    item_display: Rc<ItemsDisplay>,
    view: RefCell<Option<Rc<View>>>,
    items: RefCell<ResearchItems>,
    root_planets: RefCell<Vec<&'static Planet>>,
    show_tech_select: Cell<bool>,
    needs_rebuild: Cell<bool>,
}

/// `ResearchDialog`
pub struct ResearchDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<S>,
}

impl ResearchDialog {
    /// `ResearchDialog.debugShowRequirements`
    pub fn set_debug_show_requirements(v: bool) {
        DEBUG_SHOW_REQUIREMENTS.with(|c| c.set(v));
    }

    /// `new ResearchDialog()`
    pub fn new() -> ResearchDialog {
        let dialog = BaseDialog::new("");
        let node_size = Scl::scl(60.0);
        let mut nodes = Vec::new();
        let first = TechTree::roots().first().copied().expect("TechTree.roots");
        let root = TechTreeNode::new(&mut nodes, first, None, node_size);

        let s = Rc::new(S {
            dialog: Rc::downgrade(&dialog),
            node_size,
            nodes: RefCell::new(nodes),
            root: RefCell::new(root),
            last_node: Cell::new(first),
            bounds: Cell::new(Rect::new(0.0, 0.0, 0.0, 0.0)),
            item_display: Rc::new(ItemsDisplay::new()),
            view: RefCell::new(None),
            items: RefCell::new(ResearchItems { seq: ItemSeq::new(), cache: Vec::new() }),
            root_planets: RefCell::new(Vec::new()),
            show_tech_select: Cell::new(false),
            needs_rebuild: Cell::new(false),
        });

        {
            let dw = Rc::downgrade(&dialog);
            std::mem::forget(Events::on(move |_: &ResetEvent| {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }));
        }

        {
            let s2 = s.clone();
            std::mem::forget(Events::on(move |_: &UnlockEvent| {
                if Vars::net().client() && !s2.needs_rebuild.get() {
                    s2.needs_rebuild.set(true);
                    let s3 = s2.clone();
                    arc_core::rt::main_post::post(move || {
                        s3.needs_rebuild.set(false);

                        let root = s3.root.borrow().clone();
                        Self::check_nodes(&s3, &root);
                        let view = s3.view.borrow().clone().expect("view");
                        *view.hover_node.borrow_mut() = None;
                        Self::tree_layout(&s3);
                        View::rebuild(&view, None);
                        Core::scene().act(Core::graphics().get_delta_time());
                    });
                }
            }));
        }

        let title_table = dialog.title_table.clone();
        title_table.remove();
        title_table.clear();
        title_table.top();
        {
            let s2 = s.clone();
            let s3 = s.clone();
            title_table
                .button_cons(
                    move |b| {
                        // TODO custom icon here.
                        let s4 = s2.clone();
                        b.image_draw(Rc::new(move || s4.root.borrow().node.icon())).pad_right(8.0).size(Vars::iconMed);
                        b.add_empty().grow_x();
                        let s5 = s2.clone();
                        b.label(Rc::new(move || s5.root.borrow().node.localized_name())).color(&Pal::accent);
                        b.add_empty().grow_x();
                        b.add_empty().size(Vars::iconMed);
                    },
                    Rc::new(move || Self::show_tree_select(&s3)),
                )
                .visible_by({
                    let s6 = s.clone();
                    Rc::new(move || {
                        let n = TechTree::roots().iter().filter(|node| !(node.requires_unlock.get() && !node.content.unlocked_host())).count();
                        s6.show_tech_select.set(n > 1);
                        n > 1
                    })
                })
                .min_width(300.0);
        }

        dialog.margin(0.0).margin_bottom(8.0);
        let view = View::new(&s);
        *s.view.borrow_mut() = Some(view.clone());
        {
            let s2 = s.clone();
            let item_display = s.item_display.table.clone();
            item_display.visible_by(Rc::new(|| !Vars::net().client()));
            let _ = &s2;
            dialog.cont.stack(vec![title_table.clone() as ElementRef, view.clone() as ElementRef, item_display as ElementRef]).grow();
        }

        title_table.to_front();

        dialog.should_pause.set(true);

        {
            let s2 = s.clone();
            BaseDialog::on_resize(&(dialog.clone() as Rc<dyn Element>), Rc::new(move || Self::check_margin(&s2)));
        }

        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                Self::check_margin(&s2);
                let s3 = s2.clone();
                arc_core::rt::main_post::post(move || Self::check_margin(&s3));

                let planet_dialog = Vars::ui().planet.borrow().clone();
                let state = Vars::state();
                let curr_planet: Option<&'static Planet> = match &planet_dialog {
                    Some(p) if p.is_shown() => Some(p.state.borrow().planet),
                    _ if state.is_campaign() => state.rules.sector.as_ref().map(|s| s.planet),
                    _ => None,
                };

                if let Some(tt) = curr_planet.and_then(|p| p.tech_tree.get()) {
                    Self::switch_tree(&s2, Some(tt));
                }
                Self::rebuild_items(&s2);

                let root = s2.root.borrow().clone();
                Self::check_nodes(&s2, &root);
                Self::tree_layout(&s2);

                let view = s2.view.borrow().clone().expect("view");
                *view.hover_node.borrow_mut() = None;
                view.info_table.remove();
                view.info_table.clear();
            }));
        }

        dialog.hidden(Rc::new(|| {
            let p = Vars::ui().planet.borrow().clone();
            if let Some(p) = p {
                p.setup();
            }
        }));

        dialog.add_close_button();

        {
            let dw = Rc::downgrade(&dialog);
            dialog.key_down(move |key: KeyCode| {
                if Binding::research().value.get().key == Some(key) {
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
            let dw = Rc::downgrade(&dialog);
            dialog
                .buttons
                .button_image("@database", Icon::book(), Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                    if let Some(db) = Vars::ui().database.borrow().as_ref() {
                        db.show();
                    }
                }))
                .size_wh(210.0, 64.0)
                .name("database");
        }

        // scaling/drag input
        {
            let s2 = s.clone();
            dialog.scrolled(move |amount_y| {
                let view = s2.view.borrow().clone().expect("view");
                view.set_scale(Mathf::clamp(view.base().scale_x.get() - amount_y / 10.0 * view.base().scale_x.get(), 0.25, 1.0), Mathf::clamp(view.base().scale_x.get() - amount_y / 10.0 * view.base().scale_x.get(), 0.25, 1.0));
                view.set_origin_align(Align::center);
                view.set_transform(true);
            });
        }
        {
            let s2 = s.clone();
            dialog.add_listener(Rc::new(ResearchMouse { s: s2 }));
        }

        dialog.set_touchable(Touchable::enabled);

        dialog.add_capture_listener(Rc::new_cyclic(|w: &Weak<ResearchGestures>| ResearchGestures {
            gesture: ElementGestureListener::new(w.clone() as Weak<dyn ElementGestureListenerT>),
            s: s.clone(),
        }));

        ResearchDialog { dialog, s }
    }

    fn show_tree_select(s: &Rc<S>) {
        let d = BaseDialog::new("@techtree.select");
        let (s2, dw) = (s.clone(), Rc::downgrade(&d));
        d.cont.pane_cons(move |t| {
            let (s3, dw2) = (s2.clone(), dw.clone());
            t.table_background_cons(Some(Tex::button()), move |inn| {
                inn.defaults().width(300.0).height(60.0);
                for node in TechTree::roots() {
                    if node.requires_unlock.get() && !node.content.unlocked_host() && !Self::get_pref_root().is_some_and(|p| std::ptr::eq(p, node)) {
                        continue;
                    }

                    // TODO toggle
                    let (s4, dw3) = (s3.clone(), dw2.clone());
                    inn.button_image_style_size(
                        &node.localized_name(),
                        node.icon(),
                        Styles::flat_togglet(),
                        Vars::iconMed,
                        Rc::new(move || {
                            if std::ptr::eq(node, s4.last_node.get()) {
                                return;
                            }

                            Self::rebuild_tree(&s4, node);
                            if let Some(d) = dw3.upgrade() {
                                d.hide();
                            }
                        }),
                    )
                    .margin_left(12.0)
                    .checked(std::ptr::eq(node, s3.last_node.get()))
                    .row();
                }
            });
        });
        d.add_close_button();
        d.show();
    }

    /// `getPrefRoot()`
    pub fn get_pref_root() -> Option<&'static TechNode> {
        let planet_dialog = Vars::ui().planet.borrow().clone();
        let state = Vars::state();
        let curr_planet: Option<&'static Planet> = match &planet_dialog {
            Some(p) if p.is_shown() => Some(p.state.borrow().planet),
            _ if state.is_campaign() => state.rules.sector.as_ref().map(|s| s.planet),
            _ => None,
        };
        curr_planet.and_then(|p| p.tech_tree.get())
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    fn check_margin(s: &Rc<S>) {
        if Core::graphics().is_portrait() && s.show_tech_select.get() {
            s.item_display.table.margin_top(60.0);
        } else {
            s.item_display.table.margin_top(0.0);
        }
        s.item_display.table.invalidate();
        s.item_display.table.layout();
    }

    /// `rebuildItems()`
    fn rebuild_items(s: &Rc<S>) {
        // first, find a planets associated with the current tree
        let mut root_planets: Vec<&'static Planet> = Vec::new();
        let last = s.last_node.get();
        for planet in Vars::content().planets() {
            if planet.tech_tree.get().is_some_and(|t| std::ptr::eq(t, last)) || last.planet.get().is_some_and(|p| std::ptr::eq(p, planet)) {
                root_planets.push(planet);
            }
        }

        // if there is no root, fall back to serpulo
        if root_planets.is_empty() {
            root_planets.push(Planets::serpulo());
        }

        *s.items.borrow_mut() = ResearchItems::new(&root_planets);
        *s.root_planets.borrow_mut() = root_planets;

        s.item_display.rebuild(Some(&s.items.borrow().seq));
    }

    /// `switchTree(TechNode node)`
    fn switch_tree(s: &Rc<S>, node: Option<&'static TechNode>) {
        let Some(node) = node else { return };
        if std::ptr::eq(s.last_node.get(), node) {
            return;
        }
        s.nodes.borrow_mut().clear();
        let mut nodes = Vec::new();
        let root = TechTreeNode::new(&mut nodes, node, None, s.node_size);
        *s.nodes.borrow_mut() = nodes;
        *s.root.borrow_mut() = root;
        s.last_node.set(node);
        let view = s.view.borrow().clone().expect("view");
        View::rebuild_all(&view);

        Self::rebuild_items(s);
    }

    /// `rebuildTree(TechNode node)`
    fn rebuild_tree(s: &Rc<S>, node: &'static TechNode) {
        Self::switch_tree(s, Some(node));
        let view = s.view.borrow().clone().expect("view");
        view.pan_x.set(0.0);
        view.pan_y.set(-200.0);
        view.set_scale(1.0, 1.0);

        *view.hover_node.borrow_mut() = None;
        view.info_table.remove();
        view.info_table.clear();

        let root = s.root.borrow().clone();
        Self::check_nodes(s, &root);
        Self::tree_layout(s);
    }

    fn tree_layout(s: &Rc<S>) {
        let spacing = 20.0;
        let node = Self::make_layout_node(&s.root.borrow(), None, s.node_size);
        let children: Vec<Rc<LayoutNode>> = node.kids.borrow().clone();
        let half = Mathf::ceil(children.len() as f32 / 2.0) as usize;
        let left_half: Vec<Rc<LayoutNode>> = children[..half].to_vec();
        let right_half: Vec<Rc<LayoutNode>> = children[half..].to_vec();

        let set_children = |v: &[Rc<LayoutNode>]| {
            *node.tree.children.borrow_mut() = Some(v.iter().map(|c| c.clone() as TreeNodeRef).collect());
        };

        set_children(&left_half);
        let root_ref: TreeNodeRef = node.clone();
        {
            let mut l = BranchTreeLayout::new();
            l.gap_between_levels = spacing;
            l.gap_between_nodes = spacing;
            l.root_location = TreeLocation::top;
            l.layout(&root_ref);
        }

        let last_y = node.tree.y.get();

        if !right_half.is_empty() {
            set_children(&right_half);
            {
                let mut l = BranchTreeLayout::new();
                l.gap_between_levels = spacing;
                l.gap_between_nodes = spacing;
                l.root_location = TreeLocation::bottom;
                l.layout(&root_ref);
            }

            Self::shift(&left_half, node.tree.y.get() - last_y);
        }

        set_children(&children);

        let (mut minx, mut miny, mut maxx, mut maxy) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        Self::copy_info(&node);

        for n in s.nodes.borrow().iter() {
            if !n.visible.get() {
                continue;
            }
            minx = (n.x() - n.tree.width.get() / 2.0).min(minx);
            maxx = (n.x() + n.tree.width.get() / 2.0).max(maxx);
            miny = (n.y() - n.tree.height.get() / 2.0).min(miny);
            maxy = (n.y() + n.tree.height.get() / 2.0).max(maxy);
        }
        let mut bounds = Rect::new(minx, miny, maxx - minx, maxy - miny);
        bounds.y += s.node_size * 1.5;
        s.bounds.set(bounds);
    }

    fn make_layout_node(node: &Rc<TechTreeNode>, parent: Option<&Rc<LayoutNode>>, node_size: f32) -> Rc<LayoutNode> {
        let n = Rc::new(LayoutNode { tree: TreeNode::new(), node: node.clone(), kids: RefCell::new(Vec::new()) });
        if let Some(p) = parent {
            *n.tree.parent.borrow_mut() = Some(Rc::downgrade(p) as Weak<dyn TreeNodeT>);
        }
        n.tree.width.set(node_size);
        n.tree.height.set(node_size);
        let kids: Vec<Rc<LayoutNode>> = node.kids.borrow().iter().map(|t| Self::make_layout_node(t, Some(&n), node_size)).collect();
        *n.tree.children.borrow_mut() = Some(kids.iter().map(|k| k.clone() as TreeNodeRef).collect());
        *n.kids.borrow_mut() = kids;
        n
    }

    fn shift(children: &[Rc<LayoutNode>], amount: f32) {
        for node in children {
            node.tree.y.set(node.tree.y.get() + amount);
            let kids = node.kids.borrow().clone();
            if !kids.is_empty() {
                Self::shift(&kids, amount);
            }
        }
    }

    fn copy_info(node: &Rc<LayoutNode>) {
        node.node.tree.x.set(node.tree.x.get());
        node.node.tree.y.set(node.tree.y.get());
        for child in node.kids.borrow().iter() {
            Self::copy_info(child);
        }
    }

    fn check_nodes(s: &Rc<S>, node: &Rc<TechTreeNode>) {
        let locked = Self::locked(node.node);
        let parent_visible = node.tree.parent.borrow().as_ref().and_then(|p| p.upgrade()).map(|p| {
            // the parent is a `TechTreeNode`
            let p: *const dyn TreeNodeT = &*p;
            unsafe { (*(p as *const TechTreeNode)).visible.get() }
        });
        if !locked && parent_visible.unwrap_or(true) {
            node.visible.set(true);
        }
        node.selectable.set(Self::selectable(node.node));
        for l in node.kids.borrow().iter() {
            l.visible.set(!locked && node.visible.get());
            Self::check_nodes(s, l);
        }

        s.item_display.rebuild(Some(&s.items.borrow().seq));
    }

    fn selectable(node: &TechNode) -> bool {
        // there's a desync here as far as sectors go, since the client doesn't know about that, but I'm not too concerned
        node.content.unlocked_host() || !node.objectives.borrow().iter().any(|i| !i.complete())
    }

    fn locked(node: &TechNode) -> bool {
        !node.content.unlocked_host()
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.dialog.is_shown()
    }
}

impl Default for ResearchDialog {
    fn default() -> Self {
        Self::new()
    }
}

/// the pinch zoom / pan of the dialog (`ElementGestureListener`)
struct ResearchGestures {
    gesture: ElementGestureListener,
    s: Rc<S>,
}

impl ElementGestureListenerT for ResearchGestures {
    fn gesture(&self) -> &ElementGestureListener {
        &self.gesture
    }

    fn zoom(&self, _event: &InputEvent, initial_distance: f32, distance: f32) {
        let view = self.s.view.borrow().clone().expect("view");
        if view.last_zoom.get() < 0.0 {
            view.last_zoom.set(view.base().scale_x.get());
        }

        let sc = Mathf::clamp(distance / initial_distance * view.last_zoom.get(), 0.25, 1.0);
        view.set_scale(sc, sc);
        view.set_origin_align(Align::center);
        view.set_transform(true);
    }

    fn touch_up(&self, _event: &InputEvent, _x: f32, _y: f32, _pointer: i32, _button: KeyCode) {
        let view = self.s.view.borrow().clone().expect("view");
        view.last_zoom.set(view.base().scale_x.get());
    }

    fn pan(&self, _event: &InputEvent, _x: f32, _y: f32, delta_x: f32, delta_y: f32) {
        let view = self.s.view.borrow().clone().expect("view");
        view.pan_x.set(view.pan_x.get() + delta_x / view.base().scale_x.get());
        view.pan_y.set(view.pan_y.get() + delta_y / view.base().scale_y.get());
        view.moved.set(true);
        view.clamp();
    }
}

arc_core::element_gesture_listener_impl!(ResearchGestures);

/// `ResearchDialog.View`
pub struct View {
    pub group: Group,
    s: Weak<S>,
    pub pan_x: Cell<f32>,
    pub pan_y: Cell<f32>,
    pub last_zoom: Cell<f32>,
    pub moved: Cell<bool>,
    pub hover_node: RefCell<Option<Rc<ImageButton>>>,
    pub info_table: Rc<Table>,
    me: RefCell<Weak<View>>,
}

impl View {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.dialogs.ResearchDialog$View", draw_children: Self::draw_children, ..Group::VT };

    fn new(s: &Rc<S>) -> Rc<View> {
        let v = new_element(View {
            group: Group::new(),
            s: Rc::downgrade(s),
            pan_x: Cell::new(0.0),
            pan_y: Cell::new(-200.0),
            last_zoom: Cell::new(-1.0),
            moved: Cell::new(false),
            hover_node: RefCell::new(None),
            info_table: Table::create(),
            me: RefCell::new(Weak::new()),
        });
        *v.me.borrow_mut() = Rc::downgrade(&v);
        Self::rebuild_all(&v);
        v
    }

    fn s(&self) -> Rc<S> {
        self.s.upgrade().expect("ResearchDialog state")
    }

    /// `rebuildAll()`
    pub fn rebuild_all(this: &Rc<View>) {
        let s = this.s();
        this.clear();
        *this.hover_node.borrow_mut() = None;
        this.info_table.clear();
        this.info_table.set_touchable(Touchable::enabled);

        let nodes = s.nodes.borrow().clone();
        for node in nodes {
            let icon = Rc::new(TextureRegionDrawable::new_region(&node.node.content.ui_icon.borrow().clone().expect("uiIcon")));
            let button = ImageButton::new_icon_style(Some(icon.clone() as DrawableRef), Styles::nodei());
            button.resize_image(32.0);
            button.get_image().set_scaling(Scaling::fit);
            {
                let node = node.clone();
                button.visible_by(Rc::new(move || node.visible.get()));
            }
            if !Vars::net().client() {
                let (vw, bw, node) = (Rc::downgrade(this), Rc::downgrade(&button), node.clone());
                button.clicked(Rc::new(move || {
                    let (Some(view), Some(button)) = (vw.upgrade(), bw.upgrade()) else { return };
                    if view.moved.get() {
                        return;
                    }

                    if Vars::mobile() {
                        *view.hover_node.borrow_mut() = Some(button);
                        Self::rebuild(&view, None);
                        let right = view.info_table.get_right();
                        if right > Core::graphics().get_width() as f32 {
                            let move_by = right - Core::graphics().get_width() as f32;
                            view.add_action(Rc::new(PanAction::new(Rc::downgrade(&view), move_by)));
                        }
                    } else if view.can_spend(node.node) && ResearchDialog::locked(node.node) {
                        view.spend(node.node);
                    }
                }));
            }

            {
                let (vw, bw, node) = (Rc::downgrade(this), Rc::downgrade(&button), node.clone());
                button.hovered(Rc::new(move || {
                    let (Some(view), Some(button)) = (vw.upgrade(), bw.upgrade()) else { return };
                    let same = view.hover_node.borrow().as_ref().is_some_and(|h| Rc::ptr_eq(h, &button));
                    if !Vars::mobile() && !same && node.visible.get() {
                        *view.hover_node.borrow_mut() = Some(button);
                        Self::rebuild(&view, None);
                    }
                }));
            }
            {
                let (vw, bw) = (Rc::downgrade(this), Rc::downgrade(&button));
                button.exited(Rc::new(move || {
                    let (Some(view), Some(button)) = (vw.upgrade(), bw.upgrade()) else { return };
                    let hn = view.hover_node.borrow().clone();
                    if let Some(hn) = hn {
                        if !Vars::mobile() && Rc::ptr_eq(&hn, &button) && !view.info_table.has_mouse() && !hn.has_mouse() {
                            *view.hover_node.borrow_mut() = None;
                            Self::rebuild(&view, None);
                        }
                    }
                }));
            }
            {
                let node = node.clone();
                button.touchable_by(Rc::new(move || if !node.visible.get() { Touchable::disabled } else { Touchable::enabled }));
            }
            *button.base().user_object.borrow_mut() = Some(Rc::new(node.node) as Rc<dyn std::any::Any>);
            button.set_size(s.node_size, s.node_size);
            {
                let (vw, bw, node, icon) = (Rc::downgrade(this), Rc::downgrade(&button), node.clone(), icon.clone());
                let last_up: Cell<i32> = Cell::new(-1);
                button.update(Rc::new(move || {
                    let (Some(view), Some(button)) = (vw.upgrade(), bw.upgrade()) else { return };
                    button.set_disabled(Vars::net().client() && !Vars::mobile());
                    let offset = (Core::graphics().get_height() % 2) as f32 / 2.0;
                    button.set_position_align(node.x() + view.pan_x.get() + view.get_width() / 2.0, node.y() + view.pan_y.get() + view.get_height() / 2.0 + offset, Align::center);
                    let up = if !ResearchDialog::locked(node.node) {
                        0
                    } else if !ResearchDialog::selectable(node.node) || (!view.can_spend(node.node) && !Vars::net().client()) {
                        2
                    } else {
                        1
                    };
                    if up != last_up.get() {
                        last_up.set(up);
                        let mut style = (*button.get_style()).clone();
                        style.button.up = Some(match up {
                            0 => Tex::buttonOver(),
                            2 => Tex::buttonRed(),
                            _ => Tex::button(),
                        });
                        button.set_style(Rc::new(style));
                    }

                    if node.selectable.get() {
                        icon.set_region(&node.node.content.ui_icon.borrow().clone().expect("uiIcon"));
                    } else if let Some(r) = Icon::lock().as_any().downcast_ref::<TextureRegionDrawable>().and_then(|d| d.get_region()) {
                        icon.set_region(&r);
                    }
                    button.get_image().set_color(&if !ResearchDialog::locked(node.node) {
                        Color::white
                    } else if node.selectable.get() {
                        Color::gray
                    } else {
                        Pal::gray
                    });
                    button.get_image().layout();
                }));
            }
            this.add_child(button as ElementRef);
        }

        if Vars::mobile() {
            let vw = Rc::downgrade(this);
            this.add_listener(Rc::new(MobileTouch { view: vw }));
        }

        this.set_origin_align(Align::center);
        this.set_transform(true);
        {
            let vw = Rc::downgrade(this);
            this.released(Rc::new(move || {
                if let Some(v) = vw.upgrade() {
                    v.moved.set(false);
                }
            }));
        }
    }

    fn clamp(&self) {
        let s = self.s();
        let pad = s.node_size;
        let bounds = s.bounds.get();

        let (ox, oy) = (self.get_width() / 2.0, self.get_height() / 2.0);
        let mut rx = bounds.x + self.pan_x.get() + ox;
        let mut ry = self.pan_y.get() + oy + bounds.y;
        let (rw, rh) = (bounds.width, bounds.height);
        rx = Mathf::clamp(rx, -rw + pad, Core::graphics().get_width() as f32 - pad);
        ry = Mathf::clamp(ry, -rh + pad, Core::graphics().get_height() as f32 - pad);
        self.pan_x.set(rx - bounds.x - ox);
        self.pan_y.set(ry - bounds.y - oy);
    }

    fn can_spend(&self, node: &TechNode) -> bool {
        if !ResearchDialog::selectable(node) || Vars::net().client() {
            return false;
        }

        let reqs = node.requirements.borrow();
        if reqs.is_empty() {
            return true;
        }

        // can spend when there's at least 1 item that can be spent (non complete)
        let s = self.s();
        let fin = node.finished_requirements.borrow();
        for i in 0..reqs.len() {
            if fin[i].amount < reqs[i].amount && s.items.borrow().has(reqs[i].item) {
                return true;
            }
        }

        // can always spend when locked
        node.content.locked()
    }

    fn spend(&self, node: &'static TechNode) {
        if Vars::net().client() {
            return;
        }
        let s = self.s();

        let mut complete = true;

        let n = node.requirements.borrow().len();
        let mut shine = vec![false; n];
        let mut used_shine = vec![false; Vars::content().items_size() as usize];

        for i in 0..n {
            let req = node.requirements.borrow()[i].clone();
            let completed_amount = node.finished_requirements.borrow()[i].amount;

            // amount actually taken from inventory
            let used = (req.amount - completed_amount).min(s.items.borrow().get(req.item)).max(0);
            s.items.borrow_mut().remove(req.item, used);
            node.finished_requirements.borrow_mut()[i].amount += used;

            if used > 0 {
                shine[i] = true;
                used_shine[req.item.id.get() as usize] = true;
            }

            // disable completion if the completed amount has not reached requirements
            if node.finished_requirements.borrow()[i].amount < req.amount {
                complete = false;
            }
        }

        if complete {
            self.unlock(node);
        }

        node.save();

        // ??????
        Core::scene().act(Core::graphics().get_delta_time());
        if let Some(me) = self.group_rc() {
            Self::rebuild(&me, Some(&shine));
        }
        s.item_display.rebuild_shine(Some(&s.items.borrow().seq), Some(&used_shine));
        ResearchDialog::check_margin(&s);
    }

    fn group_rc(&self) -> Option<Rc<View>> {
        self.me.borrow().upgrade()
    }

    fn unlock(&self, node: &'static TechNode) {
        node.content.unlock();

        // unlock parent nodes in multiplayer.
        let mut parent = node.parent.get();
        while let Some(p) = parent {
            p.content.unlock();
            parent = p.parent.get();
        }

        let s = self.s();
        let root = s.root.borrow().clone();
        ResearchDialog::check_nodes(&s, &root);
        *self.hover_node.borrow_mut() = None;
        ResearchDialog::tree_layout(&s);
        if let Some(me) = self.group_rc() {
            Self::rebuild(&me, None);
        }
        Core::scene().act(Core::graphics().get_delta_time());
        Sounds::uiUnlock().play();
        Events::fire(&ResearchEvent { content: node.content });
    }

    /// pass an array of stack indexes that should shine here
    /// `rebuild(@Nullable boolean[] shine)`
    pub fn rebuild(this: &Rc<View>, shine: Option<&[bool]>) {
        let s = this.s();
        let button = this.hover_node.borrow().clone();

        this.info_table.remove();
        this.info_table.clear();
        this.info_table.update(Rc::new(|| {}));
        this.info_table.set_touchable(Touchable::enabled);

        let Some(button) = button else { return };

        let node: &'static TechNode = button.base().user_object.borrow().clone().and_then(|o| o.downcast_ref::<&'static TechNode>().copied()).expect("TechNode");

        {
            let (vw, bw, it) = (Rc::downgrade(this), Rc::downgrade(&button), Rc::downgrade(&this.info_table));
            this.info_table.add_listener(Rc::new(InfoExit { view: vw, button: bw, info: it }));
        }

        {
            let (bw, it) = (Rc::downgrade(&button), Rc::downgrade(&this.info_table));
            this.info_table.update(Rc::new(move || {
                if let (Some(b), Some(t)) = (bw.upgrade(), it.upgrade()) {
                    t.set_position_align(b.base().x.get() + b.get_width(), b.base().y.get() + b.get_height(), Align::topLeft);
                }
            }));
        }

        let info = &this.info_table;
        info.left();
        info.background(Some(Tex::button())).margin(8.0);

        let selectable = ResearchDialog::selectable(node);
        let shine_v: Option<Vec<bool>> = shine.map(|s| s.to_vec());

        {
            let (vw, s2, shine_v) = (Rc::downgrade(this), s.clone(), shine_v.clone());
            info.table_cons(move |b| {
                b.left();
                b.margin(0.0).left().defaults().left();

                if selectable {
                    b.button_icon_style(Icon::info(), Styles::flati(), Rc::new(move || {
                        if let Some(c) = Vars::ui().content.borrow().as_ref() {
                            c.show(node.content);
                        }
                    }))
                    .grow_y()
                    .width(50.0);
                }
                b.add_empty().grow();
                let (s3, shine_v, vw2) = (s2.clone(), shine_v.clone(), vw.clone());
                b.table_cons(move |desc| {
                    desc.left().defaults().left();
                    desc.add_str(&if selectable { node.content.localized_name.borrow().clone() } else { "[accent]???".to_string() });
                    desc.row();
                    if ResearchDialog::locked(node) || (debug_show_requirements() && !Vars::net().client()) {
                        if Vars::net().client() {
                            desc.add_str("@locked").color(&Pal::remove);
                        } else {
                            let (s4, shine_v) = (s3.clone(), shine_v.clone());
                            desc.table_cons(move |t| {
                                t.left();
                                if selectable {
                                    let fin = node.finished_requirements.borrow().clone();
                                    let reqs = node.requirements.borrow().clone();
                                    // check if there is any progress, add research progress text
                                    if fin.iter().any(|st| st.amount > 0) {
                                        let (mut sum, mut used, mut shiny) = (0.0f32, 0.0f32, false);

                                        for i in 0..reqs.len() {
                                            sum += reqs[i].item.cost.get() * reqs[i].amount as f32;
                                            used += fin[i].item.cost.get() * fin[i].amount as f32;
                                            if let Some(sh) = &shine_v {
                                                shiny |= sh[i];
                                            }
                                        }

                                        let label = t.add_str(&Core::bundle().format("research.progress", &[(((used / sum * 100.0) as i32).min(99)).into()])).left().get();

                                        if shiny {
                                            label.set_color(&Pal::accent);
                                            label.add_action(Actions::color_interp(&Color::lightGray, 0.75, Some(&interp::fade)));
                                        } else {
                                            label.set_color(&Color::lightGray);
                                        }

                                        t.row();
                                    }

                                    for i in 0..reqs.len() {
                                        let req = reqs[i].clone();
                                        let completed = fin[i].clone();

                                        // skip finished stacks
                                        if req.amount <= completed.amount && !debug_show_requirements() {
                                            continue;
                                        }
                                        let shiny = shine_v.as_ref().is_some_and(|sh| sh[i]);

                                        let s5 = s4.clone();
                                        t.table_cons(move |list| {
                                            let req_amount = if debug_show_requirements() { req.amount } else { req.amount - completed.amount };

                                            list.left();
                                            if let Some(ic) = req.item.ui_icon.borrow().clone() {
                                                list.image(Some(Rc::new(TextureRegionDrawable::new_region(&ic)))).size(8.0 * 3.0).pad_right(3.0);
                                            }
                                            list.add_str(&req.item.localized_name.borrow()).color(&Color::lightGray);
                                            let (s6, item) = (s5.clone(), req.item);
                                            let label = list
                                                .label(Rc::new(move || format!(" {} / {}", UI::format_amount(s6.items.borrow().get(item).min(req_amount) as i64), UI::format_amount(req_amount as i64))))
                                                .get();

                                            let target_color = if s5.items.borrow().has(req.item) { Color::lightGray } else { Color::scarlet };

                                            if shiny {
                                                label.set_color(&Pal::accent);
                                                label.add_action(Actions::color_interp(&target_color, 0.75, Some(&interp::fade)));
                                            } else {
                                                label.set_color(&target_color);
                                            }
                                        })
                                        .fill_x()
                                        .left();
                                        t.row();
                                    }
                                } else if node.objectives.borrow().size() > 0 {
                                    t.table_cons(move |r| {
                                        r.add_str("@complete").colspan(2).left();
                                        r.row();
                                        for o in node.objectives.borrow().iter() {
                                            if o.complete() {
                                                continue;
                                            }

                                            r.add_str(&format!("> {}", o.display())).color(&Color::lightGray).left();
                                            r.image_color(Some(if o.complete() { Icon::ok() } else { Icon::cancel() }), if o.complete() { Color::lightGray } else { Color::scarlet }).pad_left(3.0);
                                            r.row();
                                        }
                                    });
                                    t.row();
                                }
                            });
                        }
                    } else {
                        desc.add_str("@completed");
                    }
                })
                .pad(9.0)
                .left()
                .grow_x();

                if Vars::mobile() && ResearchDialog::locked(node) && !Vars::net().client() {
                    b.row();
                    let mut style = (*Styles::cleart()).clone();
                    style.button.disabled = Some(Tex::button());
                    style.font = Some(crate::ui::fonts::Fonts::def());
                    style.font_color = Some(Color::white);
                    style.disabled_font_color = Some(Color::gray);
                    style.button.up = Some(Tex::buttonOver());
                    style.button.over = Some(Tex::buttonDown());
                    let (vw3, vw4) = (vw2.clone(), vw2.clone());
                    b.button_image_style("@research", Icon::ok(), Rc::new(style), Rc::new(move || {
                        if let Some(v) = vw3.upgrade() {
                            v.spend(node);
                        }
                    }))
                    .disabled_by(move |_| !vw4.upgrade().is_some_and(|v| v.can_spend(node)))
                    .grow_x()
                    .height(44.0)
                    .colspan(3);
                }
            })
            .grow_x()
            .left();
        }

        info.row();
        if node.content.description.borrow().is_some() && node.content.inline_description.get() && selectable {
            let desc = node.content.display_description().unwrap_or_default();
            info.table_cons(move |t| {
                t.margin(3.0).left().label_wrap(&desc).color(&Color::lightGray).max_width(if desc.chars().count() > 20 { 270.0 } else { 0.0 }).grow_x();
            })
            .fill_x();
        }

        this.add_child(this.info_table.clone() as ElementRef);

        ResearchDialog::check_margin(&s);
        {
            let s2 = s.clone();
            arc_core::rt::main_post::post(move || ResearchDialog::check_margin(&s2));
        }

        Table::pack(&*this.info_table);
        this.info_table.act(Core::graphics().get_delta_time());
    }

    fn draw_children(this: &dyn Element) {
        let v = this.find_class::<View>().expect("View");
        let Some(s) = v.s.upgrade() else { return };
        v.clamp();
        let (offset_x, offset_y) = (v.pan_x.get() + this.get_width() / 2.0, v.pan_y.get() + this.get_height() / 2.0);
        Draw::sort(true);

        let parent_alpha = this.base().parent_alpha.get();
        for node in s.nodes.borrow().iter() {
            if !node.visible.get() {
                continue;
            }
            for child in node.kids.borrow().iter() {
                if !child.visible.get() {
                    continue;
                }
                let lock = ResearchDialog::locked(node.node) || ResearchDialog::locked(child.node);
                Draw::z(if lock { 1.0 } else { 2.0 });

                Lines::stroke_color(Scl::scl(4.0), &if lock { Pal::gray } else { Pal::accent });
                Draw::alpha(parent_alpha);
                if Mathf::equal_tol((node.y() - child.y()).abs(), (node.x() - child.x()).abs(), 1.0) && Mathf::dstm(node.x(), node.y(), child.x(), child.y()) <= node.tree.width.get() * 3.0 {
                    Lines::line(node.x() + offset_x, node.y() + offset_y, child.x() + offset_x, child.y() + offset_y);
                } else {
                    Lines::line(node.x() + offset_x, node.y() + offset_y, child.x() + offset_x, node.y() + offset_y);
                    Lines::line(child.x() + offset_x, node.y() + offset_y, child.x() + offset_x, child.y() + offset_y);
                }
            }
        }

        Draw::sort(false);
        Draw::reset();
        Group::draw_children(this);
    }
}

arc_core::impl_element!(View, group, View::VT);

impl std::ops::Deref for View {
    type Target = Group;

    fn deref(&self) -> &Group {
        &self.group
    }
}

/// the mobile pan of `View` (`RelativeTemporalAction`): scrolls the tree so that the info table is visible
struct PanAction {
    base: arc_core::scene::action::ActionBase,
    relative: arc_core::scene::actions::relative_temporal_action::RelativeTemporalAction,
    view: Weak<View>,
    move_by: f32,
}

impl PanAction {
    fn new(view: Weak<View>, move_by: f32) -> PanAction {
        let a = PanAction { base: Default::default(), relative: Default::default(), view, move_by };
        a.set_duration(0.1);
        a.set_interpolation(Some(&interp::fade));
        a
    }

    fn update_relative(&self, percent_delta: f32) {
        if let Some(v) = self.view.upgrade() {
            v.pan_x.set(v.pan_x.get() - self.move_by * percent_delta);
        }
    }
}

arc_core::relative_temporal_action_impl!(PanAction, "mindustry.ui.dialogs.ResearchDialog$View$1");

/// the touch listener of the mobile `View`
struct MobileTouch {
    view: Weak<View>,
}

impl arc_core::scene::event::input_listener::InputListener for MobileTouch {
    fn touch_down(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _button: KeyCode) -> bool {
        if pointer == -1 {
            return false;
        }
        let Some(view) = self.view.upgrade() else { return false };
        let e = Core::scene().hit(Core::input().mouse_x_pointer(pointer) as f32, Core::input().mouse_y_pointer(pointer) as f32, true);
        if e.is_some_and(|e| std::ptr::addr_eq(&*e as *const dyn Element, &*view as *const View as *const dyn Element)) {
            *view.hover_node.borrow_mut() = None;
            View::rebuild(&view, None);
        }

        false
    }
}

/// the exit listener of the info table
struct InfoExit {
    view: Weak<View>,
    button: Weak<ImageButton>,
    info: Weak<Table>,
}

impl arc_core::scene::event::input_listener::InputListener for InfoExit {
    fn exit(&self, _event: &InputEvent, _x: f32, _y: f32, pointer: i32, _to_actor: Option<&ElementRef>) {
        let (Some(view), Some(button), Some(info)) = (self.view.upgrade(), self.button.upgrade(), self.info.upgrade()) else { return };
        let p = if pointer == -1 { 0 } else { pointer };
        let e = Core::scene().hit(Core::input().mouse_x_pointer(p) as f32, Core::input().mouse_y_pointer(p) as f32, true);

        let same = view.hover_node.borrow().as_ref().is_some_and(|h| Rc::ptr_eq(h, &button));
        let over = e.as_ref().is_some_and(|e| {
            let ep = &**e as *const dyn Element;
            std::ptr::addr_eq(ep, &*info as *const Table as *const dyn Element) || e.is_descendant_of(&*info) || std::ptr::addr_eq(ep, &*button as *const ImageButton as *const dyn Element) || e.is_descendant_of(&*button)
        });
        if same && !over && (Core::app().is_desktop() || pointer == 0) {
            *view.hover_node.borrow_mut() = None;
            View::rebuild(&view, None);
        }
    }
}

/// `mouseMoved` of the dialog: the tree takes the scroll focus
struct ResearchMouse {
    s: Rc<S>,
}

impl arc_core::scene::event::input_listener::InputListener for ResearchMouse {
    fn mouse_moved(&self, _event: &InputEvent, _x: f32, _y: f32) -> bool {
        if let Some(v) = self.s.view.borrow().clone() {
            v.request_scroll();
        }
        false
    }
}
