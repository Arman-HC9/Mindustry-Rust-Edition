// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/MessageBlock.java

// PORT-INCOMPLETE: drawSelect/buildConfiguration/updateTableAlign (UI, renderer).

use std::cell::Cell;

use crate::ctype::content::{leak, ContentVt};
use std::cell::RefCell;
use std::rc::Rc;

use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;

use crate::gen_::building::{Building, BuildingVt};
use crate::gen_::Buildingc;
use crate::io::type_io::JObj;
use crate::logic::l_access::LAccess;
use crate::logic::l_executor::LExecutor;
use crate::logic::l_printable::LPrintable;
use crate::logic::l_readable::LReadable;
use crate::logic::l_var::LVarRef;
use crate::vars::Vars;
use crate::world::block::{Block, BlockT, BlockVt, ConfigKind};

/// `MessageBlock`
pub struct MessageBlock {
    pub block: Block,
    pub max_text_length: Cell<i32>,
    pub max_newlines: Cell<i32>,
}

impl std::ops::Deref for MessageBlock {
    type Target = Block;

    fn deref(&self) -> &Block {
        &self.block
    }
}

crate::impl_content!(MessageBlock, block, MessageBlock::VT, unlockable);
crate::impl_block!(MessageBlock, MessageBlock::BVT);

impl MessageBlock {
    pub const VT: ContentVt = ContentVt { class_name: "mindustry.world.blocks.logic.MessageBlock", ..Block::VT };
    pub const BVT: BlockVt = BlockVt { build_type: Some(MessageBuild::create), can_break: |this, _| Self::accessible_of(this), ..Block::BVT };

    /// `accessible()`
    pub fn accessible_of(block: &dyn BlockT) -> bool {
        let state = Vars::state();
        !block.privileged.get() || state.rules.editor || state.rules.allow_edit_world_processors
    }

    /// The fields and the constructor body of `MessageBlock(String name)`.
    pub fn new_part(name: &str) -> MessageBlock {
        let this = MessageBlock {
            block: Block::new_part(name),
            max_text_length: Cell::new(400),
            max_newlines: Cell::new(24),
        };
        this.configurable.set(true);
        this.solid.set(true);
        this.destructible.set(true);
        this.group.set(crate::world::meta::block_group::BlockGroup::logic);
        this.draw_disabled.set(false);
        this.env_enabled.set(crate::world::meta::env::Env::any);
        this.config(ConfigKind::Str, |tile, value| {
            let (JObj::Str(text), Some(me)) = (value, tile.find_class::<MessageBuild>()) else { return };
            let text: Vec<u16> = text.encode_utf16().collect();
            if text.len() as i32 > me.outer.max_text_length.get() || !MessageBlock::accessible_of(tile.block()) {
                return; // no.
            }

            let mut message = me.message.borrow_mut();
            message.clear();
            // `String.trim()`: strips everything up to ' ' on both ends
            let start = text.iter().position(|&c| c > 0x20).unwrap_or(text.len());
            let end = text.iter().rposition(|&c| c > 0x20).map_or(start, |e| e + 1);
            let text = &text[start..end.max(start)];
            let mut count = 0;
            for &c in text {
                if c == '\n' as u16 {
                    let allowed = count <= me.outer.max_newlines.get();
                    count += 1;
                    if allowed {
                        message.push('\n' as u16);
                    }
                } else {
                    message.push(c);
                }
            }
        });
        this
    }

    /// `MessageBlock(String name)`
    pub fn new(name: &str) -> &'static MessageBlock {
        let b = leak(Self::new_part(name));
        Block::init(b);
        b
    }
}

/// `MessageBlock.MessageBuild`
pub struct MessageBuild {
    pub building: Building,
    /// the outer block (`MessageBlock.this`)
    pub outer: &'static MessageBlock,
    /// the message as UTF-16 (a Java `StringBuilder`)
    pub message: RefCell<Vec<u16>>,
}

impl std::ops::Deref for MessageBuild {
    type Target = Building;

    fn deref(&self) -> &Building {
        &self.building
    }
}

crate::gen_::building::impl_building!(MessageBuild, building, MessageBuild::VT);

