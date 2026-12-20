// port of: Mindustry-160.8/core/src/mindustry/logic/LAssembler.java

//! "Compiles" a sequence of statements into instructions.
//!
//! Port notes: the variables are shared `LVarRef`s; `vars` and `instructions` have interior mutability so that
//! `LStatement::build` can take `&LAssembler`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::graphics::color::Color;
use arc_core::graphics::colors::Colors;
use arc_core::rt::java::char_digit;
use arc_core::struct_::ordered_map::OrderedMap;
use arc_core::util::strings::Strings;

use crate::logic::l_executor::LInstruction;
use crate::logic::l_parser::LParser;
use crate::logic::l_statement::LStatement;
use crate::logic::l_var::{LObj, LVar, LVarRef};
use crate::vars::Vars;

/// A custom statement parser (`Func<String[], LStatement>`), for mods.
pub type CustomParser = Rc<dyn Fn(&[String]) -> Option<Box<dyn LStatement>>>;

thread_local! {
    /// `customParsers`
    static CUSTOM_PARSERS: RefCell<std::collections::HashMap<String, CustomParser>> = RefCell::new(std::collections::HashMap::new());
}

/// `LAssembler`
pub struct LAssembler {
    pub privileged: Cell<bool>,
    /// Maps names to variable.
    pub vars: RefCell<OrderedMap<String, LVarRef>>,
    /// All instructions to be executed.
    pub instructions: RefCell<Vec<Rc<dyn LInstruction>>>,
}

impl LAssembler {
    /// `customParsers.put(name, parser)`
    pub fn add_custom_parser(name: &str, parser: CustomParser) {
        CUSTOM_PARSERS.with(|p| p.borrow_mut().insert(name.to_string(), parser));
    }

    /// `customParsers.get(name)`
    pub fn custom_parser(name: &str) -> Option<CustomParser> {
        CUSTOM_PARSERS.with(|p| p.borrow().get(name).cloned())
    }

    /// `LAssembler()`
    pub fn new() -> LAssembler {
        let asm = LAssembler { privileged: Cell::new(false), vars: RefCell::new(OrderedMap::new()), instructions: RefCell::new(Vec::new()) };
        // instruction counter
        asm.put_var("@counter").borrow_mut().isobj = false;
        // currently controlled unit
        asm.put_const_obj("@unit", None);
        // reference to self
        asm.put_const_obj("@this", None);
        asm
    }

    /// `assemble(String data, boolean privileged)`
    pub fn assemble(data: &str, privileged: bool) -> LAssembler {
        let asm = LAssembler::new();
        let st = Self::read(data, privileged);

        asm.privileged.set(privileged);

        let instructions: Vec<Rc<dyn LInstruction>> = st.iter().filter_map(|l| l.build(&asm)).collect();
        *asm.instructions.borrow_mut() = instructions;
        asm
    }

    /// `write(Seq<LStatement> statements)`
    pub fn write(statements: &[Box<dyn LStatement>]) -> String {
        let mut out = String::new();
        for s in statements {
            s.write(&mut out);
            out.push('\n');
        }

        out
    }

    /// `write(Seq<LStatement> statements)` for statements held by the UI (borrowed from their shared cells).
    pub fn write_refs(statements: &[&dyn LStatement]) -> String {
        let mut out = String::new();
        for s in statements {
            s.write(&mut out);
            out.push('\n');
        }

        out
    }

    /// Parses a sequence of statements from a string.
    /// `read(String text, boolean privileged)`
    pub fn read(text: &str, privileged: bool) -> Vec<Box<dyn LStatement>> {
        // don't waste time parsing null/empty text
        if text.is_empty() {
            return Vec::new();
        }
        LParser::new(text, privileged).parse()
    }

    /// @return a variable by name. This may be a constant variable referring to a number or object.
    /// @param symbol the string literal, numeric literal, or variable name. Leading or trailing spaces are not allowed.
    /// `var(String symbol)`
    pub fn var(&self, symbol: &str) -> LVarRef {
        if let Some(const_var) = Vars::logic_vars().get(symbol, self.privileged.get()) {
            return const_var;
        }

        // string case
        let chars: Vec<char> = symbol.chars().collect();
        if chars.len() > 1 && chars[0] == '"' && chars[chars.len() - 1] == '"' {
            let inner: String = chars[1..chars.len() - 1].iter().collect();
            return self.put_const_obj(&format!("___{symbol}"), Some(LObj::Str(Rc::from(Self::unescape(&inner).as_str()))));
        }

        // use a positive invalid number if number might be negative, else use a negative invalid number
        let mut value = Self::parse_double(symbol);

        if value.is_nan() {
            self.put_var(symbol)
        } else {
            if value.is_infinite() {
                value = 0.0;
            }
            // this creates a hidden const variable with the specified value
            self.put_const_num(&format!("___{}", arc_core::rt::java::double_to_string(value)), value)
        }
    }

