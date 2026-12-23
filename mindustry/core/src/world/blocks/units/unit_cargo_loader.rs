// port of: Mindustry-160.8/core/src/mindustry/world/blocks/units/UnitCargoLoader.java

#[allow(unused_imports)]
use arc_core::graphics::g2d::draw::Draw;
#[allow(unused_imports)]
use arc_core::graphics::g2d::lines::Lines;
#[allow(unused_imports)]
use arc_core::util::time::Time;
#[allow(unused_imports)]
use crate::graphics::layer::Layer;
#[allow(unused_imports)]
use crate::graphics::drawf::Drawf;
#[allow(unused_imports)]
use crate::graphics::pal::Pal;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::mathf::Mathf;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::content::fx::Fx;
use crate::ctype::content::{leak, ContentT, ContentVt};
use crate::entities::units_class::Units;
use crate::game::team::Team;
use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::{Buildingc, Unitc};
use crate::type_::item::Item;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt};
use crate::world::blocks::unit_tether_block::UnitTetherBlock;
use crate::world::tile::Tile;

/// `UnitCargoLoader`
pub struct UnitCargoLoader {
    pub block: Block,
    pub unit_build_time: Cell<f32>,
    pub poly_stroke: Cell<f32>,
    pub poly_radius: Cell<f32>,
    pub poly_sides: Cell<i32>,
    pub poly_rotate_speed: Cell<f32>,
    pub poly_color: Cell<Color>,
    pub unit_type: Cell<Option<&'static dyn crate::type_::unit_type::UnitTypeT>>,
}

impl std::ops::Deref for UnitCargoLoader {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(UnitCargoLoader, block, UnitCargoLoader::VT, unlockable);
crate::impl_block!(UnitCargoLoader, UnitCargoLoader::BVT);

impl UnitCargoLoader {
    /// `unitTetherBlockSpawned(Tile tile, int id)` (`@Remote(called = Loc.server)`)
    #[mindustry_attrs::remote(called = server, packet = "UnitTetherBlockSpawnedCallPacket")]
    pub fn unit_tether_block_spawned(tile: Option<Rc<crate::world::tile::Tile>>, id: i32) {
        let Some(build) = tile.and_then(|t| t.build()) else { return };
        if let Some(b) = build.as_unit_tether_block() {
            b.spawned(id);
        }
    }

    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.units.UnitCargoLoader", ..Block::VT };
    pub const BVT: BlockVt = BlockVt {
        set_bars: Self::set_bars_vt,

        draw_place: Self::draw_place_vt,

        build_type: Some(UnitTransportSourceBuild::create),
        outputs_items: |_| false,
        can_place_on: Self::can_place_on_loader,
        ..Block::BVT
    };

    /// The fields and the constructor body of `UnitCargoLoader(String name)`.
    pub fn new_part(name: &str) -> UnitCargoLoader {
        let this = UnitCargoLoader {
            block: Block::new_part(name),
            unit_build_time: Cell::new(60.0 * 8.0),
            poly_stroke: Cell::new(1.8),
            poly_radius: Cell::new(8.0),
            poly_sides: Cell::new(6),
            poly_rotate_speed: Cell::new(1.0),
            poly_color: Cell::new(crate::graphics::pal::Pal::accent),
            unit_type: Cell::new(crate::content::unit_types::UnitTypes::manifold_opt()),
        };
        this.solid.set(true);
        this.update.set(true);
        this.has_items.set(true);
        this.item_capacity.set(200);
        *this.ambient_sound.borrow_mut() = crate::gen_::Sounds::loopUnitBuilding();
        this
    }

    /// `UnitCargoLoader(String name)`
    pub fn new(name: &str) -> &'static UnitCargoLoader {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }

    /// `canPlaceOn(Tile tile, Team team, int rotation)`
    pub fn can_place_on_loader(this: &dyn BlockT, _tile: &Rc<Tile>, team: &'static Team, _rotation: i32) -> bool {
        let me = (this as &dyn ContentT).find_class::<UnitCargoLoader>().expect("UnitCargoLoader");
        Units::can_create(team, me.unit_type.get().expect("unitType"))
    }
}

/// `UnitCargoLoader.UnitTransportSourceBuild`
pub struct UnitTransportSourceBuild {
    pub building: Building,
    /// the outer block (`UnitCargoLoader.this`)
    pub outer: &'static UnitCargoLoader,
    // needs to be "unboxed" after reading, since units are read after buildings.
    pub read_unit_id: Cell<i32>,
    pub build_progress: Cell<f32>,
    pub total_progress: Cell<f32>,
    pub warmup: Cell<f32>,
    pub readyness: Cell<f32>,
    pub unit: RefCell<Option<Rc<dyn Unitc>>>,
}

impl std::ops::Deref for UnitTransportSourceBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(UnitTransportSourceBuild, building, UnitTransportSourceBuild::VT);

impl UnitTransportSourceBuild {
    pub const VT: BuildingVt = BuildingVt {
        draw: Self::draw,
        as_unit_tether_block: |this| Some(Self::of(this)),
        update_tile: Self::update_tile,
        accept_item: |this, _, _| this.items().as_ref().unwrap().total() < this.block().item_capacity.get(),
        should_consume: |this| Self::of(this).unit.borrow().is_none(),
        total_progress: |this| Self::of(this).total_progress.get(),
        progress: |this| Self::of(this).build_progress.get(),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "UnitTransportSourceBuild".to_string(),
        ..Building::VT
    };

