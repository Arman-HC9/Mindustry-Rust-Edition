// port of: Arc-160.8/arc-core/src/arc/math/geom/IntQuadTree.java

//! A quad tree that stores ints; hitboxes are provided by an `IntQuadTreeProvider` function.

use std::rc::Rc;

use super::rect::Rect;
use crate::struct_::int_seq::IntSeq;

/// `IntQuadTree.IntQuadTreeProvider`: fills `out` with the hitbox of `object`.
pub type IntQuadTreeProvider = Rc<dyn Fn(i32, &mut Rect)>;

const MAX_OBJECTS_PER_NODE: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Quadrant {
    BotLeft,
    BotRight,
    TopLeft,
    TopRight,
}

pub struct IntQuadTree {
    tmp: Rect,
    pub prov: IntQuadTreeProvider,
    pub bounds: Rect,
    pub objects: IntSeq,
    pub bot_left: Option<Box<IntQuadTree>>,
    pub bot_right: Option<Box<IntQuadTree>>,
    pub top_left: Option<Box<IntQuadTree>>,
    pub top_right: Option<Box<IntQuadTree>>,
    pub leaf: bool,
    pub total_objects: i32,
}

impl IntQuadTree {
    pub fn new(bounds: Rect, prov: IntQuadTreeProvider) -> Self {
        IntQuadTree {
            tmp: Rect::default(),
            prov,
            bounds,
            objects: IntSeq::with_ordered_capacity(false, 10),
            bot_left: None,
            bot_right: None,
            top_left: None,
            top_right: None,
            leaf: true,
            total_objects: 0,
        }
    }

    fn new_child(&self, rect: Rect) -> Box<IntQuadTree> {
        Box::new(IntQuadTree::new(rect, self.prov.clone()))
    }

    fn hitbox(&mut self, t: i32) {
        (self.prov)(t, &mut self.tmp);
    }

    fn hitbox_of(&self, t: i32) -> Rect {
        let mut r = Rect::default();
        (self.prov)(t, &mut r);
        r
    }

    fn child_mut(&mut self, q: Quadrant) -> &mut IntQuadTree {
        let c = match q {
            Quadrant::BotLeft => &mut self.bot_left,
            Quadrant::BotRight => &mut self.bot_right,
            Quadrant::TopLeft => &mut self.top_left,
            Quadrant::TopRight => &mut self.top_right,
        };
        c.as_mut().expect("quadtree child")
    }

    fn children(&self) -> [&IntQuadTree; 4] {
        [
            self.top_left.as_ref().unwrap(),
            self.top_right.as_ref().unwrap(),
            self.bot_left.as_ref().unwrap(),
            self.bot_right.as_ref().unwrap(),
        ]
    }

