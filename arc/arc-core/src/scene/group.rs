// port of: Arc-160.8/arc-core/src/arc/scene/Group.java

//! 2D scene graph node that may contain other actors.
//!
//! Actors have a z-order equal to the order they were inserted into the group. Actors inserted later will be drawn on top
//! of actors added earlier. Touch events that hit more than one actor are distributed to topmost actors first.
//! @author mzechner
//! @author Nathan Sweet
//!
//! Port notes: see `element.rs` for the class design. The children are a `SnapshotSeq<ElementRef>`; iterations take a
//! snapshot (`begin`) so children may be added or removed meanwhile. `fill(DrawRect)` and `fill(Cons<Table>)` are in
//! `ui/layout/table.rs` (`Table::fill_group`), next to `Table`.

use crate::scene::element::ElementExt;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use super::element::{new_element, same, BaseElement, Element, ElementRef, ElementVt, RectRef};
use super::event::touchable::Touchable;
use super::scene::Scene;
use crate::graphics::g2d::draw::Draw;
use crate::math::affine2::Affine2;
use crate::math::geom::vec2::Vec2;
use crate::math::mat::Mat;
use crate::struct_::snapshot_seq::SnapshotSeq;

pub struct Group {
    pub element: BaseElement,
    pub(crate) children: RefCell<SnapshotSeq<ElementRef>>,
    world_transform: RefCell<Affine2>,
    computed_transform: RefCell<Mat>,
    old_transform: RefCell<Mat>,
    pub(crate) transform: Cell<bool>,
    pub(crate) culling_area: RefCell<Option<RectRef>>,
}

impl Default for Group {
    fn default() -> Self {
        Group {
            element: BaseElement::new(),
            children: RefCell::new(SnapshotSeq::new()),
            world_transform: RefCell::new(Affine2::new()),
            computed_transform: RefCell::new(Mat::new()),
            old_transform: RefCell::new(Mat::new()),
            transform: Cell::new(false),
            culling_area: RefCell::new(None),
        }
    }
}

impl Element for Group {
    fn base(&self) -> &BaseElement {
        &self.element
    }

    fn super_(&self) -> Option<&dyn Element> {
        Some(&self.element)
    }

    fn vt(&self) -> &'static ElementVt {
        &Group::VT
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_group(&self) -> Option<&Group> {
        Some(self)
    }

    fn as_dyn(&self) -> &dyn Element {
        self
    }
}

impl Group {
    pub const VT: ElementVt = ElementVt {
        class_name: "arc.scene.Group",
        act: Self::act,
        draw: Self::draw,
        hit: Self::hit,
        clear: Self::clear,
        set_scene: Self::set_scene,
        to_string: Self::to_string,
        draw_children: Self::draw_children,
        children_changed: Self::children_changed,
        add_child: Self::add_child,
        add_child_at: Self::add_child_at,
        add_child_before: Self::add_child_before,
        add_child_after: Self::add_child_after,
        remove_child: Self::remove_child,
        clear_children: Self::clear_children,
        set_transform: Self::set_transform,
        set_culling_area: Some(Self::set_culling_area),
        ..BaseElement::VT
    };

    pub fn new() -> Self {
        Self::default()
    }

    /// `new Group()`
    pub fn create() -> Rc<Group> {
        new_element(Group::new())
    }

    fn g(this: &dyn Element) -> &Group {
        this.as_group().unwrap()
    }

    pub fn act(this: &dyn Element, delta: f32) {
        BaseElement::act(this, delta);
        let g = Self::g(this);
        let actors = g.children.borrow_mut().begin();
        for actor in actors.iter() {
            actor.update_visibility();
            if actor.base().visible.get() {
                actor.act(delta);
            }
        }
        g.children.borrow_mut().end();
    }

    /// Draws the group and its children. The default implementation calls `applyTransform(Mat)` if needed, then
    /// `drawChildren()`, then `resetTransform()` if needed.
    pub fn draw(this: &dyn Element) {
        let g = Self::g(this);
        if g.transform.get() {
            let t = Self::compute_transform(this);
            g.apply_transform(&t);
        }
        this.draw_children();
        if g.transform.get() {
            g.reset_transform();
        }
    }

