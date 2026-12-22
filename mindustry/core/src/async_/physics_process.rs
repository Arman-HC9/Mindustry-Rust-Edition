// port of: Mindustry-160.8/core/src/mindustry/async/PhysicsProcess.java

//! Port notes: the per-layer world updates run on the main thread, right after the bodies are flushed (`begin`); their result is
//! applied at the next `begin`, as with the executor of Java.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::math::geom::quad_tree::{QuadTree, QuadTreeObject};
use arc_core::math::geom::rect::Rect;
use arc_core::math::geom::vec2::Vec2;
use arc_core::math::geom::vector::Vector;
use arc_core::math::mathf::Mathf;
use arc_core::math::rand::Rand;
use arc_core::struct_::seq::Seq;
use arc_core::util::time::Time;

use crate::async_::async_process::AsyncProcess;
use crate::core::perf_counter::PerfCounter;
use crate::gen_::Unitc;
use crate::vars::Vars;

const MOBILE_ITERATIONS: i32 = 1;
const DESKTOP_ITERATIONS: i32 = 1;

/// `PhysicsWorld.PhysicsBody`
pub struct PhysicsBody {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub mass: f32,
    pub collided: bool,
    pub local: bool,
}

impl Default for PhysicsBody {
    fn default() -> Self {
        PhysicsBody { x: 0.0, y: 0.0, radius: 0.0, mass: 0.0, collided: false, local: true }
    }
}

/// A shared body (the quad tree stores handles).
#[derive(Clone)]
pub struct BodyRef(pub Rc<RefCell<PhysicsBody>>);

impl QuadTreeObject for BodyRef {
    fn hitbox(&self, out: &mut Rect) {
        let b = self.0.borrow();
        out.set_centered_wh(b.x, b.y, b.radius * 2.0, b.radius * 2.0);
    }
}

/// `PhysicsProcess.PhysicRef`
pub struct PhysicRef {
    pub entity: Rc<dyn Unitc>,
    pub body: BodyRef,
    /// position before simulation start
    pub start_x: f32,
    pub start_y: f32,
    pub last_layer: i32,
}

impl PhysicRef {
    /// `PhysicRef(Unit entity, PhysicsBody body)`
    pub fn new(entity: Rc<dyn Unitc>, body: BodyRef) -> PhysicRef {
        let last_layer = entity.collision_layer();
        let (start_x, start_y) = (entity.x(), entity.y());
        PhysicRef { entity, body, start_x, start_y, last_layer }
    }
}

/// `PhysicsProcess.PhysicsWorld`: world for simulating a single collision layer's physics.
pub struct PhysicsWorld {
    tree: RefCell<QuadTree<BodyRef>>,
    bodies: RefCell<Vec<BodyRef>>,
    seq: RefCell<Seq<BodyRef>>,
    vec: RefCell<Vec2>,
    rand: RefCell<Rand>,
}

/// how much to soften movement by
const SCL: f32 = 1.25;

impl PhysicsWorld {
    /// `PhysicsWorld(Rect bounds)`
    pub fn new(bounds: &Rect) -> PhysicsWorld {
        PhysicsWorld {
            tree: RefCell::new(QuadTree::new(*bounds)),
            bodies: RefCell::new(Vec::new()),
            seq: RefCell::new(Seq::new()),
            vec: RefCell::new(Vec2::default()),
            rand: RefCell::new(Rand::new()),
        }
    }

    /// `add(PhysicsBody body)`
    pub fn add(&self, body: &BodyRef) {
        self.bodies.borrow_mut().push(body.clone());
    }

    /// `remove(PhysicsBody body)`
    pub fn remove(&self, body: &BodyRef) {
        let mut bodies = self.bodies.borrow_mut();
        if let Some(i) = bodies.iter().position(|b| Rc::ptr_eq(&b.0, &body.0)) {
            // (`bodies` is an unordered `Seq`: the last body takes the free place)
            bodies.swap_remove(i);
        }
    }

