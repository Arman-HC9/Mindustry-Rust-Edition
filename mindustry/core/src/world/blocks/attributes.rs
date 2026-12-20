// port of: Mindustry-160.8/core/src/mindustry/world/blocks/Attributes.java

use std::fmt;

use arc_core::rt::java::float_to_string;
use arc_core::rt::reflect::Value;
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;

use crate::world::meta::attribute::Attribute;

#[derive(Clone)]
pub struct Attributes {
    arr: Vec<f32>,
}

impl Default for Attributes {
    fn default() -> Self {
        Self::new()
    }
}

impl Attributes {
    pub fn new() -> Self {
        Attributes { arr: vec![0.0; Attribute::all().len()] }
    }

    pub fn clear(&mut self) {
        self.arr.fill(0.0);
    }

    pub fn get(&mut self, attr: &Attribute) -> f32 {
        self.check();
        self.arr[attr.id as usize]
    }

    pub fn set(&mut self, attr: &Attribute, value: f32) {
        self.check();
        self.arr[attr.id as usize] = value;
    }

    /// `add(Attributes other)`
    pub fn add(&mut self, other: &mut Attributes) {
        self.check();
        other.check();
        for i in 0..self.arr.len() {
            self.arr[i] += other.arr[i];
        }
    }

    /// `add(Attributes other, float scl)`
    pub fn add_scl(&mut self, other: &mut Attributes, scl: f32) {
        self.check();
        other.check();
        for i in 0..self.arr.len() {
            self.arr[i] += other.arr[i] * scl;
        }
    }

    fn check(&mut self) {
        let len = Attribute::all().len();
        if self.arr.len() != len {
            self.arr.resize(len, 0.0);
        }
    }
}

impl JsonSerializable for Attributes {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        self.check();
        for at in Attribute::all() {
            if self.arr[at.id as usize] != 0.0 {
                json.write_value_named(&at.name, &Value::Float(self.arr[at.id as usize]))?;
            }
        }
        Ok(())
    }

    fn read(&mut self, _json: &mut Json, data: &JsonValue) -> JResult<()> {
        self.check();
        for at in Attribute::all() {
            self.arr[at.id as usize] = data.get_float_or(&at.name, 0.0);
        }
        Ok(())
    }
}

impl fmt::Display for Attributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut res = String::from("Attributes{");
        let mut any = false;
        for (i, v) in self.arr.iter().enumerate() {
            if *v != 0.0 {
                res.push_str(&format!("{}: {}, ", Attribute::all()[i], float_to_string(*v)));
                any = true;
            }
        }
        if any {
            res.truncate(res.len() - 2);
        }
        res.push('}');
        f.write_str(&res)
    }
}

/// `mindustry.world.blocks.Attributes` for reflection (JsonSerializable).
pub static ATTRIBUTES_CLASS: arc_core::rt::reflect::Class = arc_core::rt::reflect::Class {
    new_instance: Some(|| arc_core::rt::reflect::Value::obj(Attributes::default())),
    ..arc_core::rt::reflect::Class::plain("mindustry.world.blocks.Attributes", Some(&arc_core::rt::reflect::OBJECT))
};

impl arc_core::rt::reflect::Reflect for Attributes {
    fn get_class(&self) -> &'static arc_core::rt::reflect::Class {
        &ATTRIBUTES_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }
}

impl arc_core::rt::reflect::ClassOf for Attributes {
    const CLASS: &'static arc_core::rt::reflect::Class = &ATTRIBUTES_CLASS;
}

impl arc_core::rt::reflect::ToValue for Attributes {
    fn to_value(&self) -> arc_core::rt::reflect::Value {
        arc_core::rt::reflect::Value::obj(self.clone())
    }
}

impl arc_core::rt::reflect::FromValue for Attributes {
    fn from_value(v: &arc_core::rt::reflect::Value) -> Self {
        match v {
            arc_core::rt::reflect::Value::Obj(o) => o.borrow().downcast_ref::<Attributes>().expect("ClassCastException").clone(),
            _ => panic!("IllegalArgumentException: expected Attributes"),
        }
    }
}
