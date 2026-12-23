// port of: Mindustry-160.8/core/src/mindustry/logic/LExecutor.java

//! Port notes: logic variables are shared `LVarRef`s (the Java objects are shared between the instructions and the
//! executor); instructions are `Rc<dyn LInstruction>` with interior mutability for their own state; the text buffer is
//! UTF-16 like the Java `StringBuilder`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::math::geom::position::Position;
use arc_core::math::mathf::Mathf;
use arc_core::rt::java::{double_to_string, math_round_d};
use arc_core::struct_::int_set::IntSet;
use arc_core::util::align::Align;
use arc_core::util::time::Time;

use crate::ctype::content::ContentExt;
use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::map_objectives::MarkerRef;
use crate::game::team::Team;
use crate::gen_::{Buildingc, Entityc};
use crate::io::type_io::JObj;
use crate::logic::condition_op::ConditionOp;
use crate::logic::l_access::LAccess;
use crate::logic::l_assembler::LAssembler;
use crate::logic::l_marker_control::LMarkerControl;
use crate::logic::l_var::{obj_eq, LObj, LVarRef};
use crate::logic::logic_op::LogicOp;
use crate::logic::senseable::{Senseable, Sensed};
use crate::vars::Vars;
use crate::world::blocks::logic::logic_block::LogicBuild;

thread_local! {
    /// `unitTimeouts`: yes, this is a minor memory leak, but it's probably not significant enough to matter
    static UNIT_TIMEOUTS: RefCell<HashMap<i32, f32>> = RefCell::new(HashMap::new());
    /// `maxInstructions`
    static MAX_INSTRUCTIONS: Cell<i32> = const { Cell::new(1000) };
}

/// `LExecutor.LInstruction`
pub trait LInstruction {
    /// `run(LExecutor exec)`
    fn run(&self, exec: &mut LExecutor);

    /// `instanceof WaitI`
    fn as_wait(&self) -> Option<&WaitI> {
        None
    }

    /// `instanceof SetI`
    fn as_set(&self) -> Option<&SetI> {
        None
    }

    /// `instanceof PrintI`
    fn as_print(&self) -> Option<&PrintI> {
        None
    }
}

/// `LExecutor`
pub struct LExecutor {
    pub instructions: Vec<Rc<dyn LInstruction>>,
    /// Non-constant variables used for network sync
    pub vars: Vec<LVarRef>,

    pub counter: Option<LVarRef>,
    pub unit: Option<LVarRef>,
    pub thisv: Option<LVarRef>,
    pub ipt: Option<LVarRef>,
    pub query_result: Option<LVarRef>,

    pub binds: Option<Vec<i32>>,
    pub yield_: bool,
    pub stop: bool,

    pub graphics_buffer: Vec<i64>,
    pub text_buffer: Vec<u16>,
    pub links: Vec<Rc<dyn Buildingc>>,
    /// the processor building (`LogicBuild`), weak: the building owns its executor
    pub build: Option<std::rc::Weak<dyn Buildingc>>,
    pub link_ids: IntSet,
    pub team: &'static Team,
    pub privileged: bool,
    /// maps variable name to index in vars; lazily initialized
    name_map: Option<HashMap<String, i32>>,
}

impl LExecutor {
    pub const maxGraphicsBuffer: i32 = 256;
    pub const maxDisplayBuffer: i32 = 1024;
    pub const maxTextBuffer: i32 = 400;

    /// `maxInstructions`
    pub fn max_instructions() -> i32 {
        MAX_INSTRUCTIONS.with(|m| m.get())
    }

    /// `maxInstructions = value`
    pub fn set_max_instructions(value: i32) {
        MAX_INSTRUCTIONS.with(|m| m.set(value));
    }

    /// `LExecutor()`
    pub fn new() -> LExecutor {
        LExecutor {
            instructions: Vec::new(),
            vars: Vec::new(),
            counter: None,
            unit: None,
            thisv: None,
            ipt: None,
            query_result: None,
            binds: None,
            yield_: false,
            stop: false,
            graphics_buffer: Vec::new(),
            text_buffer: Vec::new(),
            links: Vec::new(),
            build: None,
            link_ids: IntSet::new(),
            team: Team::derelict(),
            privileged: false,
            name_map: None,
        }
    }

    /// `Events.on(ResetEvent.class, e -> unitTimeouts.clear())`
    pub fn clear_unit_timeouts() {
        UNIT_TIMEOUTS.with(|t| t.borrow_mut().clear());
    }

    /// `runLogicScript(String code)`
    pub fn run_logic_script(code: Option<&str>) {
        Self::run_logic_script_full(code, 100_000, false);
    }

    /// `runLogicScript(String code, int maxInstructions, boolean loop)`
    pub fn run_logic_script_full(code: Option<&str>, max_instructions: i32, loop_: bool) {
        let Some(code) = code else { return };
        if code.is_empty() {
            return;
        }

        let mut executor = LExecutor::new();
        executor.privileged = true;

        // assembler has no variables, all the standard ones are null
        let assembled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| LAssembler::assemble(code, true)));
        match assembled {
            Ok(asm) => executor.load(&asm),
            Err(_) => return,
        }

        // executions are limited to prevent a game freeze
        for _ in 1..max_instructions {
            let counter = executor.counter.as_ref().unwrap().borrow().numval;
            if (!loop_ && counter >= executor.instructions.len() as f64 || counter < 0.0) || executor.yield_ {
                break;
            }
            executor.run_once();
        }
    }

    /// `timeoutDone(Unit unit, float delay)`
    pub fn timeout_done(&self, unit_id: i32, delay: f32) -> bool {
        let last = UNIT_TIMEOUTS.with(|t| t.borrow().get(&unit_id).copied().unwrap_or(0.0));
        Time::get().time >= last + delay
    }

    /// `updateTimeout(Unit unit)`
    pub fn update_timeout(&self, unit_id: i32) {
        UNIT_TIMEOUTS.with(|t| t.borrow_mut().insert(unit_id, Time::get().time));
    }

    /// `initialized()`
    pub fn initialized(&self) -> bool {
        !self.instructions.is_empty()
    }

    /// Runs a single instruction.
    /// `runOnce()`
    pub fn run_once(&mut self) {
        let counter = self.counter.clone().expect("NullPointerException: counter");
        // reset to start
        {
            let mut c = counter.borrow_mut();
            if c.numval >= self.instructions.len() as f64 || c.numval < 0.0 {
                c.numval = 0.0;
            }
        }

        let index = counter.borrow().numval;
        if index < self.instructions.len() as f64 {
            let ins = {
                let mut c = counter.borrow_mut();
                c.isobj = false;
                let i = c.numval as i32;
                c.numval += 1.0;
                self.instructions[i as usize].clone()
            };
            ins.run(self);
        }
    }

    /// Loads with a specified assembler. Resets all variables.
    /// `load(LAssembler builder)`
    pub fn load(&mut self, builder: &LAssembler) {
        self.stop = false;
        self.text_buffer.clear();
        self.graphics_buffer.clear();
        self.name_map = None;
        // retain constants that are links, which, by convention, don't start with @ (builtin) or _ (numeric constant)
        self.vars = builder
            .vars
            .borrow()
            .values()
            .filter(|v| {
                let v = v.borrow();
                let first = v.name.chars().next();
                !v.constant || (first != Some('_') && first != Some('@'))
            })
            .cloned()
            .collect();
        for (i, v) in self.vars.iter().enumerate() {
            v.borrow_mut().id = i as i32;
        }

        self.instructions = builder.instructions.borrow().clone();
        self.counter = builder.get_var("@counter");
        self.unit = builder.get_var("@unit");
        self.thisv = builder.get_var("@this");
        let ipt = self.build.as_ref().and_then(|b| b.upgrade()).and_then(|b| b.find_class::<LogicBuild>().map(|l| l.ipt.get())).unwrap_or(0);
        self.ipt = Some(builder.put_const_num("@ipt", ipt as f64));
        if builder.privileged.get() {
            self.query_result = Some(builder.put_const_obj("@queries", None));
        }
    }

    /// `optionalVar(String name)`
    pub fn optional_var(&mut self, name: &str) -> Option<LVarRef> {
        if self.name_map.is_none() {
            let mut map = HashMap::new();
            for (i, v) in self.vars.iter().enumerate() {
                map.insert(v.borrow().name.clone(), i as i32);
            }
            self.name_map = Some(map);
        }
        let index = self.name_map.as_ref().unwrap().get(name).copied().unwrap_or(-1);
        self.optional_var_index(index)
    }

    /// @return a Var from this processor. May be null if out of bounds.
    /// `optionalVar(int index)`
    pub fn optional_var_index(&self, index: i32) -> Option<LVarRef> {
        if index < 0 || index as usize >= self.vars.len() { None } else { Some(self.vars[index as usize].clone()) }
    }

    /// `counter`
    pub fn counter(&self) -> &LVarRef {
        self.counter.as_ref().expect("NullPointerException: counter")
    }
}

impl LExecutor {
    /// `logicExplosion(Team team, float x, float y, float radius, float damage, boolean air, boolean ground, boolean pierce, boolean effect)`
    #[mindustry_attrs::remote(called = server, unreliable, packet = "LogicExplosionCallPacket")]
    #[allow(clippy::too_many_arguments)]
    pub fn logic_explosion(team: Option<&'static Team>, x: f32, y: f32, radius: f32, damage: f32, air: bool, ground: bool, pierce: bool, effect: bool) {
        if damage < 0.0 {
            return;
        }

        crate::entities::damage::Damage::damage_source(team, x, y, radius, damage, pierce, air, ground, true, None);
        if effect {
            if pierce {
                crate::content::fx::Fx::spawn_shockwave().at_rot(x, y, crate::core::world::World::conv(radius));
            } else {
                crate::content::fx::Fx::dynamic_explosion().at_rot(x, y, crate::core::world::World::conv(radius) / 8.0);
            }
        }
    }

    /// `setFlag(String flag, boolean add)`
    #[mindustry_attrs::remote(called = server, packet = "SetFlagCallPacket")]
    pub fn set_flag(flag: Option<String>, add: bool) {
        let Some(flag) = flag else { return };
        if add {
            Vars::state().rules.objective_flags.add(flag);
        } else {
            Vars::state().rules.objective_flags.remove(&flag);
        }
    }
}

impl Default for LExecutor {
    fn default() -> Self {
        Self::new()
    }
}

/// `Math.round(value)` printed like `StringBuilder.append(long)`.
fn round_str(value: f64) -> String {
    math_round_d(value).to_string()
}

