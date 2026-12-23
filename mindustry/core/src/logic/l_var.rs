// port of: Mindustry-160.8/core/src/mindustry/logic/LVar.java

//! Port notes: the Java `Object objval` of logic variables is [`LObj`]: the object kinds logic manipulates (strings,
//! content, teams, buildings, other entities, and any other object as `Rc<dyn Any>`), with Java `equals` and
//! `toString`.

use std::any::Any;
use std::rc::Rc;

use arc_core::rt::java::double_to_string;

use crate::core::world::World;
use crate::ctype::content::ContentT;
use crate::game::team::Team;
use crate::gen_::{Buildingc, Entityc};

/// A Java object held by a logic variable.
#[derive(Clone)]
pub enum LObj {
    Str(Rc<str>),
    Content(&'static dyn ContentT),
    Team(&'static Team),
    Building(Rc<dyn Buildingc>),
    Entity(Rc<dyn Entityc>),
    Other(Rc<dyn Any>),
}

impl LObj {
    /// `a.equals(b)` (strings by value, everything else by identity like the Java classes involved)
    pub fn java_equals(&self, other: &LObj) -> bool {
        match (self, other) {
            (LObj::Str(a), LObj::Str(b)) => a == b,
            (LObj::Content(a), LObj::Content(b)) => std::ptr::addr_eq(*a as *const dyn ContentT, *b as *const dyn ContentT),
            (LObj::Team(a), LObj::Team(b)) => std::ptr::eq(*a, *b),
            (LObj::Building(a), LObj::Building(b)) => Rc::ptr_eq(a, b),
            (LObj::Entity(a), LObj::Entity(b)) => Rc::ptr_eq(a, b),
            (LObj::Other(a), LObj::Other(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        match self {
            LObj::Str(s) => s.to_string(),
            LObj::Content(c) => crate::ctype::content::ContentExt::to_string_(*c),
            LObj::Team(t) => t.name.borrow().clone(),
            LObj::Building(b) => b.java_to_string(),
            LObj::Entity(e) => e.java_to_string(),
            LObj::Other(_) => "java.lang.Object".into(),
        }
    }
}

/// `Structs.eq(a, b)` on nullable objects.
pub fn obj_eq(a: Option<&LObj>, b: Option<&LObj>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.java_equals(b),
        _ => false,
    }
}

/// A shared logic variable (Java shares `LVar` objects between instructions and the executor).
pub type LVarRef = Rc<std::cell::RefCell<LVar>>;

/// `LVar`
#[derive(Clone)]
pub struct LVar {
    pub name: String,
    pub id: i32,
    pub isobj: bool,
    pub constant: bool,
    pub objval: Option<LObj>,
    pub numval: f64,
    /// ms timestamp for when this was last synced; used in the sync instruction
    pub sync_time: i64,
}

impl LVar {
    /// `LVar(String name)`
    pub fn new(name: &str) -> LVar {
        Self::new_id(name, -1)
    }

    /// `LVar(String name, int id)`
    pub fn new_id(name: &str, id: i32) -> LVar {
        Self::new_id_constant(name, id, false)
    }

    /// `LVar(String name, int id, boolean constant)`
    pub fn new_id_constant(name: &str, id: i32, constant: bool) -> LVar {
        LVar { name: name.to_string(), id, isobj: false, constant, objval: None, numval: 0.0, sync_time: 0 }
    }

    /// `building()`
    pub fn building(&self) -> Option<Rc<dyn Buildingc>> {
        if self.isobj {
            if let Some(LObj::Building(b)) = &self.objval {
                return Some(b.clone());
            }
        }
        None
    }

    /// `obj()`
    pub fn obj(&self) -> Option<&LObj> {
        if self.isobj { self.objval.as_ref() } else { None }
    }

    /// `obj()` as an owned value
    pub fn objval_if_obj(&self) -> Option<LObj> {
        self.obj().cloned()
    }

    /// `team()`
    pub fn team(&self) -> Option<&'static Team> {
        if self.isobj {
            if let Some(LObj::Team(t)) = &self.objval { Some(*t) } else { None }
        } else {
            let t = self.numval as i32;
            if !(0..Team::all().len() as i32).contains(&t) {
                return None;
            }
            Team::all()[t as usize]
        }
    }

    /// `bool()`
    pub fn bool(&self) -> bool {
        if self.isobj { self.objval.is_some() } else { self.numval.abs() >= 0.00001 }
    }

    /// `num()`
    pub fn num(&self) -> f64 {
        if self.isobj {
            if self.objval.is_some() { 1.0 } else { 0.0 }
        } else if Self::invalid(self.numval) {
            0.0
        } else {
            self.numval
        }
    }

    /// Get num value from variable, convert null to NaN to handle it differently in some instructions
    /// `numOrNan()`
    pub fn num_or_nan(&self) -> f64 {
        if self.isobj {
            if self.objval.is_some() { 1.0 } else { f64::NAN }
        } else if Self::invalid(self.numval) {
            0.0
        } else {
            self.numval
        }
    }

    /// `numf()`
    pub fn numf(&self) -> f32 {
        if self.isobj {
            if self.objval.is_some() { 1.0 } else { 0.0 }
        } else if Self::invalid(self.numval) {
            0.0
        } else {
            self.numval as f32
        }
    }

    /// @return float number converted from tile (logic) to world coordinates
    /// `numfWorld()`
    pub fn numf_world(&self) -> f32 {
        World::unconv(self.numf())
    }

    /// Get float value from variable, convert null to NaN to handle it differently in some instructions
    /// `numfOrNan()`
    pub fn numf_or_nan(&self) -> f32 {
        if self.isobj {
            if self.objval.is_some() { 1.0 } else { f32::NAN }
        } else if Self::invalid(self.numval) {
            0.0
        } else {
            self.numval as f32
        }
    }

    /// `numi()`
    pub fn numi(&self) -> i32 {
        self.num() as i32
    }

    /// `setbool(boolean value)`
    pub fn setbool(&mut self, value: bool) {
        self.setnum(if value { 1.0 } else { 0.0 });
    }

    /// `setnum(double value)`
    pub fn setnum(&mut self, value: f64) {
        if self.constant {
            return;
        }
        if Self::invalid(value) {
            self.objval = None;
            self.isobj = true;
        } else {
            self.numval = value;
            self.objval = None;
            self.isobj = false;
        }
    }

    /// `setobj(Object value)`
    pub fn setobj(&mut self, value: Option<LObj>) {
        if self.constant {
            return;
        }
        self.objval = value;
        self.isobj = true;
    }

    /// `setconst(Object value)`
    pub fn setconst(&mut self, value: Option<LObj>) {
        self.objval = value;
        self.isobj = true;
    }

    /// `setlink(Object value)`
    pub fn setlink(&mut self, value: Option<LObj>) {
        self.isobj = true;
        if value.is_none() {
            self.objval = None;
            // convert a former linked block into a regular variable
            self.constant = false;
        } else {
            self.objval = value;
            // make this variable a linked block
            self.constant = true;
        }
    }

    /// `set(LVar other)`
    pub fn set(&mut self, other: &LVar) {
        self.isobj = other.isobj;
        // Setting a non-numeric value to @counter must preserve its numeric field
        if self.isobj {
            self.objval = other.objval.clone();
        } else {
            self.numval = if Self::invalid(other.numval) { 0.0 } else { other.numval };
        }
    }

    /// `invalid(double d)`
    pub fn invalid(d: f64) -> bool {
        d.is_nan() || d.is_infinite()
    }

    /// `toString()`
    pub fn java_to_string(&self) -> String {
        format!(
            "{}: {}{}",
            self.name,
            if self.isobj { self.objval.as_ref().map_or("null".to_string(), |o| o.java_to_string()) } else { double_to_string(self.numval) },
            if self.constant { " [const]" } else { "" }
        )
    }
}

/// A logic variable value as a `TypeIO` object (`Object` of `Boxed` types: numbers become `Double`).
pub fn lobj_to_jobj(o: Option<&LObj>) -> Option<crate::io::type_io::JObj> {
    use crate::io::type_io::JObj;
    Some(match o? {
        LObj::Str(s) => JObj::Str(s.to_string()),
        LObj::Content(c) => JObj::Content(*c),
        LObj::Team(t) => JObj::Team(t),
        LObj::Building(b) => JObj::Building(b.clone()),
        // (`TypeIO.writeObject` writes bullets as null)
        LObj::Entity(e) if e.rc_bulletc().is_some() => JObj::WrittenAsNull,
        LObj::Entity(e) => JObj::UnitBox(e.id()),
        LObj::Other(a) => JObj::LAccess(*a.downcast_ref::<crate::logic::l_access::LAccess>()?),
    })
}

/// A `TypeIO` object as a logic variable value: `Ok(num)` for a `Number`, `Err(obj)` otherwise.
pub fn jobj_to_lvalue(o: Option<crate::io::type_io::JObj>) -> Result<f64, Option<LObj>> {
    use crate::io::type_io::JObj;
    let Some(o) = o else { return Err(None) };
    Err(match o {
        JObj::Int(i) => return Ok(i as f64),
        JObj::Long(l) => return Ok(l as f64),
        JObj::Float(f) => return Ok(f as f64),
        JObj::Double(d) => return Ok(d),
        JObj::Str(s) => Some(LObj::Str(Rc::from(s.as_str()))),
        JObj::Content(c) => Some(LObj::Content(c)),
        JObj::Team(t) => Some(LObj::Team(t)),
        JObj::Building(b) => Some(LObj::Building(b)),
        JObj::BuildingBox(pos) => crate::vars::Vars::world().build_pos(pos).map(LObj::Building),
        JObj::UnitBox(id) => crate::gen_::Groups::unit().get_by_id(id).and_then(|u| u.rc_entityc()).map(LObj::Entity),
        JObj::LAccess(a) => Some(LObj::Other(Rc::new(a))),
        _ => None,
    })
}

/// A `Seq<Object>` held by a logic variable (the result of the `query` instruction).
#[derive(Default)]
pub struct LogicSeq(pub std::cell::RefCell<Vec<LObj>>);
