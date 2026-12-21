// port of: Mindustry-160.8/core/src/mindustry/io/TypeIO.java

// PORT-INCOMPLETE: the payload, logic, rules/objectives, marker, trace, kick and spawn serializers wait for their classes.

//! Port notes: the Java `Object`s of `writeObject/readObject` (block configs, logic values sent over the network)
//! are [`JObj`]; `null` is `None`. Readers that mutate their argument in Java (`readItems(read, stack)`,
//! `readMounts(read, mounts)`...) take it by reference. `readPlansQueue` cannot keep the null plans of Java (a plan on a
//! missing tile) in a queue of plans: they are dropped, and a missing queue (`-1`) reads as empty. `readItems` with a
//! null item (`-1`, never written by the game) keeps the previous item (an `ItemStack` always has an item here).

use std::collections::VecDeque;
use std::rc::Rc;

use arc_core::math::geom::point2::Point2;
use arc_core::math::geom::vec2::Vec2;
use arc_core::rt::nio::ByteBuffer;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::ai::unit_command::UnitCommand;
use crate::ai::unit_stance::UnitStance;
use crate::entities::abilities::ability::AbilityT;
use crate::entities::abilities::empty_data_ability::EmptyDataAbility;
use crate::entities::comp::weapons_comp::MountRef;
use crate::entities::units::build_plan::BuildPlan;
use crate::entities::units::status_entry::StatusEntry;
use crate::type_::item::Item;
use crate::type_::item_stack::ItemStack;
use crate::type_::status_effect::StatusEffect;
use crate::type_::unit_type::{UnitType, UnitTypeT};
use crate::world::block::BlockT;
use crate::world::tile::Tile;
use arc_core::graphics::color::Color;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::ctype::content::{ContentExt, ContentT};
use crate::ctype::content_type::ContentType;
use crate::game::team::Team;
use crate::gen_::Buildingc;
use crate::logic::l_access::LAccess;
use crate::vars::Vars;