/// `Math.abs(value.numval - Math.round(value.numval)) < 0.00001`: display the integer version when possible
fn is_integral(numval: f64) -> bool {
    (numval - math_round_d(numval) as f64).abs() < 0.00001
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

pub struct SetI {
    pub from: LVarRef,
    pub to: LVarRef,
}

impl SetI {
    pub fn new(from: LVarRef, to: LVarRef) -> SetI {
        SetI { from, to }
    }
}

impl LInstruction for SetI {
    fn as_set(&self) -> Option<&SetI> {
        Some(self)
    }

    fn run(&self, _exec: &mut LExecutor) {
        if !self.to.borrow().constant {
            let from = self.from.borrow().clone();
            self.to.borrow_mut().set(&from);
        }
    }
}

pub struct OpI {
    pub op: LogicOp,
    pub a: LVarRef,
    pub b: LVarRef,
    pub dest: LVarRef,
}

impl OpI {
    pub fn new(op: LogicOp, a: LVarRef, b: LVarRef, dest: LVarRef) -> OpI {
        OpI { op, a, b, dest }
    }
}

impl LInstruction for OpI {
    fn run(&self, _exec: &mut LExecutor) {
        let value = {
            let a = self.a.borrow();
            let b = self.b.borrow();
            if self.op == LogicOp::strictEqual {
                if a.isobj == b.isobj && ((a.isobj && obj_eq(a.objval.as_ref(), b.objval.as_ref())) || (!a.isobj && a.numval == b.numval)) { 1.0 } else { 0.0 }
            } else if self.op.unary() {
                self.op.function1(a.num()).expect("function1")
            } else if self.op.has_obj_function2() && a.isobj && b.isobj {
                // use object function if both are objects
                self.op.obj_function2(a.obj(), b.obj()).expect("objFunction2")
            } else {
                // otherwise use the numeric function
                self.op.function2(a.num(), b.num()).expect("function2")
            }
        };
        self.dest.borrow_mut().setnum(value);
    }
}

pub struct SelectI {
    pub op: ConditionOp,
    pub result: LVarRef,
    pub comp0: LVarRef,
    pub comp1: LVarRef,
    pub a: LVarRef,
    pub b: LVarRef,
}

impl SelectI {
    pub fn new(op: ConditionOp, result: LVarRef, comp0: LVarRef, comp1: LVarRef, a: LVarRef, b: LVarRef) -> SelectI {
        SelectI { op, result, comp0, comp1, a, b }
    }
}

impl LInstruction for SelectI {
    fn run(&self, _exec: &mut LExecutor) {
        if self.result.borrow().constant {
            return;
        }
        let pick = self.op.test(&self.comp0.borrow(), &self.comp1.borrow());
        let src = if pick { self.a.borrow().clone() } else { self.b.borrow().clone() };
        self.result.borrow_mut().set(&src);
    }
}

pub struct EndI;

impl LInstruction for EndI {
    fn run(&self, exec: &mut LExecutor) {
        exec.counter().borrow_mut().numval = exec.instructions.len() as f64;
    }
}

pub struct NoopI;

impl LInstruction for NoopI {
    fn run(&self, _exec: &mut LExecutor) {}
}

pub struct PrintI {
    pub value: LVarRef,
}

impl PrintI {
    pub fn new(value: LVarRef) -> PrintI {
        PrintI { value }
    }

    /// `toString(Object obj)`
    pub fn to_string(obj: Option<&LObj>) -> String {
        match obj {
            None => "null".to_string(),
            Some(LObj::Str(s)) => s.to_string(),
            Some(LObj::Content(c)) => match c.as_mappable() {
                Some(m) => m.name.clone(),
                None => "[content]".to_string(),
            },
            Some(LObj::Building(b)) => b.block().name.clone(),
            Some(LObj::Entity(e)) => match e.as_unitc() {
                Some(u) => u.type_().name.clone(),
                None => "[object]".to_string(),
            },
            Some(LObj::Team(t)) => t.name.borrow().clone(),
            Some(LObj::Other(o)) => match o.downcast_ref::<LAccess>() {
                Some(a) => a.name().to_string(),
                None => "[object]".to_string(),
            },
        }
    }
}

impl LInstruction for PrintI {
    fn as_print(&self) -> Option<&PrintI> {
        Some(self)
    }

    fn run(&self, exec: &mut LExecutor) {
        if exec.text_buffer.len() as i32 >= LExecutor::maxTextBuffer {
            return;
        }

        let value = self.value.borrow();
        if value.isobj {
            let str_value = utf16(&Self::to_string(value.objval.as_ref()));

            let room = (LExecutor::maxTextBuffer - exec.text_buffer.len() as i32) as usize;
            let n = str_value.len().min(room);
            exec.text_buffer.extend_from_slice(&str_value[..n]);
        } else {
            // display integer version when possible
            if is_integral(value.numval) {
                exec.text_buffer.extend(utf16(&round_str(value.numval)));
            } else {
                exec.text_buffer.extend(utf16(&double_to_string(value.numval)));
            }
        }
    }
}

pub struct PrintCharI {
    pub value: LVarRef,
}

impl PrintCharI {
    pub fn new(value: LVarRef) -> PrintCharI {
        PrintCharI { value }
    }
}

impl LInstruction for PrintCharI {
    fn run(&self, exec: &mut LExecutor) {
        if exec.text_buffer.len() as i32 >= LExecutor::maxTextBuffer {
            return;
        }
        let value = self.value.borrow();
        if value.isobj {
            if let Some(LObj::Content(c)) = &value.objval {
                if let Some(content) = c.as_unlockable() {
                    exec.text_buffer.push(content.emoji_char() as u16);
                }
            }
            return;
        }

        exec.text_buffer.push(value.numval.floor() as i64 as u16);
    }
}

pub struct FormatI {
    pub value: LVarRef,
}

impl FormatI {
    pub fn new(value: LVarRef) -> FormatI {
        FormatI { value }
    }
}

impl LInstruction for FormatI {
    fn run(&self, exec: &mut LExecutor) {
        let mut placeholder_index: i32 = -1;
        let mut placeholder_number = 10;

        let buf = &exec.text_buffer;
        for i in 0..buf.len() {
            if buf[i] == '{' as u16 && buf.len() - i > 2 {
                let num_char = buf[i + 1];

                if num_char >= '0' as u16 && num_char <= '9' as u16 && buf[i + 2] == '}' as u16 && ((num_char - '0' as u16) as i32) < placeholder_number {
                    placeholder_number = (num_char - '0' as u16) as i32;
                    placeholder_index = i as i32;
                }
            }
        }

        if placeholder_index == -1 {
            return;
        }
        let at = placeholder_index as usize;

        let value = self.value.borrow();
        let replacement = if value.isobj {
            utf16(&PrintI::to_string(value.objval.as_ref()))
        } else if is_integral(value.numval) {
            // display integer version when possible
            utf16(&round_str(value.numval))
        } else {
            utf16(&double_to_string(value.numval))
        };
        exec.text_buffer.splice(at..at + 3, replacement);

        if exec.text_buffer.len() as i32 > LExecutor::maxTextBuffer {
            exec.text_buffer.truncate(LExecutor::maxTextBuffer as usize);
        }
    }
}

pub struct PrintFlushI {
    pub target: LVarRef,
}

impl PrintFlushI {
    pub fn new(target: LVarRef) -> PrintFlushI {
        PrintFlushI { target }
    }
}

impl LInstruction for PrintFlushI {
    fn run(&self, exec: &mut LExecutor) {
        let building = self.target.borrow().building();
        if let Some(b) = building {
            if let Some(d) = b.as_printable() {
                if d.printable(exec) {
                    d.print(&mut exec.text_buffer);
                }
            }
        }
        exec.text_buffer.clear();
    }
}

pub struct JumpI {
    pub op: ConditionOp,
    pub value: LVarRef,
    pub compare: LVarRef,
    pub address: i32,
}

impl JumpI {
    pub fn new(op: ConditionOp, value: LVarRef, compare: LVarRef, address: i32) -> JumpI {
        JumpI { op, value, compare, address }
    }
}

impl LInstruction for JumpI {
    fn run(&self, exec: &mut LExecutor) {
        if self.address != -1 && self.op.test(&self.value.borrow(), &self.compare.borrow()) {
            exec.counter().borrow_mut().numval = self.address as f64;
        }
    }
}

pub struct WaitI {
    pub value: LVarRef,
    pub cur_time: Cell<f32>,
}

impl WaitI {
    pub fn new(value: LVarRef) -> WaitI {
        WaitI { value, cur_time: Cell::new(0.0) }
    }
}

impl LInstruction for WaitI {
    fn as_wait(&self) -> Option<&WaitI> {
        Some(self)
    }

    fn run(&self, exec: &mut LExecutor) {
        let v = self.value.borrow().num();
        if v <= 0.0 {
            // Just yield without executing the wait again
            exec.yield_ = true;
            // Start the next wait afresh ('value' might have been modified remotely by a different processor)
            self.cur_time.set(0.0);
        } else if self.cur_time.get() as f64 >= v {
            self.cur_time.set(0.0);
        } else {
            // skip back to self.
            exec.counter().borrow_mut().numval -= 1.0;
            exec.yield_ = true;
            self.cur_time.set(self.cur_time.get() + Time::get().delta / 60.0);
        }
    }
}

pub struct StopI;

impl LInstruction for StopI {
    fn run(&self, exec: &mut LExecutor) {
        // skip back to self.
        exec.counter().borrow_mut().numval -= 1.0;
        exec.yield_ = true;
        exec.stop = true;
    }
}

pub struct LookupI {
    pub dest: LVarRef,
    pub from: LVarRef,
    pub type_: crate::ctype::content_type::ContentType,
}

impl LookupI {
    pub fn new(dest: LVarRef, from: LVarRef, type_: crate::ctype::content_type::ContentType) -> LookupI {
        LookupI { dest, from, type_ }
    }
}

impl LInstruction for LookupI {
    fn run(&self, _exec: &mut LExecutor) {
        let id = self.from.borrow().numi();
        let value = Vars::logic_vars().lookup_content(self.type_, id);
        self.dest.borrow_mut().setobj(value);
    }
}

pub struct PackColorI {
    pub result: LVarRef,
    pub r: LVarRef,
    pub g: LVarRef,
    pub b: LVarRef,
    pub a: LVarRef,
}

impl PackColorI {
    pub fn new(result: LVarRef, r: LVarRef, g: LVarRef, b: LVarRef, a: LVarRef) -> PackColorI {
        PackColorI { result, r, g, b, a }
    }
}

impl LInstruction for PackColorI {
    fn run(&self, _exec: &mut LExecutor) {
        let value = Color::to_double_bits_f(
            Mathf::clamp01(self.r.borrow().numf()),
            Mathf::clamp01(self.g.borrow().numf()),
            Mathf::clamp01(self.b.borrow().numf()),
            Mathf::clamp01(self.a.borrow().numf()),
        );
        self.result.borrow_mut().setnum(value);
    }
}

pub struct UnpackColorI {
    pub r: LVarRef,
    pub g: LVarRef,
    pub b: LVarRef,
    pub a: LVarRef,
    pub value: LVarRef,
}

impl UnpackColorI {
    pub fn new(r: LVarRef, g: LVarRef, b: LVarRef, a: LVarRef, value: LVarRef) -> UnpackColorI {
        UnpackColorI { r, g, b, a, value }
    }
}

impl LInstruction for UnpackColorI {
    fn run(&self, _exec: &mut LExecutor) {
        let mut color = Color::default();
        color.from_double(self.value.borrow().num());
        self.r.borrow_mut().setnum(color.r as f64);
        self.g.borrow_mut().setnum(color.g as f64);
        self.b.borrow_mut().setnum(color.b as f64);
        self.a.borrow_mut().setnum(color.a as f64);
    }
}

pub struct GetLinkI {
    pub output: LVarRef,
    pub index: LVarRef,
}

impl GetLinkI {
    pub fn new(output: LVarRef, index: LVarRef) -> GetLinkI {
        GetLinkI { index, output }
    }
}

impl LInstruction for GetLinkI {
    fn run(&self, exec: &mut LExecutor) {
        let address = self.index.borrow().numi();

        let value = if address >= 0 && (address as usize) < exec.links.len() { Some(LObj::Building(exec.links[address as usize].clone())) } else { None };
        self.output.borrow_mut().setobj(value);
    }
}

pub struct ReadI {
    pub target: LVarRef,
    pub position: LVarRef,
    pub output: LVarRef,
}

impl ReadI {
    pub fn new(target: LVarRef, position: LVarRef, output: LVarRef) -> ReadI {
        ReadI { target, position, output }
    }
}

impl LInstruction for ReadI {
    fn run(&self, exec: &mut LExecutor) {
        let target_obj = self.target.borrow().objval_if_obj();
        if let Some(LObj::Building(b)) = &target_obj {
            if let Some(read) = b.as_readable() {
                if !read.readable(exec) {
                    self.output.borrow_mut().setobj(None);
                    return;
                }
                read.read(&self.position, &self.output);
                return;
            }
        }
        let address = self.position.borrow().numi();
        if let Some(LObj::Str(s)) = &target_obj {
            let units: Vec<u16> = s.encode_utf16().collect();
            let v = if address < 0 || address as usize >= units.len() { f64::NAN } else { units[address as usize] as f64 };
            self.output.borrow_mut().setnum(v);
        } else if let Some(LObj::Other(o)) = &target_obj {
            match o.downcast_ref::<crate::logic::l_var::LogicSeq>() {
                Some(seq) => {
                    let seq = seq.0.borrow();
                    self.output.borrow_mut().setobj(if address < 0 || address as usize >= seq.len() { None } else { Some(seq[address as usize].clone()) });
                }
                None => self.output.borrow_mut().setobj(None),
            }
        } else {
            self.output.borrow_mut().setobj(None);
        }
    }
}

pub struct WriteI {
    pub target: LVarRef,
    pub position: LVarRef,
    pub value: LVarRef,
}

impl WriteI {
    pub fn new(target: LVarRef, position: LVarRef, value: LVarRef) -> WriteI {
        WriteI { target, position, value }
    }
}

impl LInstruction for WriteI {
    fn run(&self, exec: &mut LExecutor) {
        let target_obj = self.target.borrow().objval_if_obj();
        if let Some(LObj::Building(b)) = &target_obj {
            if let Some(write) = b.as_writable() {
                if !write.writable(exec) {
                    return;
                }
                write.write(&self.position, &self.value);
            }
        }
    }
}

pub struct SenseI {
    pub from: LVarRef,
    pub to: LVarRef,
    pub type_: LVarRef,
}

impl SenseI {
    pub fn new(from: LVarRef, to: LVarRef, type_: LVarRef) -> SenseI {
        SenseI { from, to, type_ }
    }
}

impl SenseI {
    /// the `Senseable` branch of `run`: `true` if the value was written
    fn sense_with(
        sense_content: impl Fn(&'static dyn crate::ctype::content::ContentT) -> f64,
        sense_object: impl Fn(LAccess) -> Sensed,
        sense_num: impl Fn(LAccess) -> f64,
        sense: &Option<LObj>,
        sense_access: Option<LAccess>,
        privileged: bool,
        to: &LVarRef,
    ) -> bool {
        if let Some(LObj::Content(co)) = sense {
            to.borrow_mut().setnum(sense_content(*co));
            return true;
        } else if let Some(la) = sense_access {
            if privileged || !la.privileged() {
                match sense_object(la) {
                    // numeric output
                    Sensed::NoSensed => to.borrow_mut().setnum(sense_num(la)),
                    // object output
                    Sensed::Value(obj_out) => to.borrow_mut().setobj(obj_out),
                }
                return true;
            }
        }
        false
    }
}

/// `content instanceof Senseable`
fn senseable_content(c: &'static dyn crate::ctype::content::ContentT) -> Option<&'static dyn Senseable> {
    if let Some(item) = c.find_class::<crate::type_::item::Item>() {
        Some(item)
    } else if let Some(liquid) = c.find_class::<crate::type_::liquid::Liquid>() {
        Some(liquid)
    } else if let Some(block) = c.find_class::<crate::world::block::Block>() {
        Some(block)
    } else {
        c.find_class::<crate::type_::unit_type::UnitType>().map(|u| u as &dyn Senseable)
    }
}

impl LInstruction for SenseI {
    fn run(&self, exec: &mut LExecutor) {
        let target = self.from.borrow().objval_if_obj();
        let sense = self.type_.borrow().objval_if_obj();
        let sense_access = match &sense {
            Some(LObj::Other(o)) => o.downcast_ref::<LAccess>().copied(),
            _ => None,
        };

        if target.is_none() && sense_access == Some(LAccess::dead) {
            self.to.borrow_mut().setnum(1.0);
            return;
        }

        // note that remote units/buildings can be sensed as well
        let sensed = match &target {
            Some(LObj::Building(b)) => Some(Self::sense_with(
                |c| b.sense_content(c),
                |la| b.sense_object(la),
                |la| b.sense(la),
                &sense,
                sense_access,
                exec.privileged,
                &self.to,
            )),
            Some(LObj::Entity(e)) => match e.as_unitc() {
                Some(u) => Some(Self::sense_with(|c| u.sense_content(c), |la| u.sense_object(la), |la| u.sense(la), &sense, sense_access, exec.privileged, &self.to)),
                // bullets are `Senseable` too (`BulletComp.sense`; the default `sense(Content)` is 0 and `senseObject` is `noSensed`)
                None => e.rc_bulletc().map(|b| Self::sense_with(|_| 0.0, |_| Sensed::NoSensed, |la| crate::entities::comp::bullet_comp::BulletComp::sense(&*b, la), &sense, sense_access, exec.privileged, &self.to)),
            },
            Some(LObj::Content(c)) => senseable_content(*c).map(|s| Self::sense_with(|c| s.sense_content(c), |la| s.sense_object(la), |la| s.sense(la), &sense, sense_access, exec.privileged, &self.to)),
            Some(LObj::Team(t)) => Some(Self::sense_with(|c| t.sense_content(c), |la| t.sense_object(la), |la| t.sense(la), &sense, sense_access, exec.privileged, &self.to)),
            _ => None,
        };
        if sensed == Some(true) {
            return;
        }
        if sensed.is_none() && (sense_access == Some(LAccess::size) || sense_access == Some(LAccess::bufferSize)) {
            if let Some(LObj::Str(s)) = &target {
                self.to.borrow_mut().setnum(s.encode_utf16().count() as f64);
                return;
            }
            if let Some(LObj::Other(o)) = &target {
                if let Some(seq) = o.downcast_ref::<crate::logic::l_var::LogicSeq>() {
                    self.to.borrow_mut().setnum(seq.0.borrow().len() as f64);
                    return;
                }
            }
        }

        // unrecognized or unhandled property
        self.to.borrow_mut().setobj(None);
    }
}

pub struct GetFlagI {
    pub result: LVarRef,
    pub flag: LVarRef,
}

impl GetFlagI {
    pub fn new(result: LVarRef, flag: LVarRef) -> GetFlagI {
        GetFlagI { result, flag }
    }
}

impl LInstruction for GetFlagI {
    fn run(&self, _exec: &mut LExecutor) {
        let flag = self.flag.borrow().objval_if_obj();
        if let Some(LObj::Str(s)) = flag {
            let present = Vars::state().rules.objective_flags.contains(&s.to_string());
            self.result.borrow_mut().setbool(present);
        } else {
            self.result.borrow_mut().setobj(None);
        }
    }
}

/// `Entityc` of a logic object, if any.
#[allow(dead_code)]
fn entity_of(obj: &LObj) -> Option<Rc<dyn Entityc>> {
    match obj {
        LObj::Entity(e) => Some(e.clone()),
        LObj::Building(b) => b.rc_entityc(),
        _ => None,
    }
}

#[allow(dead_code)]
fn content_name(c: &dyn crate::ctype::content::ContentT) -> String {
    c.to_string_()
}

/// `UnitBindI`: binds the processor to a unit based on some filters.
pub struct UnitBindI {
    pub type_: LVarRef,
}

impl UnitBindI {
    pub fn new(type_: LVarRef) -> UnitBindI {
        UnitBindI { type_ }
    }
}

impl LInstruction for UnitBindI {
    fn run(&self, exec: &mut LExecutor) {
        if !exec.privileged && !Vars::state().rules.logic_unit_control {
            return;
        }

        let units = Vars::content().units();
        if exec.binds.as_ref().is_none_or(|b| b.len() != units.len()) {
            exec.binds = Some(vec![0; units.len()]);
        }

        let unit_var = exec.unit.clone().expect("NullPointerException: unit");
        let type_obj = self.type_.borrow().objval_if_obj();
        // binding to `null` was previously possible, but was too powerful and exploitable
        let as_type = match &type_obj {
            Some(LObj::Content(c)) => c.find_class::<crate::type_::unit_type::UnitType>().map(|u| u.this()),
            _ => None,
        };
        if let Some(ty) = as_type.filter(|t| t.logic_controllable.get()) {
            let seq = exec.team.data().unit_cache(ty);

            match seq.filter(|s| !s.is_empty()) {
                Some(seq) => {
                    let id = ty.id.get() as usize;
                    let binds = exec.binds.as_mut().unwrap();
                    binds[id] %= seq.len() as i32;
                    if (binds[id] as usize) < seq.len() {
                        // bind to the next unit
                        unit_var.borrow_mut().setconst(seq[binds[id] as usize].rc_entityc().map(LObj::Entity));
                    }
                    binds[id] += 1;
                }
                None => {
                    // no units of this type found
                    unit_var.borrow_mut().setconst(None);
                }
            }
        } else if let Some(u) = match &type_obj {
            Some(LObj::Entity(e)) => e.as_unitc().filter(|u| (std::ptr::eq(u.team(), exec.team) || exec.privileged) && u.type_().logic_controllable.get()).map(|_| e.clone()),
            _ => None,
        } {
            // bind to specific unit object
            unit_var.borrow_mut().setconst(Some(LObj::Entity(u)));
        } else {
            unit_var.borrow_mut().setconst(None);
        }
    }
}

/// `UnitLocateI.Cache`
#[derive(Default)]
struct LocateCache {
    x: Cell<f32>,
    y: Cell<f32>,
    found: Cell<bool>,
    build: RefCell<Option<Rc<dyn Buildingc>>>,
}

/// `UnitLocateI`: uses a unit to find something that may not be in its range.
pub struct UnitLocateI {
    pub locate: crate::logic::l_locate::LLocate,
    pub flag: crate::world::meta::block_flag::BlockFlag,
    pub enemy: LVarRef,
    pub ore: LVarRef,
    pub out_x: LVarRef,
    pub out_y: LVarRef,
    pub out_found: LVarRef,
    pub out_build: LVarRef,
}

impl UnitLocateI {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        locate: crate::logic::l_locate::LLocate,
        flag: crate::world::meta::block_flag::BlockFlag,
        enemy: LVarRef,
        ore: LVarRef,
        out_x: LVarRef,
        out_y: LVarRef,
        out_found: LVarRef,
        out_build: LVarRef,
    ) -> UnitLocateI {
        UnitLocateI { locate, flag, enemy, ore, out_x, out_y, out_found, out_build }
    }
}

/// `UnitControlI.checkLogicAI(LExecutor exec, Object unitObj, boolean control)`
pub fn check_logic_ai(exec: &LExecutor, unit_obj: &Option<LObj>, control: bool) -> Option<Rc<crate::ai::types::logic_ai::LogicAI>> {
    use crate::ai::types::logic_ai::LogicAI;
    let Some(LObj::Entity(e)) = unit_obj else { return None };
    let unit = e.rc_unitc()?;
    let exec_unit = exec.unit.as_ref()?.borrow().objval_if_obj();
    let same_unit = matches!(&exec_unit, Some(LObj::Entity(x)) if Rc::ptr_eq(x, e));
    if unit.is_valid() && same_unit && (std::ptr::eq(unit.team(), exec.team) || exec.privileged) && unit.controller().is_logic_controllable() {
        let ctrl = unit.controller();
        let this_build = exec.thisv.as_ref().and_then(|t| t.borrow().building());
        if let Some(la) = (*ctrl).controller_any().downcast_ref::<LogicAI>().map(|l| l.rc()) {
            *la.controller.borrow_mut() = this_build;
            return Some(la);
        } else if control {
            let la = LogicAI::new();
            *la.controller.borrow_mut() = this_build;

            unit.set_controller(la.clone());
            // clear old state
            unit.set_mine_tile(None);
            unit.clear_building();

            return Some(la);
        }
    }
    None
}

impl LInstruction for UnitLocateI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::logic::l_locate::LLocate;
        use crate::ai::types::logic_ai::LogicAI;

        if !exec.privileged && !Vars::state().rules.logic_unit_control {
            return;
        }

        let unit_obj = exec.unit.as_ref().unwrap().borrow().objval_if_obj();
        let ai = check_logic_ai(exec, &unit_obj, true);

        let unit = match &unit_obj {
            Some(LObj::Entity(e)) => e.rc_unitc(),
            _ => None,
        };
        if let (Some(unit), Some(ai)) = (unit, ai) {
            ai.control_timer.set(LogicAI::logicControlTimeout);

            let key = self as *const Self as usize;
            let cache: Rc<LocateCache> = {
                let mut map = ai.exec_cache.borrow_mut();
                let entry = map.entry(key).or_insert_with(|| Rc::new(LocateCache::default()) as arc_core::rt::java::AnyObj);
                entry.clone().downcast::<LocateCache>().unwrap_or_else(|_| panic!("LocateCache"))
            };

            if ai.check_target_timer(key) {
                let mut res: Option<Rc<crate::world::tile::Tile>> = None;
                let mut build = false;

                match self.locate {
                    LLocate::ore => {
                        if let Some(LObj::Content(c)) = self.ore.borrow().obj() {
                            if let Some(item) = c.find_class::<crate::type_::item::Item>() {
                                res = Vars::indexer().find_closest_ore_unit(&*unit, item);
                            }
                        }
                    }
                    LLocate::building => {
                        let list = if self.enemy.borrow().bool() { Vars::indexer().get_enemy(unit.team(), self.flag) } else { Vars::indexer().get_flagged(unit.team(), self.flag) };
                        let b = arc_core::math::geom::geometry::Geometry::find_closest(unit.x(), unit.y(), list.iter().map(|b| &**b));
                        res = b.map(|b| b.tile());
                        build = true;
                    }
                    LLocate::spawn => {
                        let spawns = Vars::spawner().get_spawns();
                        // `Geometry.findClosest` (the first one on ties)
                        let mut best_tile: Option<Rc<crate::world::tile::Tile>> = None;
                        let mut best_dst = f32::MAX;
                        for t in spawns.iter() {
                            let d = t.dst2_xy(unit.x(), unit.y());
                            if best_tile.is_none() || d < best_dst {
                                best_dst = d;
                                best_tile = Some(t.clone());
                            }
                        }
                        res = best_tile;
                    }
                    LLocate::damaged => {
                        let b = crate::entities::units_class::Units::find_damaged_tile(unit.team(), unit.x(), unit.y());
                        res = b.map(|b| b.tile());
                        build = true;
                    }
                }

                if let Some(res) = res.as_ref().filter(|r| !build || r.build().is_some()) {
                    cache.found.set(true);
                    // set result if found
                    let (rx, ry) = if build {
                        let b = res.build().unwrap();
                        (crate::core::world::World::conv(b.x()), crate::core::world::World::conv(b.y()))
                    } else {
                        (crate::core::world::World::conv(res.worldx()), crate::core::world::World::conv(res.worldy()))
                    };
                    cache.x.set(rx);
                    cache.y.set(ry);
                    self.out_x.borrow_mut().setnum(rx as f64);
                    self.out_y.borrow_mut().setnum(ry as f64);
                    self.out_found.borrow_mut().setnum(1.0);
                } else {
                    cache.found.set(false);
                    self.out_found.borrow_mut().setnum(0.0);
                }

                let near = res.as_ref().and_then(|r| r.build()).filter(|b| unit.within_xy(b.x(), b.y(), unit.range().max(Vars::buildingRange)) || std::ptr::eq(b.team(), exec.team));
                match near {
                    Some(b) => {
                        *cache.build.borrow_mut() = Some(b.clone());
                        self.out_build.borrow_mut().setobj(Some(LObj::Building(b)));
                    }
                    None => self.out_build.borrow_mut().setobj(None),
                }
            } else {
                self.out_build.borrow_mut().setobj(cache.build.borrow().clone().map(LObj::Building));
                self.out_found.borrow_mut().setbool(cache.found.get());
                self.out_x.borrow_mut().setnum(cache.x.get() as f64);
                self.out_y.borrow_mut().setnum(cache.y.get() as f64);
            }
        } else {
            self.out_found.borrow_mut().setbool(false);
        }
    }
}