    /// `draw()`
    pub fn draw(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;
        Draw::rect_region(&this.block().region.borrow(), this.x(), this.y());
        if me.unit.borrow().is_none() {
            let build = this.rc_buildingc().expect("ClassCastException: not a Building");
            Draw::draw(Layer::blockOver, std::rc::Rc::new(move || {
                let me = Self::of(&*build);
                let icon = me.outer.unit_type.get().expect("NullPointerException: unitType").full_icon.borrow().clone().expect("NullPointerException: fullIcon");
                // TODO make sure it looks proper
                Drawf::construct_building(&*build, &icon, 0.0, me.build_progress.get(), me.warmup.get(), me.total_progress.get());
            }));
        } else {
            Draw::z(Layer::bullet - 0.01);
            Draw::color_c(&o.poly_color.get());
            Lines::stroke(o.poly_stroke.get() * me.readyness.get());
            Lines::poly_rot(this.x(), this.y(), o.poly_sides.get(), o.poly_radius.get(), Time::get().time * o.poly_rotate_speed.get());
            Draw::reset();
            Draw::z(Layer::block);
        }
    }

    /// The fields of a new `UnitTransportSourceBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> UnitTransportSourceBuild {
        let c: &'static dyn ContentT = outer;
        UnitTransportSourceBuild {
            building: Building::new_part(),
            outer: c.find_class::<UnitCargoLoader>().expect("ClassCastException: not a UnitCargoLoader"),
            read_unit_id: Cell::new(-1),
            build_progress: Cell::new(0.0),
            total_progress: Cell::new(0.0),
            warmup: Cell::new(0.0),
            readyness: Cell::new(0.0),
            unit: RefCell::new(None),
        }
    }

    /// `new UnitTransportSourceBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(UnitTransportSourceBuild)build`
    pub fn of(this: &dyn Buildingc) -> &UnitTransportSourceBuild {
        this.find_class::<UnitTransportSourceBuild>().expect("ClassCastException: not a UnitTransportSourceBuild")
    }

    /// `updateTile()`
    pub fn update_tile(this: &dyn Buildingc) {
        let me = Self::of(this);
        let o = me.outer;

        // unit was lost/destroyed
        let lost = me.unit.borrow().as_ref().is_some_and(|u| u.dead() || !u.is_added());
        if lost {
            *me.unit.borrow_mut() = None;
        }

        if me.read_unit_id.get() != -1 {
            let found = crate::gen_::Groups::unit().get_by_id(me.read_unit_id.get()).map(|u| u as Rc<dyn Unitc>);
            *me.unit.borrow_mut() = found.clone();
            if found.is_some() || !Vars::net().client() {
                me.read_unit_id.set(-1);
            }
        }

        me.warmup.set(Mathf::approach_delta(me.warmup.get(), this.efficiency(), 1.0 / 60.0));
        me.readyness.set(Mathf::approach_delta(me.readyness.get(), if me.unit.borrow().is_some() { 1.0 } else { 0.0 }, 1.0 / 60.0));

        let unit_type = o.unit_type.get().expect("unitType");
        if me.unit.borrow().is_none() && Units::can_create(this.team(), unit_type) {
            me.build_progress.set(me.build_progress.get() + this.edelta() / o.unit_build_time.get());
            me.total_progress.set(me.total_progress.get() + this.edelta());

            if me.build_progress.get() >= 1.0 && !Vars::net().client() {
                let unit = unit_type.create(this.team());
                if let Some(bt) = unit.as_building_tetherc() {
                    bt.set_building(this.rc_buildingc());
                }
                crate::gen_::Posc::set(&*unit, this.x(), this.y());
                unit.set_rotation(90.0);
                unit.add();
                let id = unit.id();
                *me.unit.borrow_mut() = Some(unit);
                crate::world::blocks::units::unit_cargo_loader::UnitCargoLoader::unit_tether_block_spawned(Some(this.tile()), id);
            }
        }
    }

    /// `spawned(int id)`
    pub fn spawned_at(&self, this: &dyn Buildingc, id: i32) {
        Fx::spawn().at(this.x(), this.y());
        self.build_progress.set(0.0);
        if Vars::net().client() {
            self.read_unit_id.set(id);
        }
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.i(Self::of(this).unit.borrow().as_ref().map_or(-1, |u| u.id()));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        Self::of(this).read_unit_id.set(read.i());
    }
}

impl UnitTetherBlock for UnitTransportSourceBuild {
    /// `spawned(int id)`
    fn spawned(&self, id: i32) {
        let me = crate::gen_::Entityc::rc_buildingc(self).expect("building");
        self.spawned_at(&*me, id);
    }
}

#[allow(dead_code)]
fn _unused(_: &Item) {}

#[allow(unused_variables)]
impl UnitCargoLoader {
    fn draw_place_vt(this: &dyn BlockT, x: i32, y: i32, rotation: i32, valid: bool) {
        (Block::BVT.draw_place)(this, x, y, rotation, valid);
        let this_ = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitCargoLoader>().expect("ClassCastException: not a UnitCargoLoader");
        if !crate::entities::units_class::Units::can_create(crate::vars::Vars::player().team(), this_.unit_type.get().expect("NullPointerException: unitType")) {
            this_.draw_place_text(&arc_core::core::Core::bundle().get("bar.cargounitcap"), x, y, valid);
        }
    }

}

#[allow(unused_variables)]
impl UnitCargoLoader {
    fn set_bars_vt(this: &dyn crate::world::block::BlockT) {
        (Block::BVT.set_bars)(this);
        let a = (this as &dyn crate::ctype::content::ContentT).find_class::<UnitCargoLoader>().expect("ClassCastException: not a UnitCargoLoader");
        let ut = a.unit_type.get();
        a.add_bar("units", crate::world::block::unit_cap_bar(std::rc::Rc::new(move |_| ut)));
    }

}