    /// Decodes \n, \", \\ and uXXXX escape sequences in a string literal's contents (quotes already stripped).
    /// `unescape(String s)`
    pub fn unescape(s: &str) -> String {
        if !s.contains('\\') {
            return s.to_string();
        }

        let units: Vec<u16> = s.encode_utf16().collect();
        let mut out: Vec<u16> = Vec::with_capacity(units.len());
        let mut i = 0;
        while i < units.len() {
            let c = units[i];
            if c == '\\' as u16 && i + 1 < units.len() {
                let next = units[i + 1];
                if next == 'n' as u16 {
                    out.push('\n' as u16);
                    i += 2;
                    continue;
                } else if next == '"' as u16 || next == '\\' as u16 {
                    out.push(next);
                    i += 2;
                    continue;
                } else if next == 'u' as u16 && i + 5 < units.len() {
                    let hex = String::from_utf16_lossy(&units[i + 2..i + 6]);
                    out.push(arc_core::rt::java::parse_int(&hex, 16).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{hex}\"")) as u16);
                    i += 6;
                    continue;
                }
            }
            out.push(c);
            i += 1;
        }
        String::from_utf16_lossy(&out)
    }

    /// `parseDouble(String symbol)`
    pub fn parse_double(symbol: &str) -> f64 {
        // fail fast for obvious non-numbers
        let Some(first) = symbol.chars().next() else { return f64::NAN };
        if !Self::is_num_start(first) {
            return f64::NAN;
        }

        // parse hex/binary syntax
        if symbol.starts_with("0b") {
            return Self::parse_hex_or_bin(false, symbol, true, 2);
        }
        if symbol.starts_with("+0b") {
            return Self::parse_hex_or_bin(false, symbol, true, 3);
        }
        if symbol.starts_with("-0b") {
            return Self::parse_hex_or_bin(true, symbol, true, 3);
        }
        if symbol.starts_with("0x") {
            return Self::parse_hex_or_bin(false, symbol, false, 2);
        }
        if symbol.starts_with("+0x") {
            return Self::parse_hex_or_bin(false, symbol, false, 3);
        }
        if symbol.starts_with("-0x") {
            return Self::parse_hex_or_bin(true, symbol, false, 3);
        }
        let len = symbol.encode_utf16().count();
        if symbol.starts_with("%[") && symbol.ends_with(']') && len > 3 {
            return Self::parse_named_color(symbol);
        }
        if symbol.starts_with('%') && (len == 7 || len == 9) {
            return Self::parse_color(symbol);
        }

        Strings::parse_double(symbol, f64::NAN)
    }

    /// `isNumStart(char c)`
    pub fn is_num_start(c: char) -> bool {
        // note that 'e10' isn't a valid number; '%ffffff' is. Hex numbers start with '0x'.
        c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == '%'
    }

    /// parses *unsigned* hex or bin number, including negative ones (0xffffffffffffffff as -1)
    /// detects overflow by input length and uses bit manipulation to avoid signed arithmetics
    /// `parseHexOrBin(boolean negative, String s, boolean binary, int offset)`
    pub fn parse_hex_or_bin(negative: bool, s: &str, binary: bool, offset: i32) -> f64 {
        let chars: Vec<u16> = s.encode_utf16().collect();
        let end = chars.len() as i32;
        if offset >= end {
            return f64::NAN;
        }

        let mut pos = offset;
        while pos < end && chars[pos as usize] == '0' as u16 {
            // skip leading zeros to avoid incorrect overflow detection
            pos += 1;
        }

        let shift = if binary { 1 } else { 4 };
        if end - pos > 64 / shift {
            return f64::NAN;
        }

        let mut acc: i64 = 0;
        let radix = 1 << shift;
        while pos < end {
            let digit = char_digit(chars[pos as usize], radix);
            if digit < 0 {
                return f64::NAN;
            }
            acc = (acc << shift) | digit as i64;
            pos += 1;
        }
        if negative { (acc.wrapping_neg()) as f64 } else { acc as f64 }
    }

    /// `parseColor(String symbol)`
    pub fn parse_color(symbol: &str) -> f64 {
        let r = Strings::parse_int_range(symbol, 16, 0, 1, 3);
        let g = Strings::parse_int_range(symbol, 16, 0, 3, 5);
        let b = Strings::parse_int_range(symbol, 16, 0, 5, 7);
        let a = if symbol.encode_utf16().count() == 9 { Strings::parse_int_range(symbol, 16, 0, 7, 9) } else { 255 };

        Color::to_double_bits_i(r, g, b, a)
    }

    /// `parseNamedColor(String symbol)`
    pub fn parse_named_color(symbol: &str) -> f64 {
        let inner: String = symbol.chars().skip(2).take(symbol.chars().count() - 3).collect();
        match Colors::get(&inner) {
            Some(c) => c.to_double_bits(),
            None => f64::NAN,
        }
    }

    /// Adds a constant numeric value by name.
    /// `putConst(String name, Object value)` (a `Number`)
    pub fn put_const_num(&self, name: &str, value: f64) -> LVarRef {
        let var = self.put_var(name);
        {
            let mut v = var.borrow_mut();
            v.isobj = false;
            v.numval = value;
            v.objval = None;
            v.constant = true;
        }
        var
    }

    /// Adds a constant object value by name.
    /// `putConst(String name, Object value)`
    pub fn put_const_obj(&self, name: &str, value: Option<LObj>) -> LVarRef {
        let var = self.put_var(name);
        {
            let mut v = var.borrow_mut();
            v.isobj = true;
            v.objval = value;
            v.constant = true;
        }
        var
    }

    /// Registers a variable name mapping.
    /// `putVar(String name)`
    pub fn put_var(&self, name: &str) -> LVarRef {
        if let Some(v) = self.vars.borrow().get(&name.to_string()) {
            return v.clone();
        }
        // variables are null objects by default
        let mut var = LVar::new(name);
        var.isobj = true;
        let var = Rc::new(RefCell::new(var));
        self.vars.borrow_mut().put(name.to_string(), var.clone());
        var
    }

    /// `getVar(String name)`
    pub fn get_var(&self, name: &str) -> Option<LVarRef> {
        self.vars.borrow().get(&name.to_string()).cloned()
    }
}

impl Default for LAssembler {
    fn default() -> Self {
        Self::new()
    }
}