/// `RadarI`: radar instructions are special in that they cache their output and only change it at fixed intervals.
/// This prevents lag from spam of radar instructions
pub struct RadarI {
    pub target1: crate::logic::radar_target::RadarTarget,
    pub target2: crate::logic::radar_target::RadarTarget,
    pub target3: crate::logic::radar_target::RadarTarget,
    pub sort: crate::logic::radar_sort::RadarSort,
    pub radar: LVarRef,
    pub sort_order: LVarRef,
    pub output: LVarRef,

    pub last_target: RefCell<Option<Rc<dyn crate::gen_::Unitc>>>,
    pub last_source_build: RefCell<Option<LObj>>,
    pub timer: RefCell<arc_core::util::interval::Interval>,
}

impl RadarI {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        target1: crate::logic::radar_target::RadarTarget,
        target2: crate::logic::radar_target::RadarTarget,
        target3: crate::logic::radar_target::RadarTarget,
        sort: crate::logic::radar_sort::RadarSort,
        radar: LVarRef,
        sort_order: LVarRef,
        output: LVarRef,
    ) -> RadarI {
        RadarI {
            target1,
            target2,
            target3,
            sort,
            radar,
            sort_order,
            output,
            last_target: RefCell::new(None),
            last_source_build: RefCell::new(None),
            timer: RefCell::new(arc_core::util::interval::Interval::new()),
        }
    }

    fn find(&self, base: &dyn crate::logic::ranged::Ranged, range: f32, sort_dir: i32, team: &'static Team, best: &mut Option<Rc<dyn crate::gen_::Unitc>>, best_value: &mut f32) {
        crate::entities::units_class::Units::nearby_team(Some(team), base.x(), base.y(), range, &mut |u| {
            if !u.within_pos(base, range) || !u.targetable(team) || std::ptr::addr_eq(&**u as *const dyn crate::gen_::Unitc, base as *const dyn crate::logic::ranged::Ranged) {
                return;
            }

            let valid = self.target1.func(base.team(), &**u) && self.target2.func(base.team(), &**u) && self.target3.func(base.team(), &**u);

            if !valid {
                return;
            }

            let val = self.sort.func(base, &**u) * sort_dir as f32;
            if val > *best_value || best.is_none() {
                *best_value = val;
                *best = Some(u.clone());
            }
        });
    }
}

