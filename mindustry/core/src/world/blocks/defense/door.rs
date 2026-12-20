// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/Door.java

#[allow(unused_imports)]
use arc_core::math::mathf::Mathf;
use arc_core::graphics::g2d::draw::Draw;
use std::rc::Rc;
use crate::ctype::content::ContentT;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::world::block::BlockT;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use crate::logic::l_access::LAccess;
use crate::world::blocks::defense::wall::WallBuild;
use std::collections::VecDeque;
use crate::entities::units_class::Units;
use crate::io::type_io::JObj;
use crate::vars::Vars;
use crate::world::block::ConfigKind;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::wall::Wall;

/// `Door`
#[mindustry_attrs::loads]
pub struct Door {
    pub wall: Wall,
    pub timer_toggle: Cell<i32>,
    pub openfx: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub closefx: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub door_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    pub chain_effect: Cell<bool>,
    #[load("@-open")]
    pub open_region: RefCell<TextureRegion>,
}

impl std::ops::Deref for Door {
    type Target = Wall;

    fn deref(&self) -> &Wall {
        &self.wall
    }
}

crate::impl_content!(Door, wall, Door::VT, unlockable);
crate::impl_block!(Door, Door::BVT);

impl Door {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.defense.Door", ..Wall::VT };
    pub const BVT: BlockVt = BlockVt {
        get_plan_region: Self::get_plan_region_vt,
 build_type: Some(DoorBuild::create), ..Wall::BVT };

    /// The fields and the constructor body of `Door(String name)`.
    pub fn new_part(name: &str) -> Door {
        let this = Door {
            wall: Wall::new_part(name),
            timer_toggle: Cell::new(0),
            openfx: Cell::new(crate::content::fx::Fx::dooropen().this()),
            closefx: Cell::new(crate::content::fx::Fx::doorclose().this()),
            door_sound: RefCell::new(crate::gen_::Sounds::door()),
            chain_effect: Cell::new(false),
            open_region: RefCell::new(Default::default()),
        };
        this.timer_toggle.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.solid.set(false);
        this.solidifes.set(true);
        this.consumes_tap.set(true);
        this.config(ConfigKind::Bool, |base, value| {
            if let JObj::Bool(open) = value {
                Door::toggle(base, *open);
            }
        });
        this
    }

    /// `Door(String name)`
    pub fn new(name: &str) -> &'static Door {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

impl Door {
    /// the handler of `config(Boolean.class, ...)`
    pub fn toggle(base: &Rc<dyn Buildingc>, open: bool) {
        let door = (base.block() as &dyn ContentT).find_class::<Door>().expect("Door");
        if !Vars::world().is_generating() {
            door.door_sound.borrow().at_pos(&**base);
            DoorBuild::of(&**base).effect(&**base);
        }

        let chained = DoorBuild::of(&**base).chained.borrow().clone();
        let list: Vec<Rc<dyn Buildingc>> = if chained.borrow().is_empty() { vec![base.clone()] } else { chained.borrow().clone() };
        for entity in list {
            let tile = entity.tile();
            let e = DoorBuild::of(&*entity);
            if (Units::any_entities_tile(&tile) && !open) || e.open.get() == open {
                continue;
            }

            if door.chain_effect.get() {
                e.effect(&*entity);
            }
            e.open.set(open);
            if !Vars::world().is_generating() {
                Vars::pathfinder().update_tile(&tile);
            }
        }
    }
}

/// `Door.DoorBuild`
pub struct DoorBuild {
    pub wall_build: WallBuild,
    /// the outer block (`Door.this`)
    pub outer: &'static Door,
    pub open: Cell<bool>,
    pub chained: RefCell<Rc<RefCell<Vec<Rc<dyn Buildingc>>>>>,
}

impl std::ops::Deref for DoorBuild {
    type Target = WallBuild;

