// port of: Mindustry-160.8/core/src/mindustry/ui/builder/UiDslParser.java

use arc_core::rt::java::char_is_whitespace;
use arc_core::util::strings::Strings;

use crate::ui::builder::ui_builder::{Entry, EntryValue, NodeBuilder, TableBuilder};
use crate::ui::builder::ui_key::UiKey;

/// Parses String -> UiBuilders.
/// Text is UTF-16 like Java's `String` (`charAt` indices and line numbers match).
pub struct UiDslParser {
    src: Vec<u16>,
    pos: usize,
    /// whether the most recently parsed value was a quoted string
    last_quoted: bool,
}

fn exception(msg: String) -> ! {
    panic!("SerializationException: {msg}")
}

fn string_of(chars: &[u16]) -> String {
    String::from_utf16_lossy(chars)
}

impl UiDslParser {
    fn new(src: &str) -> UiDslParser {
        UiDslParser { src: src.encode_utf16().collect(), pos: 0, last_quoted: false }
    }

    /// Parses source text into a root TableBuilder (the implicit root table's body).
    /// `parse(String source)`
    pub fn parse(source: &str) -> TableBuilder {
        let mut root = TableBuilder::new();
        let mut p = UiDslParser::new(source);
        p.parse_statements_into(&mut root.0);
        p.skip_ws();
        if !p.at_end() {
            exception(format!("Unexpected character '{}' at line {}", string_of(&[p.peek()]), p.line(p.pos)));
        }
        root
    }

    /// `parseStatementsInto(NodeBuilder<?> node)`
    fn parse_statements_into(&mut self, node: &mut NodeBuilder) {
        self.skip_ws();
        while !self.at_end() && self.peek() != '}' as u16 {
            self.parse_statement(node);
            self.skip_ws();
        }
    }

    /// `parseStatement(NodeBuilder<?> node)`
    fn parse_statement(&mut self, node: &mut NodeBuilder) {
        self.skip_ws();
        if self.at_end() || self.peek() == '"' as u16 {
            exception(format!("Expected identifier at line {}", self.line(self.pos)));
        }
        let ident = self.read_bare_token();
        if ident.is_empty() {
            exception(format!("Unexpected character '{}' at line {}", string_of(&[self.peek()]), self.line(self.pos)));
        }

        if ident == "row" {
            node.entries.push(Entry::new(UiKey::row, EntryValue::Bool(true)));
            return;
        }

        let Some(key) = UiKey::value_of(&ident) else {
            exception(format!("Unknown property: \"{}\" at line {}", ident, self.line(self.pos)));
        };

        //TODO hack: everything before the row ordinal is a node type
        let is_node_type = key.ordinal() < UiKey::row.ordinal();
        self.skip_ws();

        //"ident: value" - shorthand node (label: "text") or plain property (width: 100)
        if !self.at_end() && self.peek() == ':' as u16 {
            self.pos += 1;
            let raw = self.parse_value();

            if is_node_type {
                let mut child = NodeBuilder::create(key);
                // (`raw` stays a String, like the Java `Entry(getShorthandType(key), raw)`)
                child.entries.push(Entry::new(Self::get_shorthand_type(key), EntryValue::Str(raw)));
                self.skip_ws();
                if !self.at_end() && self.peek() == '{' as u16 {
                    self.pos += 1;
                    self.parse_statements_into(&mut child);
                    self.expect('}');
                }
                node.entries.push(Entry::new(child.type_, EntryValue::Node(child)));
            } else {
                let value = self.coerce(raw);
                node.entries.push(Entry::new(key, value));
            }
            return;
        }

        // "ident { ... }" - a node with a block
        if !self.at_end() && self.peek() == '{' as u16 {
            self.pos += 1;
            if !is_node_type {
                exception(format!("Unknown node type '{}' at line {}", ident, self.line(self.pos)));
            }
            let mut child = NodeBuilder::create(key);
            self.parse_statements_into(&mut child);
            self.expect('}');
            node.entries.push(Entry::new(child.type_, EntryValue::Node(child)));
            return;
        }

        // bare "ident" - childless node (e.g. "space")
        if !is_node_type {
            exception(format!("Unknown node type '{}' at line {}", ident, self.line(self.pos)));
        }
        node.entries.push(Entry::new(key, EntryValue::Node(NodeBuilder::create(key))));
    }