impl LInstruction for RadarI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::logic::radar_target::RadarTarget;
        let base = self.radar.borrow().objval_if_obj();

        let sort_dir = if self.sort_order.borrow().bool() { 1 } else { -1 };
        let mut ai: Option<Rc<crate::ai::types::logic_ai::LogicAI>> = None;

        // must be a building or a controllable unit
        let ranged: Option<(Rc<dyn Buildingc>, bool)> = match &base {
            Some(LObj::Building(b)) if b.as_ranged().is_some() && (exec.privileged || std::ptr::eq(b.team(), exec.team)) && (!b.block().privileged.get() || exec.privileged) => Some((b.clone(), true)),
            _ => None,
        };
        let unit_ranged = if ranged.is_none() {
            match &base {
                Some(LObj::Entity(e)) if e.as_unitc().is_some() => {
                    let u = e.rc_unitc().unwrap();
                    if (exec.privileged || std::ptr::eq(u.team(), exec.team)) && {
                        ai = check_logic_ai(exec, &base, true);
                        ai.is_some()
                    } {
                        Some(u)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else {
            None
        };

        let r: Option<&dyn crate::logic::ranged::Ranged> = match (&ranged, &unit_ranged) {
            (Some((b, _)), _) => b.as_ranged(),
            // (every unit is `Ranged`)
            (None, Some(u)) => Some(&**u as &dyn crate::logic::ranged::Ranged),
            _ => None,
        };

        if let Some(r) = r {
            let range = r.range();
            let key = self as *const Self as usize;
            let mut best: Option<Rc<dyn crate::gen_::Unitc>> = None;
            let mut best_value = 0.0f32;

            let same_source = matches!((&base, &*self.last_source_build.borrow()), (Some(LObj::Building(a)), Some(LObj::Building(b))) if Rc::ptr_eq(a, b));
            // timers update on a fixed 30 tick interval
            // units update on a special timer per controller instance
            let is_building = matches!(base, Some(LObj::Building(_)));
            let targeted: Option<Rc<dyn crate::gen_::Unitc>>;
            if (is_building && (self.timer.borrow_mut().get(30.0) || !same_source)) || (ai.as_ref().is_some_and(|a| a.check_target_timer(key))) {
                // if any of the targets involve enemies
                let enemies = self.target1 == RadarTarget::enemy || self.target2 == RadarTarget::enemy || self.target3 == RadarTarget::enemy;
                let allies = self.target1 == RadarTarget::ally || self.target2 == RadarTarget::ally || self.target3 == RadarTarget::ally;

                if enemies {
                    let data: Vec<_> = Vars::state().teams.present.borrow().clone();
                    for d in data.iter() {
                        if !std::ptr::eq(d.team, r.team()) {
                            self.find(r, range, sort_dir, d.team, &mut best, &mut best_value);
                        }
                    }
                } else if !allies {
                    let data: Vec<_> = Vars::state().teams.present.borrow().clone();
                    for d in data.iter() {
                        self.find(r, range, sort_dir, d.team, &mut best, &mut best_value);
                    }
                } else {
                    self.find(r, range, sort_dir, r.team(), &mut best, &mut best_value);
                }

                if let Some(a) = &ai {
                    a.exec_cache.borrow_mut().insert(key, Rc::new(best.clone()) as arc_core::rt::java::AnyObj);
                }

                *self.last_source_build.borrow_mut() = base.clone();
                *self.last_target.borrow_mut() = best.clone();
                targeted = best;
            } else if let Some(a) = &ai {
                targeted = a.exec_cache.borrow().get(&key).and_then(|o| o.clone().downcast::<Option<Rc<dyn crate::gen_::Unitc>>>().ok()).and_then(|o| (*o).clone());
            } else {
                targeted = self.last_target.borrow().clone();
            }

            self.output.borrow_mut().setobj(targeted.and_then(|u| u.rc_entityc()).map(LObj::Entity));
        } else {
            self.output.borrow_mut().setobj(None);
        }
    }
}

/// `UnitControlI`: controls the unit based on some parameters.
pub struct UnitControlI {
    pub type_: crate::logic::l_unit_control::LUnitControl,
    pub p1: LVarRef,
    pub p2: LVarRef,
    pub p3: LVarRef,
    pub p4: LVarRef,
    pub p5: LVarRef,
}

impl UnitControlI {
    pub fn new(type_: crate::logic::l_unit_control::LUnitControl, p1: LVarRef, p2: LVarRef, p3: LVarRef, p4: LVarRef, p5: LVarRef) -> UnitControlI {
        UnitControlI { type_, p1, p2, p3, p4, p5 }
    }
}

impl LInstruction for UnitControlI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::ai::types::logic_ai::LogicAI;
        use crate::core::world::World;
        use crate::logic::l_unit_control::LUnitControl as U;
        use crate::world::meta::build_visibility::BuildVisibility;
        use crate::gen_::Teamc;

        if !exec.privileged && !Vars::state().rules.logic_unit_control {
            return;
        }

        let unit_obj = exec.unit.as_ref().unwrap().borrow().objval_if_obj();
        let control = self.type_ != U::unbind && self.type_ != U::within;
        let ai = check_logic_ai(exec, &unit_obj, control);

        // only control standard AI units
        let unit = match &unit_obj {
            Some(LObj::Entity(e)) => e.rc_unitc(),
            _ => None,
        };
        let Some(unit) = unit else { return };
        if !(ai.is_some() || !control) {
            return;
        }
        if let Some(ai) = &ai {
            ai.control_timer.set(LogicAI::logicControlTimeout);
        }
        let x1 = World::unconv(self.p1.borrow().numf());
        let y1 = World::unconv(self.p2.borrow().numf());
        let d1 = World::unconv(self.p3.borrow().numf());
        let ai_ref = || ai.as_ref().expect("NullPointerException: logic AI");
        let tilesize = Vars::tilesize as f32;

        match self.type_ {
            U::idle | U::autoPathfind => {
                ai_ref().control.set(self.type_);
            }
            U::r#move | U::stop | U::approach | U::pathfind => {
                let ai = ai_ref();
                ai.control.set(self.type_);
                ai.move_x.set(x1);
                ai.move_y.set(y1);
                if self.type_ == U::approach {
                    ai.move_rad.set(d1);
                }

                // stop mining/building
                if self.type_ == U::stop {
                    unit.set_mine_tile(None);
                    unit.clear_building();
                }
            }
            U::unbind => {
                if (*unit.controller()).controller_any().is::<LogicAI>() {
                    unit.reset_controller();
                }
            }
            U::within => {
                self.p4.borrow_mut().setnum(if unit.within_xy(x1, y1, d1) { 1.0 } else { 0.0 });
            }
            U::target => {
                let ai = ai_ref();
                crate::gen_::Posc::set(&*ai.pos_target, x1, y1);
                ai.aim_control.set(self.type_);
                *ai.main_target.borrow_mut() = None;
                ai.shoot.set(self.p3.borrow().bool());
            }
            U::targetp => {
                let ai = ai_ref();
                ai.aim_control.set(self.type_);
                *ai.main_target.borrow_mut() = match self.p1.borrow().obj() {
                    Some(LObj::Entity(e)) => e.rc_teamc(),
                    Some(LObj::Building(b)) => b.rc_teamc(),
                    _ => None,
                };
                ai.shoot.set(self.p2.borrow().bool());
            }
            U::boost => {
                ai_ref().boost.set(self.p1.borrow().bool());
            }
            U::flag => {
                unit.set_flag(self.p1.borrow().num());
            }
            U::mine => {
                let tile = Vars::world().tile_world(x1, y1);
                if unit.can_mine() {
                    unit.set_mine_tile(if unit.valid_mine(tile.as_ref()) { tile } else { None });
                }
            }
            U::payDrop => {
                if !exec.timeout_done(unit.id(), LogicAI::transferDelay) {
                    return;
                }

                if let Some(pay) = unit.as_payloadc() {
                    if pay.has_payload() {
                        crate::gen_::call::Call::payload_dropped(Some(unit.clone()), unit.x(), unit.y());
                        exec.update_timeout(unit.id());
                    }
                }
            }
            U::payTake => {
                if !exec.timeout_done(unit.id(), LogicAI::transferDelay) {
                    return;
                }

                if let Some(pay) = unit.as_payloadc() {
                    // units
                    if self.p1.borrow().bool() {
                        let result = crate::entities::units_class::Units::closest(unit.team(), unit.x(), unit.y(), unit.type_().hit_size.get() * 2.0, |u| {
                            !Rc::ptr_eq(&(u.clone() as Rc<dyn crate::gen_::Unitc>), &unit) && u.is_ai() && u.is_grounded() && pay.can_pickup_unit(u) && u.within_pos(&*unit, u.hit_size() + unit.hit_size() * 1.2)
                        });

                        if let Some(result) = result {
                            crate::gen_::call::Call::picked_unit_payload(Some(unit.clone()), Some(result));
                        }
                    } else {
                        // buildings
                        let build = Vars::world().build_world(unit.x(), unit.y());

                        // TODO copy pasted code
                        if let Some(build) = build.filter(|b| std::ptr::eq(b.team(), unit.team())) {
                            let current = build.get_payload();
                            if current.as_ref().is_some_and(|c| pay.can_pickup_payload(c)) {
                                crate::gen_::call::Call::picked_build_payload(Some(unit.clone()), Some(build.clone()), false);
                                // pick up whole building directly
                            } else if !std::ptr::eq(build.block().build_visibility.get(), BuildVisibility::hidden()) && build.can_pickup() && pay.can_pickup_build(&build) {
                                crate::gen_::call::Call::picked_build_payload(Some(unit.clone()), Some(build.clone()), true);
                            }
                        }
                    }
                    exec.update_timeout(unit.id());
                }
            }
            U::payEnter => {
                let build = Vars::world().build_world(unit.x(), unit.y());
                if let Some(build) = build {
                    if std::ptr::eq(unit.team(), build.team()) && build.can_control_select(&unit) {
                        crate::gen_::call::Call::unit_building_control_select(Some(unit.clone()), Some(build));
                    }
                }
            }
            U::build => {
                let block = match self.p3.borrow().obj() {
                    Some(LObj::Content(c)) => c.find_class::<crate::world::block::Block>().map(|b| b.this()),
                    _ => None,
                };
                if let Some(block) = block.filter(|b| (Vars::state().rules.logic_unit_build || exec.privileged) && unit.can_build() && b.can_be_built() && (b.unlocked_now() || unit.team().is_ai())) {
                    let ai = ai_ref();
                    let x = World::to_tile(x1 - block.offset.get() / tilesize);
                    let y = World::to_tile(y1 - block.offset.get() / tilesize);
                    let rot = Mathf::mod_int(self.p4.borrow().numi(), 4);

                    // reset state of last request when necessary
                    let plan = &ai.plan;
                    if plan.x.get() != x || plan.y.get() != y || !plan.block.get().is_some_and(|b| std::ptr::addr_eq(b as *const dyn crate::world::block::BlockT, block as *const dyn crate::world::block::BlockT)) || unit.plans().is_empty() {
                        plan.progress.set(0.0);
                        plan.initialized.set(false);
                        plan.stuck.set(false);
                    }

                    let conf = self.p5.borrow().objval_if_obj();
                    plan.set(x, y, rot, Some(block));
                    *plan.config.borrow_mut() = match conf {
                        Some(LObj::Content(c)) => Some(crate::io::type_io::JObj::Content(c)),
                        Some(LObj::Building(b)) => Some(crate::io::type_io::JObj::Building(b)),
                        _ => None,
                    };

                    unit.clear_building();
                    let tile = plan.tile();

                    if let Some(tile) = tile {
                        if !(std::ptr::addr_eq(tile.block() as *const dyn crate::world::block::BlockT, block as *const dyn crate::world::block::BlockT) && tile.build().is_some_and(|b| b.rotation() == rot)) {
                            unit.set_update_building(true);
                            unit.add_build(plan.clone());
                        }
                    }
                }
            }
            U::deconstruct => {
                if (Vars::state().rules.logic_unit_deconstruct || exec.privileged) && unit.can_build() {
                    let ai = ai_ref();
                    let plan = &ai.plan;
                    // reset state of last request when necessary
                    if plan.x.get() != World::to_tile(x1) || plan.y.get() != World::to_tile(y1) || !plan.breaking.get() || unit.plans().is_empty() {
                        plan.progress.set(0.0);
                        plan.initialized.set(false);
                        plan.stuck.set(false);
                    }

                    plan.x.set(World::to_tile(x1));
                    plan.y.set(World::to_tile(y1));
                    plan.breaking.set(true);

                    unit.clear_building();
                    let tile = plan.tile();

                    if tile.is_some() && crate::world::build_::Build::valid_break(unit.team(), plan.x.get(), plan.y.get()) {
                        unit.set_update_building(true);
                        unit.add_build(plan.clone());
                    }
                }
            }
            U::getBlock => {
                let range = unit.range().max(unit.type_().build_range.get());
                if !unit.within_xy(x1, y1, range) {
                    self.p3.borrow_mut().setobj(None);
                    self.p4.borrow_mut().setobj(None);
                    self.p5.borrow_mut().setobj(None);
                } else {
                    let tile = Vars::world().tile_world(x1, y1);
                    match tile {
                        None => {
                            self.p3.borrow_mut().setobj(None);
                            self.p4.borrow_mut().setobj(None);
                            self.p5.borrow_mut().setobj(None);
                        }
                        Some(tile) => {
                            use crate::ctype::content::ContentT;
                            self.p3.borrow_mut().setobj(Some(LObj::Content(tile.block() as &'static dyn ContentT)));
                            self.p4.borrow_mut().setobj(tile.build().map(LObj::Building));
                            // Allows reading of ore tiles if they are present (overlay is not air) otherwise returns the floor
                            let air = crate::content::blocks::Blocks::air();
                            let overlay_is_air = std::ptr::addr_eq(tile.overlay() as *const crate::world::blocks::environment::floor::Floor, air as *const dyn crate::world::block::BlockT as *const crate::world::blocks::environment::floor::Floor);
                            let pick = if overlay_is_air { tile.floor() } else { tile.overlay() };
                            self.p5.borrow_mut().setobj(Some(LObj::Content(pick as &'static dyn ContentT)));
                        }
                    }
                }
            }
            U::itemDrop => {
                let air = crate::content::blocks::Blocks::air();
                let p1_is_air = matches!(self.p1.borrow().obj(), Some(LObj::Content(c)) if std::ptr::addr_eq(*c as *const dyn crate::ctype::content::ContentT, air as *const dyn crate::world::block::BlockT as *const dyn crate::ctype::content::ContentT));
                if !p1_is_air && !exec.timeout_done(unit.id(), LogicAI::transferDelay) {
                    return;
                }

                // clear item when dropping to @air
                if p1_is_air {
                    // only server-side; no need to call anything, as items are synced in snapshots
                    if !Vars::net().client() {
                        unit.clear_item();
                    }
                } else {
                    let build = self.p1.borrow().building();
                    let dropped = unit.stack().amount.min(self.p2.borrow().numi());
                    if let Some(build) = build {
                        if std::ptr::eq(build.team(), unit.team())
                            && build.is_valid()
                            && build.allow_deposit()
                            && dropped > 0
                            && unit.within_pos(&*build, Vars::logicItemTransferRange + build.block().size.get() as f32 * tilesize / 2.0)
                        {
                            let accepted = build.accept_stack(unit.item(), dropped, Some(&*unit as &dyn Teamc));
                            if accepted > 0 {
                                crate::gen_::call::Call::transfer_item_to(Some(unit.clone()), Some(unit.item()), accepted, unit.x(), unit.y(), Some(build));
                                exec.update_timeout(unit.id());
                            }
                        }
                    }
                }
            }
            U::itemTake => {
                if !exec.timeout_done(unit.id(), LogicAI::transferDelay) {
                    return;
                }

                let build = self.p1.borrow().building();
                let amount = self.p3.borrow().numi();
                let item = match self.p2.borrow().obj() {
                    Some(LObj::Content(c)) => c.find_class::<crate::type_::item::Item>(),
                    _ => None,
                };

                if let (Some(build), Some(item)) = (build, item) {
                    if std::ptr::eq(build.team(), unit.team())
                        && build.is_valid()
                        && build.items().is_some()
                        && unit.within_pos(&*build, Vars::logicItemTransferRange + build.block().size.get() as f32 * tilesize / 2.0)
                    {
                        let have = build.items().as_ref().unwrap().get(item);
                        let taken = have.min(amount.min(unit.max_accepted(item)));

                        if taken > 0 {
                            crate::gen_::call::Call::take_items(Some(build), Some(item), taken, Some(unit.clone()));
                            exec.update_timeout(unit.id());
                        }
                    }
                }
            }
        }
    }
}

/// `obj instanceof Block`
/// `ui.hudfrag.blockfrag.rebuild()`
fn rebuild_placement() {
    if let Some(hud) = Vars::ui_opt().and_then(|u| u.hudfrag.borrow().clone()) {
        hud.blockfrag.rebuild_blocks();
    }
}

fn obj_block(o: Option<&LObj>) -> Option<&'static dyn crate::world::block::BlockT> {
    match o {
        Some(LObj::Content(c)) => c.find_class::<crate::world::block::Block>().map(|b| b.this()),
        _ => None,
    }
}

/// `obj instanceof UnitType`
fn obj_unit_type(o: Option<&LObj>) -> Option<&'static dyn crate::type_::unit_type::UnitTypeT> {
    match o {
        Some(LObj::Content(c)) => c.find_class::<crate::type_::unit_type::UnitType>().map(|u| u.this()),
        _ => None,
    }
}

/// `FetchI`
pub struct FetchI {
    pub type_: crate::logic::fetch_type::FetchType,
    pub result: LVarRef,
    pub team: LVarRef,
    pub extra: LVarRef,
    pub index: LVarRef,
}

impl FetchI {
    pub fn new(type_: crate::logic::fetch_type::FetchType, result: LVarRef, team: LVarRef, extra: LVarRef, index: LVarRef) -> FetchI {
        FetchI { type_, result, team, extra, index }
    }
}

impl LInstruction for FetchI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::logic::fetch_type::FetchType as F;
        let i = self.index.borrow().numi();
        let Some(t) = self.team.borrow().team() else { return };
        let data = t.data();
        let in_range = |len: usize| i >= 0 && (i as usize) < len;
        let extra = self.extra.borrow().objval_if_obj();

        match self.type_ {
            F::unit => {
                let value = match obj_unit_type(extra.as_ref()) {
                    None => {
                        let units = data.units.borrow();
                        if in_range(units.len()) { units[i as usize].rc_entityc().map(LObj::Entity) } else { None }
                    }
                    Some(ty) => match data.unit_cache(ty) {
                        Some(units) if in_range(units.len()) => units[i as usize].rc_entityc().map(LObj::Entity),
                        _ => None,
                    },
                };
                self.result.borrow_mut().setobj(value);
            }
            F::player => {
                let players = data.players.borrow();
                let value = if in_range(players.len()) {
                    let u = players[i as usize].unit_ref();
                    match u {
                        Some(u) => match u.as_block_unitc() {
                            Some(block) => block.tile().map(LObj::Building),
                            None => u.rc_entityc().map(LObj::Entity),
                        },
                        None => None,
                    }
                } else {
                    None
                };
                self.result.borrow_mut().setobj(value);
            }
            F::core => {
                let cores = data.cores.borrow();
                let value = if in_range(cores.len()) { Some(LObj::Building(cores[i as usize].clone())) } else { None };
                self.result.borrow_mut().setobj(value);
            }
            F::build => {
                let value = match obj_block(extra.as_ref()) {
                    None => {
                        let builds = data.buildings.borrow();
                        if in_range(builds.len()) { Some(LObj::Building(builds[i as usize].clone())) } else { None }
                    }
                    Some(block) => {
                        let builds = data.get_buildings(block);
                        if in_range(builds.len()) { Some(LObj::Building(builds[i as usize].clone())) } else { None }
                    }
                };
                self.result.borrow_mut().setobj(value);
            }
            F::unitCount => {
                let n = match obj_unit_type(extra.as_ref()) {
                    None => data.units.borrow().len(),
                    Some(ty) => data.unit_cache(ty).map_or(0, |u| u.len()),
                };
                self.result.borrow_mut().setnum(n as f64);
            }
            F::coreCount => self.result.borrow_mut().setnum(data.cores.borrow().len() as f64),
            F::playerCount => self.result.borrow_mut().setnum(data.players.borrow().len() as f64),
            F::buildCount => {
                let n = match obj_block(extra.as_ref()) {
                    None => data.buildings.borrow().len(),
                    Some(block) => data.get_buildings(block).len(),
                };
                self.result.borrow_mut().setnum(n as f64);
            }
        }
    }
}

/// `GetBlockI`
pub struct GetBlockI {
    pub x: LVarRef,
    pub y: LVarRef,
    pub dest: LVarRef,
    pub layer: crate::logic::tile_layer::TileLayer,
}

impl GetBlockI {
    pub fn new(x: LVarRef, y: LVarRef, dest: LVarRef, layer: crate::logic::tile_layer::TileLayer) -> GetBlockI {
        GetBlockI { x, y, dest, layer }
    }
}

impl LInstruction for GetBlockI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::ctype::content::ContentT;
        use crate::logic::tile_layer::TileLayer as T;
        let tile = Vars::world().tile(Mathf::round(self.x.borrow().numf()), Mathf::round(self.y.borrow().numf()));
        match tile {
            None => self.dest.borrow_mut().setobj(None),
            Some(tile) => {
                let value = match self.layer {
                    T::floor => Some(LObj::Content(tile.floor() as &'static dyn ContentT)),
                    T::ore => Some(LObj::Content(tile.overlay() as &'static dyn ContentT)),
                    T::block => Some(LObj::Content(tile.block() as &'static dyn ContentT)),
                    T::building => tile.build().map(LObj::Building),
                };
                self.dest.borrow_mut().setobj(value);
            }
        }
    }
}

/// `SetBlockI`
pub struct SetBlockI {
    pub x: LVarRef,
    pub y: LVarRef,
    pub block: LVarRef,
    pub team: LVarRef,
    pub rotation: LVarRef,
    pub layer: crate::logic::tile_layer::TileLayer,
}

impl SetBlockI {
    pub fn new(x: LVarRef, y: LVarRef, block: LVarRef, team: LVarRef, rotation: LVarRef, layer: crate::logic::tile_layer::TileLayer) -> SetBlockI {
        SetBlockI { x, y, block, team, rotation, layer }
    }
}

impl LInstruction for SetBlockI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::logic::tile_layer::TileLayer as T;
        use crate::world::block::BlockT;
        use crate::world::blocks::environment::floor::Floor;
        use crate::world::blocks::environment::overlay_floor::OverlayFloor;
        if Vars::net().client() {
            return;
        }

        let tile = Vars::world().tile(self.x.borrow().numi(), self.y.borrow().numi());
        let b = obj_block(self.block.borrow().obj());
        let same = |a: &dyn BlockT, b: &dyn BlockT| std::ptr::addr_eq(a as *const dyn BlockT, b as *const dyn BlockT);
        if let (Some(tile), Some(b)) = (tile, b) {
            let air = crate::content::blocks::Blocks::air();
            match self.layer {
                T::ore => {
                    if ((b as &dyn crate::ctype::content::ContentT).find_class::<OverlayFloor>().is_some() || same(b, air)) && !same(tile.overlay(), b) {
                        tile.set_overlay_net(b);
                    }
                }
                T::floor => {
                    if let Some(f) = (b as &dyn crate::ctype::content::ContentT).find_class::<Floor>() {
                        if !same(tile.floor(), b) && !b.is_overlay() && !b.is_air() {
                            let _ = f;
                            tile.set_floor_net(b);
                        }
                    }
                }
                T::block => {
                    if !b.is_floor() || same(b, air) {
                        let t = self.team.borrow().team().unwrap_or_else(Team::derelict);

                        if !same(tile.block(), b) || !std::ptr::eq(tile.team(), t) {
                            tile.set_net(b, t, Mathf::clamp_int(self.rotation.borrow().numi(), 0, 3));
                        }
                    }
                }
                // building case not allowed
                T::building => {}
            }
        }
    }
}

/// `SpawnUnitI`
pub struct SpawnUnitI {
    pub type_: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
    pub rotation: LVarRef,
    pub team: LVarRef,
    pub result: LVarRef,
    pub effect: LVarRef,
}

impl SpawnUnitI {
    pub fn new(type_: LVarRef, x: LVarRef, y: LVarRef, rotation: LVarRef, team: LVarRef, result: LVarRef, effect: LVarRef) -> SpawnUnitI {
        SpawnUnitI { type_, x, y, rotation, team, result, effect }
    }
}

impl LInstruction for SpawnUnitI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::entities::units_class::Units;
        if Vars::net().client() {
            return;
        }

        let t = self.team.borrow().team();
        let ty = obj_unit_type(self.type_.borrow().obj());

        if let (Some(t), Some(ty)) = (t, ty) {
            if !ty.internal.get() && Units::can_create(t, ty) {
                // random offset to prevent stacking
                let unit = ty.spawn_rot(
                    t,
                    crate::core::world::World::unconv(self.x.borrow().numf()) + Mathf::range(0.01),
                    crate::core::world::World::unconv(self.y.borrow().numf()) + Mathf::range(0.01),
                    self.rotation.borrow().numf(),
                );
                if self.effect.borrow().bool() {
                    crate::ai::wave_spawner::WaveSpawner::spawn_effect(&unit);
                } else {
                    // manually call events
                    unit.unloaded();
                    arc_core::events::Events::fire(&crate::game::event_type::UnitSpawnEvent { unit: unit.clone() });
                }
                self.result.borrow_mut().setobj(unit.rc_entityc().map(LObj::Entity));
            }
        }
    }
}

/// `ApplyEffectI`
pub struct ApplyEffectI {
    pub clear: bool,
    pub effect: LVarRef,
    pub unit: LVarRef,
    pub duration: LVarRef,
}

impl ApplyEffectI {
    pub fn new(clear: bool, effect: LVarRef, unit: LVarRef, duration: LVarRef) -> ApplyEffectI {
        ApplyEffectI { clear, effect, unit, duration }
    }
}

impl LInstruction for ApplyEffectI {
    fn run(&self, _exec: &mut LExecutor) {
        if Vars::net().client() {
            return;
        }
        let unit = match self.unit.borrow().obj() {
            Some(LObj::Entity(e)) => e.rc_unitc(),
            _ => None,
        };
        let effect = match self.effect.borrow().obj() {
            Some(LObj::Content(c)) => c.find_class::<crate::type_::status_effect::StatusEffect>(),
            _ => None,
        };
        if let (Some(unit), Some(effect)) = (unit, effect) {
            if self.clear {
                unit.unapply(effect);
            } else {
                unit.apply_duration(effect, self.duration.borrow().numf() * 60.0);
            }
        }
    }
}

/// `ExplosionI`
pub struct ExplosionI {
    pub team: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
    pub radius: LVarRef,
    pub damage: LVarRef,
    pub air: LVarRef,
    pub ground: LVarRef,
    pub pierce: LVarRef,
    pub effect: LVarRef,
}

impl ExplosionI {
    #[allow(clippy::too_many_arguments)]
    pub fn new(team: LVarRef, x: LVarRef, y: LVarRef, radius: LVarRef, damage: LVarRef, air: LVarRef, ground: LVarRef, pierce: LVarRef, effect: LVarRef) -> ExplosionI {
        ExplosionI { team, x, y, radius, damage, air, ground, pierce, effect }
    }
}

impl LInstruction for ExplosionI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::core::world::World;
        if Vars::net().client() {
            return;
        }

        let t = self.team.borrow().team();
        // note that there is a radius cap
        crate::gen_::call::Call::logic_explosion(
            t,
            World::unconv(self.x.borrow().numf()),
            World::unconv(self.y.borrow().numf()),
            World::unconv(self.radius.borrow().numf().min(100.0)),
            self.damage.borrow().numf(),
            self.air.borrow().bool(),
            self.ground.borrow().bool(),
            self.pierce.borrow().bool(),
            self.effect.borrow().bool(),
        );
    }
}