    /// Draws all children. `applyTransform(Mat)` should be called before and `resetTransform()` after this method if
    /// `setTransform(boolean) transform` is true. If `setTransform(boolean) transform` is false these methods don't need to
    /// be called, children positions are temporarily offset by the group position when drawn. This method avoids drawing
    /// children completely outside the `setCullingArea(Rect) culling area`, if set.
    pub fn draw_children(this: &dyn Element) {
        let g = Self::g(this);
        let b = this.base();
        b.parent_alpha.set(b.parent_alpha.get() * b.color.get().a);
        let parent_alpha = b.parent_alpha.get();
        let actors = g.children.borrow_mut().begin();
        let culling_area = g.culling_area.borrow().as_ref().map(|r| *r.borrow());
        if let Some(culling_area) = culling_area {
            // Draw children only if inside culling area.
            let cull_left = culling_area.x;
            let cull_right = cull_left + culling_area.width;
            let cull_bottom = culling_area.y;
            let cull_top = cull_bottom + culling_area.height;
            if g.transform.get() {
                for child in actors.iter() {
                    let cb = child.base();
                    cb.parent_alpha.set(parent_alpha);
                    if !cb.visible.get() {
                        continue;
                    }
                    let (cx, cy) = (cb.x.get(), cb.y.get());
                    let t = cb.translation.get();
                    cb.x.set(cb.x.get() + t.x);
                    cb.y.set(cb.y.get() + t.y);
                    if (cx <= cull_right && cy <= cull_top && cx + cb.width.get() >= cull_left && cy + cb.height.get() >= cull_bottom) || !cb.cullable.get() {
                        child.draw();
                    }
                    let t = cb.translation.get();
                    cb.x.set(cb.x.get() - t.x);
                    cb.y.set(cb.y.get() - t.y);
                }
            } else {
                // No transform for this group, offset each child.
                let (offset_x, offset_y) = (b.x.get(), b.y.get());
                b.x.set(0.0);
                b.y.set(0.0);
                for child in actors.iter() {
                    let cb = child.base();
                    cb.parent_alpha.set(parent_alpha);
                    if !cb.visible.get() {
                        continue;
                    }
                    let (cx, cy) = (cb.x.get(), cb.y.get());
                    if (cx <= cull_right && cy <= cull_top && cx + cb.width.get() >= cull_left && cy + cb.height.get() >= cull_bottom) || !cb.cullable.get() {
                        let t = cb.translation.get();
                        cb.x.set(cx + offset_x + t.x);
                        cb.y.set(cy + offset_y + t.y);
                        child.draw();
                        cb.x.set(cx);
                        cb.y.set(cy);
                    }
                }
                b.x.set(offset_x);
                b.y.set(offset_y);
            }
        } else {
            // No culling, draw all children.
            if g.transform.get() {
                for child in actors.iter() {
                    let cb = child.base();
                    cb.parent_alpha.set(parent_alpha);
                    if !cb.visible.get() {
                        continue;
                    }
                    let t = cb.translation.get();
                    cb.x.set(cb.x.get() + t.x);
                    cb.y.set(cb.y.get() + t.y);
                    child.draw();
                    let t = cb.translation.get();
                    cb.x.set(cb.x.get() - t.x);
                    cb.y.set(cb.y.get() - t.y);
                }
            } else {
                // No transform for this group, offset each child.
                let (offset_x, offset_y) = (b.x.get(), b.y.get());
                b.x.set(0.0);
                b.y.set(0.0);
                for child in actors.iter() {
                    let cb = child.base();
                    cb.parent_alpha.set(parent_alpha);
                    if !cb.visible.get() {
                        continue;
                    }
                    let (cx, cy) = (cb.x.get(), cb.y.get());
                    let t = cb.translation.get();
                    cb.x.set(cx + offset_x + t.x);
                    cb.y.set(cy + offset_y + t.y);
                    child.draw();
                    cb.x.set(cx);
                    cb.y.set(cy);
                }
                b.x.set(offset_x);
                b.y.set(offset_y);
            }
        }
        g.children.borrow_mut().end();
    }

