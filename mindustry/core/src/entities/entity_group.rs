// port of: Mindustry-160.8/core/src/mindustry/entities/EntityGroup.java


//! Port notes: a group holds `Rc<T>` for an entity trait object `T` (`dyn Unitc`...). Its methods take `&self`
//! (interior mutability): an entity's `update()` removes itself (or others) from the groups while they iterate, and
//! the iteration index is fixed by `remove`/`removeIndex` like the Java field `index`. No borrow is held while an
//! entity method runs.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::math::geom::quad_tree::{HitboxFn, QuadTree};
use arc_core::math::geom::rect::Rect;
use arc_core::struct_::int_map::IntMap;
use arc_core::struct_::int_set::IntSet;
use arc_core::struct_::seq::Seq;
use arc_core::util::time::Time;

use crate::gen_::Entityc;
use arc_core::rt::global::Global;

/// `EntityIndexer`: called with an entity and its new index in the group.
pub type EntityIndexer<T> = Rc<dyn Fn(&Rc<T>, i32)>;

static LAST_ID: Global<i32> = Global::lazy(|| 0);

/// `EntityGroup<T extends Entityc>`
pub struct EntityGroup<T: ?Sized + Entityc + 'static> {
    array: RefCell<Seq<Rc<T>>>,
    intersect_array: RefCell<Seq<Rc<T>>>,
    viewport: Cell<Rect>,
    indexer: Option<EntityIndexer<T>>,
    map: Option<RefCell<IntMap<Rc<T>>>>,
    tree: RefCell<Option<QuadTree<Rc<T>>>>,
    hitbox: Option<HitboxFn<Rc<T>>>,
    clearing: Cell<bool>,

    index: Cell<i32>,

    fixed_counter: Cell<f64>,
    time_counter: Cell<f64>,
    last_time_access: Cell<i64>,
    time_runs: RefCell<Seq<arc_core::util::time::DelayRun>>,
}

/// Identity of an entity (the data pointer, without the vtable).
fn same<T: ?Sized>(a: &Rc<T>, b: &Rc<T>) -> bool {
    std::ptr::addr_eq(Rc::as_ptr(a), Rc::as_ptr(b))
}

/// The next id (for the comparison with the original game, see `ui_tour`).
pub(crate) fn last_id() -> i32 {
    *LAST_ID.get()
}

/// The ids start again at 0 (for the comparison with the original game, see `ui_tour`).
pub(crate) fn reset_last_id() {
    *LAST_ID.get() = 0;
}

impl EntityGroup<dyn Entityc> {
    /// `nextId()`
    pub fn next_id() -> i32 {
        let last = LAST_ID.get();
        if *last >= i32::MAX - 2 {
            *last = 0;
        }
        let id = *last;
        *last += 1;
        id
    }

    /// Makes sure the next ID counter is higher than this number, so future entities cannot possibly use this ID.
    /// `checkNextId(int id)`
    pub fn check_next_id(id: i32) {
        let last = LAST_ID.get();
        *last = (*last).max(id.wrapping_add(1));
    }
}

