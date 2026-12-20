// port of: Arc-160.8/arc-core/src/arc/math/geom/QuadTree.java

//! A basic quad tree. Objects are stored by value (`T: Clone`, typically entity handles); the
//! Java subclasses that override `hitbox`/`newChild` (e.g. Mindustry's `TurretQuadtree`) use
//! `with_hitbox`, whose function is inherited by the children.

use std::rc::Rc;

use super::rect::Rect;
use crate::struct_::seq::Seq;

/// `QuadTree.QuadTreeObject`
pub trait QuadTreeObject {
    /// Fills the out parameter with this element's rough bounding box. This should never be
    /// smaller than the actual object, but may be larger.
    fn hitbox(&self, out: &mut Rect);
}

/// Hitbox function of a quad tree (the Java `hitbox` method, overridable).
pub type HitboxFn<T> = Rc<dyn Fn(&T, &mut Rect)>;

const MIN_NODE_SIZE: f32 = 10.0;
const MAX_OBJECTS_PER_NODE: i32 = 5;

/// Which child node an object fits in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Quadrant {
    BotLeft,
    BotRight,
    TopLeft,
    TopRight,
}

pub struct QuadTree<T: Clone> {
    tmp: Rect,
    pub bounds: Rect,
    pub objects: Seq<T>,
    pub bot_left: Option<Box<QuadTree<T>>>,
    pub bot_right: Option<Box<QuadTree<T>>>,
    pub top_left: Option<Box<QuadTree<T>>>,
    pub top_right: Option<Box<QuadTree<T>>>,
    pub leaf: bool,
    pub total_objects: i32,
    fill_bl: Seq<T>,
    fill_br: Seq<T>,
    fill_tl: Seq<T>,
    fill_tr: Seq<T>,
    hitbox_fn: HitboxFn<T>,
}

impl<T: Clone + QuadTreeObject + 'static> QuadTree<T> {
    pub fn new(bounds: Rect) -> Self {
        Self::with_hitbox(bounds, Rc::new(|t: &T, out: &mut Rect| t.hitbox(out)))
    }
}

impl<T: Clone> QuadTree<T> {
    /// A tree using a custom hitbox function (the Java `hitbox` override).
    pub fn with_hitbox(bounds: Rect, hitbox: HitboxFn<T>) -> Self {
        QuadTree {
            tmp: Rect::default(),
            bounds,
            objects: Seq::with_ordered(false),
            bot_left: None,
            bot_right: None,
            top_left: None,
            top_right: None,
            leaf: true,
            total_objects: 0,
            fill_bl: Seq::with_ordered(false),
            fill_br: Seq::with_ordered(false),
            fill_tl: Seq::with_ordered(false),
            fill_tr: Seq::with_ordered(false),
            hitbox_fn: hitbox,
        }
    }

    fn new_child(&self, rect: Rect) -> Box<QuadTree<T>> {
        Box::new(QuadTree::with_hitbox(rect, self.hitbox_fn.clone()))
    }

    /// Computes the hitbox of `t` into the node's scratch rectangle.
    fn hitbox(&mut self, t: &T) {
        (self.hitbox_fn)(t, &mut self.tmp);
    }

    fn child_mut(&mut self, q: Quadrant) -> &mut QuadTree<T> {
        let c = match q {
            Quadrant::BotLeft => &mut self.bot_left,
            Quadrant::BotRight => &mut self.bot_right,
            Quadrant::TopLeft => &mut self.top_left,
            Quadrant::TopRight => &mut self.top_right,
        };
        c.as_mut().expect("quadtree child")
    }

    fn children(&self) -> [&QuadTree<T>; 4] {
        [
            self.top_left.as_ref().unwrap(),
            self.top_right.as_ref().unwrap(),
            self.bot_left.as_ref().unwrap(),
            self.bot_right.as_ref().unwrap(),
        ]
    }

    fn create_children(&mut self) {
        let sub_w = self.bounds.width / 2.0;
        let sub_h = self.bounds.height / 2.0;
        let b = self.bounds;
        self.bot_left = Some(self.new_child(Rect::new(b.x, b.y, sub_w, sub_h)));
        self.bot_right = Some(self.new_child(Rect::new(b.x + sub_w, b.y, sub_w, sub_h)));
        self.top_left = Some(self.new_child(Rect::new(b.x, b.y + sub_h, sub_w, sub_h)));
        self.top_right = Some(self.new_child(Rect::new(b.x + sub_w, b.y + sub_h, sub_w, sub_h)));
    }

