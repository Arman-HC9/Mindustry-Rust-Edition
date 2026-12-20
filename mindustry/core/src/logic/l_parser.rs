// port of: Mindustry-160.8/core/src/mindustry/logic/LParser.java

use std::cell::RefCell;
use std::collections::HashMap;

use crate::ctype::content_type::ContentType;
use crate::logic::l_assembler::LAssembler;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_statement::LStatement;
use crate::logic::l_statements::{InvalidStatement, JumpStatement};
use crate::logic::logic_io::LogicIO;
use crate::vars::Vars;

const MAX_JUMPS: usize = 500;

/// `JumpIndex`: the index of a statement in the statement list and the label it jumps to.
struct JumpIndex {
    statement: usize,
    location: String,
}

thread_local! {
    /// `jumps`
    static JUMPS: RefCell<Vec<JumpIndex>> = const { RefCell::new(Vec::new()) };
    /// `jumpLocations`
    static JUMP_LOCATIONS: RefCell<HashMap<String, i32>> = RefCell::new(HashMap::new());
}

/// `LParser`
pub struct LParser {
    statements: Vec<Box<dyn LStatement>>,
    chars: Vec<u16>,
    pos: usize,
    line: i32,
    tok: usize,
    privileged: bool,
    tokens: Vec<String>,
}

fn is(c: u16, ch: char) -> bool {
    c == ch as u16
}

impl LParser {
    /// `LParser(String text, boolean privileged)`
    pub fn new(text: &str, privileged: bool) -> LParser {
        let mut chars: Vec<u16> = text.encode_utf16().collect();

        // normalize CRLF and lone-CR line endings to LF in place; avoids extra allocations, and an extra \n is harmless
        for c in chars.iter_mut() {
            if *c == '\r' as u16 {
                *c = '\n' as u16;
            }
        }
        LParser { statements: Vec::new(), chars, pos: 0, line: 0, tok: 0, privileged, tokens: vec![String::new(); 16] }
    }