/// `SetFlagI`
pub struct SetFlagI {
    pub flag: LVarRef,
    pub value: LVarRef,
}

impl SetFlagI {
    pub fn new(flag: LVarRef, value: LVarRef) -> SetFlagI {
        SetFlagI { flag, value }
    }
}

impl LInstruction for SetFlagI {
    fn run(&self, _exec: &mut LExecutor) {
        // don't invoke unless the flag state actually changes
        if let Some(LObj::Str(s)) = self.flag.borrow().obj() {
            let want = self.value.borrow().bool();
            if Vars::state().rules.objective_flags.contains(&s.to_string()) != want {
                crate::gen_::call::Call::set_flag(Some(s.to_string()), want);
            }
        }
    }
}

/// `SpawnWaveI`
pub struct SpawnWaveI {
    pub natural: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
}

impl SpawnWaveI {
    pub fn new(natural: LVarRef, x: LVarRef, y: LVarRef) -> SpawnWaveI {
        SpawnWaveI { natural, x, y }
    }
}

impl LInstruction for SpawnWaveI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::core::world::World;
        if Vars::net().client() {
            return;
        }

        if self.natural.borrow().bool() {
            Vars::logic().skip_wave();
            return;
        }

        let spawn_x = World::unconv(self.x.borrow().numf());
        let spawn_y = World::unconv(self.y.borrow().numf());
        let packed = arc_core::math::geom::point2::Point2::pack(self.x.borrow().numi(), self.y.borrow().numi());
        let tilesize = Vars::tilesize as f32;

        let n = Vars::state().rules.spawns.size() as usize;
        for gi in 0..n {
            let (spawned, ok) = {
                let state = Vars::state();
                let group = &mut state.rules.spawns.items[gi];
                if group.type_.is_none() || (group.spawn != -1 && group.spawn != packed) {
                    (0, false)
                } else {
                    let wave = state.wave - 1;
                    let group = &mut state.rules.spawns.items[gi];
                    (group.get_spawned(wave), true)
                }
            };
            if !ok {
                continue;
            }
            let spread = tilesize * 2.0;
            for _ in 0..spawned {
                let mut v = arc_core::math::geom::vec2::Vec2::default();
                v.rnd(spread);
                let group = &Vars::state().rules.spawns.items[gi];
                Vars::spawner().spawn_unit(group, spawn_x + v.x, spawn_y + v.y);
            }
        }
    }
}

/// `ControlI`: controls a building's state.
pub struct ControlI {
    pub target: LVarRef,
    pub type_: LAccess,
    pub p1: LVarRef,
    pub p2: LVarRef,
    pub p3: LVarRef,
    pub p4: LVarRef,
}

impl ControlI {
    pub fn new(type_: LAccess, target: LVarRef, p1: LVarRef, p2: LVarRef, p3: LVarRef, p4: LVarRef) -> ControlI {
        ControlI { target, type_, p1, p2, p3, p4 }
    }
}

