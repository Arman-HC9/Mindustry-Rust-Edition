// port of: Arc-160.8/extensions/tiled/src/arc/maps/loaders/XmlReader.java

//! Lightweight XML parser. Supports a subset of XML features: elements, attributes, text, predefined entities, CDATA,
//! mixed content. Namespaces are parsed as part of the element or attribute name. Prologs and doctypes are ignored. Only
//! 8-bit character encodings are supported. Input is assumed to be well formed.
//!
//! The default behavior is to parse the XML into a DOM. Extends this class and override methods to perform event driven
//! parsing. When this is done, the parse methods will return null.
//! @author Nathan Sweet
//!
//! Port notes: the Ragel state machine (generated from XmlReader.rl) runs on UTF-16 units like the Java `char[]`. The
//! DOM nodes are shared `XmlRef = Rc<RefCell<Xml>>` (parent as `Weak`). The overridable event methods (`open`,
//! `attribute`, `entity`, `text`, `close`) are the trait [`XmlEvents`], whose defaults build the DOM.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use arc_core::files::fi::Fi;
use arc_core::rt::java::{parse_boolean, parse_float, parse_int};
use arc_core::struct_::object_map::ObjectMap;

/// A shared XML element.
pub type XmlRef = Rc<RefCell<Xml>>;

const XML_START: i32 = 1;

const XML_ACTIONS: [u8; 26] = [0, 1, 0, 1, 1, 1, 2, 1, 3, 1, 4, 1, 5, 1, 6, 1, 7, 2, 0, 6, 2, 1, 4, 2, 2, 4];

const XML_KEY_OFFSETS: [u8; 36] =
    [0, 0, 4, 9, 14, 20, 26, 30, 35, 36, 37, 42, 46, 50, 51, 52, 56, 57, 62, 67, 73, 79, 83, 88, 89, 90, 95, 99, 103, 104, 108, 109, 110, 111, 112, 115];

const XML_TRANS_KEYS: [u16; 116] = [
    32, 60, 9, 13, 32, 47, 62, 9, 13, 32, 47, 62, 9, 13, 32, 47, 61, 62, 9, 13, 32, 47, 61, 62, 9, 13, 32, 61, 9, 13, 32, 34, 39, 9, 13, 34, 34, 32,
    47, 62, 9, 13, 32, 62, 9, 13, 32, 62, 9, 13, 39, 39, 32, 60, 9, 13, 60, 32, 47, 62, 9, 13, 32, 47, 62, 9, 13, 32, 47, 61, 62, 9, 13, 32, 47,
    61, 62, 9, 13, 32, 61, 9, 13, 32, 34, 39, 9, 13, 34, 34, 32, 47, 62, 9, 13, 32, 62, 9, 13, 32, 62, 9, 13, 60, 32, 47, 9, 13, 62, 62, 39, 39,
    32, 9, 13, 0,
];

const XML_SINGLE_LENGTHS: [u8; 36] = [0, 2, 3, 3, 4, 4, 2, 3, 1, 1, 3, 2, 2, 1, 1, 2, 1, 3, 3, 4, 4, 2, 3, 1, 1, 3, 2, 2, 1, 2, 1, 1, 1, 1, 1, 0];

const XML_RANGE_LENGTHS: [u8; 36] = [0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 0, 1, 0, 0, 0, 0, 1, 0];

const XML_INDEX_OFFSETS: [i16; 36] =
    [0, 0, 4, 9, 14, 20, 26, 30, 35, 37, 39, 44, 48, 52, 54, 56, 60, 62, 67, 72, 78, 84, 88, 93, 95, 97, 102, 106, 110, 112, 116, 118, 120, 122, 124, 127];

