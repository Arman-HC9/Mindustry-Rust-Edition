// port of: Mindustry-160.8/core/src/mindustry/game/SpawnGroup.java

//! Port notes: `hashCode` (the identity hash of the unit type) is not needed: no hash collection holds spawn groups.

use std::rc::Rc;

use arc_core::math::mathf::java_fmax;
use arc_core::rt::reflect::{self as r, Class, ClassOf, FromValue, Reflect, ToValue, Value};
use arc_core::struct_::seq::Seq;
use arc_core::util::serialization::json::{JResult, Json, JsonSerializable};
use arc_core::util::serialization::json_value::JsonValue;

use crate::content::status_effects::StatusEffects;
use crate::content::unit_types::UnitTypes;
use crate::ctype::content_type::ContentType;
use crate::game::team::Team;
use crate::gen_::Unitc;
use crate::type_::item_stack::ItemStack;
use crate::type_::status_effect::StatusEffect;
use crate::type_::unit_type::UnitTypeT;
use crate::vars::Vars;

/// A spawn definition of a single unit type or group of unit types for waves.
#[derive(Clone)]
pub struct SpawnGroup {
    /// The unit type spawned (`null` until `UnitTypes` is loaded if constructed with `new_default` early).
    pub type_: Option<&'static dyn UnitTypeT>,
    /// When this spawn should end.
    pub end: i32,
    /// When this spawn should start.
    pub begin: i32,
    /// The spacing, in waves, of spawns.
    pub spacing: i32,
    /// Maximum amount of units that spawn.
    pub max: i32,
    /// Scaling factor for unit count over waves; `never` disables scaling.
    pub unit_scaling: f32,
    /// Shield amount assigned at `begin` wave.
    pub shields: f32,
    /// Shield increase per wave after `begin`.
    pub shield_scaling: f32,
    /// Base number of units to spawn.
    pub unit_amount: i32,
    /// Tile position packed as `Point2.pack(x, y)` to spawn at, or `-1` for all spawns.
    pub spawn: i32,
    /// Optional payloads carried by each spawned unit.
    pub payloads: Option<Seq<&'static dyn UnitTypeT>>,
    /// Status effect applied to spawned units.
    pub effect: Option<&'static StatusEffect>,
    /// Items carried by spawned units.
    pub items: Option<ItemStack>,
    /// Team override for spawned units (`None` uses the wave team).
    pub team: Option<&'static Team>,
}

#[allow(non_upper_case_globals)]
impl SpawnGroup {
    /// Sentinel wave/scaling value (`Integer.MAX_VALUE`).
    pub const never: i32 = i32::MAX;

    /// `SpawnGroup(UnitType type)`
    pub fn new(type_: &'static dyn UnitTypeT) -> Self {
        Self {
            type_: Some(type_),
            ..Self::new_default()
        }
    }

    /// `SpawnGroup()`: for serialization.
    pub fn new_default() -> Self {
        Self {
            type_: UnitTypes::dagger_opt(),
            end: Self::never,
            begin: 0,
            spacing: 1,
            max: 40,
            unit_scaling: Self::never as f32,
            shields: 0.0,
            shield_scaling: 0.0,
            unit_amount: 1,
            spawn: -1,
            payloads: None,
            effect: None,
            items: None,
            team: None,
        }
    }