/// A Java object written by `writeObject` and read by `readObject`.
#[derive(Clone)]
pub enum JObj {
    Int(i32),
    Long(i64),
    Float(f32),
    Str(String),
    Content(&'static dyn ContentT),
    IntSeq(Vec<i32>),
    Point2(Point2),
    Point2Array(Vec<Point2>),
    Bool(bool),
    Double(f64),
    Building(Rc<dyn Buildingc>),
    /// `BuildingBox`: a building position (read with boxing)
    BuildingBox(i32),
    LAccess(LAccess),
    Bytes(Vec<u8>),
    Bools(Vec<bool>),
    /// `UnitBox`: a unit id (units are written by id)
    UnitBox(i32),
    Vec2Array(Vec<Vec2>),
    Vec2(Vec2),
    Team(&'static Team),
    Ints(Vec<i32>),
    Objects(Vec<Option<JObj>>),
    UnitCommand(&'static UnitCommand),
    /// a unit read without boxing
    Unit(Rc<dyn crate::gen_::Unitc>),
    TechNode(&'static crate::content::tech_tree::TechNode),
    /// bullets and `Seq`s are written as null
    WrittenAsNull,
}

impl JObj {
    /// This object as the data of an effect (`Effect.at(x, y, rotation, color, data)`).
    pub fn effect_data(&self) -> Option<arc_core::rt::java::AnyObj> {
        use crate::entities::effect_class::{content_data, entity_data};
        Some(match self {
            JObj::Int(i) => Rc::new(*i),
            JObj::Long(l) => Rc::new(*l),
            JObj::Float(f) => Rc::new(*f),
            JObj::Double(d) => Rc::new(*d),
            JObj::Bool(b) => Rc::new(*b),
            JObj::Str(s) => Rc::new(s.clone()),
            JObj::Content(c) => content_data(*c),
            JObj::Point2(p) => Rc::new(*p),
            JObj::Vec2(v) => Rc::new(*v),
            JObj::Vec2Array(v) => Rc::new(v.clone()),
            JObj::Team(t) => Rc::new(*t),
            JObj::Building(b) => Rc::new(b.clone()),
            JObj::BuildingBox(pos) => Rc::new(Vars::world().build_pos(*pos)?),
            JObj::Unit(u) => Rc::new(u.clone()),
            JObj::UnitBox(id) => entity_data(crate::gen_::Groups::unit().get_by_id(*id)?.rc_entityc()?),
            JObj::IntSeq(_) | JObj::Point2Array(_) | JObj::LAccess(_) | JObj::Bytes(_) | JObj::Bools(_) | JObj::Ints(_) | JObj::Objects(_) | JObj::UnitCommand(_) | JObj::TechNode(_) | JObj::WrittenAsNull => return None,
        })
    }

    /// The key of `Block.configurations` for this value (the Java class of the object; nulls are `Void`).
    pub fn config_kind(&self) -> crate::world::block::ConfigKind {
        use crate::world::block::ConfigKind as K;
        match self {
            JObj::Int(_) => K::Int,
            JObj::Long(_) => K::Long,
            JObj::Float(_) => K::Float,
            JObj::Str(_) => K::Str,
            JObj::Content(c) => {
                if c.find_class::<crate::type_::item::Item>().is_some() {
                    K::Item
                } else if c.find_class::<crate::type_::liquid::Liquid>().is_some() {
                    K::Liquid
                } else if c.find_class::<crate::world::block::Block>().is_some() {
                    K::Block
                } else if c.find_class::<crate::type_::unit_type::UnitType>().is_some() {
                    K::UnitType
                } else {
                    K::Other
                }
            }
            JObj::IntSeq(_) | JObj::Ints(_) => K::Ints,
            JObj::Point2(_) => K::Point2,
            JObj::Point2Array(_) => K::Point2Array,
            JObj::Bool(_) => K::Bool,
            JObj::Double(_) => K::Double,
            JObj::Bytes(_) => K::Bytes,
            JObj::Vec2(_) => K::Vec2,
            JObj::Team(_) => K::Team,
            JObj::LAccess(_) => K::LAccess,
            JObj::UnitCommand(_) => K::UnitCommand,
            _ => K::Other,
        }
    }

    /// `String.valueOf(object)`. Arrays print as `Type[]` (the Java identity hash of an array is not reproducible).
    pub fn java_to_string(&self) -> String {
        use arc_core::rt::java::{double_to_string, float_to_string};
        match self {
            JObj::Int(i) | JObj::BuildingBox(i) | JObj::UnitBox(i) => i.to_string(),
            JObj::Long(l) => l.to_string(),
            JObj::Float(f) => float_to_string(*f),
            JObj::Double(d) => double_to_string(*d),
            JObj::Str(s) => s.clone(),
            JObj::Content(c) => c.to_string(),
            JObj::IntSeq(a) => format!("[{}]", a.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")),
            JObj::Point2(p) => p.to_string(),
            JObj::Bool(b) => b.to_string(),
            JObj::Building(b) => format!("Building#{}", b.id()),
            JObj::LAccess(l) => l.to_string(),
            JObj::Vec2(v) => format!("({},{})", float_to_string(v.x), float_to_string(v.y)),
            JObj::Team(t) => t.to_string(),
            JObj::UnitCommand(c) => (*c as &dyn crate::ctype::content::ContentT).to_string(),
            JObj::Point2Array(_) => "Point2[]".into(),
            JObj::Bytes(_) => "byte[]".into(),
            JObj::Bools(_) => "boolean[]".into(),
            JObj::Vec2Array(_) => "Vec2[]".into(),
            JObj::Ints(_) => "int[]".into(),
            JObj::Objects(_) => "Object[]".into(),
            JObj::Unit(u) => format!("Unit#{}", u.id()),
            JObj::TechNode(n) => format!("TechNode({})", n.content as &dyn ContentT),
            JObj::WrittenAsNull => "null".into(),
        }
    }
}

/// `ContentMapper`: `Content get(ContentType type, int id)`
pub type ContentMapper<'a> = &'a dyn Fn(ContentType, i32) -> Option<&'static dyn ContentT>;

#[allow(non_upper_case_globals)]
impl TypeIO {
    pub const nullType: i8 = 0;
    pub const integerType: i8 = 1;
    pub const longType: i8 = 2;
    pub const floatType: i8 = 3;
    pub const stringType: i8 = 4;
    pub const contentType: i8 = 5;
    pub const intSeqType: i8 = 6;
    pub const point2Type: i8 = 7;
    pub const point2ArrayType: i8 = 8;
    pub const techNodeType: i8 = 9;
    pub const booleanType: i8 = 10;
    pub const doubleType: i8 = 11;
    pub const buildingType: i8 = 12;
    pub const lAccessType: i8 = 13;
    pub const byteArrayType: i8 = 14;
    pub const legacyType: i8 = 15;
    pub const booleanArrayType: i8 = 16;
    pub const unitType: i8 = 17;
    pub const vec2ArrayType: i8 = 18;
    pub const vec2Type: i8 = 19;
    pub const teamType: i8 = 20;
    pub const intArrayType: i8 = 21;
    pub const objectArrayType: i8 = 22;
    pub const unitCommandType: i8 = 23;

    const MAX_SYNCED_PLANS: i32 = 20;
    const MAX_ARRAY_SIZE: i32 = 1000;
    const MAX_BYTE_ARRAY_SIZE: i32 = 40_000;
}

fn check_size(len: usize, max: i32) {
    if len as i64 > max as i64 {
        panic!("ArcRuntimeException: Array size too large: {len}");
    }
}

/// `TypeIO`: serialization of game types for the network and save files.
pub struct TypeIO;

impl TypeIO {
    /// Write an object, prepending its `ObjectType`.
    /// `writeObject(Writes write, Object object)`
    pub fn write_object(write: &mut Writes, object: Option<&JObj>) {
        let Some(object) = object else {
            write.b(Self::nullType as i32);
            return;
        };
        match object {
            JObj::Int(i) => {
                write.b(Self::integerType as i32);
                write.i(*i);
            }
            JObj::Long(l) => {
                write.b(Self::longType as i32);
                write.l(*l);
            }
            JObj::Float(f) => {
                write.b(Self::floatType as i32);
                write.f(*f);
            }
            JObj::Str(s) => {
                write.b(Self::stringType as i32);
                Self::write_string(write, Some(s));
            }
            JObj::Content(map) => {
                write.b(Self::contentType as i32);
                write.b(map.get_content_type().ordinal() as i8 as i32);
                write.s(map.id.get() as i32);
            }
            JObj::IntSeq(arr) => {
                check_size(arr.len(), Self::MAX_ARRAY_SIZE);
                write.b(Self::intSeqType as i32);
                write.s(arr.len() as i16 as i32);
                for &i in arr {
                    write.i(i);
                }
            }
            JObj::Point2(p) => {
                write.b(Self::point2Type as i32);
                write.i(p.x);
                write.i(p.y);
            }
            JObj::Point2Array(p) => {
                // 255 is the limit here, because it's a byte for some reason
                check_size(p.len(), 255);
                write.b(Self::point2ArrayType as i32);
                write.b(p.len() as i32);
                for point2 in p {
                    write.i(point2.packed());
                }
            }
            JObj::Bool(b) => {
                write.b(Self::booleanType as i32);
                write.bool(*b);
            }
            JObj::Double(d) => Self::write_object_double(write, *d),
            JObj::Building(b) => {
                write.b(Self::buildingType as i32);
                write.i(b.pos());
            }
            JObj::BuildingBox(pos) => {
                write.b(Self::buildingType as i32);
                write.i(*pos);
            }
            JObj::LAccess(l) => {
                write.b(Self::lAccessType as i32);
                write.s(l.ordinal());
            }
            JObj::Bytes(b) => {
                check_size(b.len(), Self::MAX_BYTE_ARRAY_SIZE);
                write.b(Self::byteArrayType as i32);
                write.i(b.len() as i32);
                write.b_all(b);
            }
            JObj::Bools(b) => {
                check_size(b.len(), Self::MAX_ARRAY_SIZE);
                write.b(Self::booleanArrayType as i32);
                write.i(b.len() as i32);
                for &bool in b {
                    write.bool(bool);
                }
            }
            JObj::UnitBox(id) => {
                write.b(Self::unitType as i32);
                write.i(*id);
            }
            JObj::Vec2Array(vecs) => {
                check_size(vecs.len(), Self::MAX_ARRAY_SIZE);
                write.b(Self::vec2ArrayType as i32);
                write.s(vecs.len() as i32);
                for v in vecs {
                    write.f(v.x);
                    write.f(v.y);
                }
            }
            JObj::Vec2(v) => {
                write.b(Self::vec2Type as i32);
                write.f(v.x);
                write.f(v.y);
            }
            JObj::Team(t) => {
                write.b(Self::teamType as i32);
                write.b(t.id);
            }
            JObj::Ints(i) => {
                check_size(i.len(), Self::MAX_ARRAY_SIZE);
                write.b(Self::intArrayType as i32);
                Self::write_ints(write, i);
            }
            JObj::Objects(objs) => {
                check_size(objs.len(), Self::MAX_ARRAY_SIZE);
                write.b(Self::objectArrayType as i32);
                write.i(objs.len() as i32);
                for obj in objs {
                    Self::write_object(write, obj.as_ref());
                }
            }
            // a UnitCommand is a Content: the `instanceof Content` branch comes first in Java
            JObj::UnitCommand(command) => {
                write.b(Self::contentType as i32);
                write.b(ContentType::unitCommand.ordinal() as i8 as i32);
                write.s(command.id.get() as i32);
            }
            JObj::Unit(u) => {
                write.b(Self::unitType as i32);
                write.i(u.id());
            }
            JObj::TechNode(n) => {
                let content: &dyn ContentT = n.content;
                write.b(Self::techNodeType as i32);
                write.b(content.get_content_type().ordinal() as i8 as i32);
                write.s(content.content().id.get() as i32);
            }
            // write bullets as null
            JObj::WrittenAsNull => write.b(0),
        }
    }

    /// Overload of `writeObject(Writes, Object)` which prevents boxing.
    /// `writeObject(Writes write, double object)`
    pub fn write_object_double(write: &mut Writes, object: f64) {
        write.b(Self::doubleType as i32);
        write.d(object);
    }

    /// `readObject(Reads read)`
    pub fn read_object(read: &mut Reads) -> Option<JObj> {
        Self::read_object_boxed(read, false)
    }

    /// Reads an object, but optionally boxes buildings.
    /// `readObjectBoxed(Reads read, boolean box)`
    pub fn read_object_boxed(read: &mut Reads, box_: bool) -> Option<JObj> {
        Self::read_object_mapper(read, box_, None)
    }

    /// `readObject(Reads read, boolean box, @Nullable ContentMapper mapper)`
    pub fn read_object_mapper(read: &mut Reads, box_: bool, mapper: Option<ContentMapper>) -> Option<JObj> {
        Self::read_object_safe_flag(read, box_, mapper, false)
    }

    /// `readObjectSafe(Reads read)`
    pub fn read_object_safe(read: &mut Reads) -> Option<JObj> {
        Self::read_object_safe_flag(read, false, None, true)
    }

    /// `readObject(Reads read, boolean box, @Nullable ContentMapper mapper, boolean safe)`
    pub fn read_object_safe_flag(read: &mut Reads, box_: bool, mapper: Option<ContentMapper>, safe: bool) -> Option<JObj> {
        Self::read_object_arrays(read, box_, mapper, safe, true)
    }

    /// `readObject(Reads read, boolean box, @Nullable ContentMapper mapper, boolean safe, boolean allowArrays)`
    pub fn read_object_arrays(read: &mut Reads, box_: bool, mapper: Option<ContentMapper>, safe: bool, allow_arrays: bool) -> Option<JObj> {
        let type_ = read.b();
        Self::read_object_typed(read, box_, mapper, safe, allow_arrays, type_)
    }

    /// `readObject(Reads read, boolean box, @Nullable ContentMapper mapper, boolean safe, boolean allowArrays, byte type)`
    pub fn read_object_typed(read: &mut Reads, box_: bool, mapper: Option<ContentMapper>, safe: bool, allow_arrays: bool, type_: i8) -> Option<JObj> {
        // use a much lower array size limit for build plans
        let max_array_size = if safe { Self::MAX_ARRAY_SIZE } else { 200 };
        let no_arrays = || {
            if !allow_arrays {
                panic!("RuntimeException: Nested arrays are not allowed");
            }
        };
        let check = |len: i32| {
            if len > max_array_size {
                panic!("RuntimeException: Invalid array size: {len}");
            }
        };
        let content_type = |b: i8| -> ContentType {
            *ContentType::all.get(b as usize).unwrap_or_else(|| panic!("ArrayIndexOutOfBoundsException: Index {b} out of bounds"))
        };

        Some(match type_ {
            Self::nullType => return None,
            Self::integerType => JObj::Int(read.i()),
            Self::longType => JObj::Long(read.l()),
            Self::floatType => JObj::Float(read.f()),
            Self::stringType => {
                let exists = read.b();
                if exists != 0 {
                    // in a safe context, strings can only be 1200 chars
                    JObj::Str(read.str_max(if safe { 1200 } else { 0 }))
                } else {
                    return None;
                }
            }
            Self::contentType => {
                let t = content_type(read.b());
                let id = read.s() as i32;
                let c = match mapper {
                    None => Vars::content().get_by_id(t, id),
                    Some(m) => m(t, id),
                };
                JObj::Content(c?)
            }
            Self::intSeqType => {
                no_arrays();
                let len = read.s() as i32;
                check(len);
                // `new IntSeq(len)`: a negative capacity throws
                if len < 0 {
                    panic!("NegativeArraySizeException: {len}");
                }
                JObj::IntSeq((0..len).map(|_| read.i()).collect())
            }
            Self::point2Type => {
                let x = read.i();
                let y = read.i();
                JObj::Point2(Point2::new(x, y))
            }
            Self::point2ArrayType => {
                no_arrays();
                let len = read.ub();
                JObj::Point2Array((0..len).map(|_| Point2::unpack(read.i())).collect())
            }
            Self::techNodeType => {
                let type_ = read.b() as usize;
                let id = read.s() as i32;
                let content = Vars::content().get_by_id(ContentType::all[type_], id);
                let node = content.and_then(|c| c.as_unlockable()).and_then(|u| u.unlockable_part().tech_node.get());
                JObj::TechNode(node?)
            }
            Self::booleanType => JObj::Bool(read.bool()),
            Self::doubleType => JObj::Double(read.d()),
            Self::buildingType => {
                let pos = read.i();
                if !box_ { JObj::Building(Vars::world().build_pos(pos)?) } else { JObj::BuildingBox(pos) }
            }
            Self::lAccessType => {
                let i = read.s();
                JObj::LAccess(*LAccess::all.get(i as usize).unwrap_or_else(|| panic!("ArrayIndexOutOfBoundsException: Index {i} out of bounds")))
            }
            Self::byteArrayType => {
                no_arrays();
                let len = read.i();
                if len > Self::MAX_BYTE_ARRAY_SIZE {
                    panic!("RuntimeException: Invalid array size: {len}");
                }
                if len < 0 {
                    panic!("NegativeArraySizeException: {len}");
                }
                JObj::Bytes(read.b_len(len))
            }
            // unit command
            Self::legacyType => {
                read.b();
                return None;
            }
            Self::booleanArrayType => {
                no_arrays();
                let len = read.i();
                check(len);
                if len < 0 {
                    panic!("NegativeArraySizeException: {len}");
                }
                JObj::Bools((0..len).map(|_| read.bool()).collect())
            }
            Self::unitType => {
                let id = read.i();
                if !box_ { JObj::Unit(crate::gen_::Groups::unit().get_by_id(id)?) } else { JObj::UnitBox(id) }
            }
            Self::vec2ArrayType => {
                no_arrays();
                let len = read.s() as i32;
                check(len);
                if len < 0 {
                    panic!("NegativeArraySizeException: {len}");
                }
                JObj::Vec2Array(
                    (0..len)
                        .map(|_| {
                            let x = read.f();
                            let y = read.f();
                            Vec2::new(x, y)
                        })
                        .collect(),
                )
            }
            Self::vec2Type => {
                let x = read.f();
                let y = read.f();
                JObj::Vec2(Vec2::new(x, y))
            }
            Self::teamType => JObj::Team(Team::all()[read.ub() as usize].unwrap_or_else(|| panic!("NullPointerException: team"))),
            Self::intArrayType => JObj::Ints(Self::read_ints(read)),
            Self::objectArrayType => {
                no_arrays();
                let len = read.i();
                check(len);
                if len < 0 {
                    panic!("NegativeArraySizeException: {len}");
                }
                JObj::Objects((0..len).map(|_| Self::read_object_arrays(read, box_, mapper, safe, false)).collect())
            }
            Self::unitCommandType => {
                let id = read.us();
                JObj::UnitCommand(UnitCommand::of(Vars::content().get_by_id(ContentType::unitCommand, id)?))
            }
            _ => panic!("IllegalArgumentException: Unknown object type: {type_}"),
        })
    }

    /// `writeController(Writes write, UnitController control)`
    pub fn write_controller(write: &mut Writes, control: Option<&Rc<dyn crate::entities::units::unit_controller::UnitController>>) {
        // no real unit controller state is written, only the type
        if let Some(p) = control.and_then(|c| (**c).controller_any().downcast_ref::<crate::gen_::Player>()) {
            write.b(0);
            write.i(crate::gen_::Entityc::id(p));
        } else if let Some(logic) = control
            .and_then(|c| (**c).controller_any().downcast_ref::<crate::ai::types::logic_ai::LogicAI>())
            .filter(|l| l.controller.borrow().is_some())
        {
            write.b(3);
            let pos = logic.controller.borrow().as_ref().unwrap().pos();
            write.i(pos);
        } else if let Some(ai) = control.and_then(|c| (**c).controller_any().downcast_ref::<crate::ai::types::command_ai::CommandAI>()) {
            use crate::ai::types::command_ai::CommandPos;
            write.b(9);
            let at = ai.attack_target.borrow().clone();
            let tp = *ai.target_pos.borrow();
            write.bool(at.is_some());
            write.bool(tp.is_some());

            if let Some(tp) = tp {
                write.f(tp.x);
                write.f(tp.y);
            }
            if let Some(at) = at {
                if let Some(b) = at.as_buildingc() {
                    write.b(1);
                    write.i(b.pos());
                } else {
                    write.b(0);
                    write.i(at.as_unitc().map_or(0, |u| u.id()));
                }
            }
            write.b(ai.command.get().map_or(-1, |c| c.id.get() as i32));

            let q = ai.command_queue.borrow();
            write.b(q.len() as i32);
            for pos in q.iter() {
                match pos {
                    CommandPos::Build(b) => {
                        write.b(0);
                        write.i(b.pos());
                    }
                    CommandPos::Unit(u) => {
                        write.b(1);
                        write.i(u.id());
                    }
                    CommandPos::Vec(v) => {
                        write.b(2);
                        write.f(v.x);
                        write.f(v.y);
                    }
                }
            }

            let stances = Vars::content().unit_stances();
            let count = stances.iter().filter(|st| ai.has_stance_self(Some(st))).count() as i32;
            write.b(count);
            for stance in stances {
                if ai.has_stance_self(Some(stance)) {
                    Self::write_stance(write, Some(stance));
                }
            }
        } else if control.is_some_and(|c| (**c).controller_any().is::<crate::ai::types::assembler_ai::AssemblerAI>()) {
            write.b(5);
        } else {
            write.b(2);
        }
    }

    /// `readController(Reads read, UnitController prev)`
    pub fn read_controller(
        read: &mut Reads,
        prev: Option<Rc<dyn crate::entities::units::unit_controller::UnitController>>,
    ) -> Option<Rc<dyn crate::entities::units::unit_controller::UnitController>> {
        use crate::ai::types::assembler_ai::AssemblerAI;
        use crate::ai::types::command_ai::{CommandAI, CommandPos};
        use crate::ai::types::ground_ai::GroundAI;
        use crate::ai::types::logic_ai::LogicAI;
        let type_ = read.b();
        match type_ {
            // is player
            0 => {
                let id = read.i();
                // make sure player exists
                match crate::gen_::Groups::player().get_by_id(id) {
                    None => prev,
                    Some(player) => Some(player),
                }
            }
            // formation controller (ignored)
            1 => {
                read.i();
                prev
            }
            3 => {
                let pos = read.i();
                let build = Vars::world().build_pos(pos);
                if let Some(pai) = prev.as_ref().and_then(|c| (**c).controller_any().downcast_ref::<LogicAI>()) {
                    *pai.controller.borrow_mut() = build;
                    prev
                } else {
                    let out = LogicAI::new();
                    out.control_timer.set(LogicAI::logicControlTimeout);
                    *out.controller.borrow_mut() = build;
                    Some(out)
                }
            }
            // type 4 is old CommandAI, 6 adds command index, 7 adds queue, 8 adds a stance, 9 adds multiple stances
            4 | 6 | 7 | 8 | 9 => {
                let ai = prev
                    .as_ref()
                    .and_then(|c| (**c).controller_any().downcast_ref::<CommandAI>().map(|a| a.rc()))
                    .unwrap_or_else(CommandAI::new);

                let has_attack = read.bool();
                let has_pos = read.bool();
                if has_pos {
                    let x = read.f();
                    let y = read.f();
                    let mut tp = ai.target_pos.borrow_mut();
                    match &mut *tp {
                        Some(v) => {
                            v.set_xy(x, y);
                        }
                        None => *tp = Some(Vec2::new(x, y)),
                    }
                } else {
                    *ai.target_pos.borrow_mut() = None;
                }
                ai.setup_last_pos();
                ai.read_attack_target.set(-1);

                if has_attack {
                    let entity_type = read.b();
                    if entity_type == 1 {
                        let pos = read.i();
                        *ai.attack_target.borrow_mut() = Vars::world().build_pos(pos).map(|b| b as Rc<dyn crate::gen_::Teamc>);
                    } else {
                        let uid = read.i();
                        ai.read_attack_target.set(uid);
                        *ai.attack_target.borrow_mut() = crate::gen_::Groups::unit().get_by_id(uid).map(|u| u as Rc<dyn crate::gen_::Teamc>);
                    }
                } else {
                    *ai.attack_target.borrow_mut() = None;
                }

                if matches!(type_, 6..=9) {
                    let id = read.b() as i32;
                    let cmd = if id < 0 { None } else { Vars::content().unit_command(id) };
                    ai.command.set(Some(cmd.unwrap_or_else(UnitCommand::move_command)));
                }

                if matches!(type_, 7..=9) {
                    let mut q = ai.command_queue.borrow_mut();
                    q.clear();
                    let length = read.ub();
                    for _ in 0..length {
                        let command_type = read.b();
                        match command_type {
                            0 => {
                                if let Some(build) = Vars::world().build_pos(read.i()) {
                                    q.push(CommandPos::Build(build));
                                }
                            }
                            1 => {
                                if let Some(unit) = crate::gen_::Groups::unit().get_by_id(read.i()) {
                                    q.push(CommandPos::Unit(unit));
                                }
                            }
                            2 => {
                                q.push(CommandPos::Vec(Vec2::new(read.f(), read.f())));
                            }
                            _ => {}
                        }
                    }
                }

                if type_ == 8 {
                    ai.set_stance(Self::read_stance(read));
                } else if type_ == 9 {
                    let stances = read.ub();
                    for _ in 0..stances {
                        ai.set_stance(Self::read_stance(read));
                    }
                }

                Some(ai)
            }
            5 => {
                if prev.as_ref().is_some_and(|c| (**c).controller_any().is::<AssemblerAI>()) {
                    prev
                } else {
                    Some(AssemblerAI::new())
                }
            }
            _ => {
                if !prev.as_ref().is_some_and(|p| p.as_ai().is_some())
                    || prev.as_ref().is_some_and(|p| (**p).controller_any().is::<LogicAI>())
                {
                    Some(GroundAI::new())
                } else {
                    prev
                }
            }
        }
    }

    /// `writeAbilities(Writes write, Ability[] abilities)`
    pub fn write_abilities(write: &mut Writes, abilities: &[Rc<dyn AbilityT>]) {
        write.b(abilities.len() as i32);
        for a in abilities {
            write.f(a.data.get());
        }
    }

    /// `readAbilities(Reads read, Ability[] abilities)`
    pub fn read_abilities_mut(read: &mut Reads, abilities: Vec<Rc<dyn AbilityT>>) -> Vec<Rc<dyn AbilityT>> {
        let len = read.b() as i32;

        let abilities = if len != abilities.len() as i32 {
            if len < 0 {
                panic!("NegativeArraySizeException: {len}");
            }
            (0..len).map(|_| EmptyDataAbility::new().copy()).collect()
        } else {
            abilities
        };

        for i in 0..len {
            let data = read.f();
            if (abilities.len() as i32) > i {
                abilities[i as usize].data.set(data);
            }
        }
        abilities
    }

    /// `readAbilities(Reads read)`
    pub fn read_abilities(read: &mut Reads) -> Vec<Rc<dyn AbilityT>> {
        let n = read.b() as i32;
        read.skip(n);
        Vec::new()
    }

    /// `writeMounts(Writes writes, WeaponMount[] mounts)`
    pub fn write_mounts(writes: &mut Writes, mounts: &[MountRef]) {
        writes.b(mounts.len() as i32);
        for m in mounts {
            let m = m.borrow();
            writes.b((if m.shoot { 1 } else { 0 }) | (if m.rotate { 2 } else { 0 }));
            writes.f(m.aim_x);
            writes.f(m.aim_y);
        }
    }

    /// `readMounts(Reads read, WeaponMount[] mounts)`
    pub fn read_mounts_mut(read: &mut Reads, mounts: Vec<MountRef>) -> Vec<MountRef> {
        let len = read.b() as i32;
        for i in 0..len {
            let state = read.b() as i32;
            let ax = read.f();
            let ay = read.f();

            if i <= mounts.len() as i32 - 1 {
                let mut m = mounts[i as usize].borrow_mut();
                m.aim_x = ax;
                m.aim_y = ay;
                m.shoot = (state & 1) != 0;
                m.rotate = (state & 2) != 0;
            }
        }

        mounts
    }

    /// `readMounts(Reads read)`
    pub fn read_mounts(read: &mut Reads) -> Vec<MountRef> {
        let n = read.b() as i32;
        read.skip(n * (1 + 4 + 4));
        Vec::new()
    }

    /// `writeStatus(Writes write, StatusEntry entry)`
    pub fn write_status(write: &mut Writes, entry: &StatusEntry) {
        let effect = entry.effect.unwrap_or_else(|| panic!("NullPointerException: StatusEntry.effect"));
        write.s(effect.id.get() as i32);
        write.f(entry.time);

        // write dynamic fields
        if effect.dynamic.get() {
            // write a byte with bits set based on which field is actually used
            write.b((if entry.damage_multiplier != 1.0 { 1 << 0 } else { 0 })
                | (if entry.health_multiplier != 1.0 { 1 << 1 } else { 0 })
                | (if entry.speed_multiplier != 1.0 { 1 << 2 } else { 0 })
                | (if entry.reload_multiplier != 1.0 { 1 << 3 } else { 0 })
                | (if entry.build_speed_multiplier != 1.0 { 1 << 4 } else { 0 })
                | (if entry.drag_multiplier != 1.0 { 1 << 5 } else { 0 })
                | (if entry.armor_override >= 0.0 { 1 << 6 } else { 0 }));

            if entry.damage_multiplier != 1.0 {
                write.f(entry.damage_multiplier);
            }
            if entry.health_multiplier != 1.0 {
                write.f(entry.health_multiplier);
            }
            if entry.speed_multiplier != 1.0 {
                write.f(entry.speed_multiplier);
            }
            if entry.reload_multiplier != 1.0 {
                write.f(entry.reload_multiplier);
            }
            if entry.build_speed_multiplier != 1.0 {
                write.f(entry.build_speed_multiplier);
            }
            if entry.drag_multiplier != 1.0 {
                write.f(entry.drag_multiplier);
            }
            if entry.armor_override >= 0.0 {
                write.f(entry.armor_override);
            }
        }
    }

    /// `readStatus(Reads read)`
    pub fn read_status(read: &mut Reads) -> StatusEntry {
        let id = read.s() as i32;
        let time = read.f();

        let effect = Vars::content()
            .get_by_id(ContentType::status, id)
            .and_then(|c| c.find_class::<StatusEffect>())
            .unwrap_or_else(|| panic!("NullPointerException: no status effect {id}"));
        let mut result = StatusEntry::new();
        result.set(effect, time);

        if effect.dynamic.get() {
            // read flags that store which fields are set
            let flags = read.ub();

            if (flags & (1 << 0)) != 0 {
                result.damage_multiplier = read.f();
            }
            if (flags & (1 << 1)) != 0 {
                result.health_multiplier = read.f();
            }
            if (flags & (1 << 2)) != 0 {
                result.speed_multiplier = read.f();
            }
            if (flags & (1 << 3)) != 0 {
                result.reload_multiplier = read.f();
            }
            if (flags & (1 << 4)) != 0 {
                result.build_speed_multiplier = read.f();
            }
            if (flags & (1 << 5)) != 0 {
                result.drag_multiplier = read.f();
            }
            if (flags & (1 << 6)) != 0 {
                result.armor_override = read.f();
            }
        }

        result
    }

    /// `writeItems(Writes write, ItemStack stack)`
    pub fn write_items(write: &mut Writes, stack: &ItemStack) {
        Self::write_item(write, Some(stack.item));
        write.i(stack.amount);
    }

    /// `readItems(Reads read, ItemStack stack)` (a null item keeps the previous one, see the port notes)
    pub fn read_items_mut(read: &mut Reads, stack: &mut ItemStack) {
        let item = Self::read_item(read);
        let amount = read.i();
        if let Some(item) = item {
            stack.item = item;
        }
        stack.amount = amount;
    }

    /// `readItems(Reads read)`
    pub fn read_items(read: &mut Reads) -> ItemStack {
        let item = Self::read_item(read).unwrap_or_else(|| panic!("NullPointerException: null item"));
        ItemStack::new(item, read.i())
    }

    /// `writeItem(Writes write, Item item)`
    /// `writeVecNullable(Writes write, Vec2 v)`
    pub fn write_vec_nullable(write: &mut Writes, v: Option<Vec2>) {
        match v {
            None => {
                write.f(f32::NAN);
                write.f(f32::NAN);
            }
            Some(v) => {
                write.f(v.x);
                write.f(v.y);
            }
        }
    }

    /// `readVecNullable(Reads read)`
    pub fn read_vec_nullable(read: &mut Reads) -> Option<Vec2> {
        let x = read.f();
        let y = read.f();
        if x.is_nan() || y.is_nan() {
            None
        } else {
            Some(Vec2::new(x, y))
        }
    }

    /// `writeItem(Writes write, Item item)`
    pub fn write_item(write: &mut Writes, item: Option<&'static Item>) {
        write.s(item.map_or(-1, |i| i.id.get() as i32));
    }

    /// `readItem(Reads read)`
    pub fn read_item(read: &mut Reads) -> Option<&'static Item> {
        let id = read.s() as i32;
        if id == -1 { None } else { Vars::content().item(id) }
    }

    /// `writeTile(Writes write, Tile tile)`
    pub fn write_tile(write: &mut Writes, tile: Option<&Rc<Tile>>) {
        write.i(match tile {
            None => Point2::pack(-1, -1),
            Some(t) => t.pos(),
        });
    }

    /// `readTile(Reads read)`
    pub fn read_tile(read: &mut Reads) -> Option<Rc<Tile>> {
        Vars::world().tile_pos(read.i())
    }

    /// `writeTeam(Writes write, Team team)`
    pub fn write_team(write: &mut Writes, team: Option<&'static Team>) {
        write.b(team.map_or(0, |t| t.id));
    }

    /// `readTeam(Reads read)`
    pub fn read_team(read: &mut Reads) -> &'static Team {
        Team::get(read.b() as i32)
    }

    /// `writeVec2(Writes write, Vec2 v)`
    pub fn write_vec2(write: &mut Writes, v: Option<&Vec2>) {
        match v {
            None => {
                write.f(0.0);
                write.f(0.0);
            }
            Some(v) => {
                write.f(v.x);
                write.f(v.y);
            }
        }
    }

    /// `readVec2(Reads read, Vec2 base)`
    pub fn read_vec2_mut(read: &mut Reads, base: &mut Vec2) {
        let x = read.f();
        let y = read.f();
        base.set_xy(x, y);
    }

    /// `readVec2(Reads read)`
    pub fn read_vec2(read: &mut Reads) -> Vec2 {
        let x = read.f();
        let y = read.f();
        Vec2::new(x, y)
    }

    /// `writePlan(Writes write, BuildPlan plan)`
    pub fn write_plan(write: &mut Writes, plan: &BuildPlan) {
        write.b(if plan.breaking.get() { 1 } else { 0 });
        write.i(Point2::pack(plan.x.get(), plan.y.get()));
        if !plan.breaking.get() {
            write.s(plan.block().id.get() as i32);
            write.b(plan.rotation.get() as i8 as i32);
            // always has config
            write.b(1);
            Self::write_object(write, plan.config.borrow().as_ref());
        }
    }

    /// `readPlan(Reads read)`
    pub fn read_plan(read: &mut Reads) -> Option<Rc<BuildPlan>> {
        let type_ = read.b();
        let position = read.i();

        Vars::world().tile_pos(position)?;

        let current = if type_ == 1 {
            // remove
            BuildPlan::new_remove(Point2::x_of(position) as i32, Point2::y_of(position) as i32)
        } else {
            // place
            let block = read.s() as i32;
            let rotation = read.b() as i32;
            let has_config = read.b() == 1;
            let config = Self::read_object_safe(read);
            let current = BuildPlan::new(Point2::x_of(position) as i32, Point2::y_of(position) as i32, rotation, Some(Vars::content().block(block)));
            // should always happen, but is kept for legacy reasons just in case
            if has_config {
                *current.config.borrow_mut() = config;
            }
            current
        };

        Some(Rc::new(current))
    }

    /// `writePlans(Writes write, BuildPlan[] plans)`
    pub fn write_plans(write: &mut Writes, plans: Option<&[Rc<BuildPlan>]>) {
        let Some(plans) = plans else {
            write.s(-1);
            return;
        };
        write.s(plans.len() as i16 as i32);
        for plan in plans {
            Self::write_plan(write, plan);
        }
    }

    /// `readPlans(Reads read)`
    pub fn read_plans(read: &mut Reads) -> Option<Vec<Option<Rc<BuildPlan>>>> {
        let reqamount = read.s() as i32;
        if reqamount == -1 {
            return None;
        }
        if reqamount < 0 {
            panic!("NegativeArraySizeException: {reqamount}");
        }

        Some((0..reqamount).map(|_| Self::read_plan(read)).collect())
    }

    /// `readPlansQueue(Reads read)` (null plans dropped, see the port notes)
    pub fn read_plans_queue(read: &mut Reads) -> VecDeque<Rc<BuildPlan>> {
        let used = read.i();
        if used == -1 {
            return VecDeque::new();
        }
        // this is ONLY used in saves, so don't enforce a max size, it can be anything.
        let mut out = VecDeque::new();
        for _ in 0..used {
            if let Some(p) = Self::read_plan(read) {
                out.push_back(p);
            }
        }
        out
    }

    /// `getMaxPlans(Queue<BuildPlan> plans)`
    pub fn get_max_plans(plans: &VecDeque<Rc<BuildPlan>>) -> i32 {
        // limit to prevent buffer overflows
        let mut used = (plans.len() as i32).min(Self::MAX_SYNCED_PLANS);
        let mut total_length = 0;

        // prevent buffer overflow by checking config length
        for i in 0..used {
            let plan = &plans[i as usize];
            match &*plan.config.borrow() {
                Some(JObj::Bytes(b)) => total_length += b.len() as i32,
                Some(JObj::Str(b)) => total_length += b.encode_utf16().count() as i32,
                _ => {}
            }

            if total_length > 500 {
                used = i + 1;
                break;
            }
        }

        used
    }

    /// on the network, plans must be capped by size
    /// `writePlansQueueNet(Writes write, Queue<BuildPlan> plans)`
    pub fn write_plans_queue_net(write: &mut Writes, plans: &VecDeque<Rc<BuildPlan>>) {
        let used = Self::get_max_plans(plans);

        write.i(used);
        for i in 0..used {
            Self::write_plan(write, &plans[i as usize]);
        }
    }

    /// `readPlansQueueNet(Reads read)` (null plans dropped, see the port notes)
    pub fn read_plans_queue_net(read: &mut Reads) -> VecDeque<Rc<BuildPlan>> {
        let used = read.i();
        if used == -1 {
            return VecDeque::new();
        }
        if used > Self::MAX_SYNCED_PLANS {
            panic!("RuntimeException: Queue too long: {used}");
        }
        let mut out = VecDeque::new();
        for _ in 0..used {
            if let Some(p) = Self::read_plan(read) {
                out.push_back(p);
            }
        }
        out
    }

    /// `writeUnit(Writes write, Unit unit)`
    pub fn write_unit(write: &mut Writes, unit: Option<&dyn crate::gen_::Unitc>) {
        match unit {
            None => {
                write.b(0);
                write.i(0);
            }
            // block units are special: written as the position of their building
            Some(unit) => match unit.as_block_unitc().and_then(|b| b.tile()) {
                Some(tile) => {
                    write.b(1);
                    write.i(tile.pos());
                }
                None => {
                    write.b(2);
                    write.i(unit.id());
                }
            },
        }
    }

    /// `readUnit(Reads read)`
    pub fn read_unit(read: &mut Reads) -> Option<Rc<dyn crate::gen_::Unitc>> {
        let type_ = read.b();
        let id = read.i();
        match type_ {
            // nothing
            0 => None,
            // standard unit
            2 => crate::gen_::Groups::unit().get_by_id(id),
            // block
            1 => Vars::world().build_pos(id).and_then(|b| b.as_control_block().map(|c| c.unit())),
            _ => None,
        }
    }

    /// `writeStance(Writes write, UnitStance stance)`
    pub fn write_stance(write: &mut Writes, stance: Option<&'static UnitStance>) {
        write.b(stance.map_or(255, |s| s.id.get() as i32));
    }

    /// `readStance(Reads read)`
    pub fn read_stance(read: &mut Reads) -> &'static UnitStance {
        let val = read.ub();
        // never returns null
        let all = Vars::content().get_by(ContentType::unitStance);
        if val == 255 || val as usize >= all.len() {
            UnitStance::stop()
        } else {
            UnitStance::of(all[val as usize])
        }
    }

    /// `writeCommand(Writes write, UnitCommand command)`
    pub fn write_command(write: &mut Writes, command: Option<&'static UnitCommand>) {
        write.b(command.map_or(255, |c| c.id.get() as i32));
    }

    /// `readCommand(Reads read)`
    pub fn read_command(read: &mut Reads) -> Option<&'static UnitCommand> {
        let val = read.ub();
        if val == 255 { None } else { Vars::content().get_by_id(ContentType::unitCommand, val).map(UnitCommand::of) }
    }

    /// `writeEntity(Writes write, Entityc entity)`
    pub fn write_entity(write: &mut Writes, entity: Option<&dyn crate::gen_::Entityc>) {
        write.i(entity.map_or(-1, |e| e.id()));
    }

    /// `readEntity(Reads read)`
    pub fn read_entity(read: &mut Reads) -> Option<Rc<dyn crate::gen_::Syncc>> {
        crate::gen_::Groups::sync().get_by_id(read.i())
    }

    /// `writePayload(Writes writes, Payload payload)`
    pub fn write_payload(write: &mut Writes, payload: Option<&Rc<dyn crate::world::blocks::payloads::payload::Payload>>) {
        crate::world::blocks::payloads::payload::write_payload(payload, write);
    }

    /// `readPayload(Reads read)`
    pub fn read_payload(read: &mut Reads) -> Option<Rc<dyn crate::world::blocks::payloads::payload::Payload>> {
        crate::world::blocks::payloads::payload::read_payload(read)
    }

    /// `writeBuilding(Writes write, Building tile)`
    pub fn write_building(write: &mut Writes, tile: Option<&dyn Buildingc>) {
        write.i(tile.map_or(-1, |t| t.pos()));
    }

    /// `readBuilding(Reads read)`
    pub fn read_building(read: &mut Reads) -> Option<Rc<dyn Buildingc>> {
        Vars::world().build_pos(read.i())
    }

    /// `writeBlock(Writes write, Block block)`
    pub fn write_block(write: &mut Writes, block: Option<&'static dyn BlockT>) {
        write.s(block.map_or(-1, |b| b.id.get() as i32));
    }

    /// `readBlock(Reads read)`
    pub fn read_block(read: &mut Reads) -> Option<&'static dyn BlockT> {
        let id = read.s() as i32;
        if id == -1 { None } else { Some(Vars::content().block(id)) }
    }