const XML_INDICIES: [u8; 129] = [
    0, 2, 0, 1, 2, 1, 1, 2, 3, 5, 6, 7, 5, 4, 9, 10, 1, 11, 9, 8, 13, 1, 14, 1, 13, 12, 15, 16, 15, 1, 16, 17, 18, 16, 1, 20, 19, 22, 21, 9, 10,
    11, 9, 1, 23, 24, 23, 1, 25, 11, 25, 1, 20, 26, 22, 27, 29, 30, 29, 28, 32, 31, 30, 34, 1, 30, 33, 36, 37, 38, 36, 35, 40, 41, 1, 42, 40, 39,
    44, 1, 45, 1, 44, 43, 46, 47, 46, 1, 47, 48, 49, 47, 1, 51, 50, 53, 52, 40, 41, 42, 40, 1, 54, 55, 54, 1, 56, 42, 56, 1, 57, 1, 57, 34, 57,
    1, 1, 58, 59, 58, 51, 60, 53, 61, 62, 62, 1, 1, 0,
];

const XML_TRANS_TARGS: [u8; 63] = [
    1, 0, 2, 3, 3, 4, 11, 34, 5, 4, 11, 34, 5, 6, 7, 6, 7, 8, 13, 9, 10, 9, 10, 12, 34, 12, 14, 14, 16, 15, 17, 16, 17, 18, 30, 18, 19, 26, 28,
    20, 19, 26, 28, 20, 21, 22, 21, 22, 23, 32, 24, 25, 24, 25, 27, 28, 27, 29, 31, 35, 33, 33, 34,
];

const XML_TRANS_ACTIONS: [u8; 63] = [
    0, 0, 0, 1, 0, 3, 3, 20, 1, 0, 0, 9, 0, 11, 11, 0, 0, 0, 0, 1, 17, 0, 13, 5, 23, 0, 1, 0, 1, 0, 0, 0, 15, 1, 0, 0, 3, 3, 20, 1, 0, 0, 9, 0,
    11, 11, 0, 0, 0, 0, 1, 17, 0, 13, 5, 23, 0, 0, 0, 7, 1, 0, 0,
];

fn string(data: &[u16], offset: usize, count: usize) -> String {
    String::from_utf16_lossy(&data[offset..offset + count])
}

/// The overridable methods of `XmlReader` (event driven parsing). The defaults build the DOM (`*_base`).
pub trait XmlEvents {
    fn reader(&mut self) -> &mut XmlReader;

    fn open(&mut self, name: String) {
        self.reader().open_base(name);
    }

    fn attribute(&mut self, name: String, value: String) {
        self.reader().attribute_base(name, value);
    }

    fn entity(&mut self, name: &str) -> Option<String> {
        XmlReader::entity_base(name)
    }

    fn text(&mut self, text: String) {
        self.reader().text_base(text);
    }

    fn close(&mut self) {
        self.reader().close_base();
    }
}

#[derive(Default)]
pub struct XmlReader {
    elements: Vec<XmlRef>,
    text_buffer: String,
    root: Option<XmlRef>,
    current: Option<XmlRef>,
}

impl XmlEvents for XmlReader {
    fn reader(&mut self) -> &mut XmlReader {
        self
    }
}

impl XmlReader {
    pub fn new() -> Self {
        Self::default()
    }

    /// `parse(String xml)`
    pub fn parse(&mut self, xml: &str) -> Option<XmlRef> {
        let data: Vec<u16> = xml.encode_utf16().collect();
        parse_chars(self, &data, 0, data.len())
    }

    /// `parse(Fi file)`
    pub fn parse_file(&mut self, file: &Fi) -> Option<XmlRef> {
        let text = match arc_core::rt::throwable::try_catch(|| file.read_string_charset(Some("UTF-8"))) {
            Ok(t) => t,
            Err(ex) => panic!("SerializationException: Error parsing file: {file}: {}", ex.stack_trace_string()),
        };
        self.parse(&text)
    }

    /// `parse(char[] data, int offset, int length)`
    pub fn parse_chars(&mut self, data: &[u16], offset: usize, length: usize) -> Option<XmlRef> {
        parse_chars(self, data, offset, length)
    }