impl LInstruction for ControlI {
    fn run(&self, exec: &mut LExecutor) {
        let obj = self.target.borrow().objval_if_obj();
        let Some(LObj::Building(b)) = obj else { return };
        let processor = exec.build.as_ref().and_then(|w| w.upgrade());
        let valid = exec.privileged || processor.as_ref().and_then(|p| p.find_class::<LogicBuild>()).is_some_and(|l| l.valid_link(Some(&b)));
        if !valid {
            return;
        }

        if self.type_ == LAccess::enabled {
            if self.p1.borrow().bool() {
                b.no_sleep();
            } else {
                b.set_last_disabler(processor);
            }
        }

        let p2 = self.p2.borrow().num();
        let p3 = self.p3.borrow().num();
        let p4 = self.p4.borrow().num();
        let p1 = self.p1.borrow().clone();
        if self.type_.is_obj() && p1.isobj {
            b.control_obj(self.type_, p1.obj().cloned(), p2, p3, p4);
        } else {
            b.control(self.type_, p1.num(), p2, p3, p4);
        }
    }
}

/// `SetRateI`
pub struct SetRateI {
    pub amount: LVarRef,
}

impl SetRateI {
    pub fn new(amount: LVarRef) -> SetRateI {
        SetRateI { amount }
    }
}

impl LInstruction for SetRateI {
    fn run(&self, exec: &mut LExecutor) {
        let Some(build) = exec.build.as_ref().and_then(|w| w.upgrade()) else { return };
        let Some(l) = build.find_class::<LogicBuild>() else { return };
        let block = l.outer;
        let max = if block.privileged.get() { block.max_instructions_per_tick.get() } else { block.instructions_per_tick.get() };
        l.ipt.set(Mathf::clamp_int(self.amount.borrow().numi(), 1, max));
        if let Some(ipt) = &exec.ipt {
            ipt.borrow_mut().numval = l.ipt.get() as f64;
        }
    }
}

/// `DrawI`
pub struct DrawI {
    pub type_: i8,
    pub x: LVarRef,
    pub y: LVarRef,
    pub p1: LVarRef,
    pub p2: LVarRef,
    pub p3: LVarRef,
    pub p4: LVarRef,
}

impl DrawI {
    pub fn new(type_: i8, x: LVarRef, y: LVarRef, p1: LVarRef, p2: LVarRef, p3: LVarRef, p4: LVarRef) -> DrawI {
        DrawI { type_, x, y, p1, p2, p3, p4 }
    }

    /// `pack(int value)`
    pub fn pack(value: i32) -> i32 {
        value & 0b0111111111
    }

    /// `packSign(int value)`
    pub fn pack_sign(value: i32) -> i32 {
        (value.wrapping_abs() & 0b0111111111) | if value < 0 { 0b1000000000 } else { 0 }
    }
}

impl LInstruction for DrawI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::gen_::DisplayCmd;
        use crate::world::blocks::logic::logic_display::LogicDisplay as LD;

        // graphics on headless servers are useless.
        if Vars::headless() || exec.graphics_buffer.len() as i32 >= LExecutor::maxGraphicsBuffer {
            return;
        }

        // explicitly unpack colorPack, it's pre-processed here
        if self.type_ == LD::commandColorPack {
            let packed = self.x.borrow().num();

            let value = packed.to_bits() as i64 as i32;
            let r = (value as u32 & 0xff000000) >> 24;
            let g = (value & 0x00ff0000) >> 16;
            let b = (value & 0x0000ff00) >> 8;
            let a = value & 0x000000ff;

            exec.graphics_buffer.push(DisplayCmd::get(LD::commandColor as i32, Self::pack(r as i32), Self::pack(g), Self::pack(b), Self::pack(a), 0, 0));
        } else if self.type_ == LD::commandPrint {
            let text = std::mem::take(&mut exec.text_buffer);

            if !text.is_empty() {
                let font = crate::ui::fonts::Fonts::logic();
                let (advance, line_height) = {
                    let data = font.get_data();
                    (data.space_xadvance as i32, data.line_height as i32)
                };
                let align = self.p1.borrow().numi();

                let (mut max_width, mut lines, mut line_width) = (0, 1, 0);
                for &next in &text {
                    if next == b'\n' as u16 {
                        max_width = max_width.max(line_width);
                        line_width = 0;
                        lines += 1;
                    } else {
                        line_width += 1;
                    }
                }
                max_width = max_width.max(line_width);

                let width = (max_width * advance) as f32;
                let height = (lines * line_height) as f32;
                let ha = (if Align::is_left(align) { -1.0f32 } else { 0.0 } + 1.0 + if Align::is_right(align) { 1.0 } else { 0.0 }) / 2.0;
                let va = (if Align::is_bottom(align) { -1.0f32 } else { 0.0 } + 1.0 + if Align::is_top(align) { 1.0 } else { 0.0 }) / 2.0;

                let x_offset = -((width * ha) as i32);
                let y_offset = -((height * va) as i32) + (lines - 1) * line_height;

                let start_x = self.x.borrow().numi();
                let (mut cur_x, mut cur_y) = (start_x, self.y.borrow().numi());
                for &next in &text {
                    if next == b'\n' as u16 {
                        // move Y down when newline is encountered
                        cur_y -= line_height;
                        cur_x = start_x; // reset
                        continue;
                    }
                    if font.get_data().has_glyph(next) {
                        exec.graphics_buffer.push(DisplayCmd::get(LD::commandPrint as i32, Self::pack_sign(cur_x + x_offset), Self::pack_sign(cur_y + y_offset), next as i32, 0, 0, 0));
                    }
                    cur_x += advance;

                    if exec.graphics_buffer.len() as i32 >= LExecutor::maxGraphicsBuffer {
                        break;
                    }
                }
            }
        } else {
            let mut num1 = Self::pack_sign(self.p1.borrow().numi());
            let mut num4 = Self::pack_sign(self.p4.borrow().numi());
            let mut xval = Self::pack_sign(self.x.borrow().numi());
            let mut yval = Self::pack_sign(self.y.borrow().numi());

            if self.type_ == LD::commandImage {
                let mut packed: i32 = -1;
                match self.p1.borrow().obj() {
                    Some(LObj::Content(c)) if c.as_unlockable().is_some() => {
                        packed = (c.find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32) << 5 | (c.get_content_type() as i32 & 31);
                    }
                    Some(LObj::Building(b)) => {
                        if let Some(d) = b.find_class::<crate::world::blocks::logic::logic_display::LogicDisplayBuild>() {
                            packed = (crate::world::blocks::logic::logic_display::LogicDisplayBuild::of(&*d.root()).index.get() << 5) | LD::displayDrawType;
                        }
                    }
                    _ => {}
                }
                num1 = packed & 0x3FF;
                num4 = packed >> 10;
            } else if self.type_ == LD::commandScale {
                xval = Self::pack_sign((self.x.borrow().numf() / LD::scaleStep) as i32);
                yval = Self::pack_sign((self.y.borrow().numf() / LD::scaleStep) as i32);
            }

            // add graphics calls, cap graphics buffer size
            exec.graphics_buffer.push(DisplayCmd::get(self.type_ as i32, xval, yval, num1, Self::pack_sign(self.p2.borrow().numi()), Self::pack_sign(self.p3.borrow().numi()), num4));
        }
    }
}

/// `DrawFlushI`
pub struct DrawFlushI {
    pub target: LVarRef,
}

impl DrawFlushI {
    pub fn new(target: LVarRef) -> DrawFlushI {
        DrawFlushI { target }
    }
}

impl LInstruction for DrawFlushI {
    fn run(&self, exec: &mut LExecutor) {
        let building = self.target.borrow().building();
        if let Some(b) = building {
            if let Some(d) = b.as_drawable() {
                if d.drawable(exec) {
                    d.draw(&mut exec.graphics_buffer);
                }
            }
        }
        exec.graphics_buffer.clear();
    }
}

/// `QueryI`
pub struct QueryI {
    pub shape: crate::logic::query_shape::QueryShape,
    pub type_: crate::logic::query_type::QueryType,
    pub team: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
    pub width: LVarRef,
    pub height: LVarRef,
}

impl QueryI {
    pub fn new(shape: crate::logic::query_shape::QueryShape, type_: crate::logic::query_type::QueryType, team: LVarRef, x: LVarRef, y: LVarRef, width: LVarRef, height: LVarRef) -> QueryI {
        QueryI { shape, type_, team, x, y, width, height }
    }
}

impl LInstruction for QueryI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::logic::l_var::LogicSeq;
        use crate::logic::query_shape::QueryShape;
        use crate::logic::query_type::QueryType;
        use arc_core::struct_::seq::Seq;
        let Some(query_result) = exec.query_result.clone() else { return };
        let existing = match query_result.borrow().obj() {
            Some(LObj::Other(o)) => o.clone().downcast::<LogicSeq>().ok(),
            _ => None,
        };
        let results = match existing {
            Some(r) => r,
            None => {
                let r = Rc::new(LogicSeq::default());
                query_result.borrow_mut().setconst(Some(LObj::Other(r.clone())));
                r
            }
        };

        let (mut x, mut y, mut w, mut h) = (self.x.borrow().numf_world(), self.y.borrow().numf_world(), self.width.borrow().numf_world(), self.height.borrow().numf_world());
        let radius = w;
        let (circle_x, circle_y) = (x, y);
        let circle = self.shape == QueryShape::circle;
        if circle {
            x -= radius;
            y -= radius;
            w = radius * 2.0;
            h = radius * 2.0;
        }

        results.0.borrow_mut().clear();
        let team = self.team.borrow().team();

        // TODO in Java: bugged due to bullets being pooled, need a way to have references to them cleaned up after death.
        if self.type_ == QueryType::bullet {
            return;
        }

        match self.type_ {
            QueryType::unit => {
                // (without order, like the list of the results: a removed element is replaced by the last one)
                let mut found: Seq<Rc<dyn crate::gen_::Unitc>> = Seq::with_ordered(false);
                match team {
                    Some(t) => t.data().tree().intersect(x, y, w, h, &mut found),
                    None => {
                        let present: Vec<_> = Vars::state().teams.present.borrow().clone();
                        for other in present.iter() {
                            other.tree().intersect(x, y, w, h, &mut found);
                        }
                    }
                }
                if circle {
                    found.remove_all_by(|u| !u.within_xy(circle_x, circle_y, radius + u.hit_size() / 2.0));
                }
                results.0.borrow_mut().extend(found.iter().filter_map(|u| u.rc_entityc()).map(LObj::Entity));
            }
            QueryType::building => {
                let mut found: Seq<Rc<dyn Buildingc>> = Seq::with_ordered(false);
                match team {
                    Some(t) => {
                        let data = t.data();
                        let tree = data.building_tree.borrow();
                        let Some(tree) = tree.as_ref() else { return };
                        tree.intersect(x, y, w, h, &mut found);
                    }
                    None => {
                        let present: Vec<_> = Vars::state().teams.present.borrow().clone();
                        for other in present.iter() {
                            if let Some(tree) = other.building_tree.borrow().as_ref() {
                                tree.intersect(x, y, w, h, &mut found);
                            }
                        }
                    }
                }
                if circle {
                    found.remove_all_by(|b| !b.within_xy(circle_x, circle_y, radius + b.hit_size() / 2.0));
                }
                results.0.borrow_mut().extend(found.iter().cloned().map(LObj::Building));
            }
            QueryType::bullet => {}
        }
    }
}

/// `SpawnBulletI`
pub struct SpawnBulletI {
    pub result: LVarRef,
    pub from: LVarRef,
    pub weapon: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
    pub rotation: LVarRef,
    pub team: LVarRef,
    pub owner: LVarRef,
    pub damage: LVarRef,
    pub velocity_scl: LVarRef,
    pub life_scl: LVarRef,
    pub aim_x: LVarRef,
    pub aim_y: LVarRef,
}

impl SpawnBulletI {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        result: LVarRef,
        from: LVarRef,
        index: LVarRef,
        x: LVarRef,
        y: LVarRef,
        rotation: LVarRef,
        team: LVarRef,
        owner: LVarRef,
        damage: LVarRef,
        velocity_scl: LVarRef,
        life_scl: LVarRef,
        aim_x: LVarRef,
        aim_y: LVarRef,
    ) -> SpawnBulletI {
        SpawnBulletI { result, from, weapon: index, x, y, rotation, team, owner, damage, velocity_scl, life_scl, aim_x, aim_y }
    }
}

impl LInstruction for SpawnBulletI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::core::world::World;
        use crate::entities::bullet::bullet_type::{BulletTypeT, CreateArgs};
        use crate::world::blocks::defense::turrets::{
            continuous_liquid_turret::ContinuousLiquidTurret, continuous_turret::ContinuousTurret, item_turret::ItemTurret, liquid_turret::LiquidTurret, power_turret::PowerTurret,
        };

        let mut team_val = self.team.borrow().team();

        let from_val = self.from.borrow().objval_if_obj();
        let owner_val: Option<Rc<dyn Entityc>> = match self.owner.borrow().obj() {
            Some(LObj::Entity(e)) => Some(e.clone()),
            Some(LObj::Building(b)) => b.rc_entityc(),
            _ => None,
        };
        if team_val.is_none() {
            if let Some(t) = owner_val.as_ref().and_then(|o| o.as_teamc()) {
                team_val = Some(t.team());
            }
        }
        let team_val = team_val.unwrap_or_else(Team::derelict);

        let weapon_obj = self.weapon.borrow().objval_if_obj();
        let content = match &from_val {
            Some(LObj::Content(c)) => *c,
            _ => return,
        };
        let ty: Option<&'static dyn BulletTypeT> = if let Some(u) = content.find_class::<crate::type_::unit_type::UnitType>() {
            let index = self.weapon.borrow().numi();
            let weapons = u.weapons.borrow();
            if index < 0 || index as usize >= weapons.len() { None } else { weapons[index as usize].bullet.get() }
        } else if let Some(t) = content.find_class::<ItemTurret>() {
            match &weapon_obj {
                Some(LObj::Content(c)) => c.find_class::<crate::type_::item::Item>().and_then(|item| t.ammo_types.borrow().iter().find(|(i, _)| std::ptr::eq(*i, item)).map(|(_, b)| *b)),
                _ => None,
            }
        } else if let Some(t) = content.find_class::<LiquidTurret>() {
            match &weapon_obj {
                Some(LObj::Content(c)) => c.find_class::<crate::type_::liquid::Liquid>().and_then(|l| t.ammo_types.borrow().iter().find(|(i, _)| std::ptr::addr_eq(*i as *const dyn crate::type_::liquid::LiquidT, l.this() as *const dyn crate::type_::liquid::LiquidT)).map(|(_, b)| *b)),
                _ => None,
            }
        } else if let Some(t) = content.find_class::<ContinuousLiquidTurret>() {
            match &weapon_obj {
                Some(LObj::Content(c)) => c.find_class::<crate::type_::liquid::Liquid>().and_then(|l| t.ammo_types.borrow().iter().find(|(i, _)| std::ptr::addr_eq(*i as *const dyn crate::type_::liquid::LiquidT, l.this() as *const dyn crate::type_::liquid::LiquidT)).map(|(_, b)| *b)),
                _ => None,
            }
        } else if let Some(t) = content.find_class::<PowerTurret>() {
            t.shoot_type.get()
        } else if let Some(t) = content.find_class::<ContinuousTurret>() {
            t.shoot_type.get()
        } else {
            return;
        };

        let Some(ty) = ty else { return };

        let bullet = ty.create_full(CreateArgs {
            owner: owner_val.clone(),
            shooter: owner_val,
            team: team_val,
            x: World::unconv(self.x.borrow().numf()),
            y: World::unconv(self.y.borrow().numf()),
            angle: self.rotation.borrow().numf(),
            damage: self.damage.borrow().numf(),
            velocity_scl: self.velocity_scl.borrow().numf(),
            lifetime_scl: self.life_scl.borrow().numf(),
            data: None,
            mover: None,
            aim_x: World::unconv(self.aim_x.borrow().numf()),
            aim_y: World::unconv(self.aim_y.borrow().numf()),
            target: None,
        });
        self.result.borrow_mut().setobj(bullet.and_then(|b| b.rc_entityc()).map(LObj::Entity));
    }
}