    fn comment(&mut self) {
        // read until \n or eof
        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            self.pos += 1;
            if c == '\n' as u16 {
                break;
            }
        }
    }

    fn error(&self, message: &str) -> ! {
        panic!("RuntimeException: Invalid code. {message}")
    }

    fn string(&mut self) -> String {
        let from = self.pos;
        let mut utflen = 0;

        loop {
            self.pos += 1;
            if self.pos >= self.chars.len() {
                break;
            }
            let c = self.chars[self.pos];

            // skip over \n, \" and \\ escape sequences
            // this doesn't actually transform the sequences, as that would output invalid characters into Statement fields and break round-trip parsing
            if is(c, '\\') && self.pos + 1 < self.chars.len() && (is(self.chars[self.pos + 1], 'n') || is(self.chars[self.pos + 1], '"') || is(self.chars[self.pos + 1], '\\')) {
                utflen += Self::utf16size(self.chars[self.pos + 1] as i32);
                self.pos += 1; // consume the escaped character too
                continue;
            }

            // uXXXX: validate 4 hex digits
            if is(c, '\\') && self.pos + 1 < self.chars.len() && is(self.chars[self.pos + 1], 'u') {
                if self.pos + 5 >= self.chars.len() {
                    self.error("Invalid \\u escape; expected 4 hex digits.");
                }
                let mut value: i32 = 0;
                for j in self.pos + 2..=self.pos + 5 {
                    // if any of the digits is invalid, digit() returns -1 and value becomes and stays negative
                    value = (value << 4) | arc_core::rt::java::char_digit(self.chars[j], 16);
                }
                if value < 0 {
                    self.error("Invalid \\u escape; expected 4 hex digits.");
                }
                utflen += Self::utf16size(value);
                self.pos += 5; // consume u and the 4 hex digits
                continue;
            }

            if is(c, '\n') {
                self.error("Missing closing quote \" before end of line.");
            } else if is(c, '"') {
                break;
            }

            utflen += Self::utf16size(c as i32);
        }

        if self.pos >= self.chars.len() || !is(self.chars[self.pos], '"') {
            self.error("Missing closing quote \" before end of file.");
        }
        if utflen > 65535 {
            self.error("String value too long.");
        }

        self.pos += 1; // move past the closing quote

        String::from_utf16_lossy(&self.chars[from..self.pos])
    }

    /// `utf16size(int c)`
    pub fn utf16size(c: i32) -> i32 {
        // see ByteBufferOutput.writeUTF()
        if c != 0 && c < 0x80 { 1 } else if c < 0x800 { 2 } else { 3 }
    }

    fn token(&mut self) -> String {
        let from = self.pos;

        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if is(c, '\n') || is(c, ' ') || is(c, '#') || is(c, '\t') || is(c, ';') || is(c, '"') {
                break;
            }
            self.pos += 1;
        }

        String::from_utf16_lossy(&self.chars[from..self.pos])
    }

    /// Apply changes after reading a list of tokens.
    fn check_read(&mut self) {
        if self.tokens[0] == "op" {
            // legacy name change
            let t = self.tokens[1].clone();
            self.tokens[1] = match t.as_str() {
                "atan2" => "angle".to_string(),
                "dst" => "len".to_string(),
                _ => t,
            };
        }
        if self.tokens[0] == "status" && Vars::content().get_by_name(ContentType::status, Some(&self.tokens[2])).is_some() {
            self.tokens[2] = format!("@status-{}", self.tokens[2]);
        }
    }

    /// Reads the next statement until EOL/EOF.
    fn statement(&mut self) {
        let mut expect_next = false;
        self.tok = 0;

        while self.pos < self.chars.len() {
            let c = self.chars[self.pos];
            if self.tok >= self.tokens.len() {
                self.error(&format!("Line too long; may only contain {} tokens", self.tokens.len()));
            }

            // reached end of line, bail out.
            if is(c, '\n') || is(c, ';') {
                break;
            }

            if expect_next && !is(c, ' ') && !is(c, '#') && !is(c, '\t') {
                self.error("Expected space after string/token.");
            }

            expect_next = false;

            if is(c, '#') {
                self.comment();
                break;
            } else if is(c, '"') {
                let s = self.string();
                self.tokens[self.tok] = s;
                self.tok += 1;
                expect_next = true;
            } else if !is(c, ' ') && !is(c, '\t') {
                let s = self.token();
                self.tokens[self.tok] = s;
                self.tok += 1;
                expect_next = true;
            } else {
                self.pos += 1;
            }
        }

        // only process lines with at least 1 token
        if self.tok > 0 {
            self.check_read();

            // store jump location, always ends with colon
            if self.tok == 1 && self.tokens[0].ends_with(':') {
                if JUMP_LOCATIONS.with(|j| j.borrow().len()) >= MAX_JUMPS {
                    self.error(&format!("Too many jump locations. Max jumps: {MAX_JUMPS}"));
                }
                let label = self.tokens[0][..self.tokens[0].len() - 1].to_string();
                if JUMP_LOCATIONS.with(|j| j.borrow().contains_key(&label)) {
                    self.error(&format!("Jump label already defined: \"{label}\"."));
                }
                JUMP_LOCATIONS.with(|j| j.borrow_mut().insert(label, self.line));
            } else {
                let mut jump_loc: Option<String> = None;
                // clean up jump position before parsing
                let was_jump = self.tokens[0] == "jump" && self.tok > 1 && !arc_core::util::strings::Strings::can_parse_int(&self.tokens[1]);
                if was_jump {
                    jump_loc = Some(self.tokens[1].clone());
                    self.tokens[1] = "-1".to_string();
                }

                for i in 1..self.tok {
                    if self.tokens[i] == "@configure" {
                        self.tokens[i] = "@config".to_string();
                    }
                    if self.tokens[i] == "configure" {
                        self.tokens[i] = "config".to_string();
                    }
                }

                let tokens: Vec<String> = self.tokens[..self.tok].to_vec();
                // replace invalid statements
                let mut st: Option<Box<dyn LStatement>> = LogicIO::read(&tokens, self.tok).unwrap_or_else(|_| Some(Box::new(InvalidStatement::default())));

                // discard misplaced privileged instructions
                if !self.privileged && st.as_ref().is_some_and(|s| s.privileged()) {
                    st = Some(Box::new(InvalidStatement::default()));
                }

                // store jumps that use labels
                if was_jump && st.as_ref().is_some_and(|s| s.as_any().is::<JumpStatement>()) {
                    JUMPS.with(|j| j.borrow_mut().push(JumpIndex { statement: self.statements.len(), location: jump_loc.unwrap() }));
                }

                if let Some(st) = st {
                    self.statements.push(st);
                } else {
                    // attempt parsing using custom parser if a match is found; this is for mods
                    if let Some(custom) = LAssembler::custom_parser(&self.tokens[0]) {
                        let parsed = custom(&tokens);

                        match parsed {
                            Some(p) if !self.privileged && p.privileged() => self.statements.push(Box::new(InvalidStatement::default())),
                            Some(p) => self.statements.push(p),
                            // `statements.add(null)` in Java
                            None => self.statements.push(Box::new(InvalidStatement::default())),
                        }
                    } else {
                        // unparseable statement
                        self.statements.push(Box::new(InvalidStatement::default()));
                    }
                }
                self.line += 1;
            }
        }
    }

    /// `parse()`
    pub fn parse(mut self) -> Vec<Box<dyn LStatement>> {
        JUMPS.with(|j| j.borrow_mut().clear());
        JUMP_LOCATIONS.with(|j| j.borrow_mut().clear());

        while self.pos < self.chars.len() && self.line < LExecutor::max_instructions() {
            let c = self.chars[self.pos];
            if is(c, '\n') || is(c, ';') || is(c, ' ') {
                // skip newlines and spaces
                self.pos += 1;
            } else {
                self.statement();
            }
        }

        // load destination indices
        let jumps: Vec<JumpIndex> = JUMPS.with(|j| std::mem::take(&mut *j.borrow_mut()));
        for i in jumps {
            let dest = JUMP_LOCATIONS.with(|j| j.borrow().get(&i.location).copied());
            let Some(dest) = dest else {
                self.error(&format!("Undefined jump location: \"{}\". Make sure the jump label exists and is typed correctly.", i.location));
            };
            self.statements[i.statement].as_any_mut().downcast_mut::<JumpStatement>().expect("JumpStatement").dest_index = dest;
        }

        self.statements
    }
}