    /// Splits this node into 4 quadrants.
    fn split(&mut self) {
        if !self.leaf || self.bounds.width <= MIN_NODE_SIZE || self.bounds.height <= MIN_NODE_SIZE {
            return;
        }
        if self.bot_left.is_none() {
            self.create_children();
        }
        self.leaf = false;

        // Transfer objects to children if they fit entirely in one
        let mut i = 0;
        while i < self.objects.items.len() {
            let obj = self.objects.items[i].clone();
            self.hitbox(&obj);
            let tmp = self.tmp;
            if let Some(child) = self.get_fitting_child(&tmp) {
                self.child_mut(child).insert(obj);
                // Unordered removal: the last item moves into slot i, which is checked again.
                self.objects.items.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// Merges all children into this node - this does not remove the children.
    fn unsplit(&mut self) {
        if self.leaf {
            return;
        }
        for q in [Quadrant::BotLeft, Quadrant::BotRight, Quadrant::TopLeft, Quadrant::TopRight] {
            let objs = std::mem::replace(&mut self.child_mut(q).objects, Seq::with_ordered(false));
            self.objects.add_all(&objs);
            self.child_mut(q).objects = objs;
        }
        for q in [Quadrant::BotLeft, Quadrant::BotRight, Quadrant::TopLeft, Quadrant::TopRight] {
            self.child_mut(q).clear();
        }
        self.leaf = true;
    }

    /// Inserts an object into this node or its child nodes. This will split a leaf node if it exceeds the object limit.
    pub fn insert(&mut self, obj: T) {
        self.hitbox(&obj);
        if !self.bounds.overlaps(&self.tmp) {
            // New object not in quad tree, ignoring
            return;
        }
        self.total_objects += 1;
        if self.leaf && self.objects.size() + 1 > MAX_OBJECTS_PER_NODE {
            self.split();
        }
        if self.leaf {
            // Leaf, so no need to add to children, just add to root
            self.objects.add(obj);
        } else {
            self.hitbox(&obj);
            let tmp = self.tmp;
            // Add to relevant child, or root if can't fit completely in a child
            match self.get_fitting_child(&tmp) {
                Some(child) => self.child_mut(child).insert(obj),
                None => {
                    self.objects.add(obj);
                }
            }
        }
    }

    /// Clears the tree and fills it with the given list; faster than inserting one by one.
    pub fn fill(&mut self, list: &Seq<T>) {
        self.clear();
        self.total_objects = list.size();

        if list.size() <= MAX_OBJECTS_PER_NODE || self.bounds.width <= MIN_NODE_SIZE || self.bounds.height <= MIN_NODE_SIZE {
            self.objects.add_all(list);
            return;
        }

        if self.bot_left.is_none() {
            self.create_children();
        }
        self.leaf = false;

        let mut fill_bl = std::mem::replace(&mut self.fill_bl, Seq::with_ordered(false));
        let mut fill_br = std::mem::replace(&mut self.fill_br, Seq::with_ordered(false));
        let mut fill_tl = std::mem::replace(&mut self.fill_tl, Seq::with_ordered(false));
        let mut fill_tr = std::mem::replace(&mut self.fill_tr, Seq::with_ordered(false));
        fill_bl.clear();
        fill_br.clear();
        fill_tl.clear();
        fill_tr.clear();

        for obj in list.iter() {
            self.hitbox(obj);
            let tmp = self.tmp;
            match self.get_fitting_child(&tmp) {
                Some(Quadrant::BotLeft) => {
                    fill_bl.add(obj.clone());
                }
                Some(Quadrant::BotRight) => {
                    fill_br.add(obj.clone());
                }
                Some(Quadrant::TopLeft) => {
                    fill_tl.add(obj.clone());
                }
                Some(Quadrant::TopRight) => {
                    fill_tr.add(obj.clone());
                }
                None => {
                    // doesn't fit any quadrant, stays in this node
                    self.objects.add(obj.clone());
                }
            }
        }

        self.child_mut(Quadrant::BotLeft).fill(&fill_bl);
        self.child_mut(Quadrant::BotRight).fill(&fill_br);
        self.child_mut(Quadrant::TopLeft).fill(&fill_tl);
        self.child_mut(Quadrant::TopRight).fill(&fill_tr);

        self.fill_bl = fill_bl;
        self.fill_br = fill_br;
        self.fill_tl = fill_tl;
        self.fill_tr = fill_tr;
    }

    /// Removes an object matching `eq` from this node or its child nodes.
    pub fn remove_by(&mut self, obj: &T, eq: &impl Fn(&T, &T) -> bool) -> bool {
        let result;
        if self.leaf {
            // Leaf, no children, remove from root
            result = self.objects.remove_by(|item| eq(item, obj));
        } else {
            // Remove from relevant child
            self.hitbox(obj);
            let tmp = self.tmp;
            result = match self.get_fitting_child(&tmp) {
                Some(child) => self.child_mut(child).remove_by(obj, eq),
                // Or root if object doesn't fit in a child
                None => self.objects.remove_by(|item| eq(item, obj)),
            };
            if self.total_objects <= MAX_OBJECTS_PER_NODE {
                self.unsplit();
            }
        }
        if result {
            self.total_objects -= 1;
        }
        result
    }

    /// Removes an object from this node or its child nodes (Java compares by identity; equality here).
    pub fn remove(&mut self, obj: &T) -> bool
    where
        T: PartialEq,
    {
        self.remove_by(obj, &|a, b| a == b)
    }

    /// Removes all objects.
    pub fn clear(&mut self) {
        self.objects.clear();
        self.total_objects = 0;
        if !self.leaf {
            for q in [Quadrant::TopLeft, Quadrant::TopRight, Quadrant::BotLeft, Quadrant::BotRight] {
                self.child_mut(q).clear();
            }
        }
        self.leaf = true;
    }

    fn get_fitting_child(&self, bounding_box: &Rect) -> Option<Quadrant> {
        let vertical_midpoint = self.bounds.x + (self.bounds.width / 2.0);
        let horizontal_midpoint = self.bounds.y + (self.bounds.height / 2.0);

        // Object can completely fit within the top quadrants
        let top_quadrant = bounding_box.y > horizontal_midpoint;
        // Object can completely fit within the bottom quadrants
        let bottom_quadrant = bounding_box.y < horizontal_midpoint && (bounding_box.y + bounding_box.height) < horizontal_midpoint;

        // Object can completely fit within the left quadrants
        if bounding_box.x < vertical_midpoint && bounding_box.x + bounding_box.width < vertical_midpoint {
            if top_quadrant {
                return Some(Quadrant::TopLeft);
            } else if bottom_quadrant {
                return Some(Quadrant::BotLeft);
            }
        } else if bounding_box.x > vertical_midpoint {
            // Object can completely fit within the right quadrants
            if top_quadrant {
                return Some(Quadrant::TopRight);
            } else if bottom_quadrant {
                return Some(Quadrant::BotRight);
            }
        }
        // Else, object needs to be in parent cause it can't fit completely in a quadrant
        None
    }

    /// Hitbox of `item` without the node's scratch rectangle (for read-only queries).
    fn hitbox_of(&self, item: &T) -> Rect {
        let mut r = Rect::default();
        (self.hitbox_fn)(item, &mut r);
        r
    }

    /// `intersect(float x, float y, float width, float height, Cons<T> out)`:
    /// processes objects that may intersect the given rectangle.
    pub fn intersect_each(&self, x: f32, y: f32, width: f32, height: f32, out: &mut dyn FnMut(&T)) {
        if !self.leaf {
            for child in self.children() {
                if child.bounds.overlaps_xywh(x, y, width, height) {
                    child.intersect_each(x, y, width, height, out);
                }
            }
        }
        for item in self.objects.iter() {
            if self.hitbox_of(item).overlaps_xywh(x, y, width, height) {
                out(item);
            }
        }
    }

    /// `intersect(float x, float y, float width, float height, Boolf<T> out)`:
    /// stops and returns true as soon as `out` returns true.
    pub fn intersect_until(&self, x: f32, y: f32, width: f32, height: f32, out: &mut dyn FnMut(&T) -> bool) -> bool {
        if !self.leaf {
            for child in self.children() {
                if child.bounds.overlaps_xywh(x, y, width, height) && child.intersect_until(x, y, width, height, out) {
                    return true;
                }
            }
        }
        for item in self.objects.iter() {
            if self.hitbox_of(item).overlaps_xywh(x, y, width, height) && out(item) {
                return true;
            }
        }
        false
    }

    /// The first object intersecting the rectangle for which `out` returns true.
    pub fn find(&self, x: f32, y: f32, width: f32, height: f32, out: &mut dyn FnMut(&T) -> bool) -> Option<&T> {
        if !self.leaf {
            for child in self.children() {
                if child.bounds.overlaps_xywh(x, y, width, height) {
                    if let Some(result) = child.find(x, y, width, height, out) {
                        return Some(result);
                    }
                }
            }
        }
        self.objects.iter().find(|item| self.hitbox_of(item).overlaps_xywh(x, y, width, height) && out(item))
    }

    /// Whether any object's hitbox intersects the rectangle.
    pub fn any(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        if !self.leaf {
            for child in self.children() {
                if child.bounds.overlaps_xywh(x, y, width, height) && child.any(x, y, width, height) {
                    return true;
                }
            }
        }
        self.objects.iter().any(|item| self.hitbox_of(item).overlaps_xywh(x, y, width, height))
    }

    /// `intersect(Rect rect, Cons<T> out)`
    pub fn intersect_rect_each(&self, rect: &Rect, out: &mut dyn FnMut(&T)) {
        self.intersect_each(rect.x, rect.y, rect.width, rect.height, out);
    }

    /// `intersect(Rect toCheck, Seq<T> out)`
    pub fn intersect_rect(&self, to_check: &Rect, out: &mut Seq<T>) {
        self.intersect(to_check.x, to_check.y, to_check.width, to_check.height, out);
    }

    /// `intersect(float x, float y, float width, float height, Seq<T> out)`
    pub fn intersect(&self, x: f32, y: f32, width: f32, height: f32, out: &mut Seq<T>) {
        self.intersect_each(x, y, width, height, &mut |t| {
            out.add(t.clone());
        });
    }

    /// Adds all quadtree objects to the specified Seq.
    pub fn get_objects(&self, out: &mut Seq<T>) {
        out.add_all(&self.objects);
        if !self.leaf {
            for child in self.children() {
                child.get_objects(out);
            }
        }
    }
}