/// `SetRuleI`
pub struct SetRuleI {
    pub rule: crate::logic::logic_rule::LogicRule,
    pub value: LVarRef,
    pub p1: LVarRef,
    pub p2: LVarRef,
    pub p3: LVarRef,
    pub p4: LVarRef,
}

impl SetRuleI {
    pub fn new(rule: crate::logic::logic_rule::LogicRule, value: LVarRef, p1: LVarRef, p2: LVarRef, p3: LVarRef, p4: LVarRef) -> SetRuleI {
        SetRuleI { rule, value, p1, p2, p3, p4 }
    }

    /// `checkMapArea(int x, int y, int w, int h, boolean set)`: whether the map area is already set to this value.
    pub fn check_map_area(x: i32, y: i32, w: i32, h: i32, set: bool) -> bool {
        let x = x.max(0);
        let y = y.max(0);
        let w = Vars::world().width().min(w);
        let h = Vars::world().height().min(h);
        let full = x == 0 && y == 0 && w == Vars::world().width() && h == Vars::world().height();

        let rules = &mut Vars::state().rules;
        if rules.limit_map_area {
            if rules.limit_x == x && rules.limit_y == y && rules.limit_width == w && rules.limit_height == h {
                return true;
            } else if full {
                // disable the rule, covers the whole map
                if set {
                    let (prev_x, prev_y, prev_w, prev_h) = (rules.limit_x, rules.limit_y, rules.limit_width, rules.limit_height);
                    rules.limit_map_area = false;
                    if !Vars::headless() {
                        Vars::renderer().update_all_darkness();
                    }
                    Vars::world().check_map_area(prev_x, prev_y, prev_w, prev_h);
                    return false;
                }
            }
        } else if full {
            // was already disabled, no need to change anything
            return true;
        }

        if set {
            let (mut prev_x, mut prev_y, mut prev_w, mut prev_h) = (rules.limit_x, rules.limit_y, rules.limit_width, rules.limit_height);
            if !rules.limit_map_area {
                // it was never on in the first place, so the old bounds don't apply
                prev_w = 0;
                prev_h = 0;
                prev_x = -1;
                prev_y = -1;
            }
            rules.limit_map_area = true;
            rules.limit_x = x;
            rules.limit_y = y;
            rules.limit_width = w;
            rules.limit_height = h;
            Vars::world().check_map_area(prev_x, prev_y, prev_w, prev_h);

            if !Vars::headless() {
                Vars::renderer().update_all_darkness();
            }
        }

        false
    }

    /// `setMapArea(int x, int y, int w, int h)`
    #[mindustry_attrs::remote(called = server, packet = "SetMapAreaCallPacket")]
    pub fn set_map_area(x: i32, y: i32, w: i32, h: i32) {
        Self::check_map_area(x, y, w, h, true);
    }
}

impl LInstruction for SetRuleI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::logic::logic_rule::LogicRule as R;
        let state = Vars::state();
        let value = self.value.borrow();
        match self.rule {
            R::waveTimer => state.rules.wave_timer = value.bool(),
            R::wave => state.wave = value.numi().max(1),
            R::currentWaveTime => state.wavetime = (value.numf() * 60.0).max(0.0),
            R::waves => state.rules.waves = value.bool(),
            R::waveSending => state.rules.wave_sending = value.bool(),
            R::attackMode => state.rules.attack_mode = value.bool(),
            R::waveSpacing => state.rules.wave_spacing = value.numf() * 60.0,
            R::enemyCoreBuildRadius => state.rules.enemy_core_build_radius = value.numf() * 8.0,
            R::dropZoneRadius => state.rules.drop_zone_radius = value.numf() * 8.0,
            R::unitCap => state.rules.unit_cap = value.numi().max(0),
            R::lighting => state.rules.lighting = value.bool(),
            R::canGameOver => state.rules.can_game_over = value.bool(),
            R::pauseDisabled => state.rules.pause_disabled = value.bool(),
            R::musicVolume => state.rules.music_volume = Mathf::clamp01(value.numf()),
            R::mapArea => {
                let (x, y, w, h) = (self.p1.borrow().numi(), self.p2.borrow().numi(), self.p3.borrow().numi(), self.p4.borrow().numi());
                if !Self::check_map_area(x, y, w, h, false) {
                    crate::gen_::call::Call::set_map_area(x, y, w, h);
                }
            }
            R::ambientLight => {
                state.rules.ambient_light.from_double(value.num());
            }
            R::unitLight => state.rules.unit_light = value.bool(),
            R::solarMultiplier => state.rules.solar_multiplier = value.numf().max(0.0),
            R::dragMultiplier => state.rules.drag_multiplier = value.numf().max(0.0),
            R::ban => match value.obj() {
                Some(LObj::Content(c)) if c.find_class::<crate::world::block::Block>().is_some() => {
                    // Rebuild PlacementFragment if anything has changed
                    if state.rules.banned_blocks.add(c.find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32) && !Vars::headless() {
                        rebuild_placement();
                    }
                }
                Some(LObj::Content(c)) if c.find_class::<crate::type_::unit_type::UnitType>().is_some() => {
                    state.rules.banned_units.add(c.find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32);
                }
                _ => {}
            },
            R::unban => match value.obj() {
                Some(LObj::Content(c)) if c.find_class::<crate::world::block::Block>().is_some() => {
                    if state.rules.banned_blocks.remove(c.find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32) && !Vars::headless() {
                        rebuild_placement();
                    }
                }
                Some(LObj::Content(c)) if c.find_class::<crate::type_::unit_type::UnitType>().is_some() => {
                    state.rules.banned_units.remove(c.find_class::<crate::ctype::content::Content>().unwrap().id.get() as i32);
                }
                _ => {}
            },
            R::unitHealth | R::unitBuildSpeed | R::unitMineSpeed | R::unitCost | R::unitDamage | R::blockHealth | R::blockDamage | R::buildSpeed | R::rtsMinSquad | R::rtsMinWeight => {
                if let Some(team) = self.p1.borrow().team() {
                    let num = value.numf();
                    let rules = team.rules();
                    match self.rule {
                        R::buildSpeed => rules.build_speed_multiplier = Mathf::clamp(num, 0.001, 50.0),
                        R::unitHealth => rules.unit_health_multiplier = num.max(0.001),
                        R::unitBuildSpeed => rules.unit_build_speed_multiplier = Mathf::clamp(num, 0.0, 50.0),
                        R::unitMineSpeed => rules.unit_mine_speed_multiplier = num.max(0.0),
                        R::unitCost => rules.unit_cost_multiplier = num.max(0.0),
                        R::unitDamage => rules.unit_damage_multiplier = num.max(0.0),
                        R::blockHealth => rules.block_health_multiplier = num.max(0.001),
                        R::blockDamage => rules.block_damage_multiplier = num.max(0.0),
                        R::rtsMinWeight => rules.rts_min_weight = num,
                        R::rtsMinSquad => rules.rts_min_squad = num as i32,
                        _ => {}
                    }
                }
            }
        }
    }
}

/// `SetPropI`
pub struct SetPropI {
    pub type_: LVarRef,
    pub of: LVarRef,
    pub value: LVarRef,
}

impl SetPropI {
    pub fn new(type_: LVarRef, of: LVarRef, value: LVarRef) -> SetPropI {
        SetPropI { type_, of, value }
    }
}

impl LInstruction for SetPropI {
    fn run(&self, _exec: &mut LExecutor) {
        let of = self.of.borrow().objval_if_obj();
        let key = self.type_.borrow().objval_if_obj();
        let value = self.value.borrow().clone();
        let access = match &key {
            Some(LObj::Other(o)) => o.downcast_ref::<LAccess>().copied(),
            _ => None,
        };
        let content = match &key {
            Some(LObj::Content(c)) if c.as_unlockable().is_some() => Some(*c),
            _ => None,
        };
        match &of {
            // `Settable`: buildings and units
            Some(LObj::Building(b)) => {
                if let Some(property) = access {
                    if value.isobj {
                        b.set_prop_obj(property, value.objval.clone());
                    } else {
                        b.set_prop(property, value.numval);
                    }
                } else if let Some(c) = content {
                    b.set_prop_content(c, value.num());
                }
            }
            Some(LObj::Entity(e)) => {
                if let Some(u) = e.rc_unitc() {
                    if let Some(property) = access {
                        if value.isobj {
                            u.set_prop_obj(property, value.objval.clone());
                        } else {
                            u.set_prop(property, value.numval);
                        }
                    } else if let Some(c) = content {
                        u.set_prop_content(c, value.num());
                    }
                }
                // bullets are `Settable` too
                if let Some(b) = e.rc_bulletc() {
                    if let Some(property) = access {
                        if value.isobj {
                            crate::entities::comp::bullet_comp::BulletComp::set_prop_obj(&*b, property, value.objval.clone());
                        } else {
                            crate::entities::comp::bullet_comp::BulletComp::set_prop(&*b, property, value.numval);
                        }
                    } else if let Some(c) = content {
                        crate::entities::comp::bullet_comp::BulletComp::set_prop_content(&*b, c.as_unlockable().unwrap(), value.num());
                    }
                }
            }
            _ => {}
        }
    }
}

/// `SyncI`
pub struct SyncI {
    pub variable: LVarRef,
}

impl SyncI {
    /// 20 syncs per second
    pub const syncInterval: i64 = 1000 / 20;

    pub fn new(variable: LVarRef) -> SyncI {
        SyncI { variable }
    }
}

impl LInstruction for SyncI {
    fn run(&self, exec: &mut LExecutor) {
        let Some(build) = exec.build.as_ref().and_then(|b| b.upgrade()) else { return };
        let (constant, sync_time) = {
            let v = self.variable.borrow();
            (v.constant, v.sync_time)
        };
        if !constant && arc_core::util::time::Time::time_since_millis(sync_time) > Self::syncInterval {
            let (id, value) = {
                let mut v = self.variable.borrow_mut();
                v.sync_time = arc_core::util::time::Time::millis();
                (v.id, if v.isobj { crate::logic::l_var::lobj_to_jobj(v.objval.as_ref()) } else { Some(crate::io::type_io::JObj::Double(v.numval)) })
            };
            crate::gen_::call::Call::sync_variable(Some(build), id, value);
        }
    }
}

impl LExecutor {
    /// `syncVariable(Building building, int variable, Object value)`
    #[mindustry_attrs::remote(unreliable, packet = "SyncVariableCallPacket")]
    pub fn sync_variable(building: Option<Rc<dyn Buildingc>>, variable: i32, value: Option<crate::io::type_io::JObj>) {
        let Some(building) = building else { return };
        if let Some(build) = building.find_class::<LogicBuild>() {
            if let Some(v) = build.executor.borrow().optional_var_index(variable) {
                let mut v = v.borrow_mut();
                if !v.constant {
                    match crate::logic::l_var::jobj_to_lvalue(value) {
                        Ok(n) => {
                            v.isobj = false;
                            v.numval = n;
                        }
                        Err(o) => {
                            v.isobj = true;
                            v.objval = o;
                        }
                    }
                }
            }
        }
    }
}

/// `ClientDataI`
pub struct ClientDataI {
    pub channel: LVarRef,
    pub value: LVarRef,
    pub reliable: LVarRef,
}

impl ClientDataI {
    pub fn new(channel: LVarRef, value: LVarRef, reliable: LVarRef) -> ClientDataI {
        ClientDataI { channel, value, reliable }
    }
}

impl LInstruction for ClientDataI {
    fn run(&self, _exec: &mut LExecutor) {
        let channel = self.channel.borrow().objval_if_obj();
        if let Some(LObj::Str(c)) = channel {
            let v = {
                let v = self.value.borrow();
                if v.isobj { crate::logic::l_var::lobj_to_jobj(v.objval.as_ref()) } else { Some(crate::io::type_io::JObj::Double(v.numval)) }
            };
            if self.reliable.borrow().bool() {
                crate::gen_::call::Call::client_logic_data_reliable(Some(c.to_string()), v);
            } else {
                crate::gen_::call::Call::client_logic_data_unreliable(Some(c.to_string()), v);
            }
        }
    }
}

/// `EffectI`
pub struct EffectI {
    pub type_: Option<crate::logic::logic_fx::EffectEntry>,
    pub x: LVarRef,
    pub y: LVarRef,
    pub rotation: LVarRef,
    pub color: LVarRef,
    pub data: LVarRef,
}

impl EffectI {
    pub fn new(type_: Option<crate::logic::logic_fx::EffectEntry>, x: LVarRef, y: LVarRef, rotation: LVarRef, color: LVarRef, data: LVarRef) -> EffectI {
        EffectI { type_, x, y, rotation, color, data }
    }
}

impl LInstruction for EffectI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::core::world::World;
        let Some(type_) = &self.type_ else { return };
        let col = self.color.borrow().num();
        // limit size so people don't create lag with ridiculous numbers (some explosions scale with size)
        let rot = if type_.rotate { self.rotation.borrow().numf() } else { self.rotation.borrow().numf().min(1000.0) };

        let mut c = Color::default();
        c.from_double(col);
        let data: Option<arc_core::rt::java::AnyObj> = match self.data.borrow().obj() {
            Some(LObj::Content(co)) => Some(crate::entities::effect_class::content_data(*co)),
            Some(LObj::Str(s)) => Some(Rc::new(s.to_string())),
            Some(LObj::Building(b)) => Some(Rc::new(b.clone())),
            Some(LObj::Entity(e)) => Some(crate::entities::effect_class::entity_data(e.clone())),
            Some(LObj::Team(t)) => Some(Rc::new(*t)),
            Some(LObj::Other(o)) => Some(o.clone()),
            None => None,
        };
        type_.effect.at_full(World::unconv(self.x.borrow().numf()), World::unconv(self.y.borrow().numf()), rot, c, data);
    }
}