    /// for statements such as image: "cat", the key type is region, not text.
    /// `getShorthandType(UiKey key)`
    fn get_shorthand_type(key: UiKey) -> UiKey {
        match key {
            UiKey::image => UiKey::region,
            _ => UiKey::text,
        }
    }

    /// Converts a parsed bare token into the most specific type it looks like; quoted strings stay strings.
    /// `coerce(String raw)`
    fn coerce(&self, raw: String) -> EntryValue {
        if self.last_quoted {
            return EntryValue::Str(raw);
        }
        if raw == "true" {
            return EntryValue::Bool(true);
        }
        if raw == "false" {
            return EntryValue::Bool(false);
        }

        let value = Strings::parse_float_or(&raw, f32::NAN);
        if !value.is_nan() {
            EntryValue::Float(value)
        } else {
            EntryValue::Str(raw)
        }
    }

    /// `parseValue()`
    fn parse_value(&mut self) -> String {
        self.skip_ws();
        if !self.at_end() && self.peek() == '"' as u16 {
            self.last_quoted = true;
            return self.parse_string();
        }
        self.last_quoted = false;
        let tok = self.read_bare_token();
        if tok.is_empty() {
            exception(format!("Expected value at line {}", self.line(self.pos)));
        }
        tok
    }

    /// `parseString()`
    fn parse_string(&mut self) -> String {
        self.pos += 1; // opening quote
        let mut sb: Vec<u16> = Vec::new();
        while !self.at_end() && self.peek() != '"' as u16 {
            let c = self.src[self.pos];
            if c == '\\' as u16 && self.pos + 1 < self.src.len() {
                let next = self.src[self.pos + 1];
                sb.push(if next == 'n' as u16 { '\n' as u16 } else { next }); //parse \n
                self.pos += 2;
                continue;
            }
            sb.push(c);
            self.pos += 1;
        }
        if self.at_end() {
            exception(format!("Unterminated string starting at line {}", self.line(self.pos)));
        }
        self.pos += 1; // closing quote
        string_of(&sb)
    }

    // reads until whitespace/brace/colon; covers identifiers, numbers, and bare-word values alike
    /// `readBareToken()`
    fn read_bare_token(&mut self) -> String {
        let start = self.pos;
        while !self.at_end() {
            let c = self.src[self.pos];
            if char_is_whitespace(c) || c == '{' as u16 || c == '}' as u16 || c == ':' as u16 {
                break;
            }
            self.pos += 1;
        }
        string_of(&self.src[start..self.pos])
    }

    /// `skipWs()`
    fn skip_ws(&mut self) {
        while !self.at_end() {
            let c = self.src[self.pos];
            if char_is_whitespace(c) {
                self.pos += 1;
                continue;
            }
            if c == '/' as u16 && self.pos + 1 < self.src.len() && self.src[self.pos + 1] == '/' as u16 {
                // line comment
                while !self.at_end() && self.src[self.pos] != '\n' as u16 {
                    self.pos += 1;
                }
                continue;
            }
            break;
        }
    }

    /// `expect(char c)`
    fn expect(&mut self, c: char) {
        if self.at_end() || self.peek() != c as u16 {
            let found = if self.at_end() { "<eof>".to_string() } else { string_of(&[self.peek()]) };
            exception(format!("Expected '{}', found '{}' at line {}", c, found, self.line(self.pos)));
        }
        self.pos += 1;
    }

    /// `atEnd()`
    fn at_end(&self) -> bool {
        self.pos >= self.src.len()
    }

    /// `peek()`
    fn peek(&self) -> u16 {
        self.src[self.pos]
    }

    // counts newlines up to (not including) the given index to determine the 1-based line number
    /// `line(int index)`
    fn line(&self, index: usize) -> i32 {
        let mut line = 1;
        let end = index.min(self.src.len());
        for i in 0..end {
            if self.src[i] == '\n' as u16 {
                line += 1;
            }
        }
        line
    }
}