    /// Splits this node into 4 quadrants.
    fn split(&mut self) {
        if !self.leaf {
            return;
        }
        let sub_w = self.bounds.width / 2.0;
        let sub_h = self.bounds.height / 2.0;
        if self.bot_left.is_none() {
            let b = self.bounds;
            self.bot_left = Some(self.new_child(Rect::new(b.x, b.y, sub_w, sub_h)));
            self.bot_right = Some(self.new_child(Rect::new(b.x + sub_w, b.y, sub_w, sub_h)));
            self.top_left = Some(self.new_child(Rect::new(b.x, b.y + sub_h, sub_w, sub_h)));
            self.top_right = Some(self.new_child(Rect::new(b.x + sub_w, b.y + sub_h, sub_w, sub_h)));
        }
        self.leaf = false;

        // Transfer objects to children if they fit entirely in one
        let mut i = 0;
        while i < self.objects.size {
            let obj = self.objects.items[i as usize];
            self.hitbox(obj);
            let tmp = self.tmp;
            if let Some(child) = self.get_fitting_child(&tmp) {
                self.child_mut(child).insert(obj);
                self.objects.remove_index(i);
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
            let objs = self.child_mut(q).objects.clone();
            self.objects.add_all(&objs);
        }
        for q in [Quadrant::BotLeft, Quadrant::BotRight, Quadrant::TopLeft, Quadrant::TopRight] {
            self.child_mut(q).clear();
        }
        self.leaf = true;
    }

    /// Inserts an object into this node or its child nodes. This will split a leaf node if it exceeds the object limit.
    pub fn insert(&mut self, obj: i32) {
        self.hitbox(obj);
        if !self.bounds.overlaps(&self.tmp) {
            // New object not in quad tree, ignoring
            return;
        }
        self.total_objects += 1;
        if self.leaf && self.objects.size + 1 > MAX_OBJECTS_PER_NODE {
            self.split();
        }
        if self.leaf {
            self.objects.add(obj);
        } else {
            self.hitbox(obj);
            let tmp = self.tmp;
            match self.get_fitting_child(&tmp) {
                Some(child) => self.child_mut(child).insert(obj),
                None => self.objects.add(obj),
            }
        }
    }

    /// Removes an object from this node or its child nodes.
    pub fn remove(&mut self, obj: i32) -> bool {
        let result;
        if self.leaf {
            result = self.objects.remove_value(obj);
        } else {
            self.hitbox(obj);
            let tmp = self.tmp;
            result = match self.get_fitting_child(&tmp) {
                Some(child) => self.child_mut(child).remove(obj),
                None => self.objects.remove_value(obj),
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
        let top_quadrant = bounding_box.y > horizontal_midpoint;
        let bottom_quadrant = bounding_box.y < horizontal_midpoint && (bounding_box.y + bounding_box.height) < horizontal_midpoint;
        if bounding_box.x < vertical_midpoint && bounding_box.x + bounding_box.width < vertical_midpoint {
            if top_quadrant {
                return Some(Quadrant::TopLeft);
            } else if bottom_quadrant {
                return Some(Quadrant::BotLeft);
            }
        } else if bounding_box.x > vertical_midpoint {
            if top_quadrant {
                return Some(Quadrant::TopRight);
            } else if bottom_quadrant {
                return Some(Quadrant::BotRight);
            }
        }
        None
    }

    /// `intersect(float x, float y, float width, float height, Intc out)`
    pub fn intersect_each(&self, x: f32, y: f32, width: f32, height: f32, out: &mut dyn FnMut(i32)) {
        if !self.leaf {
            for child in self.children() {
                if child.bounds.overlaps_xywh(x, y, width, height) {
                    child.intersect_each(x, y, width, height, out);
                }
            }
        }
        for i in 0..self.objects.size {
            let item = self.objects.items[i as usize];
            if self.hitbox_of(item).overlaps_xywh(x, y, width, height) {
                out(item);
            }
        }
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
        (0..self.objects.size).any(|i| self.hitbox_of(self.objects.items[i as usize]).overlaps_xywh(x, y, width, height))
    }

    /// `intersect(Rect rect, Intc out)`
    pub fn intersect_rect_each(&self, rect: &Rect, out: &mut dyn FnMut(i32)) {
        self.intersect_each(rect.x, rect.y, rect.width, rect.height, out);
    }

    /// `intersect(Rect toCheck, IntSeq out)`
    pub fn intersect_rect(&self, to_check: &Rect, out: &mut IntSeq) {
        self.intersect(to_check.x, to_check.y, to_check.width, to_check.height, out);
    }

    /// `intersect(float x, float y, float width, float height, IntSeq out)`
    pub fn intersect(&self, x: f32, y: f32, width: f32, height: f32, out: &mut IntSeq) {
        self.intersect_each(x, y, width, height, &mut |t| out.add(t));
    }

    /// Adds all quadtree objects to the specified IntSeq.
    pub fn get_objects(&self, out: &mut IntSeq) {
        out.add_all(&self.objects);
        if !self.leaf {
            for child in self.children() {
                child.get_objects(out);
            }
        }
    }
}
