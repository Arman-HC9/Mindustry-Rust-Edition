// port of: Mindustry-160.8/core/src/mindustry/world/blocks/defense/AutoDoor.java

#[allow(unused_imports)]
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
use arc_core::math::geom::rect::Rect;
use arc_core::math::mathf::Mathf;
use arc_core::struct_::seq::Seq;
use crate::gen_::Unitc;
use crate::vars::Vars;
use std::cell::{Cell, RefCell};

use arc_core::graphics::g2d::texture_region::TextureRegion;

use crate::ctype::content::{leak, ContentVt};
use crate::world::block::{Block, BlockVt};
use crate::world::blocks::defense::wall::Wall;

/// `AutoDoor`
#[mindustry_attrs::loads]
pub struct AutoDoor {
    pub wall: Wall,
    pub timer_toggle: Cell<i32>,
    pub check_interval: Cell<f32>,
    pub openfx: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub closefx: Cell<&'static dyn crate::entities::effect_class::EffectT>,
    pub door_sound: RefCell<std::sync::Arc<arc_core::audio::sound::Sound>>,
    #[load("@-open")]
    pub open_region: RefCell<TextureRegion>,
    pub trigger_margin: Cell<f32>,
}

impl std::ops::Deref for AutoDoor {
    type Target = Wall;

    fn deref(&self) -> &Wall {
        &self.wall
    }
}

crate::impl_content!(AutoDoor, wall, AutoDoor::VT, unlockable);
crate::impl_block!(AutoDoor, AutoDoor::BVT);

impl AutoDoor {
    /// `autoDoorToggle(Tile tile, boolean open)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "AutoDoorToggleCallPacket")]
    pub fn auto_door_toggle(tile: Option<Rc<crate::world::tile::Tile>>, open: bool) {
        let Some(build) = tile.and_then(|t| t.build()) else { return };
        let Some(me) = build.find_class::<AutoDoorBuild>() else { return };
        me.set_open(&*build, open);
    }

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.defense.AutoDoor", ..Wall::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(AutoDoorBuild::create_door), ..Wall::BVT };

    /// The fields and the constructor body of `AutoDoor(String name)`.
    pub fn new_part(name: &str) -> AutoDoor {
        let this = AutoDoor {
            wall: Wall::new_part(name),
            timer_toggle: Cell::new(0),
            check_interval: Cell::new(20.0),
            openfx: Cell::new(crate::content::fx::Fx::dooropen().this()),
            closefx: Cell::new(crate::content::fx::Fx::doorclose().this()),
            door_sound: RefCell::new(crate::gen_::Sounds::door()),
            open_region: RefCell::new(Default::default()),
            trigger_margin: Cell::new(12.0),
        };
        this.timer_toggle.set(this.timers.get());
        this.timers.set(this.timers.get() + 1);
        this.solid.set(false);
        this.solidifes.set(true);
        this.update.set(true);
        this.team_passable.set(true);
        this.no_update_disabled.set(true);
        this.draw_disabled.set(true);
        this
    }

    /// `AutoDoor(String name)`
    pub fn new(name: &str) -> &'static AutoDoor {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `AutoDoor.AutoDoorBuild`
pub struct AutoDoorBuild {
    pub wall_build: WallBuild,
    /// the outer block (`AutoDoor.this`)
    pub outer: &'static AutoDoor,
    pub open: Cell<bool>,
}

impl std::ops::Deref for AutoDoorBuild {
    type Target = WallBuild;

    fn deref(&self) -> &WallBuild {
        &self.wall_build
    }
}

crate::gen_::building::impl_building!(AutoDoorBuild, wall_build, AutoDoorBuild::VT);

impl AutoDoorBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        update_tile: Self::update_tile,
        sense: Self::sense,
        check_solid: |this| !Self::of(this).open.get(),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "AutoDoorBuild".to_string(),
        ..WallBuild::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        if me.open.get() {
            Draw::rect_region(&me.outer.open_region.borrow(), this.x(), this.y());
        } else {
            Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        }
    }

    /// The fields of a new `AutoDoorBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> AutoDoorBuild {
        let c: &'static dyn ContentT = outer;
        AutoDoorBuild {
            wall_build: WallBuild::new_part(outer),
            outer: c.find_class::<AutoDoor>().expect("ClassCastException: not a AutoDoor"),
            open: Cell::new(false),
        }
    }

    /// `new AutoDoorBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(AutoDoorBuild)build`
    pub fn of(this: &dyn Buildingc) -> &AutoDoorBuild {
        this.find_class::<AutoDoorBuild>().expect("ClassCastException: not a AutoDoorBuild")
    }

    /// `new AutoDoorBuild()`: the constructor resets the toggle timer to a random offset
    pub fn create_door(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        let b = Self::create(outer);
        let me = Self::of(&*b);
        b.timer().reset(me.outer.timer_toggle.get(), Mathf::random_f(me.outer.check_interval.get()));
        b
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        if this.timer_index(o.timer_toggle.get(), o.check_interval.get()) && !Vars::net().client() {
            let mut units: Seq<Rc<dyn Unitc>> = Seq::new();
            let mut rect = Rect::default();
            let ts = Vars::tilesize as f32;
            rect.set_size_xy(o.size.get() as f32 * ts + o.trigger_margin.get() * 2.0).set_center(this.x(), this.y());
            this.team().data().tree().intersect_rect(&rect, &mut units);

            let mut should_open = false;
            units.each(|u| {
                if u.is_grounded() && !u.type_().allow_leg_step.get() {
                    should_open = true;
                }
            });

            if me.open.get() != should_open {
                crate::gen_::call::Call::auto_door_toggle(Some(this.tile()), should_open);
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

    /// `setOpen(boolean open)`
    pub fn set_open(&self, this: &dyn Buildingc, open: bool) {
        self.open.set(open);
        Vars::pathfinder().update_tile(&this.tile());

        if this.was_visible() {
            let o = self.outer;
            (if !open { o.closefx.get() } else { o.openfx.get() }).at_pos_rot(this, o.size.get() as f32);
            o.door_sound.borrow().at_pos(this);
        }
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