    /// `update()`
    pub fn update(&self) {
        let bodies: Vec<BodyRef> = self.bodies.borrow().clone();
        let body_size = bodies.len();

        let iterations = if Vars::net().client() || arc_core::util::os::OS::get().is_mobile { MOBILE_ITERATIONS } else { DESKTOP_ITERATIONS };

        for _iter in 0..iterations {
            {
                let mut list = Seq::new();
                for b in &bodies {
                    list.add(b.clone());
                }
                self.tree.borrow_mut().fill(&list);
            }

            for b in &bodies {
                b.0.borrow_mut().collided = false;
            }

            for body_ref in bodies.iter().take(body_size) {
                // for clients, the only body that collides is the local one; all other physics simulations are handled by the server.
                if !body_ref.0.borrow().local {
                    continue;
                }

                let mut seq = self.seq.borrow_mut();
                seq.clear();
                {
                    let b = body_ref.0.borrow();
                    self.tree.borrow().intersect(b.x - b.radius, b.y - b.radius, b.radius * 2.0, b.radius * 2.0, &mut seq);
                }

                for other_ref in seq.iter() {
                    if Rc::ptr_eq(&other_ref.0, &body_ref.0) {
                        continue;
                    }
                    let mut body = body_ref.0.borrow_mut();
                    let mut other = other_ref.0.borrow_mut();
                    if other.collided {
                        continue;
                    }

                    let rs = body.radius + other.radius;
                    let dx = body.x - other.x;
                    let dy = body.y - other.y;
                    let dst2 = dx * dx + dy * dy;

                    // skip the sqrt entirely for non-colliding pairs
                    if dst2 < rs * rs {
                        let dst = Mathf::sqrt(dst2);
                        let mut vec = self.vec.borrow_mut();
                        vec.set_xy(dx, dy);

                        if vec.is_zero() {
                            // exact stacked bodies will move in random directions away from each other
                            let angle = self.rand.borrow_mut().random(360.0);
                            vec.trns(angle, rs - dst);
                        } else {
                            vec.set_length(rs - dst);
                        }

                        let ms = body.mass + other.mass;
                        let m1 = other.mass / ms;
                        let m2 = body.mass / ms;

                        // first body is always local due to guard check above
                        body.x += vec.x * m1 / SCL;
                        body.y += vec.y * m1 / SCL;

                        if other.local {
                            other.x -= vec.x * m2 / SCL;
                            other.y -= vec.y * m2 / SCL;
                        }
                    }
                }

                body_ref.0.borrow_mut().collided = true;
            }
        }
    }
}

/// `PhysicsProcess`
pub struct PhysicsProcess {
    /// one independent world per layer; layers never interact
    physics: RefCell<Option<Vec<PhysicsWorld>>>,
    refs: RefCell<Vec<PhysicRef>>,
    pending_adds: RefCell<Vec<(BodyRef, i32)>>,
    has_updated: Cell<bool>,
    /// `maxPhysicsTime`: the longest world update of the last step (nanoseconds)
    max_physics_time: Cell<i64>,
}

impl Default for PhysicsProcess {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsProcess {
    pub const layers: i32 = 4;
    pub const layerGround: i32 = 0;
    pub const layerLegs: i32 = 1;
    pub const layerFlying: i32 = 2;
    pub const layerUnderwater: i32 = 3;

    /// `PhysicsProcess()`
    pub fn new() -> PhysicsProcess {
        PhysicsProcess { physics: RefCell::new(None), refs: RefCell::new(Vec::new()), pending_adds: RefCell::new(Vec::new()), has_updated: Cell::new(false), max_physics_time: Cell::new(0) }
    }

