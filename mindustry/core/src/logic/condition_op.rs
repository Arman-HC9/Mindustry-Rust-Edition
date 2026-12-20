// port of: Mindustry-160.8/core/src/mindustry/logic/ConditionOp.java

use crate::logic::l_var::{obj_eq, LVar, LObj};

arc_core::java_enum! {
    pub enum ConditionOp {
        equal,
        notEqual,
        lessThan,
        lessThanEq,
        greaterThan,
        greaterThanEq,
        strictEqual,
        always,
    }
}

impl ConditionOp {
    /// `all`
    pub const all: &'static [ConditionOp] = <ConditionOp as arc_core::rt::java::JavaEnum>::ALL;

    /// `symbol`
    pub fn symbol(self) -> &'static str {
        match self {
            ConditionOp::equal => "==",
            ConditionOp::notEqual => "not",
            ConditionOp::lessThan => "<",
            ConditionOp::lessThanEq => "<=",
            ConditionOp::greaterThan => ">",
            ConditionOp::greaterThanEq => ">=",
            ConditionOp::strictEqual => "===",
            ConditionOp::always => "always",
        }
    }

    /// `function.get(a, b)`
    pub fn function(self, a: f64, b: f64) -> bool {
        match self {
            ConditionOp::equal => (a - b).abs() < 0.000001,
            ConditionOp::notEqual => (a - b).abs() >= 0.000001,
            ConditionOp::lessThan => a < b,
            ConditionOp::lessThanEq => a <= b,
            ConditionOp::greaterThan => a > b,
            ConditionOp::greaterThanEq => a >= b,
            ConditionOp::strictEqual => false,
            ConditionOp::always => true,
        }
    }

    /// `objFunction.get(a, b)` (`None`: null for the comparison operations)
    pub fn obj_function(self, a: Option<&LObj>, b: Option<&LObj>) -> Option<bool> {
        match self {
            ConditionOp::equal => Some(obj_eq(a, b)),
            ConditionOp::notEqual => Some(!obj_eq(a, b)),
            _ => None,
        }
    }

    /// `test(LVar va, LVar vb)`
    pub fn test(self, va: &LVar, vb: &LVar) -> bool {
        if self == ConditionOp::strictEqual {
            return va.isobj == vb.isobj && ((va.isobj && obj_eq(va.objval.as_ref(), vb.objval.as_ref())) || (!va.isobj && va.numval == vb.numval));
        }
        if va.isobj && vb.isobj {
            // use object function if both are objects
            if let Some(r) = self.obj_function(va.obj(), vb.obj()) {
                return r;
            }
        }
        self.function(va.num(), vb.num())
    }

    /// `toString()`
    pub fn to_string_(self) -> &'static str {
        self.symbol()
    }
}