    /// Returns the transform for this group's coordinate system.
    pub fn compute_transform(this: &dyn Element) -> Mat {
        let g = Self::g(this);
        let b = this.base();
        let (origin_x, origin_y) = (b.origin_x.get(), b.origin_y.get());
        {
            let mut world_transform = g.world_transform.borrow_mut();
            world_transform.set_to_trn_rot_scl(b.x.get() + origin_x, b.y.get() + origin_y, b.rotation.get(), b.scale_x.get(), b.scale_y.get());
            if origin_x != 0.0 || origin_y != 0.0 {
                world_transform.translate(-origin_x, -origin_y);
            }
        }

        // Find the first parent that transforms.
        let mut parent_group = this.parent();
        while let Some(p) = parent_group.clone() {
            if p.as_group().unwrap().transform.get() {
                break;
            }
            parent_group = p.parent();
        }
        if let Some(p) = parent_group {
            let parent_world = *p.as_group().unwrap().world_transform.borrow();
            g.world_transform.borrow_mut().pre_mul(&parent_world);
        }

        let world = *g.world_transform.borrow();
        let mut computed = g.computed_transform.borrow_mut();
        computed.set_affine(&world);
        *computed
    }

    /// Set the batch's transformation matrix, often with the result of `computeTransform()`. Note this causes the batch to be
    /// flushed. `resetTransform()` will restore the transform to what it was before this call.
    pub fn apply_transform(&self, transform: &Mat) {
        self.old_transform.borrow_mut().set(&Draw::trans());
        Draw::trans_set(transform);
    }

    /// Restores the batch transform to what it was before `applyTransform(Mat)`. Note this causes the batch to be flushed.
    pub fn reset_transform(&self) {
        let old = *self.old_transform.borrow();
        Draw::trans_set(&old);
    }

    /// @return May be null.
    pub fn get_culling_area(&self) -> Option<RectRef> {
        self.culling_area.borrow().clone()
    }

    /// Children completely outside of this rectangle will not be drawn. This is only valid for use with unrotated and
    /// unscaled actors.
    /// @param cullingArea May be null.
    pub fn set_culling_area(this: &dyn Element, culling_area: Option<RectRef>) {
        *Self::g(this).culling_area.borrow_mut() = culling_area;
    }

    pub fn hit(this: &dyn Element, x: f32, y: f32, touchable: bool) -> Option<ElementRef> {
        let b = this.base();
        if touchable && b.touchable.get() == Touchable::disabled {
            return None;
        }
        let g = Self::g(this);
        let children: Vec<ElementRef> = g.children.borrow().iter().cloned().collect();
        let culling_area = g.culling_area.borrow().as_ref().map(|r| *r.borrow());
        for child in children.iter().rev() {
            let cb = child.base();
            //TODO: this optimization may be incorrect, needs further testing.
            let t = cb.translation.get();
            if !cb.visible.get()
                || (cb.cullable.get()
                    && culling_area.is_some_and(|c| !c.overlaps_xywh(cb.x.get() + t.x, cb.y.get() + t.y, cb.width.get(), cb.height.get())))
            {
                continue;
            }
            let mut point = Vec2::new(x, y);
            child.parent_to_local_coordinates(&mut point);
            let hit = child.hit(point.x, point.y, touchable);
            if hit.is_some() {
                return hit;
            }
        }
        BaseElement::hit(this, x, y, touchable)
    }

    /// Called when actors are added to or removed from the group.
    pub fn children_changed(_this: &dyn Element) {}

    /// Recursively iterates through every child of this group.
    pub fn for_each(&self, cons: &mut dyn FnMut(&ElementRef)) {
        let children: Vec<ElementRef> = self.children.borrow().iter().cloned().collect();
        for e in children {
            cons(&e);
            if let Some(g) = e.as_group() {
                g.for_each(cons);
            }
        }
    }

    fn detach(this: &dyn Element, actor: &ElementRef) -> bool {
        if let Some(parent) = actor.parent() {
            if same(&*parent, this) {
                return false;
            }
            parent.remove_child_unfocus(actor, false);
        }
        true
    }

    fn attach(this: &dyn Element, actor: &ElementRef) {
        *actor.base().parent.borrow_mut() = Some(Rc::downgrade(&this.self_ref()));
        actor.set_scene(this.get_scene().as_ref());
        this.children_changed();
    }

    pub fn add_child(this: &dyn Element, actor: ElementRef) {
        if !Self::detach(this, &actor) {
            return;
        }
        Self::g(this).children.borrow_mut().add(actor.clone());
        Self::attach(this, &actor);
    }

