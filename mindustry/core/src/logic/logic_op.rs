// port of: Mindustry-160.8/core/src/mindustry/logic/LogicOp.java

//! Port notes: the per-constant lambdas are `match` arms ([`LogicOp::function2`], [`LogicOp::function1`],
//! [`LogicOp::obj_function2`]); `java.lang.Math` is `StrictMath` (`rt::fdlibm`), `(long)` casts saturate like Java.

use arc_core::math::angles::Angles;
use arc_core::math::mathf::{self, java_dmax, java_dmin, Mathf};
use arc_core::rt::fdlibm;
use arc_core::rt::java::{lushr, math_round_d};
use arc_core::util::noise::simplex::Simplex;

use crate::logic::global_vars::GlobalVars;
use crate::logic::l_var::{obj_eq, LObj};

arc_core::java_enum! {
    pub enum LogicOp {
        add,
        sub,
        mul,
        div,
        idiv,
        r#mod,
        emod,
        pow,
        equal,
        notEqual,
        land,
        lessThan,
        lessThanEq,
        greaterThan,
        greaterThanEq,
        strictEqual,
        shl,
        shr,
        ushr,
        or,
        and,
        xor,
        not,
        max,
        min,
        angle,
        angleDiff,
        len,
        noise,
        abs,
        sign,
        log,
        logn,
        log10,
        floor,
        ceil,
        round,
        sqrt,
        rand,
        sin,
        cos,
        tan,
        asin,
        acos,
        atan,
    }
}

/// `Math.signum(double)`
fn signum(d: f64) -> f64 {
    if d == 0.0 || d.is_nan() { d } else { 1f64.copysign(d) }
}

fn b(v: bool) -> f64 {
    if v { 1.0 } else { 0.0 }
}

impl LogicOp {
    /// `all`
    pub const all: &'static [LogicOp] = <LogicOp as arc_core::rt::java::JavaEnum>::ALL;

    /// `symbol`
    pub fn symbol(self) -> &'static str {
        use LogicOp::*;
        match self {
            add => "+",
            sub => "-",
            mul => "*",
            div => "/",
            idiv => "//",
            r#mod => "%",
            emod => "%%",
            pow => "^",
            equal => "==",
            notEqual => "not",
            land => "and",
            lessThan => "<",
            lessThanEq => "<=",
            greaterThan => ">",
            greaterThanEq => ">=",
            strictEqual => "===",
            shl => "<<",
            shr => ">>",
            ushr => ">>>",
            or => "or",
            and => "b-and",
            xor => "xor",
            not => "flip",
            max => "max",
            min => "min",
            angle => "angle",
            angleDiff => "anglediff",
            len => "len",
            noise => "noise",
            abs => "abs",
            sign => "sign",
            log => "log",
            logn => "logn",
            log10 => "log10",
            floor => "floor",
            ceil => "ceil",
            round => "round",
            sqrt => "sqrt",
            rand => "rand",
            sin => "sin",
            cos => "cos",
            tan => "tan",
            asin => "asin",
            acos => "acos",
            atan => "atan",
        }
    }

    /// `unary`: the operation takes one argument (`function1`).
    pub fn unary(self) -> bool {
        use LogicOp::*;
        matches!(self, not | abs | sign | log | log10 | floor | ceil | round | sqrt | rand | sin | cos | tan | asin | acos | atan)
    }

    /// `func`: shown as a function in the editor.
    pub fn func(self) -> bool {
        use LogicOp::*;
        matches!(self, max | min | angle | angleDiff | len | noise)
    }

    /// `function2.get(a, b)` (`None`: `function2` is null for unary operations)
    pub fn function2(self, a: f64, b_: f64) -> Option<f64> {
        use LogicOp::*;
        Some(match self {
            add => a + b_,
            sub => a - b_,
            mul => a * b_,
            div => a / b_,
            idiv => (a / b_).floor(),
            r#mod => a % b_,
            emod => ((a % b_) + b_) % b_,
            pow => fdlibm::pow(a, b_),
            equal => b((a - b_).abs() < 0.000001),
            // `abs(a - b) < 0.000001 ? 0 : 1`: NaN gives 1
            notEqual => b(!((a - b_).abs() < 0.000001)),
            land => b(a != 0.0 && b_ != 0.0),
            lessThan => b(a < b_),
            lessThanEq => b(a <= b_),
            greaterThan => b(a > b_),
            greaterThanEq => b(a >= b_),
            // this lambda is not actually used
            strictEqual => 0.0,
            shl => (a as i64).wrapping_shl(b_ as i64 as u32) as f64,
            shr => (a as i64).wrapping_shr(b_ as i64 as u32) as f64,
            ushr => lushr(a as i64, b_ as i64 as i32) as f64,
            or => ((a as i64) | (b_ as i64)) as f64,
            and => ((a as i64) & (b_ as i64)) as f64,
            xor => ((a as i64) ^ (b_ as i64)) as f64,
            max => java_dmax(a, b_),
            min => java_dmin(a, b_),
            angle => Angles::angle_origin(a as f32, b_ as f32) as f64,
            angleDiff => Angles::angle_dist(a as f32, b_ as f32) as f64,
            len => Mathf::len(a as f32, b_ as f32) as f64,
            noise => Simplex::raw2d(0, a, b_),
            logn => fdlibm::log(a) / fdlibm::log(b_),
            _ => return None,
        })
    }

    /// `function1.get(a)` (`None`: `function1` is null for binary operations)
    pub fn function1(self, a: f64) -> Option<f64> {
        use LogicOp::*;
        Some(match self {
            not => !(a as i64) as f64,
            abs => a.abs(),
            sign => signum(a),
            log => fdlibm::log(a),
            log10 => fdlibm::log10(a),
            floor => a.floor(),
            ceil => a.ceil(),
            round => math_round_d(a) as f64,
            sqrt => fdlibm::sqrt(a),
            rand => GlobalVars::with_rand(|r| r.next_double()) * a,
            sin => fdlibm::sin(a * mathf::doubleDegRad),
            cos => fdlibm::cos(a * mathf::doubleDegRad),
            tan => fdlibm::tan(a * mathf::doubleDegRad),
            asin => fdlibm::asin(a) * mathf::doubleRadDeg,
            acos => fdlibm::acos(a) * mathf::doubleRadDeg,
            atan => fdlibm::atan(a) * mathf::doubleRadDeg,
            _ => return None,
        })
    }

    /// `objFunction2.get(a, b)` (`None`: only `equal` and `notEqual` have one)
    pub fn obj_function2(self, a: Option<&LObj>, b_: Option<&LObj>) -> Option<f64> {
        match self {
            LogicOp::equal => Some(b(obj_eq(a, b_))),
            LogicOp::notEqual => Some(b(!obj_eq(a, b_))),
            _ => None,
        }
    }

    /// `objFunction2 != null`
    pub fn has_obj_function2(self) -> bool {
        matches!(self, LogicOp::equal | LogicOp::notEqual)
    }

    /// `toString()`
    pub fn to_string_(self) -> &'static str {
        self.symbol()
    }
}