    /// The Java body of `open(String name)`.
    pub fn open_base(&mut self, name: String) {
        let child = Rc::new(RefCell::new(Xml::new(name, self.current.as_ref())));
        if let Some(parent) = &self.current {
            parent.borrow_mut().add_child(child.clone());
        }
        self.elements.push(child.clone());
        self.current = Some(child);
    }

    /// The Java body of `attribute(String name, String value)`.
    pub fn attribute_base(&mut self, name: String, value: String) {
        self.current.as_ref().unwrap_or_else(|| panic!("NullPointerException")).borrow_mut().set_attribute(name, value);
    }

    /// The Java body of `entity(String name)`.
    pub fn entity_base(name: &str) -> Option<String> {
        match name {
            "lt" => return Some("<".into()),
            "gt" => return Some(">".into()),
            "amp" => return Some("&".into()),
            "apos" => return Some("'".into()),
            "quot" => return Some("\"".into()),
            _ => {}
        }
        if let Some(hex) = name.strip_prefix("#x") {
            let v = parse_int(hex, 16).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{hex}\" under radix 16"));
            return Some(String::from_utf16_lossy(&[v as u16]));
        }
        None
    }

    /// The Java body of `text(String text)`.
    pub fn text_base(&mut self, text: String) {
        let current = self.current.as_ref().unwrap_or_else(|| panic!("NullPointerException"));
        let mut c = current.borrow_mut();
        let new_text = match &c.text {
            Some(existing) => format!("{existing}{text}"),
            None => text,
        };
        c.set_text(Some(new_text));
    }

    /// The Java body of `close()`.
    pub fn close_base(&mut self) {
        self.root = self.elements.pop();
        self.current = self.elements.last().cloned();
    }
}