    pub fn add_child_at(this: &dyn Element, index: i32, actor: ElementRef) {
        if !Self::detach(this, &actor) {
            return;
        }
        {
            let mut children = Self::g(this).children.borrow_mut();
            if index >= children.size() {
                children.add(actor.clone());
            } else {
                children.insert(index, actor.clone());
            }
        }
        Self::attach(this, &actor);
    }

    pub fn add_child_before(this: &dyn Element, actor_before: &ElementRef, actor: ElementRef) {
        if !Self::detach(this, &actor) {
            return;
        }
        {
            let mut children = Self::g(this).children.borrow_mut();
            let index = index_of(&children, actor_before);
            children.insert(index, actor.clone());
        }
        Self::attach(this, &actor);
    }

    pub fn add_child_after(this: &dyn Element, actor_after: &ElementRef, actor: ElementRef) {
        if !Self::detach(this, &actor) {
            return;
        }
        {
            let mut children = Self::g(this).children.borrow_mut();
            let index = index_of(&children, actor_after);
            if index == children.size() {
                children.add(actor.clone());
            } else {
                children.insert(index + 1, actor.clone());
            }
        }
        Self::attach(this, &actor);
    }

    /// Removes an actor from this group. If the actor will not be used again and has actions, they should be
    /// `Element#clearActions() cleared`. This is not done automatically.
    /// @param unfocus If true, `Scene#unfocus(Element)` is called.
    /// @return true if the actor was removed from this group.
    pub fn remove_child(this: &dyn Element, actor: &ElementRef, unfocus: bool) -> bool {
        {
            let mut children = Self::g(this).children.borrow_mut();
            let index = index_of(&children, actor);
            if index == -1 {
                return false;
            }
            children.remove(index);
        }
        if unfocus {
            if let Some(stage) = this.get_scene() {
                stage.unfocus(&**actor);
            }
        }
        *actor.base().parent.borrow_mut() = None;
        actor.set_scene(None);
        this.children_changed();
        true
    }

    /// Removes all actors from this group.
    pub fn clear_children(this: &dyn Element) {
        let g = Self::g(this);
        let stage = this.get_scene();
        let actors = g.children.borrow_mut().begin();
        for child in actors.iter() {
            if let Some(stage) = &stage {
                stage.unfocus(&**child);
            }
            child.set_scene(None);
            *child.base().parent.borrow_mut() = None;
        }
        g.children.borrow_mut().end();
        g.children.borrow_mut().clear();
        this.children_changed();
    }

    /// Removes all children, actions, and listeners from this group.
    pub fn clear(this: &dyn Element) {
        BaseElement::clear(this);
        this.clear_children();
    }

    /// Returns the first actor found with the specified name. Note this recursively compares the name of every actor in the
    /// group.
    pub fn find(&self, name: &str) -> Option<ElementRef> {
        let children: Vec<ElementRef> = self.children.borrow().iter().cloned().collect();
        for c in &children {
            if c.base().name.borrow().as_deref() == Some(name) {
                return Some(c.clone());
            }
        }
        for c in &children {
            if let Some(g) = c.as_group() {
                if let Some(actor) = g.find(name) {
                    return Some(actor);
                }
            }
        }
        None
    }

    /// Finds only visible elements.
    pub fn find_visible(&self, name: &str) -> Option<ElementRef> {
        let children: Vec<ElementRef> = self.children.borrow().iter().cloned().collect();
        for c in &children {
            if c.base().name.borrow().as_deref() == Some(name) && c.base().visible.get() {
                return Some(c.clone());
            }
        }
        for c in &children {
            if let Some(g) = c.as_group() {
                if c.base().visible.get() {
                    if let Some(actor) = g.find_visible(name) {
                        return Some(actor);
                    }
                }
            }
        }
        None
    }

    /// Find element by a predicate. (Java: `find(Boolf<Element> pred)`)
    pub fn find_by(&self, pred: &dyn Fn(&dyn Element) -> bool) -> Option<ElementRef> {
        let children: Vec<ElementRef> = self.children.borrow().iter().cloned().collect();
        for c in &children {
            if pred(&**c) {
                return Some(c.clone());
            }
        }
        for c in &children {
            if let Some(g) = c.as_group() {
                if let Some(actor) = g.find_by(pred) {
                    return Some(actor);
                }
            }
        }
        None
    }