impl MessageBuild {
    pub const VT: BuildingVt = BuildingVt {
        get_cursor: |this| if !MessageBlock::accessible_of(this.block()) { arc_core::graphics_class::SystemCursor::arrow } else { (Building::VT.get_cursor)(this) },
        as_readable: |this| Some(Self::of(this)),
        as_printable: |this| Some(Self::of(this)),
        sense: Self::sense,
        handle_string: |this, value| {
            let mut m = Self::of(this).message.borrow_mut();
            m.clear();
            if let Some(v) = value {
                if let Some(s) = v.downcast_ref::<String>() {
                    m.extend(s.encode_utf16());
                }
            }
        },
        damage: Self::damage,
        can_pickup: |_| false,
        collide: |this, _| !this.block().privileged.get(),
        config: |this| Some(JObj::Str(String::from_utf16_lossy(&Self::of(this).message.borrow()))),
        write: Self::write,
        read_revision: Self::read_revision,
        simple_class_name: |_| "MessageBuild".to_string(),
        ..Building::VT
    };

    /// The fields of a new `MessageBuild` of `outer` (for subclasses).
    pub fn new_part(outer: &'static dyn BlockT) -> MessageBuild {
        let c: &'static dyn crate::ctype::content::ContentT = outer;
        MessageBuild {
            building: Building::new_part(),
            outer: c.find_class::<MessageBlock>().expect("ClassCastException: not a MessageBlock"),
            message: RefCell::new(Vec::new()),
        }
    }

    /// `new MessageBuild()` (inner class of `outer`)
    pub fn create(outer: &'static dyn BlockT) -> Rc<dyn Buildingc> {
        Building::new_rc(Self::new_part(outer))
    }

    /// `(MessageBuild)build`
    pub fn of(this: &dyn Buildingc) -> &MessageBuild {
        this.find_class::<MessageBuild>().expect("ClassCastException: not a MessageBuild")
    }

    fn me(&self) -> Rc<dyn Buildingc> {
        self.building.self_ref.borrow().upgrade().expect("NullPointerException: building")
    }

    /// `sense(LAccess sensor)`
    pub fn sense(this: &dyn Buildingc, sensor: LAccess) -> f64 {
        if sensor == LAccess::bufferSize {
            return Self::of(this).message.borrow().len() as f64;
        }
        (Building::VT.sense)(this, sensor)
    }

    /// `damage(float damage)`
    pub fn damage(this: &dyn Buildingc, damage: f32) {
        if this.block().privileged.get() {
            return;
        }
        (Building::VT.damage)(this, damage);
    }

    /// `write(Writes write)`
    pub fn write(this: &dyn Buildingc, write: &mut Writes) {
        (Building::VT.write)(this, write);
        write.str(&String::from_utf16_lossy(&Self::of(this).message.borrow()));
    }

    /// `read(Reads read, byte revision)`
    pub fn read_revision(this: &dyn Buildingc, read: &mut Reads, revision: i8) {
        (Building::VT.read_revision)(this, read, revision);
        *Self::of(this).message.borrow_mut() = read.str().encode_utf16().collect();
    }
}

impl LReadable for MessageBuild {
    /// `readable(LExecutor exec)`
    fn readable(&self, _exec: &LExecutor) -> bool {
        self.me().is_valid()
    }

    /// `read(LVar position, LVar output)`
    fn read(&self, position: &LVarRef, output: &LVarRef) {
        let address = position.borrow().numi();
        let message = self.message.borrow();
        output.borrow_mut().setnum(if address < 0 || address as usize >= message.len() { f64::NAN } else { message[address as usize] as f64 });
    }
}

impl LPrintable for MessageBuild {
    /// `printable(LExecutor exec)`
    fn printable(&self, exec: &LExecutor) -> bool {
        let me = self.me();
        me.is_valid() && (exec.privileged || (std::ptr::eq(me.team(), exec.team) && !me.block().privileged.get()))
    }

    /// `print(StringBuilder text)`
    fn print(&self, text: &mut Vec<u16>) {
        let mut message = self.message.borrow_mut();
        message.clear();
        let n = text.len().min(self.outer.max_text_length.get().max(0) as usize);
        message.extend_from_slice(&text[..n]);
    }
}