    /// Returns `type` (`UnitTypes.dagger()` if unset).
    pub fn unit_type(&self) -> &'static dyn UnitTypeT {
        self.type_.unwrap_or_else(UnitTypes::dagger)
    }

    /// `canSpawn(int position)`
    pub fn can_spawn(&self, position: i32) -> bool {
        self.spawn == -1 || self.spawn == position
    }

    /// @return amount of units spawned on a specific wave. (`spacing = 1` when it is 0, like Java)
    /// `getSpawned(int wave)`
    pub fn get_spawned(&mut self, wave: i32) -> i32 {
        if self.spacing == 0 {
            self.spacing = 1;
        }
        if wave < self.begin || wave > self.end || (wave - self.begin) % self.spacing != 0 {
            return 0;
        }

        // `(int)(((wave - begin) / spacing) / unitScaling)`: int division, then float division
        let scaled = arc_core::rt::java::f2i(((wave - self.begin) / self.spacing) as f32 / self.unit_scaling);
        self.unit_amount.wrapping_add(scaled).min(self.max)
    }

    /// @return amount of shields each unit has at a specific wave.
    /// `getShield(int wave)`
    pub fn get_shield(&self, wave: i32) -> f32 {
        java_fmax(self.shields + self.shield_scaling * (wave - self.begin) as f32, 0.0)
    }

    /// Creates a unit, and assigns correct values based on this group's data.
    /// `createUnit(Team team, float x, float y, float rotation, int wave, Cons<Unit> cons)`
    pub fn create_unit_at(
        &self,
        team: &'static Team,
        x: f32,
        y: f32,
        rotation: f32,
        wave: i32,
        cons: Option<&dyn Fn(&Rc<dyn Unitc>)>,
    ) -> Rc<dyn Unitc> {
        let unit = self.unit_type().unit_type().spawn_cons(team, x, y, rotation, cons);

        if let Some(effect) = self.effect {
            unit.apply_duration(effect, 999999.0);
        }

        if let Some(items) = &self.items {
            unit.add_item_amount(items.item, items.amount);
        }

        unit.set_shield(self.get_shield(wave));

        // load up spawn payloads
        if let (Some(payloads), Some(pay)) = (&self.payloads, unit.as_payloadc()) {
            for type_ in payloads.iter() {
                let payload = type_.unit_type().create(unit.team());
                pay.pickup_unit(&payload);
            }
        }

        unit
    }

    /// Creates a unit, and assigns correct values based on this group's data.
    /// `createUnit(Team team, int wave)`
    pub fn create_unit(&self, team: &'static Team, wave: i32) -> Rc<dyn Unitc> {
        self.create_unit_at(team, 0.0, 0.0, 0.0, wave, Some(&|_| {}))
    }

    /// `copy()`
    pub fn copy(&self) -> Self {
        self.clone()
    }
}

impl Default for SpawnGroup {
    fn default() -> Self {
        Self::new_default()
    }
}

fn opt_unit_eq(a: Option<&'static dyn UnitTypeT>, b: Option<&'static dyn UnitTypeT>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => std::ptr::addr_eq(x as *const dyn UnitTypeT, y as *const dyn UnitTypeT),
        (None, None) => true,
        _ => false,
    }
}

fn opt_effect_eq(a: Option<&'static StatusEffect>, b: Option<&'static StatusEffect>) -> bool {
    match (a, b) {
        (Some(x), Some(y)) => std::ptr::eq(x, y),
        (None, None) => true,
        _ => false,
    }
}

impl PartialEq for SpawnGroup {
    fn eq(&self, other: &Self) -> bool {
        use arc_core::rt::java::float_compare;
        let items_eq = match (&self.items, &other.items) {
            (Some(a), Some(b)) => a.equals(Some(b)),
            (None, None) => true,
            _ => false,
        };
        self.end == other.end
            && self.begin == other.begin
            && self.spacing == other.spacing
            && self.max == other.max
            && float_compare(other.unit_scaling, self.unit_scaling) == 0
            && float_compare(other.shields, self.shields) == 0
            && float_compare(other.shield_scaling, self.shield_scaling) == 0
            && self.unit_amount == other.unit_amount
            && opt_unit_eq(self.type_, other.type_)
            && opt_effect_eq(self.effect, other.effect)
            && items_eq
    }
}

impl JsonSerializable for SpawnGroup {
    fn write(&mut self, json: &mut Json) -> JResult<()> {
        if self.type_.is_none() {
            self.type_ = UnitTypes::dagger_opt();
        }
        let ty = self.unit_type();
        json.write_value_named("type", &Value::str(&ty.name))?;
        if self.begin != 0 {
            json.write_value_named("begin", &Value::Int(self.begin))?;
        }
        if self.end != Self::never {
            json.write_value_named("end", &Value::Int(self.end))?;
        }
        if self.spacing != 1 {
            json.write_value_named("spacing", &Value::Int(self.spacing))?;
        }
        if self.max != 40 {
            json.write_value_named("max", &Value::Int(self.max))?;
        }
        if self.unit_scaling != Self::never as f32 {
            json.write_value_named("scaling", &Value::Float(self.unit_scaling))?;
        }
        if self.shields != 0.0 {
            json.write_value_named("shields", &Value::Float(self.shields))?;
        }
        if self.shield_scaling != 0.0 {
            json.write_value_named("shieldScaling", &Value::Float(self.shield_scaling))?;
        }
        if self.unit_amount != 1 {
            json.write_value_named("amount", &Value::Int(self.unit_amount))?;
        }
        if let Some(effect) = self.effect {
            json.write_value_named("effect", &Value::str(&effect.name))?;
        }
        if self.spawn != -1 {
            json.write_value_named("spawn", &Value::Int(self.spawn))?;
        }
        if let Some(payloads) = &self.payloads {
            if !payloads.is_empty() {
                json.write_array_start_named("payloads")?;
                for p in payloads.iter() {
                    json.write_value(&Value::str(&p.name))?;
                }
                json.write_array_end()?;
            }
        }
        if let Some(items) = &self.items {
            if items.amount > 0 {
                json.write_value_named_typed("items", &items.to_value(), Some(<ItemStack as ClassOf>::CLASS), None)?;
            }
        }
        if let Some(team) = self.team {
            json.write_value_named("team", &Value::Int(team.id))?;
        }
        Ok(())
    }