    pub fn set_scene(this: &dyn Element, stage: Option<&Rc<Scene>>) {
        BaseElement::set_scene(this, stage);
        let children: Vec<ElementRef> = Self::g(this).children.borrow().iter().cloned().collect();
        for c in children {
            c.set_scene(stage); // StackOverflowError here means the group is its own ancestor.
        }
    }

    /// Swaps two actors by index. Returns false if the swap did not occur because the indexes were out of bounds.
    pub fn swap_actor_index(&self, first: i32, second: i32) -> bool {
        let mut children = self.children.borrow_mut();
        let max_index = children.size();
        if first < 0 || first >= max_index {
            return false;
        }
        if second < 0 || second >= max_index {
            return false;
        }
        children.swap(first, second);
        true
    }

    /// Swaps two actors. Returns false if the swap did not occur because the actors are not children of this group.
    pub fn swap_actor(&self, first: &ElementRef, second: &ElementRef) -> bool {
        let mut children = self.children.borrow_mut();
        let first_index = index_of(&children, first);
        let second_index = index_of(&children, second);
        if first_index == -1 || second_index == -1 {
            return false;
        }
        children.swap(first_index, second_index);
        true
    }

    /// Returns an ordered list of child actors in this group.
    pub fn get_children(&self) -> std::cell::Ref<'_, SnapshotSeq<ElementRef>> {
        self.children.borrow()
    }

    pub fn has_children(&self) -> bool {
        self.children.borrow().size() > 0
    }

    pub fn is_transform(&self) -> bool {
        self.transform.get()
    }

    /// When true (the default), the Batch is transformed so children are drawn in their parent's coordinate system. This has
    /// a performance impact because `Batch#flush()` must be done before and after the transform. If the actors in a group
    /// are not rotated or scaled, then the transform for the group can be set to false. In this case, each child's position
    /// will be offset by the group's position for drawing, causing the children to appear in the correct location even
    /// though the Batch has not been transformed.
    pub fn set_transform(this: &dyn Element, transform: bool) {
        Self::g(this).transform.set(transform);
    }

    /// Converts coordinates for this group to those of a descendant actor. The descendant does not need to be a direct child.
    pub fn local_to_descendant_coordinates<'a>(this: &dyn Element, descendant: &dyn Element, local_coords: &'a mut Vec2) -> &'a mut Vec2 {
        let parent = descendant
            .parent()
            .unwrap_or_else(|| panic!("IllegalArgumentException: Child is not a descendant: {}", descendant.to_java_string()));
        // First convert to the actor's parent coordinates.
        if !same(&*parent, this) {
            Self::local_to_descendant_coordinates(this, &*parent, local_coords);
        }
        // Then from each parent down to the descendant.
        descendant.parent_to_local_coordinates(local_coords);
        local_coords
    }

    /// Returns a description of the actor hierarchy, recursively.
    pub fn to_string(this: &dyn Element) -> String {
        let mut buffer = String::with_capacity(128);
        Self::to_string_indent(this, &mut buffer, 1);
        buffer.pop();
        buffer
    }

    fn to_string_indent(this: &dyn Element, buffer: &mut String, indent: usize) {
        buffer.push_str(&BaseElement::to_string(this));
        buffer.push('\n');

        let g = Self::g(this);
        let actors = g.children.borrow_mut().begin();
        for actor in actors.iter() {
            for _ in 0..indent {
                buffer.push_str("|  ");
            }
            if actor.as_group().is_some() {
                Self::to_string_indent(&**actor, buffer, indent + 1);
            } else {
                buffer.push_str(&actor.to_java_string());
                buffer.push('\n');
            }
        }
        g.children.borrow_mut().end();
    }

    /// Index of `actor` in the children (identity), or -1.
    pub fn index_of_child(&self, actor: &dyn Element) -> i32 {
        self.children.borrow().iter().position(|c| same(&**c, actor)).map_or(-1, |i| i as i32)
    }
}

fn index_of(children: &SnapshotSeq<ElementRef>, actor: &ElementRef) -> i32 {
    children.iter().position(|c| same(&**c, &**actor)).map_or(-1, |i| i as i32)
}