impl<T: ?Sized + Entityc + 'static> EntityGroup<T> {
    /// `EntityGroup(Class<T> type, boolean spatial, boolean mapping, EntityIndexer indexer)`. A spatial group needs the
    /// hitbox function of its quad tree (`Hitboxc.hitbox`).
    pub fn new(hitbox: Option<HitboxFn<Rc<T>>>, mapping: bool, indexer: Option<EntityIndexer<T>>) -> Self {
        EntityGroup {
            array: RefCell::new(Seq::with_ordered(false)),
            intersect_array: RefCell::new(Seq::new()),
            viewport: Cell::new(Rect::default()),
            indexer,
            map: if mapping { Some(RefCell::new(IntMap::new())) } else { None },
            tree: RefCell::new(hitbox.as_ref().map(|h| QuadTree::with_hitbox(Rect::new(0.0, 0.0, 0.0, 0.0), h.clone()))),
            hitbox,
            clearing: Cell::new(false),
            index: Cell::new(0),
            fixed_counter: Cell::new(0.0),
            time_counter: Cell::new(0.0),
            last_time_access: Cell::new(-1),
            time_runs: RefCell::new(Seq::new()),
        }
    }

    fn at(&self, i: i32) -> Option<Rc<T>> {
        let a = self.array.borrow();
        if i >= 0 && i < a.size() { Some(a.items[i as usize].clone()) } else { None }
    }

    /// @return entities with colliding IDs, or an empty array.
    /// `checkIDCollisions()`
    pub fn check_id_collisions(&self) -> Seq<Rc<T>> {
        let mut out = Seq::new();
        let mut ints = IntSet::new();
        self.each(|u| {
            if !ints.add(u.id()) {
                out.add(u.clone());
            }
        });
        out
    }

    /// `sort(Comparator<? super T> comp)`
    pub fn sort(&self, comp: impl Fn(&Rc<T>, &Rc<T>) -> i32) {
        self.array.borrow_mut().sort_by(comp);
    }

    /// `update()`
    pub fn update(&self) {
        self.index.set(0);
        while let Some(item) = self.at(self.index.get()) {
            item.update();
            self.index.set(self.index.get() + 1);
        }
    }

    /// `update(Boolf<T> filter)`
    pub fn update_filter(&self, mut filter: impl FnMut(&Rc<T>) -> bool) {
        self.index.set(0);
        while let Some(item) = self.at(self.index.get()) {
            if filter(&item) {
                item.update();
            }
            self.index.set(self.index.get() + 1);
        }
    }

    /// Calls {@link #fixedUpdate(int, int)} with a maximum of 10 updates per frame.
    /// `fixedUpdate(int targetFps)`
    pub fn fixed_update(&self, target_fps: i32) {
        self.fixed_update_max(target_fps, 10);
    }

    /// Updates this entity group at a fixed rate and delta time, regardless of framerate.
    /// If updates per frame exceed {@param maxUpdatesPerFrame}, they will be skipped - visually, the game will look like
    /// it is slowing down. For example, a value of 60 targetUps and 10 maxUpdatesPerFrame will mean that the game only
    /// starts slowing down below (60 / 10) = 6 FPS.
    /// `fixedUpdate(int targetUps, int maxUpdatesPerFrame)`
    pub fn fixed_update_max(&self, target_ups: i32, max_updates_per_frame: i32) {
        // if fixedUpdate isn't called, e.g. when the game is paused or map is reloaded, the time counter needs to 'sync'
        // with the actual proper time
        if self.last_time_access.get() != Core::graphics().get_frame_id() {
            self.time_counter.set(Time::get_internal_time());
        }

        let target_delta = 1.0 / target_ups as f64;
        let time_delta = target_delta as f32 * 60.0;
        let prev_delta = Time::get().delta;
        let prev_time = Time::get_internal_time();
        let old_runs = Time::take_runs();

        // since some logic (incorrectly!) relies on Time.time, it has to be passed like this across several variables.
        Time::get().delta = time_delta;
        Time::set_internal_time(self.time_counter.get());
        Time::set_runs(std::mem::take(&mut *self.time_runs.borrow_mut()));
        let mut updates = 0;

        self.fixed_counter.set(self.fixed_counter.get() + Core::graphics().get_delta_time() as f64);

        while self.fixed_counter.get() >= target_delta && {
            let ok = updates < max_updates_per_frame;
            updates += 1;
            ok
        } {
            // this executes any pending tasks (manually reassigned), and increments internal time, which is local to
            // this group
            Time::update();
            self.update();
            self.fixed_counter.set(self.fixed_counter.get() - target_delta);
        }

        self.time_counter.set(Time::get_internal_time());

        Time::get().delta = prev_delta;
        Time::set_internal_time(prev_time);
        *self.time_runs.borrow_mut() = Time::take_runs();
        Time::set_runs(old_runs);

        self.last_time_access.set(Core::graphics().get_frame_id());
    }

    /// `copy()`
    pub fn copy(&self) -> Seq<Rc<T>> {
        let mut out = Seq::new();
        self.copy_into(&mut out);
        out
    }

    /// `copy(Seq<T> arr)`
    pub fn copy_into<'a>(&self, arr: &'a mut Seq<Rc<T>>) -> &'a mut Seq<Rc<T>> {
        for e in self.array.borrow().items.iter() {
            arr.add(e.clone());
        }
        arr
    }

    /// `each(Cons<T> cons)`
    pub fn each(&self, mut cons: impl FnMut(&Rc<T>)) {
        self.index.set(0);
        while let Some(item) = self.at(self.index.get()) {
            cons(&item);
            self.index.set(self.index.get() + 1);
        }
    }

    /// `each(Boolf<T> filter, Cons<T> cons)`
    pub fn each_filter(&self, mut filter: impl FnMut(&Rc<T>) -> bool, mut cons: impl FnMut(&Rc<T>)) {
        self.index.set(0);
        while let Some(item) = self.at(self.index.get()) {
            if filter(&item) {
                cons(&item);
            }
            self.index.set(self.index.get() + 1);
        }
    }

    /// `draw(Cons<T> cons)`: the entities are `Drawc`.
    pub fn draw(&self, mut cons: impl FnMut(&Rc<T>)) {
        let mut viewport = self.viewport.get();
        Core::camera().bounds(&mut viewport);
        self.viewport.set(viewport);

        self.index.set(0);
        while let Some(item) = self.at(self.index.get()) {
            let draw = item.as_drawc().expect("ClassCastException: not a Drawc");
            let clip = draw.clip_size();
            if viewport.overlaps_xywh(draw.x() - clip / 2.0, draw.y() - clip / 2.0, clip, clip) {
                cons(&item);
            }
            self.index.set(self.index.get() + 1);
        }
    }

    /// `useTree()`
    pub fn use_tree(&self) -> bool {
        self.tree.borrow().is_some()
    }

    /// `mappingEnabled()`
    pub fn mapping_enabled(&self) -> bool {
        self.map.is_some()
    }

    /// `getByID(int id)`
    pub fn get_by_id(&self, id: i32) -> Option<Rc<T>> {
        match &self.map {
            None => panic!("RuntimeException: Mapping is not enabled for group {id}!"),
            Some(m) => m.borrow().get(id).cloned(),
        }
    }

    /// `removeByID(int id)`
    pub fn remove_by_id(&self, id: i32) {
        let t = match &self.map {
            None => panic!("RuntimeException: Mapping is not enabled for group {id}!"),
            Some(m) => m.borrow().get(id).cloned(),
        };
        // remove if present in map already
        if let Some(t) = t {
            t.remove();
        }
    }

    /// `intersect(float x, float y, float width, float height, Cons<? super T> out)`
    pub fn intersect_each(&self, x: f32, y: f32, width: f32, height: f32, out: &mut dyn FnMut(&Rc<T>)) {
        // don't waste time for empty groups
        if self.is_empty() {
            return;
        }
        // the tree is copied out of the cell: the consumer may add or remove entities
        let found = self.collect(x, y, width, height);
        for e in found.items.iter() {
            out(e);
        }
    }

    /// `intersect(float x, float y, float width, float height, Boolf<? super T> out)`
    pub fn intersect_until(&self, x: f32, y: f32, width: f32, height: f32, out: &mut dyn FnMut(&Rc<T>) -> bool) -> bool {
        // don't waste time for empty groups
        if self.is_empty() {
            return false;
        }
        let found = self.collect(x, y, width, height);
        for e in found.items.iter() {
            if out(e) {
                return true;
            }
        }
        false
    }

    fn collect(&self, x: f32, y: f32, width: f32, height: f32) -> Seq<Rc<T>> {
        let mut found = Seq::new();
        self.tree.borrow().as_ref().expect("NullPointerException: tree").intersect(x, y, width, height, &mut found);
        found
    }

    /// `intersect(float x, float y, float width, float height)`: the shared result array.
    pub fn intersect(&self, x: f32, y: f32, width: f32, height: f32) -> std::cell::RefMut<'_, Seq<Rc<T>>> {
        let mut arr = self.intersect_array.borrow_mut();
        arr.clear();
        // don't waste time for empty groups
        if self.is_empty() {
            return arr;
        }
        self.tree.borrow().as_ref().expect("NullPointerException: tree").intersect_rect(&Rect::new(x, y, width, height), &mut arr);
        arr
    }

    /// `tree()`
    pub fn tree(&self) -> std::cell::RefMut<'_, QuadTree<Rc<T>>> {
        std::cell::RefMut::map(self.tree.borrow_mut(), |t| match t {
            Some(t) => t,
            None => panic!("RuntimeException: This group does not support quadtrees! Enable quadtrees when creating it."),
        })
    }

    /// `rawSeq()`
    pub fn raw_seq(&self) -> std::cell::RefMut<'_, Seq<Rc<T>>> {
        self.array.borrow_mut()
    }

    /// Resizes the internal quadtree, if it is enabled.
    /// `resize(float x, float y, float w, float h)`
    pub fn resize(&self, x: f32, y: f32, w: f32, h: f32) {
        if let Some(hitbox) = &self.hitbox {
            *self.tree.borrow_mut() = Some(QuadTree::with_hitbox(Rect::new(x, y, w, h), hitbox.clone()));
        }
    }

    /// `isEmpty()`
    pub fn is_empty(&self) -> bool {
        self.array.borrow().size() == 0
    }

    /// `index(int i)`
    pub fn index(&self, i: i32) -> Rc<T> {
        self.array.borrow().get(i).clone()
    }

    /// `size()`
    pub fn size(&self) -> i32 {
        self.array.borrow().size()
    }

    /// `contains(Boolf<T> pred)`
    pub fn contains(&self, mut pred: impl FnMut(&Rc<T>) -> bool) -> bool {
        self.array.borrow().items.iter().any(&mut pred)
    }

    /// `count(Boolf<T> pred)`
    pub fn count(&self, mut pred: impl FnMut(&Rc<T>) -> bool) -> i32 {
        self.array.borrow().items.iter().filter(|e| pred(e)).count() as i32
    }

    /// `add(T type)`
    pub fn add(&self, type_: Rc<T>) {
        if let Some(m) = &self.map {
            m.borrow_mut().put(type_.id(), type_.clone());
        }
        self.array.borrow_mut().add(type_);
    }

    /// `addIndex(T type)`
    pub fn add_index(&self, type_: Rc<T>) -> i32 {
        let index = self.size();
        self.add(type_);
        index
    }

    /// `remove(T type)`
    pub fn remove(&self, type_: &Rc<T>) {
        if self.clearing.get() {
            return;
        }
        let idx = self.array.borrow().items.iter().position(|e| same(e, type_)).map_or(-1, |i| i as i32);
        if idx != -1 {
            let swapped = {
                let mut a = self.array.borrow_mut();
                a.remove(idx);
                // fix incorrect HEAD index since it was swapped
                if a.size() > 0 && idx != a.size() { Some(a.items[idx as usize].clone()) } else { None }
            };
            if let (Some(swapped), Some(indexer)) = (swapped, &self.indexer) {
                indexer(&swapped, idx);
            }

            if let Some(m) = &self.map {
                m.borrow_mut().remove(type_.id());
            }

            // fix iteration index when removing
            if self.index.get() >= idx {
                self.index.set(self.index.get() - 1);
            }
        }
    }

    /// `removeIndex(T type, int position)`
    pub fn remove_index(&self, type_: &Rc<T>, position: i32) {
        if self.clearing.get() {
            return;
        }
        if position != -1 && position < self.size() {
            // rarely the entity index is wrong; fallback to slow implementation
            if !same(&self.array.borrow().items[position as usize], type_) {
                self.remove(type_);
                return;
            }

            // swap head with current
            let head = {
                let a = self.array.borrow();
                if a.size() > 1 { Some(a.items[a.items.len() - 1].clone()) } else { None }
            };
            if let Some(head) = head {
                if let Some(indexer) = &self.indexer {
                    indexer(&head, position);
                }
                self.array.borrow_mut().items[position as usize] = head;
            }

            self.array.borrow_mut().items.pop();

            if let Some(m) = &self.map {
                m.borrow_mut().remove(type_.id());
            }

            // fix iteration index when removing
            if self.index.get() >= position {
                self.index.set(self.index.get() - 1);
            }
        }
    }

    /// `clear()`
    pub fn clear(&self) {
        self.clearing.set(true);

        let mut i = 0;
        while let Some(e) = self.at(i) {
            e.remove();
            i += 1;
        }
        self.array.borrow_mut().clear();
        if let Some(m) = &self.map {
            m.borrow_mut().clear();
        }
        self.time_runs.borrow_mut().clear();

        self.clearing.set(false);
    }

    /// `find(Boolf<T> pred)`
    pub fn find(&self, mut pred: impl FnMut(&Rc<T>) -> bool) -> Option<Rc<T>> {
        self.array.borrow().items.iter().find(|e| pred(e)).cloned()
    }

    /// `first()`
    pub fn first(&self) -> Option<Rc<T>> {
        self.array.borrow().first_opt().cloned()
    }

    /// `iterator()`: a snapshot of the entities.
    pub fn iter(&self) -> std::vec::IntoIter<Rc<T>> {
        self.array.borrow().items.clone().into_iter()
    }
}