    /// `add(Unit unit)`
    pub fn add(&self, unit: &Rc<dyn Unitc>) {
        if !unit.type_().physics.get() || unit.has_physics_ref() {
            return;
        }
        if self.physics.borrow().is_none() {
            self.init();
        }

        unit.set_has_physics_ref(true);

        let body = PhysicsBody { x: unit.x(), y: unit.y(), mass: unit.mass(), radius: unit.hit_size() * Vars::unitCollisionRadiusScale, ..Default::default() };

        let body = BodyRef(Rc::new(RefCell::new(body)));
        let reference = PhysicRef::new(unit.clone(), body.clone());
        let layer = reference.last_layer;
        self.refs.borrow_mut().push(reference);

        // defer adds until physics update is done
        self.pending_adds.borrow_mut().push((body, layer));
    }
}

impl PhysicsProcess {
    /// The bodies of each layer, in order (for the comparison with the original game, see `ui_tour`).
    pub(crate) fn describe(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, w) in self.physics.borrow().iter().flatten().enumerate() {
            for b in w.bodies.borrow().iter() {
                let b = b.0.borrow();
                out.push(format!("layer {i} {:.5},{:.5} radius={:.5} mass={:.5} local={}", b.x, b.y, b.radius, b.mass, b.local));
            }
        }
        out
    }
}

impl AsyncProcess for PhysicsProcess {
    fn begin(&self) {
        if self.physics.borrow().is_none() {
            return;
        }
        let local = !Vars::net().client();

        // (the worlds were updated by the previous `end`: there is nothing to wait for)
        PerfCounter::unitPhysicsWait.begin();
        PerfCounter::unitPhysicsWait.end();
        PerfCounter::unitPhysicsAsync.add(self.max_physics_time.replace(0));

        // flush newly added entities
        {
            let physics = self.physics.borrow();
            let physics = physics.as_ref().unwrap();
            for (body, layer) in self.pending_adds.borrow().iter() {
                if *layer >= 0 {
                    physics[*layer as usize].add(body);
                }
            }
        }
        self.pending_adds.borrow_mut().clear();

        // move entities
        for r in self.refs.borrow().iter() {
            let b = r.body.0.borrow();
            // move by delta
            r.entity.move_xy(b.x - r.start_x, b.y - r.start_y);
        }

        let mut i = 0;
        loop {
            let mut refs = self.refs.borrow_mut();
            if i >= refs.len() {
                break;
            }
            let physics = self.physics.borrow();
            let physics = physics.as_ref().unwrap();
            // stale entity, remove it
            if !refs[i].entity.is_added() {
                refs[i].entity.set_has_physics_ref(false);
                // (`refs` is an unordered `Seq` too)
                let r = refs.swap_remove(i);

                if r.last_layer >= 0 {
                    physics[r.last_layer as usize].remove(&r.body);
                }
            } else {
                // check if layer changed
                let new_layer = refs[i].entity.collision_layer();
                if new_layer != refs[i].last_layer {
                    if refs[i].last_layer >= 0 {
                        physics[refs[i].last_layer as usize].remove(&refs[i].body);
                    }
                    refs[i].last_layer = new_layer;
                    if new_layer >= 0 {
                        physics[new_layer as usize].add(&refs[i].body);
                    }
                }

                let (x, y) = (refs[i].entity.x(), refs[i].entity.y());
                let is_local = refs[i].entity.is_local();
                refs[i].start_x = x;
                refs[i].start_y = y;
                let mut b = refs[i].body.0.borrow_mut();
                b.x = x;
                b.y = y;
                b.local = local || is_local;
                i += 1;
            }
        }

        // one task per world (run now: the results are read at the next `begin`)
        for world in self.physics.borrow().as_ref().unwrap().iter() {
            let begin = Time::nanos();
            world.update();
            self.max_physics_time.set(self.max_physics_time.get().max(Time::time_since_nanos(begin)));
        }
        self.has_updated.set(true);
    }

    fn should_process(&self) -> bool {
        false
    }

    fn reset(&self) {
        if self.physics.borrow().is_some() {
            self.refs.borrow_mut().clear();
            *self.physics.borrow_mut() = None;
        }
    }

    fn init(&self) {
        self.reset();

        let mut bounds = Rect::default();
        Vars::world().get_quad_bounds(&mut bounds);
        *self.physics.borrow_mut() = Some((0..Self::layers).map(|_| PhysicsWorld::new(&bounds)).collect());
    }
}