    /// `writeUnitType(Writes write, UnitType effect)`
    pub fn write_unit_type(write: &mut Writes, effect: &'static dyn UnitTypeT) {
        write.s(effect.id.get() as i32);
    }

    /// `readUnitType(Reads read)`
    pub fn read_unit_type(read: &mut Reads) -> Option<&'static dyn UnitTypeT> {
        let id = read.s() as i32;
        Vars::content().get_by_id(ContentType::unit, id).map(|c| c.find_class::<UnitType>().unwrap().this())
    }

    /// `writeColor(Writes write, Color color)`
    pub fn write_color(write: &mut Writes, color: &Color) {
        write.i(color.rgba());
    }

    /// `readColor(Reads read)`
    pub fn read_color(read: &mut Reads) -> Color {
        Color::from_rgba8888(read.i())
    }

    /// `readColor(Reads read, Color color)`
    pub fn read_color_mut(read: &mut Reads, color: &mut Color) {
        color.set_int(read.i());
    }

    /// `writeInts(Writes write, int[] ints)`
    pub fn write_ints(write: &mut Writes, ints: &[i32]) {
        write.s(ints.len() as i16 as i32);
        for &i in ints {
            write.i(i);
        }
    }

    /// `readInts(Reads read)`
    pub fn read_ints(read: &mut Reads) -> Vec<i32> {
        let length = read.s();
        if length < 0 {
            panic!("NegativeArraySizeException: {length}");
        }
        (0..length).map(|_| read.i()).collect()
    }

    /// `writeString(Writes write, String string)`
    pub fn write_string(write: &mut Writes, string: Option<&str>) {
        if let Some(string) = string {
            write.b(1);
            write.str(string);
        } else {
            write.b(0);
        }
    }

    /// `readString(Reads read)`
    pub fn read_string(read: &mut Reads) -> Option<String> {
        let exists = read.b();
        if exists != 0 { Some(read.str()) } else { None }
    }

    /// `writeString(ByteBuffer write, String string)` (UTF-8, `TypeIO.charset`)
    pub fn write_string_buffer(write: &mut ByteBuffer, string: Option<&str>) {
        if let Some(string) = string {
            let bytes = string.as_bytes();
            write.put_short(bytes.len() as i16);
            write.put_bytes(bytes);
        } else {
            write.put_short(-1);
        }
    }

    /// `readString(ByteBuffer read)`
    pub fn read_string_buffer(read: &mut ByteBuffer) -> Option<String> {
        let slength = read.get_short();
        if slength != -1 {
            // `new byte[slength]`: a negative length throws in Java
            let mut bytes = vec![0u8; usize::try_from(slength).unwrap_or_else(|_| panic!("NegativeArraySizeException: {slength}"))];
            read.get_bytes(&mut bytes);
            Some(arc_core::rt::charset::Charset::Utf8.decode(&bytes))
        } else {
            None
        }
    }

    /// `writeKick(Writes write, KickReason reason)`
    pub fn write_kick(write: &mut Writes, reason: crate::net::packets::KickReason) {
        write.b(reason.ordinal());
    }

    /// `readKick(Reads read)`
    pub fn read_kick(read: &mut Reads) -> crate::net::packets::KickReason {
        crate::net::packets::KickReason::all[read.b() as usize]
    }

    /// `writeMarkerControl(Writes write, LMarkerControl reason)`
    pub fn write_marker_control(write: &mut Writes, reason: crate::logic::l_marker_control::LMarkerControl) {
        write.b(reason.ordinal());
    }

    /// `readMarkerControl(Reads read)`
    pub fn read_marker_control(read: &mut Reads) -> crate::logic::l_marker_control::LMarkerControl {
        crate::logic::l_marker_control::LMarkerControl::all[read.ub() as usize]
    }

    /// `writeRules(Writes write, Rules rules)`
    pub fn write_rules(write: &mut Writes, rules: &crate::game::rules::Rules) {
        use arc_core::rt::reflect::ToValue;
        let string = crate::io::json_io::JsonIO::write(&rules.to_value());
        let bytes = string.as_bytes();
        write.i(bytes.len() as i32);
        write.b_all(bytes);
    }

    /// `readRules(Reads read)`
    pub fn read_rules(read: &mut Reads) -> crate::game::rules::Rules {
        use arc_core::rt::reflect::{FromValue, HasClass};
        let length = read.i();
        // this is only called clientside, but the byte limit is reasonable either way...
        if length > 100_000 {
            panic!("ArcRuntimeException: Rules too long");
        }
        let bytes = read.b_len(length);
        let string = arc_core::rt::charset::Charset::Utf8.decode(&bytes);
        crate::game::rules::Rules::from_value(&crate::io::json_io::JsonIO::read(<crate::game::rules::Rules as HasClass>::class(), &string))
    }

    /// `writeObjectives(Writes write, MapObjectives executor)`
    pub fn write_objectives(write: &mut Writes, executor: &crate::game::map_objectives::MapObjectives) {
        use arc_core::rt::reflect::ToValue;
        let string = crate::io::json_io::JsonIO::write(&executor.to_value());
        let bytes = string.as_bytes();
        write.i(bytes.len() as i32);
        write.b_all(bytes);
    }

    /// `readObjectives(Reads read)`
    pub fn read_objectives(read: &mut Reads) -> crate::game::map_objectives::MapObjectives {
        use arc_core::rt::reflect::{FromValue, HasClass};
        let length = read.i();
        if length >= 60_000 {
            panic!("RuntimeException: Objectives bytes too long: {length}");
        }
        let bytes = read.b_len(length);
        let string = arc_core::rt::charset::Charset::Utf8.decode(&bytes);
        crate::game::map_objectives::MapObjectives::from_value(&crate::io::json_io::JsonIO::read(<crate::game::map_objectives::MapObjectives as HasClass>::class(), &string))
    }

    /// `writeObjectiveMarker(Writes write, ObjectiveMarker marker)`
    pub fn write_objective_marker(write: &mut Writes, marker: &crate::game::map_objectives::MarkerRef) {
        use arc_core::rt::reflect::ToValue;
        let string = crate::io::json_io::JsonIO::json().to_json_known(&marker.to_value(), Some(&crate::game::map_objectives::OBJECTIVE_MARKER_CLASS)).unwrap_or_else(|e| panic!("{e}"));
        let bytes = string.as_bytes();
        write.i(bytes.len() as i32);
        write.b_all(bytes);
    }

    /// `readObjectiveMarker(Reads read)`
    pub fn read_objective_marker(read: &mut Reads) -> crate::game::map_objectives::MarkerRef {
        use arc_core::rt::reflect::FromValue;
        let length = read.i();
        if length > Self::MAX_BYTE_ARRAY_SIZE {
            panic!("ArcRuntimeException: Objective marker too long");
        }
        let bytes = read.b_len(length);
        let string = arc_core::rt::charset::Charset::Utf8.decode(&bytes);
        crate::game::map_objectives::MarkerRef::from_value(&crate::io::json_io::JsonIO::read(&crate::game::map_objectives::OBJECTIVE_MARKER_CLASS, &string))
    }

    /// `writeUnitContainer(Writes write, UnitSyncContainer cont)`
    pub fn write_unit_container(write: &mut Writes, cont: &crate::entities::units_class::UnitSyncContainer) {
        let unit = cont.unit.as_ref().unwrap_or_else(|| panic!("NullPointerException: UnitSyncContainer.unit"));
        write.i(unit.id());
        write.b(unit.class_id() & 0xFF);
        unit.before_write();
        unit.write_sync(write);
    }

    /// `readUnitContainer(Reads read)`: reading adds the unit; there is no need to actually return anything.
    pub fn read_unit_container(read: &mut Reads) -> Option<crate::entities::units_class::UnitSyncContainer> {
        let id = read.i();
        let type_id = read.ub();

        let client = crate::vars::Vars::net_client();
        let (mut add, mut created) = (false, false);

        let entity = crate::gen_::Groups::unit().get_by_id(id).unwrap_or_else(|| {
            let prov = crate::gen_::EntityMapping::map(type_id & 0xFF).unwrap_or_else(|| panic!("NullPointerException: no entity with class id {type_id}"));
            let entity = prov().rc_unitc().unwrap_or_else(|| panic!("ClassCastException: the class id {type_id} is not a unit"));
            entity.set_id(id);

            if !client.is_entity_used(id) {
                add = true;
            }
            created = true;
            entity
        });

        // read the entity
        entity.read_sync(read);

        if created {
            // snap initial starting position
            entity.snap_sync();
        }

        if add {
            entity.add();
            client.add_removed_entity(entity.id());
        }

        None
    }

    /// `writePosEntity(Writes write, Posc entity)`
    pub fn write_pos_entity(write: &mut Writes, entity: Option<&dyn crate::gen_::Posc>) {
        write.i(entity.map_or(-1, |e| e.id()));
    }

    /// `readPosEntity(Reads read)`
    pub fn read_pos_entity(read: &mut Reads) -> Option<Rc<dyn crate::gen_::Syncc>> {
        crate::gen_::Groups::sync().get_by_id(read.i())
    }

    /// `writeItemStacks(Writes write, ItemStack[] stacks)`
    pub fn write_item_stacks(write: &mut Writes, stacks: &[ItemStack]) {
        write.s(stacks.len() as i32);
        for stack in stacks {
            Self::write_items(write, stack);
        }
    }

    /// `readItemStacks(Reads read)`
    pub fn read_item_stacks(read: &mut Reads) -> Vec<ItemStack> {
        let count = read.s();
        (0..count).map(|_| Self::read_items(read)).collect()
    }

    /// `writeLiquidStacks(Writes write, LiquidStack[] stacks)`
    pub fn write_liquid_stacks(write: &mut Writes, stacks: &[crate::type_::liquid_stack::LiquidStack]) {
        write.s(stacks.len() as i32);
        for stack in stacks {
            Self::write_liquid(write, Some(stack.liquid));
            write.f(stack.amount);
        }
    }

    /// `readLiquidStacks(Reads read)`
    pub fn read_liquid_stacks(read: &mut Reads) -> Vec<crate::type_::liquid_stack::LiquidStack> {
        let count = read.s();
        (0..count)
            .map(|_| {
                let liquid = Self::read_liquid(read).unwrap_or_else(|| panic!("NullPointerException: liquid"));
                crate::type_::liquid_stack::LiquidStack::new(liquid, read.f())
            })
            .collect()
    }

    /// `writeAction(Writes write, AdminAction reason)`
    pub fn write_action(write: &mut Writes, reason: crate::net::packets::AdminAction) {
        write.b(reason.ordinal());
    }

    /// `readAction(Reads read)`
    pub fn read_action(read: &mut Reads) -> crate::net::packets::AdminAction {
        crate::net::packets::AdminAction::all[read.b() as usize]
    }

    /// `writeEffect(Writes write, Effect effect)`
    pub fn write_effect(write: &mut Writes, effect: &dyn crate::entities::effect_class::EffectT) {
        write.s(effect.id);
    }

    /// `readEffect(Reads read)`
    pub fn read_effect(read: &mut Reads) -> Option<&'static dyn crate::entities::effect_class::EffectT> {
        crate::entities::effect_class::Effect::get(read.us())
    }

    /// `writeIntSeq(Writes write, IntSeq seq)`
    pub fn write_int_seq(write: &mut Writes, seq: &arc_core::struct_::int_seq::IntSeq) {
        write.i(seq.size);
        for i in 0..seq.size {
            write.i(seq.items[i as usize]);
        }
    }

    /// `readIntSeq(Reads read)`
    pub fn read_int_seq(read: &mut Reads) -> arc_core::struct_::int_seq::IntSeq {
        let size = read.i();
        let mut result = arc_core::struct_::int_seq::IntSeq::with_capacity(size);
        for i in 0..size {
            result.items[i as usize] = read.i();
        }
        result.size = size;
        result
    }

    /// `writeContent(Writes write, Content cont)`
    pub fn write_content(write: &mut Writes, cont: &dyn ContentT) {
        write.b(cont.get_content_type().ordinal());
        write.s(cont.id.get() as i32);
    }

    /// `readContent(Reads read)`
    pub fn read_content(read: &mut Reads) -> Option<&'static dyn ContentT> {
        let id = read.b();
        Vars::content().get_by_id(ContentType::all[id as usize], read.s() as i32)
    }

    /// `writeLiquid(Writes write, Liquid liquid)`
    pub fn write_liquid(write: &mut Writes, liquid: Option<&'static dyn crate::type_::liquid::LiquidT>) {
        write.s(liquid.map_or(-1, |l| l.liquid().id.get() as i32));
    }

    /// `readLiquid(Reads read)`
    pub fn read_liquid(read: &mut Reads) -> Option<&'static dyn crate::type_::liquid::LiquidT> {
        let id = read.s() as i32;
        if id == -1 { None } else { Vars::content().liquid(id) }
    }

    /// `writeBulletType(Writes write, BulletType type)`
    pub fn write_bullet_type(write: &mut Writes, type_: &dyn ContentT) {
        write.s(type_.id.get() as i32);
    }

    /// `readBulletType(Reads read)`
    pub fn read_bullet_type(read: &mut Reads) -> Option<&'static dyn ContentT> {
        Vars::content().get_by_id(ContentType::bullet, read.s() as i32)
    }

    /// note that only the standard sound constants in Sounds are supported; modded sounds are not.
    /// `writeSound(Writes write, Sound sound)`
    pub fn write_sound(write: &mut Writes, sound: &std::sync::Arc<arc_core::audio::sound::Sound>) {
        write.s(crate::gen_::Sounds::get_sound_id(sound));
    }

    /// `readSound(Reads read)`
    pub fn read_sound(read: &mut Reads) -> std::sync::Arc<arc_core::audio::sound::Sound> {
        crate::gen_::Sounds::get_sound(read.s() as i32)
    }

    /// `writeWeather(Writes write, Weather item)`
    pub fn write_weather(write: &mut Writes, item: Option<&dyn ContentT>) {
        write.s(item.map_or(-1, |w| w.id.get() as i32));
    }

    /// `readWeather(Reads read)`
    pub fn read_weather(read: &mut Reads) -> Option<&'static dyn ContentT> {
        let id = read.s() as i32;
        if id == -1 { None } else { Vars::content().get_by_id(ContentType::weather, id) }
    }

    /// `writeBytes(Writes write, byte[] bytes)`
    pub fn write_bytes(write: &mut Writes, bytes: &[u8]) {
        write.s(bytes.len() as i16 as i32);
        write.b_all(bytes);
    }

    /// `readBytes(Reads read)`
    pub fn read_bytes(read: &mut Reads) -> Vec<u8> {
        let length = read.s();
        if length < 0 {
            panic!("NegativeArraySizeException: {length}");
        }
        read.b_len(length as i32)
    }

    /// `writeShorts(Writes write, short[] ints)`
    pub fn write_shorts(write: &mut Writes, ints: &[i16]) {
        write.s(ints.len() as i16 as i32);
        for &i in ints {
            write.s(i as i32);
        }
    }

    /// `readShorts(Reads read)`
    pub fn read_shorts(read: &mut Reads) -> Vec<i16> {
        let length = read.s();
        if length < 0 {
            panic!("NegativeArraySizeException: {length}");
        }
        (0..length).map(|_| read.s()).collect()
    }

    /// `writeStrings(Writes write, String[] strings, int maxLen)`
    pub fn write_strings_max(write: &mut Writes, strings: &[Option<String>], max_len: usize) {
        let n = strings.len().min(max_len);
        write.b(n as i32);
        for s in &strings[..n] {
            Self::write_string(write, s.as_deref());
        }
    }

    /// `writeStrings(Writes write, String[] strings)`
    pub fn write_strings(write: &mut Writes, strings: &[Option<String>]) {
        write.b(strings.len() as i32);
        for s in strings {
            Self::write_string(write, s.as_deref());
        }
    }

    /// `readStrings(Reads read)`
    pub fn read_strings(read: &mut Reads) -> Vec<Option<String>> {
        let length = read.ub();
        (0..length).map(|_| Self::read_string(read)).collect()
    }

    /// `writeStringArray(Writes write, String[][] strings)`
    pub fn write_string_array(write: &mut Writes, strings: &[Vec<Option<String>>]) {
        write.b(strings.len() as i32);
        for string in strings {
            write.b(string.len() as i32);
            for s in string {
                Self::write_string(write, s.as_deref());
            }
        }
    }

    /// `readStringArray(Reads read)`
    pub fn read_string_array(read: &mut Reads) -> Vec<Vec<Option<String>>> {
        let rows = read.ub();
        (0..rows)
            .map(|_| {
                let columns = read.ub();
                (0..columns).map(|_| Self::read_string(read)).collect()
            })
            .collect()
    }

    /// `writeUiBuilder(Writes writes, NodeBuilder<?> node)`
    pub fn write_ui_builder(writes: &mut Writes, node: &crate::ui::builder::ui_builder::NodeBuilder) {
        node.write(writes);
    }

    /// `readUiBuilder(Reads reads)`
    pub fn read_ui_builder(reads: &mut Reads) -> crate::ui::builder::ui_builder::NodeBuilder {
        crate::ui::builder::ui_builder::NodeBuilder::read(reads)
    }

    /// `writeMenuResult(Writes writes, MenuResult result)`
    pub fn write_menu_result(writes: &mut Writes, result: &crate::ui::builder::menu_result::MenuResult) {
        use crate::ui::builder::menu_result::{MenuResult, MenuValue};
        writes.l(result.token);

        Self::write_string(writes, result.result.as_deref());

        writes.s(MenuResult::maxTotalValues.min(result.values.size()));
        let mut i = 0;
        for (key, value) in result.values.entries() {
            i += 1;
            if i > MenuResult::maxTotalValues {
                break;
            }

            writes.str(key);
            match value {
                MenuValue::Float(f) => {
                    writes.b(0);
                    writes.f(*f);
                }
                MenuValue::Bool(b) => {
                    writes.b(1);
                    writes.bool(*b);
                }
                MenuValue::Str(s) => {
                    writes.b(2);
                    writes.str(s);
                }
            }
        }
    }

    /// `readMenuResult(Reads read)`
    pub fn read_menu_result(read: &mut Reads) -> crate::ui::builder::menu_result::MenuResult {
        use crate::ui::builder::menu_result::{MenuResult, MenuValue};
        let mut result = MenuResult::new();

        result.token = read.l();

        //would be nice to count bytes but sadly that's not really viable here
        let mut remaining_chars = MenuResult::maxTotalStringLen;

        let exists = read.b();
        if exists != 0 {
            let text = read.str_max(MenuResult::maxResultLen);
            remaining_chars -= text.encode_utf16().count() as i32;
            result.result = Some(text);
        } //else, no result, remains null

        let entries = read.us();
        if entries > MenuResult::maxTotalValues {
            panic!("ArcRuntimeException: UI result entry count exceeds max entries: {entries}");
        }

        for _ in 0..entries {
            if remaining_chars <= 0 {
                panic!("ArcRuntimeException: Too many long strings in MenuResult, reduce your amount of elements/IDs.");
            }
            let key = read.str_max(remaining_chars.min(MenuResult::maxValueLen));
            remaining_chars -= key.encode_utf16().count() as i32;

            let type_ = read.b();

            match type_ {
                0 => {
                    result.values.put(key, MenuValue::Float(read.f()));
                }
                1 => {
                    result.values.put(key, MenuValue::Bool(read.bool()));
                }
                2 => {
                    if remaining_chars <= 0 {
                        panic!("ArcRuntimeException: Too many long strings in MenuResult, reduce your amount of elements/IDs.");
                    }
                    let value = read.str_max(remaining_chars.min(MenuResult::maxValueLen));
                    remaining_chars -= value.encode_utf16().count() as i32;
                    result.values.put(key, MenuValue::Str(value));
                }
                _ => panic!("ArcRuntimeException: Unknown UI entry type: {type_}"),
            }
        }
        result
    }

    /// `writeStringData(DataOutput buffer, String string)`
    pub fn write_string_data(buffer: &mut dyn arc_core::rt::jio::DataOutput, string: Option<&str>) -> std::io::Result<()> {
        match string {
            Some(s) => {
                let bytes = s.as_bytes();
                buffer.write_short(bytes.len() as i16 as i32)?;
                buffer.write_bytes(bytes)
            }
            None => buffer.write_short(-1),
        }
    }

    /// `readStringData(DataInput buffer)`
    pub fn read_string_data(buffer: &mut dyn arc_core::rt::jio::DataInput) -> std::io::Result<Option<String>> {
        let slength = buffer.read_short()?;
        if slength != -1 {
            let mut bytes = vec![0u8; usize::try_from(slength).unwrap_or_else(|_| panic!("NegativeArraySizeException: {slength}"))];
            buffer.read_fully(&mut bytes)?;
            Ok(Some(arc_core::rt::charset::Charset::Utf8.decode(&bytes)))
        } else {
            Ok(None)
        }
    }

    /// `writeTraceInfo(Writes write, TraceInfo trace)`
    pub fn write_trace_info(write: &mut Writes, trace: &crate::net::administration::TraceInfo) {
        Self::write_string(write, trace.ip.as_deref());
        Self::write_string(write, trace.uuid.as_deref());
        Self::write_string(write, trace.locale.as_deref());
        write.b(if trace.modded { 1 } else { 0 });
        write.b(if trace.mobile { 1 } else { 0 });
        write.i(trace.times_joined);
        write.i(trace.times_kicked);
        // there is a cap to prevent TCP packet size overrun
        Self::write_strings_max(write, &trace.ips, 12);
        Self::write_strings_max(write, &trace.names, 12);
    }

    /// `readTraceInfo(Reads read)`
    pub fn read_trace_info(read: &mut Reads) -> crate::net::administration::TraceInfo {
        let ip = Self::read_string(read);
        let uuid = Self::read_string(read);
        let locale = Self::read_string(read);
        let modded = read.b() == 1;
        let mobile = read.b() == 1;
        let times_joined = read.i();
        let times_kicked = read.i();
        let ips = Self::read_strings(read);
        let names = Self::read_strings(read);
        crate::net::administration::TraceInfo { ip, uuid, locale, modded, mobile, times_joined, times_kicked, ips, names }
    }

    /// for client plans, most configs aren't necessary (links are intentionally not displayed/sent)
    /// `validClientPlanConfig(Object o)`
    fn valid_client_plan_config(o: Option<&JObj>) -> bool {
        matches!(o, None | Some(JObj::Int(_)) | Some(JObj::Long(_)) | Some(JObj::Float(_)) | Some(JObj::Double(_)) | Some(JObj::Bool(_)) | Some(JObj::Content(_)))
    }

    /// `writeClientPlans(Writes write, ClientBuildPlans plans)`
    pub fn write_client_plans(write: &mut Writes, plans: Option<&Vec<Rc<BuildPlan>>>) {
        let Some(plans) = plans else {
            write.s(0);
            return;
        };
        write.s(plans.len() as i16 as i32);
        // each plan should be ~7-12 bytes
        for plan in plans {
            if plan.breaking.get() {
                panic!("RuntimeException: Breaking plans should not be sent.");
            }
            write.i(Point2::pack(plan.x.get(), plan.y.get()));

            write.s(plan.block().id.get() as i32);
            if plan.block().rotate.get() {
                // no need to write rotation for blocks that don't use it
                write.b(plan.rotation.get() as i8 as i32);
            }
            let config = plan.config.borrow();
            Self::write_object(write, if Self::valid_client_plan_config(config.as_ref()) { config.as_ref() } else { None });
        }
    }

    /// `readClientPlans(Reads read)`
    pub fn read_client_plans(read: &mut Reads) -> Option<Vec<Rc<BuildPlan>>> {
        let amount = read.s();

        if amount == 0 {
            return None;
        }
        if amount as i32 > Vars::maxPlayerPreviewPlans {
            panic!("RuntimeException: Too many plans: {amount}");
        }

        let mut result = Vec::with_capacity((amount as usize).min(Vars::maxPlayerPreviewPlans as usize));
        for _ in 0..amount {
            let x = read.us();
            let y = read.us();
            let block = Vars::content().block_by_id(read.us())
                .unwrap_or_else(|| panic!("ArcRuntimeException: Invalid block ID in block plans! Client is likely using an incorrectly configured mod."));
            let rotation = if block.rotate.get() { read.b() as i32 } else { 0 };
            let config = Self::read_client_plan_config(read);
            let plan = BuildPlan::new(x, y, rotation, Some(block));
            *plan.config.borrow_mut() = config;
            result.push(Rc::new(plan));
        }

        Some(result)
    }

    /// `readClientPlanConfig(Reads read)`
    fn read_client_plan_config(read: &mut Reads) -> Option<JObj> {
        let type_ = read.b();
        match type_ {
            0 => None,
            1 => Some(JObj::Int(read.i())),
            2 => Some(JObj::Long(read.l())),
            3 => Some(JObj::Float(read.f())),
            5 => {
                let t = ContentType::all[read.b() as usize];
                Vars::content().get_by_id(t, read.s() as i32).map(JObj::Content)
            }
            10 => Some(JObj::Bool(read.bool())),
            11 => Some(JObj::Double(read.d())),
            _ => panic!("IllegalArgumentException: Unknown plan config object type: {type_}"),
        }
    }
}