/// `parse(char[] data, int offset, int length)` on any `XmlEvents` implementation.
pub fn parse_chars<E: XmlEvents + ?Sized>(events: &mut E, data: &[u16], offset: usize, length: usize) -> Option<XmlRef> {
    let mut p = offset;
    let mut s = 0usize;
    let mut attribute_name: Option<String> = None;
    let mut has_body = false;

    let mut cs = XML_START;
    let mut goto_targ = 0;

    loop {
        // case 0
        if goto_targ == 0 {
            if p == length {
                goto_targ = 4;
                continue;
            }
            if cs == 0 {
                goto_targ = 5;
                continue;
            }
        }
        // case 1
        if goto_targ <= 1 {
            let c = data[p];
            let mut keys = XML_KEY_OFFSETS[cs as usize] as i32;
            let mut trans = XML_INDEX_OFFSETS[cs as usize] as i32;
            'match_: {
                let klen = XML_SINGLE_LENGTHS[cs as usize] as i32;
                if klen > 0 {
                    let mut lower = keys;
                    let mut upper = keys + klen - 1;
                    while upper >= lower {
                        let mid = lower + ((upper - lower) >> 1);
                        if c < XML_TRANS_KEYS[mid as usize] {
                            upper = mid - 1;
                        } else if c > XML_TRANS_KEYS[mid as usize] {
                            lower = mid + 1;
                        } else {
                            trans += mid - keys;
                            break 'match_;
                        }
                    }
                    keys += klen;
                    trans += klen;
                }

                let klen = XML_RANGE_LENGTHS[cs as usize] as i32;
                if klen > 0 {
                    let mut lower = keys;
                    let mut upper = keys + (klen << 1) - 2;
                    while upper >= lower {
                        let mid = lower + (((upper - lower) >> 1) & !1);
                        if c < XML_TRANS_KEYS[mid as usize] {
                            upper = mid - 2;
                        } else if c > XML_TRANS_KEYS[mid as usize + 1] {
                            lower = mid + 2;
                        } else {
                            trans += (mid - keys) >> 1;
                            break 'match_;
                        }
                    }
                    trans += klen;
                }
            }

            let trans = XML_INDICIES[trans as usize] as usize;
            cs = XML_TRANS_TARGS[trans] as i32;

            if XML_TRANS_ACTIONS[trans] != 0 {
                let mut acts = XML_TRANS_ACTIONS[trans] as usize;
                let mut nacts = XML_ACTIONS[acts] as i32;
                acts += 1;
                let mut jumped = false;
                while nacts > 0 {
                    nacts -= 1;
                    let action = XML_ACTIONS[acts];
                    acts += 1;
                    match action {
                        0 => s = p,
                        1 => {
                            let c = data[s];
                            if c == '?' as u16 || c == '!' as u16 {
                                let is = |i: usize, ch: char| data[s + i] == ch as u16;
                                if is(1, '[') && is(2, 'C') && is(3, 'D') && is(4, 'A') && is(5, 'T') && is(6, 'A') && is(7, '[') {
                                    s += 8;
                                    p = s + 2;
                                    while data[p - 2] != ']' as u16 || data[p - 1] != ']' as u16 || data[p] != '>' as u16 {
                                        p += 1;
                                    }
                                    events.text(string(data, s, p - s - 2));
                                } else if c == '!' as u16 && data[s + 1] == '-' as u16 && data[s + 2] == '-' as u16 {
                                    p = s + 3;
                                    while data[p] != '-' as u16 || data[p + 1] != '-' as u16 || data[p + 2] != '>' as u16 {
                                        p += 1;
                                    }
                                    p += 2;
                                } else {
                                    while data[p] != '>' as u16 {
                                        p += 1;
                                    }
                                }
                                cs = 15;
                                goto_targ = 2;
                                jumped = true;
                                break;
                            }
                            has_body = true;
                            events.open(string(data, s, p - s));
                        }
                        2 => {
                            has_body = false;
                            events.close();
                            cs = 15;
                            goto_targ = 2;
                            jumped = true;
                            break;
                        }
                        3 => {
                            events.close();
                            cs = 15;
                            goto_targ = 2;
                            jumped = true;
                            break;
                        }
                        4 => {
                            if has_body {
                                cs = 15;
                                goto_targ = 2;
                                jumped = true;
                                break;
                            }
                        }
                        5 => attribute_name = Some(string(data, s, p - s)),
                        6 => events.attribute(attribute_name.clone().unwrap_or_else(|| panic!("NullPointerException")), string(data, s, p - s)),
                        7 => {
                            let mut end = p;
                            while end != s {
                                match data[end - 1] {
                                    0x20 | 0x09 | 0x0A | 0x0D => {
                                        end -= 1;
                                        continue;
                                    }
                                    _ => {}
                                }
                                break;
                            }
                            let mut current = s;
                            let mut entity_found = false;
                            while current != end {
                                let ch = data[current];
                                current += 1;
                                if ch != '&' as u16 {
                                    continue;
                                }
                                let entity_start = current;
                                while current != end {
                                    let ch = data[current];
                                    current += 1;
                                    if ch != ';' as u16 {
                                        continue;
                                    }
                                    let mut buffer = std::mem::take(&mut events.reader().text_buffer);
                                    buffer.push_str(&string(data, s, entity_start - s - 1));
                                    let name = string(data, entity_start, current - entity_start - 1);
                                    let value = events.entity(&name);
                                    buffer.push_str(value.as_deref().unwrap_or(&name));
                                    events.reader().text_buffer = buffer;
                                    s = current;
                                    entity_found = true;
                                    break;
                                }
                            }
                            if entity_found {
                                if s < end {
                                    let part = string(data, s, end - s);
                                    events.reader().text_buffer.push_str(&part);
                                }
                                let text = std::mem::take(&mut events.reader().text_buffer);
                                events.text(text);
                            } else {
                                events.text(string(data, s, end - s));
                            }
                        }
                        _ => {}
                    }
                }
                if jumped {
                    continue;
                }
            }
        }
        // case 2
        if goto_targ <= 2 {
            if cs == 0 {
                goto_targ = 5;
                continue;
            }
            p += 1;
            if p != length {
                goto_targ = 1;
                continue;
            }
        }
        // case 4, 5
        break;
    }

    if p < length {
        let mut line_number = 1;
        for &c in &data[..p] {
            if c == '\n' as u16 {
                line_number += 1;
            }
        }
        panic!("SerializationException: Error parsing XML on line {line_number} near: {}", string(data, p, 32.min(length - p)));
    } else if !events.reader().elements.is_empty() {
        let element = events.reader().elements.last().cloned().unwrap();
        events.reader().elements.clear();
        panic!("SerializationException: Error parsing XML, unclosed element: {}", element.borrow().get_name());
    }
    events.reader().root.take()
}