/// `FlushMessageI`
pub struct FlushMessageI {
    pub type_: crate::logic::message_type::MessageType,
    pub duration: LVarRef,
    pub out_success: LVarRef,
}

impl FlushMessageI {
    pub fn new(type_: crate::logic::message_type::MessageType, duration: LVarRef, out_success: LVarRef) -> FlushMessageI {
        FlushMessageI { type_, duration, out_success }
    }
}

impl LInstruction for FlushMessageI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::logic::message_type::MessageType as M;
        // set default to success
        self.out_success.borrow_mut().setnum(1.0);
        if Vars::headless() && self.type_ != M::mission {
            exec.text_buffer.clear();
            return;
        }

        let ui = Vars::ui();
        let hud = ui.hudfrag.borrow().clone();
        if self.type_ == M::announce && ui.has_announcement()
            || self.type_ == M::notify && hud.as_ref().is_some_and(|h| h.has_toast())
            || self.type_ == M::toast && ui.has_announcement()
        {
            // backwards compatibility; if it is @wait, block execution
            let wait = Vars::logic_vars().wait_var();
            if std::rc::Rc::ptr_eq(&self.out_success, &wait) {
                exec.counter().borrow_mut().numval -= 1.0;
                exec.yield_ = true;
            } else {
                // set outSuccess=false to let user retry.
                self.out_success.borrow_mut().setnum(0.0);
            }
            return;
        }

        let mut text = crate::core::ui::UI::format_icons(&String::from_utf16_lossy(&exec.text_buffer));
        if let Some(substr) = text.strip_prefix('@') {
            if arc_core::core::Core::bundle().has(substr) {
                text = arc_core::core::Core::bundle().get(substr);
            }
        }

        match self.type_ {
            M::notify => {
                if let Some(h) = &hud {
                    h.show_toast_icon(crate::gen_::Icon::info(), &text);
                }
            }
            M::announce => ui.announce_duration(&text, self.duration.borrow().numf()),
            M::toast => ui.show_info_toast(&text, self.duration.borrow().numf()),
            M::mission => Vars::state().rules.mission = Some(text),
        }

        exec.text_buffer.clear();
    }
}

/// `CutsceneI`
pub struct CutsceneI {
    pub action: crate::logic::cutscene_action::CutsceneAction,
    pub p1: LVarRef,
    pub p2: LVarRef,
    pub p3: LVarRef,
    pub p4: LVarRef,
}

impl CutsceneI {
    pub fn new(action: crate::logic::cutscene_action::CutsceneAction, p1: LVarRef, p2: LVarRef, p3: LVarRef, p4: LVarRef) -> CutsceneI {
        CutsceneI { action, p1, p2, p3, p4 }
    }
}

impl LInstruction for CutsceneI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::logic::cutscene_action::CutsceneAction as A;
        if Vars::headless() {
            return;
        }
        let input = Vars::control().input();

        match self.action {
            A::active => self.p1.borrow_mut().setbool(input.logic_cutscene.get()),
            A::pan => {
                input.logic_cutscene.set(true);
                input.logic_cam_pan.borrow_mut().set_xy(crate::core::world::World::unconv(self.p1.borrow().numf()), crate::core::world::World::unconv(self.p2.borrow().numf()));
                input.logic_cam_speed.set(self.p3.borrow().numf());
            }
            A::zoom => {
                input.logic_cutscene.set(true);
                input.logic_cutscene_zoom.set(arc_core::math::mathf::Mathf::clamp(self.p1.borrow().numf(), 0.0, 1.0));
            }
            A::stop => input.logic_cutscene.set(false),
            A::shake => Vars::renderer().shake(self.p1.borrow().numf(), self.p2.borrow().numf() * 60.0),
            A::getHud => self.p1.borrow_mut().setbool(!input.logic_hide_hud.get()),
            A::setHud => input.logic_hide_hud.set(!self.p1.borrow().bool()),
        }
    }
}

/// `PlaySoundI`
pub struct PlaySoundI {
    pub positional: bool,
    pub id: LVarRef,
    pub volume: LVarRef,
    pub pitch: LVarRef,
    pub pan: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
    pub limit: LVarRef,
}

impl PlaySoundI {
    #[allow(clippy::too_many_arguments)]
    pub fn new(positional: bool, id: LVarRef, volume: LVarRef, pitch: LVarRef, pan: LVarRef, x: LVarRef, y: LVarRef, limit: LVarRef) -> PlaySoundI {
        PlaySoundI { positional, id, volume, pitch, pan, x, y, limit }
    }
}

impl LInstruction for PlaySoundI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::core::world::World;
        let sound = crate::gen_::Sounds::get_sound(self.id.borrow().numi());

        if self.positional {
            sound.at_check(
                World::unconv(self.x.borrow().numf()),
                World::unconv(self.y.borrow().numf()),
                self.pitch.borrow().numf(),
                self.volume.borrow().numf().min(2.0),
                self.limit.borrow().bool(),
            );
        } else {
            let sfx = arc_core::core::Core::audio().sfx_volume.get();
            sound.play_check((self.volume.borrow().numf() * sfx).min(2.0), self.pitch.borrow().numf(), self.pan.borrow().numf(), false, self.limit.borrow().bool());
        }
    }
}

/// `PlayMusicI`
pub struct PlayMusicI {
    pub name: LVarRef,
    pub interrupt: LVarRef,
}

impl PlayMusicI {
    pub fn new(name: LVarRef, interrupt: LVarRef) -> PlayMusicI {
        PlayMusicI { name, interrupt }
    }
}

impl LInstruction for PlayMusicI {
    fn run(&self, _exec: &mut LExecutor) {
        if Vars::headless() {
            return;
        }

        // null music = stop
        let music = crate::audio::sound_control::SoundControl::find_music(Some(&PrintI::to_string(self.name.borrow().objval.as_ref())));
        Vars::control().sound.play_music(music, self.interrupt.borrow().bool());
    }
}

/// `LocalePrintI`
pub struct LocalePrintI {
    pub name: LVarRef,
}

impl LocalePrintI {
    pub fn new(name: LVarRef) -> LocalePrintI {
        LocalePrintI { name }
    }
}

impl LInstruction for LocalePrintI {
    fn run(&self, exec: &mut LExecutor) {
        if exec.text_buffer.len() as i32 >= LExecutor::maxTextBuffer {
            return;
        }

        let n = self.name.borrow();
        if n.isobj {
            let name = PrintI::to_string(n.objval.as_ref());
            let locales = &Vars::state().map_locales;

            let str_value = if Vars::mobile() {
                if locales.contains_property(&format!("{name}.mobile")) { locales.get_property(&format!("{name}.mobile")) } else { locales.get_property(&name) }
            } else {
                locales.get_property(&name)
            };

            exec.text_buffer.extend(str_value.encode_utf16());
        }
    }
}

fn obj_weather(o: Option<&LObj>) -> Option<&'static dyn crate::type_::weather_class::WeatherT> {
    match o {
        Some(LObj::Content(c)) => c.find_class::<crate::type_::weather_class::Weather>().map(|w| w.this()),
        _ => None,
    }
}

/// `SenseWeatherI`
pub struct SenseWeatherI {
    pub type_: LVarRef,
    pub to: LVarRef,
}

impl SenseWeatherI {
    pub fn new(type_: LVarRef, to: LVarRef) -> SenseWeatherI {
        SenseWeatherI { type_, to }
    }
}

impl LInstruction for SenseWeatherI {
    fn run(&self, _exec: &mut LExecutor) {
        let active = obj_weather(self.type_.borrow().obj()).is_some_and(|w| w.is_active());
        self.to.borrow_mut().setbool(active);
    }
}

/// `SetWeatherI`
pub struct SetWeatherI {
    pub type_: LVarRef,
    pub state: LVarRef,
}

impl SetWeatherI {
    pub fn new(type_: LVarRef, state: LVarRef) -> SetWeatherI {
        SetWeatherI { type_, state }
    }
}

impl LInstruction for SetWeatherI {
    fn run(&self, _exec: &mut LExecutor) {
        use crate::type_::weather_class::WeatherStateComp;
        let Some(weather) = obj_weather(self.type_.borrow().obj()) else { return };
        if self.state.borrow().bool() {
            if !weather.is_active() {
                // Create is not already active
                let mut v = arc_core::math::geom::vec2::Vec2::default();
                arc_core::math::geom::vector::Vector::set_to_random_direction(&mut v);
                crate::gen_::call::Call::create_weather(Some(weather), 1.0, WeatherStateComp::fadeTime, v.x, v.y);
            } else if let Some(i) = weather.instance() {
                i.set_life(WeatherStateComp::fadeTime);
            }
        } else if let Some(i) = weather.instance() {
            if i.life() > WeatherStateComp::fadeTime {
                i.set_life(WeatherStateComp::fadeTime);
            }
        }
    }
}

/// `SetMarkerI`
pub struct SetMarkerI {
    pub type_: crate::logic::l_marker_control::LMarkerControl,
    pub id: LVarRef,
    pub p1: LVarRef,
    pub p2: LVarRef,
    pub p3: LVarRef,
}

impl SetMarkerI {
    pub fn new(type_: crate::logic::l_marker_control::LMarkerControl, id: LVarRef, p1: LVarRef, p2: LVarRef, p3: LVarRef) -> SetMarkerI {
        SetMarkerI { type_, id, p1, p2, p3 }
    }

    /// The object as a marker texture.
    fn texture_value(o: &LObj) -> Option<crate::game::map_objectives::TextureValue> {
        use crate::game::map_objectives::TextureValue;
        match o {
            LObj::Str(s) => Some(TextureValue::Str(s.to_string())),
            LObj::Content(c) => Some(TextureValue::Content(*c)),
            LObj::Building(b) => Some(TextureValue::Building(b.clone())),
            _ => None,
        }
    }
}

impl LInstruction for SetMarkerI {
    fn run(&self, exec: &mut LExecutor) {
        use crate::game::map_objectives::{control_marker, with_marker, TextureValue};
        use crate::logic::l_marker_control::LMarkerControl;
        if self.type_ == LMarkerControl::remove {
            Vars::state().markers.remove(self.id.borrow().numi());
        } else {
            let Some(marker) = Vars::state().markers.get(self.id.borrow().numi()) else { return };
            if self.type_ == LMarkerControl::flushText {
                let text = String::from_utf16_lossy(&exec.text_buffer);
                with_marker(&marker, |m| m.set_text(&text, self.p1.borrow().bool()));
                exec.text_buffer.clear();
            } else if self.type_ == LMarkerControl::texture {
                if self.p1.borrow().bool() {
                    let text = String::from_utf16_lossy(&exec.text_buffer);
                    with_marker(&marker, |m| m.set_texture(Some(TextureValue::Str(text))));
                    exec.text_buffer.clear();
                } else {
                    let tex = self.p2.borrow().obj().and_then(Self::texture_value);
                    with_marker(&marker, |m| m.set_texture(tex));
                }
            } else {
                let (p1, p2, p3) = (self.p1.borrow().num_or_nan(), self.p2.borrow().num_or_nan(), self.p3.borrow().num_or_nan());
                control_marker(&marker, self.type_, p1, p2, p3);
            }
        }
    }
}

/// `MakeMarkerI`
pub struct MakeMarkerI {
    pub type_: String,
    pub id: LVarRef,
    pub x: LVarRef,
    pub y: LVarRef,
    pub replace: LVarRef,
}

impl MakeMarkerI {
    /// `maxMarkers` (TODO arbitrary number)
    pub const maxMarkers: i32 = 20000;

    pub fn new(type_: String, id: LVarRef, x: LVarRef, y: LVarRef, replace: LVarRef) -> MakeMarkerI {
        MakeMarkerI { type_, id, x, y, replace }
    }
}

impl LInstruction for MakeMarkerI {
    fn run(&self, _exec: &mut LExecutor) {
        let cons = crate::game::map_objectives::MapObjectives::new_marker(&self.type_);
        if let Some(marker) = cons {
            if Vars::state().markers.size() < Self::maxMarkers {
                let mid = self.id.borrow().numi();
                if self.replace.borrow().bool() || !Vars::state().markers.has(mid) {
                    let (x, y) = (self.x.borrow().num(), self.y.borrow().num());
                    crate::game::map_objectives::control_marker(&marker, crate::logic::l_marker_control::LMarkerControl::pos, x, y, 0.0);
                    Vars::state().markers.add(mid, Some(marker));
                }
            }
        }
    }
}

impl LExecutor {
    #[mindustry_attrs::remote(called = server, variants = both, unreliable, packet = "CreateMarkerCallPacket")]
    pub fn create_marker(id: i32, marker: MarkerRef) {
        Vars::state().markers.add(id, Some(marker.0));
    }

    #[mindustry_attrs::remote(called = server, variants = both, unreliable, packet = "RemoveMarkerCallPacket")]
    pub fn remove_marker(id: i32) {
        Vars::state().markers.remove(id);
    }

    #[mindustry_attrs::remote(called = server, variants = both, unreliable, packet = "UpdateMarkerCallPacket")]
    pub fn update_marker(id: i32, control: LMarkerControl, p1: f64, p2: f64, p3: f64) {
        if let Some(marker) = Vars::state().markers.get(id) {
            crate::game::map_objectives::control_marker(&marker, control, p1, p2, p3);
        }
    }

    #[mindustry_attrs::remote(called = server, variants = both, unreliable, packet = "UpdateMarkerTextCallPacket")]
    pub fn update_marker_text(id: i32, type_: LMarkerControl, fetch: bool, text: Option<String>) {
        if let Some(marker) = Vars::state().markers.get(id) {
            if type_ == LMarkerControl::flushText {
                crate::game::map_objectives::with_marker(&marker, |m| m.set_text(&text.unwrap_or_default(), fetch));
            }
        }
    }

    #[mindustry_attrs::remote(called = server, variants = both, unreliable, packet = "UpdateMarkerTextureCallPacket")]
    pub fn update_marker_texture(id: i32, texture: Option<JObj>) {
        if let Some(marker) = Vars::state().markers.get(id) {
            let texture = crate::logic::l_var::jobj_to_lvalue(texture).err().flatten().and_then(|o| SetMarkerI::texture_value(&o));
            crate::game::map_objectives::with_marker(&marker, |m| m.set_texture(texture));
        }
    }
}