    fn deref(&self) -> &WallBuild {
        &self.wall_build
    }
}

crate::gen_::building::impl_building!(DoorBuild, wall_build, DoorBuild::VT);

impl DoorBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if this.interactable(Vars::player().team()) { arc_core::graphics_class::SystemCursor::hand } else { arc_core::graphics_class::SystemCursor::arrow },
        draw: Self::draw,
        on_proximity_added: Self::on_proximity_added,
        on_proximity_removed: Self::on_proximity_removed,
        sense: Self::sense,
        control: Self::control,
        check_solid: |this| !Self::of(this).open.get(),
        tapped: Self::tapped,
        config: |this| Some(JObj::Bool(Self::of(this).open.get())),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "DoorBuild".to_string(),
        ..WallBuild::VT
    };

    /// `control(LAccess type, double p1, double p2, double p3, double p4)`
    pub fn control(this: &dyn Buildingc, type_: crate::logic::l_access::LAccess, p1: f64, _p2: f64, _p3: f64, _p4: f64) {
        if type_ == crate::logic::l_access::LAccess::enabled {
            let me = Self::of(this);
            let should_open = !Mathf::zero(p1 as f32);

            if Vars::net().client() || me.open.get() == should_open || (Units::any_entities_tile(&this.tile()) && !should_open) || !me.origin(this).timer_index(me.outer.timer_toggle.get(), 80.0) {
                return;
            }

            this.configure_any(Some(JObj::Bool(should_open)));
        }
    }

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if me.open.get() {
            Draw::rect_region(&o.open_region.borrow(), this.x(), this.y());
        } else {
            Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        }
    }

    /// The fields of a new `DoorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> DoorBuild {
        let c: &'static dyn ContentT = outer;
        DoorBuild {
            wall_build: WallBuild::new_part(outer),
            outer: c.find_class::<Door>().expect("ClassCastException: not a Door"),
            open: Cell::new(false),
            chained: RefCell::new(Rc::new(RefCell::new(Vec::new()))),
        }
    }

    /// `new DoorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(DoorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &DoorBuild {
        this.find_class::<DoorBuild>().expect("ClassCastException: not a DoorBuild")
    }

    /// `origin()`
    pub fn origin(&self, this: &dyn Buildingc) -> Rc<dyn Buildingc> {
        let c = self.chained.borrow();
        let c = c.borrow();
        match c.first() {
            Some(f) => f.clone(),
            None => this.rc_buildingc().expect("building"),
        }
    }

    /// `effect()`
    pub fn effect(&self, this: &dyn Buildingc) {
        let o = self.outer;
        (if self.open.get() { o.closefx.get() } else { o.openfx.get() }).at_pos_rot(this, o.size.get() as f32);
    }

    /// `onProximityAdded()`
    pub fn on_proximity_added(this: &dyn Buildingc) {
        (WallBuild::VT.on_proximity_added)(this);
        Self::of(this).update_chained(this);
    }

    /// `onProximityRemoved()`
    pub fn on_proximity_removed(this: &dyn Buildingc) {
        (WallBuild::VT.on_proximity_removed)(this);
        let prox: Vec<Rc<dyn Buildingc>> = this.proximity().iter().cloned().collect();
        for b in prox {
            if let Some(d) = b.find_class::<DoorBuild>() {
                d.update_chained(&*b);
            }
        }
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::enabled {
            return if Self::of(this).open.get() { 1.0 } else { 0.0 };
        }
        (WallBuild::VT.sense)(this, sensor)
    }

    /// `updateChained()`
    pub fn update_chained(&self, this: &dyn Buildingc) {
        let chained: Rc<RefCell<Vec<Rc<dyn Buildingc>>>> = Rc::new(RefCell::new(Vec::new()));
        *self.chained.borrow_mut() = chained.clone();
        let mut queue: VecDeque<Rc<dyn Buildingc>> = VecDeque::new();
        queue.push_back(this.rc_buildingc().expect("building"));

        while let Some(next) = queue.pop_back() {
            chained.borrow_mut().push(next.clone());

            let prox: Vec<Rc<dyn Buildingc>> = next.proximity().iter().cloned().collect();
            for b in prox {
                if let Some(d) = b.find_class::<DoorBuild>() {
                    if !Rc::ptr_eq(&*d.chained.borrow(), &chained) {
                        *d.chained.borrow_mut() = chained.clone();
                        queue.push_front(b.clone());
                    }
                }
            }
        }
    }

    /// `tapped()`
    pub fn tapped(this: &dyn Buildingc) {
        let me = Self::of(this);
        let origin = me.origin(this);
        if (Units::any_entities_tile(&this.tile()) && me.open.get()) || !origin.timer_index(me.outer.timer_toggle.get(), 60.0) {
            return;
        }
        this.configure(Some(JObj::Bool(!me.open.get())));
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (WallBuild::VT.write)(this, write);
        write.bool(Self::of(this).open.get());
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (WallBuild::VT.read_revision)(this, read, revision);
        Self::of(this).open.set(read.bool());
    }
}

#[allow(unused_variables)]
impl Door {

    fn get_plan_region_vt(this: &dyn BlockT, plan: &std::rc::Rc<crate::entities::units::build_plan::BuildPlan>, list: &dyn arc_core::util::eachable::Eachable<std::rc::Rc<crate::entities::units::build_plan::BuildPlan>>) -> arc_core::graphics::g2d::texture_region::TextureRegion {
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<Door>().expect("ClassCastException: not a Door");
        if matches!(&*plan.config.borrow(), Some(crate::io::type_io::JObj::Bool(true))) { this_.open_region.borrow().clone() } else { this.block().region.borrow().clone() }
    }

}