pub struct Xml {
    name: String,
    attributes: Option<ObjectMap<String, String>>,
    children: Option<Vec<XmlRef>>,
    text: Option<String>,
    parent: Option<Weak<RefCell<Xml>>>,
}

impl Xml {
    pub fn new(name: String, parent: Option<&XmlRef>) -> Self {
        Xml { name, attributes: None, children: None, text: None, parent: parent.map(Rc::downgrade) }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_attributes(&self) -> Option<&ObjectMap<String, String>> {
        self.attributes.as_ref()
    }

    /// @throws ArcRuntimeException if this element has no attribute with the specified name. (`getAttribute(String name)`)
    pub fn get_attribute(&self, name: &str) -> String {
        let Some(attributes) = &self.attributes else {
            panic!("ArcRuntimeException: Element {} doesn't have attribute: {name}", self.name);
        };
        match attributes.get(&name.to_string()) {
            Some(v) => v.clone(),
            None => panic!("ArcRuntimeException: Element {} doesn't have attribute: {name}", self.name),
        }
    }

    /// `getAttribute(String name, String defaultValue)`
    pub fn get_attribute_or(&self, name: &str, default_value: Option<&str>) -> Option<String> {
        let Some(attributes) = &self.attributes else { return default_value.map(str::to_string) };
        match attributes.get(&name.to_string()) {
            Some(v) => Some(v.clone()),
            None => default_value.map(str::to_string),
        }
    }

    pub fn has_attribute(&self, name: &str) -> bool {
        self.attributes.as_ref().is_some_and(|a| a.contains_key(&name.to_string()))
    }

    pub fn set_attribute(&mut self, name: String, value: String) {
        self.attributes.get_or_insert_with(|| ObjectMap::with_capacity(8)).put(name, value);
    }

    pub fn get_child_count(&self) -> i32 {
        self.children.as_ref().map_or(0, |c| c.len() as i32)
    }

    /// @throws ArcRuntimeException if the element has no children.
    pub fn get_child(&self, index: i32) -> XmlRef {
        let Some(children) = &self.children else {
            panic!("ArcRuntimeException: Element has no children: {}", self.name);
        };
        children.get(index as usize).cloned().unwrap_or_else(|| panic!("IndexOutOfBoundsException: index can't be >= size: {index} >= {}", children.len()))
    }

    pub fn add_child(&mut self, element: XmlRef) {
        self.children.get_or_insert_with(|| Vec::with_capacity(8)).push(element);
    }

    /// @return May be null.
    pub fn get_text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    pub fn set_text(&mut self, text: Option<String>) {
        self.text = text;
    }

    /// `removeChild(int index)`
    pub fn remove_child_index(&mut self, index: i32) {
        if let Some(children) = &mut self.children {
            children.remove(index as usize);
        }
    }

    /// `removeChild(Xml child)` (identity)
    pub fn remove_child(&mut self, child: &XmlRef) {
        if let Some(children) = &mut self.children {
            if let Some(i) = children.iter().position(|c| Rc::ptr_eq(c, child)) {
                children.remove(i);
            }
        }
    }

    /// `remove()`: removes this element from its parent.
    pub fn remove(this: &XmlRef) {
        let parent = this.borrow().get_parent().unwrap_or_else(|| panic!("NullPointerException"));
        parent.borrow_mut().remove_child(this);
    }

    /// @return May be null.
    pub fn get_parent(&self) -> Option<XmlRef> {
        self.parent.as_ref().and_then(|p| p.upgrade())
    }

    /// `toString(String indent)`
    pub fn to_string_indent(&self, indent: &str) -> String {
        let mut buffer = String::with_capacity(128);
        buffer.push_str(indent);
        buffer.push('<');
        buffer.push_str(&self.name);
        if let Some(attributes) = &self.attributes {
            for (key, value) in attributes.entries() {
                buffer.push(' ');
                buffer.push_str(key);
                buffer.push_str("=\"");
                buffer.push_str(value);
                buffer.push('"');
            }
        }
        let empty_text = self.text.as_ref().is_none_or(|t| t.is_empty());
        if self.children.is_none() && empty_text {
            buffer.push_str("/>");
        } else {
            buffer.push_str(">\n");
            let child_indent = format!("{indent}\t");
            if !empty_text {
                buffer.push_str(&child_indent);
                buffer.push_str(self.text.as_deref().unwrap());
                buffer.push('\n');
            }
            if let Some(children) = &self.children {
                for child in children {
                    buffer.push_str(&child.borrow().to_string_indent(&child_indent));
                    buffer.push('\n');
                }
            }
            buffer.push_str(indent);
            buffer.push_str("</");
            buffer.push_str(&self.name);
            buffer.push('>');
        }
        buffer
    }

    /// @param name the name of the child `Xml`
    /// @return the first child having the given name or null, does not recurse
    pub fn get_child_by_name(&self, name: &str) -> Option<XmlRef> {
        self.children.as_ref()?.iter().find(|e| e.borrow().name == name).cloned()
    }

    pub fn has_child(&self, name: &str) -> bool {
        self.children.is_some() && self.get_child_by_name(name).is_some()
    }

    /// @param name the name of the child `Xml`
    /// @return the first child having the given name or null, recurses
    pub fn get_child_by_name_recursive(&self, name: &str) -> Option<XmlRef> {
        for element in self.children.as_ref()? {
            if element.borrow().name == name {
                return Some(element.clone());
            }
            if let Some(found) = element.borrow().get_child_by_name_recursive(name) {
                return Some(found);
            }
        }
        None
    }

    pub fn has_child_recursive(&self, name: &str) -> bool {
        self.children.is_some() && self.get_child_by_name_recursive(name).is_some()
    }

    /// @param name the name of the children
    /// @return the children with the given name or an empty `Seq`
    pub fn get_children_by_name(&self, name: &str) -> Vec<XmlRef> {
        match &self.children {
            None => Vec::new(),
            Some(children) => children.iter().filter(|c| c.borrow().name == name).cloned().collect(),
        }
    }

    /// @param name the name of the children
    /// @return the children with the given name or an empty `Seq`
    pub fn get_children_by_name_recursively(&self, name: &str) -> Vec<XmlRef> {
        let mut result = Vec::new();
        self.get_children_by_name_recursively_into(name, &mut result);
        result
    }

    fn get_children_by_name_recursively_into(&self, name: &str, result: &mut Vec<XmlRef>) {
        let Some(children) = &self.children else { return };
        for child in children {
            if child.borrow().name == name {
                result.push(child.clone());
            }
            child.borrow().get_children_by_name_recursively_into(name, result);
        }
    }

    /// @throws ArcRuntimeException if the attribute could not be found. (`getFloatAttribute(String name)`)
    pub fn get_float_attribute(&self, name: &str) -> f32 {
        parse_f(&self.get_attribute(name))
    }

    /// `getFloatAttribute(String name, float defaultValue)`
    pub fn get_float_attribute_or(&self, name: &str, default_value: f32) -> f32 {
        match self.get_attribute_or(name, None) {
            None => default_value,
            Some(v) => parse_f(&v),
        }
    }

    /// @throws ArcRuntimeException if the attribute could not be found. (`getIntAttribute(String name)`)
    pub fn get_int_attribute(&self, name: &str) -> i32 {
        parse_i(&self.get_attribute(name))
    }

    /// `getIntAttribute(String name, int defaultValue)`
    pub fn get_int_attribute_or(&self, name: &str, default_value: i32) -> i32 {
        match self.get_attribute_or(name, None) {
            None => default_value,
            Some(v) => parse_i(&v),
        }
    }

    /// @throws ArcRuntimeException if the attribute could not be found. (`getBooleanAttribute(String name)`)
    pub fn get_boolean_attribute(&self, name: &str) -> bool {
        parse_boolean(&self.get_attribute(name))
    }

    /// `getBooleanAttribute(String name, boolean defaultValue)`
    pub fn get_boolean_attribute_or(&self, name: &str, default_value: bool) -> bool {
        match self.get_attribute_or(name, None) {
            None => default_value,
            Some(v) => parse_boolean(&v),
        }
    }

    /// Returns the attribute value with the specified name, or if no attribute is found, the text of a child with the
    /// name.
    /// @throws ArcRuntimeException if no attribute or child was not found. (`get(String name)`)
    pub fn get(&self, name: &str) -> String {
        match self.get_or(name, None) {
            Some(v) => v,
            None => panic!("ArcRuntimeException: Element {} doesn't have attribute or child: {name}", self.name),
        }
    }

    /// Returns the attribute value with the specified name, or if no attribute is found, the text of a child with the
    /// name. (`get(String name, String defaultValue)`)
    pub fn get_or(&self, name: &str, default_value: Option<&str>) -> Option<String> {
        if let Some(attributes) = &self.attributes {
            if let Some(value) = attributes.get(&name.to_string()) {
                return Some(value.clone());
            }
        }
        let Some(child) = self.get_child_by_name(name) else { return default_value.map(str::to_string) };
        let value = child.borrow().get_text().map(str::to_string);
        value.or_else(|| default_value.map(str::to_string))
    }

    /// Returns the attribute value with the specified name, or if no attribute is found, the text of a child with the
    /// name. (`getInt(String name)`)
    pub fn get_int(&self, name: &str) -> i32 {
        match self.get_or(name, None) {
            Some(v) => parse_i(&v),
            None => panic!("ArcRuntimeException: Element {} doesn't have attribute or child: {name}", self.name),
        }
    }

    /// `getInt(String name, int defaultValue)`
    pub fn get_int_or(&self, name: &str, default_value: i32) -> i32 {
        self.get_or(name, None).map_or(default_value, |v| parse_i(&v))
    }

    /// Returns the attribute value with the specified name, or if no attribute is found, the text of a child with the
    /// name. (`getFloat(String name)`)
    pub fn get_float(&self, name: &str) -> f32 {
        match self.get_or(name, None) {
            Some(v) => parse_f(&v),
            None => panic!("ArcRuntimeException: Element {} doesn't have attribute or child: {name}", self.name),
        }
    }

    /// `getFloat(String name, float defaultValue)`
    pub fn get_float_or(&self, name: &str, default_value: f32) -> f32 {
        self.get_or(name, None).map_or(default_value, |v| parse_f(&v))
    }

    /// Returns the attribute value with the specified name, or if no attribute is found, the text of a child with the
    /// name. (`getBoolean(String name)`)
    pub fn get_boolean(&self, name: &str) -> bool {
        match self.get_or(name, None) {
            Some(v) => parse_boolean(&v),
            None => panic!("ArcRuntimeException: Element {} doesn't have attribute or child: {name}", self.name),
        }
    }

    /// `getBoolean(String name, boolean defaultValue)`
    pub fn get_boolean_or(&self, name: &str, default_value: bool) -> bool {
        self.get_or(name, None).map_or(default_value, |v| parse_boolean(&v))
    }
}

impl std::fmt::Display for Xml {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string_indent(""))
    }
}

/// `Float.parseFloat`
fn parse_f(s: &str) -> f32 {
    parse_float(s).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{s}\""))
}

/// `Integer.parseInt`
fn parse_i(s: &str) -> i32 {
    parse_int(s, 10).unwrap_or_else(|_| panic!("NumberFormatException: For input string: \"{s}\""))
}