    fn read(&mut self, json: &mut Json, json_data: &JsonValue) -> JResult<()> {
        let type_name = json_data.get_string_or("type", "dagger").unwrap_or_default();
        let type_name = crate::io::versions::legacy_io::unit_map().get_or(&type_name, &type_name).to_string();
        let unit = Vars::content()
            .get_by_name(ContentType::unit, Some(&type_name))
            .and_then(|c| c.find_class::<crate::type_::unit_type::UnitType>())
            .map(|u| u.this());
        self.type_ = match unit {
            Some(u) if !u.internal.get() => Some(u),
            _ => UnitTypes::dagger_opt(),
        };
        self.begin = json_data.get_int_or("begin", 0);
        self.end = json_data.get_int_or("end", Self::never);
        self.spacing = json_data.get_int_or("spacing", 1);
        self.max = json_data.get_int_or("max", 40);
        self.unit_scaling = json_data.get_float_or("scaling", Self::never as f32);
        self.shields = json_data.get_float_or("shields", 0.0);
        self.shield_scaling = json_data.get_float_or("shieldScaling", 0.0);
        self.unit_amount = json_data.get_int_or("amount", 1);
        self.spawn = json_data.get_int_or("spawn", -1);
        if json_data.has("payloads") {
            let mut seq = Seq::new();
            for entry in json_data.get("payloads").unwrap().iter() {
                if let Some(name) = entry.as_string() {
                    // `.map(content::unit).removeAll(t -> t == null)`
                    if let Some(u) = Vars::content()
                        .get_by_name(ContentType::unit, Some(&name))
                        .and_then(|c| c.find_class::<crate::type_::unit_type::UnitType>())
                    {
                        seq.add(u.this());
                    }
                }
            }
            self.payloads = Some(seq);
        }
        if let Some(items_val) = json_data.get("items") {
            let v = json.read_value(Some(<ItemStack as ClassOf>::CLASS), Some(&items_val))?;
            self.items = Some(ItemStack::from_value(&v));
        }
        if let Some(team) = json_data.get("team") {
            self.team = Some(Team::get(team.as_int()));
        }

        // old boss effect ID
        let effect = json_data.get("effect");
        if effect.as_ref().is_some_and(|e| e.is_number()) && json_data.get_int_or("effect", -1) == 8 {
            self.effect = Some(StatusEffects::boss());
        } else {
            let name = match &effect {
                Some(e) if e.is_string() => json_data.get_string_or("effect", "none").unwrap_or_default(),
                _ => "none".to_string(),
            };
            self.effect = Vars::content().get_by_name(ContentType::status, Some(&name)).and_then(|c| c.find_class::<StatusEffect>());
        }
        Ok(())
    }
}

pub static SPAWN_GROUP_CLASS: Class = Class {
    new_instance: Some(|| Value::obj(SpawnGroup::default())),
    ..Class::plain("mindustry.game.SpawnGroup", Some(&r::OBJECT))
};

impl Reflect for SpawnGroup {
    fn get_class(&self) -> &'static Class {
        &SPAWN_GROUP_CLASS
    }

    fn as_json_serializable(&mut self) -> Option<&mut dyn JsonSerializable> {
        Some(self)
    }

    fn java_equals(&self, other: &dyn Reflect) -> bool {
        other.as_any().downcast_ref::<SpawnGroup>().is_some_and(|o| self == o)
    }
}

impl ClassOf for SpawnGroup {
    const CLASS: &'static Class = &SPAWN_GROUP_CLASS;
}

impl ToValue for SpawnGroup {
    fn to_value(&self) -> Value {
        Value::obj(self.clone())
    }
}

impl FromValue for SpawnGroup {
    fn from_value(v: &Value) -> Self {
        match v {
            Value::Obj(o) => o.borrow().downcast_ref::<SpawnGroup>().expect("ClassCastException").clone(),
            _ => panic!("IllegalArgumentException: expected SpawnGroup"),
        }
    }
}
