// port of: Mindustry-160.8/core/src/mindustry/world/blocks/logic/MessageBlock.java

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
        draw_select: Self::draw_select,
        should_show_configure: |this, _| MessageBlock::accessible_of(this.block()),
        on_configure_build_tapped: |this, other| {
            if this.rc_buildingc().is_some_and(|b| Rc::ptr_eq(&b, other)) || !MessageBlock::accessible_of(this.block()) {
                this.deselect();
                return false;
            }

            true
        },
        build_configuration: Self::build_configuration,
        update_table_align: Self::update_table_align,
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

    /// `drawSelect()`
    pub fn draw_select(this: &dyn Buildingc) {
        use arc_core::graphics::color::Color;
        use arc_core::graphics::g2d::{draw::Draw, fill::Fill, glyph_layout::GlyphLayout};
        use arc_core::scene::ui::layout::scl::Scl;
        use arc_core::util::align::Align;
        if Vars::renderer().pixelate.get() {
            return;
        }

        let message = String::from_utf16_lossy(&Self::of(this).message.borrow());
        let font = crate::ui::fonts::Fonts::outline();
        let mut l = GlyphLayout::new();
        let ints = font.uses_integer_positions();
        font.get_data().set_scale(1.0 / 4.0 / Scl::scl1());
        font.set_use_integer_positions(false);

        let text = if message.is_empty() { format!("[lightgray]{}", arc_core::core::Core::bundle().get("empty")) } else { crate::core::ui::UI::format_icons(&message) };

        l.set_text_wrap(&font, &text, &Color::white, 90.0, Align::left, true);
        let offset = 1.0;
        let ts = Vars::tilesize as f32;

        Draw::color_rgba(0.0, 0.0, 0.0, 0.2);
        Fill::rect(this.x(), this.y() - ts / 2.0 - l.height / 2.0 - offset, l.width + offset * 2.0, l.height + offset * 2.0);
        Draw::color();
        font.set_color(if message.is_empty() { &Color::lightGray } else { &Color::white });
        font.draw_wrap(&text, this.x() - l.width / 2.0, this.y() - ts / 2.0 - offset, 90.0, Align::left, true);
        font.set_use_integer_positions(ints);

        font.get_data().set_scale(1.0);
    }

    /// `buildConfiguration(Table table)`
    pub fn build_configuration(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::scene::element::ElementExt;
        let Some(b) = this.rc_buildingc() else { return };
        table
            .button_icon_style(crate::gen_::Icon::pencil(), crate::ui::styles::Styles::cleari(), Rc::new(move || {
                let me = Self::of(&*b);
                let (max_text_length, max_newlines) = (me.outer.max_text_length.get(), me.outer.max_newlines.get());
                let message = String::from_utf16_lossy(&me.message.borrow());
                if Vars::mobile() {
                    let b2 = b.clone();
                    arc_core::core::Core::input().get_text_input(arc_core::input_class::TextInput {
                        text: message,
                        multiline: true,
                        max_length: max_text_length,
                        accepted: Rc::new(move |text: String| {
                            if text.encode_utf16().collect::<Vec<_>>() != *Self::of(&*b2).message.borrow() {
                                b2.configure(Some(JObj::Str(text)));
                            }
                        }),
                        ..Default::default()
                    });
                    b.deselect();
                    return;
                }
                let dialog = crate::ui::dialogs::base_dialog::BaseDialog::new("@editmessage");
                dialog.set_fill_parent(false);
                let a = arc_core::scene::ui::text_area::TextArea::new(Some(&message.replace('\r', "\n")));
                dialog.cont.add(a.clone()).size_wh(380.0, 160.0);
                a.set_filter(Some(Rc::new(move |text_field: &arc_core::scene::ui::text_field::TextField, c: u16| {
                    if c == '\n' as u16 {
                        let count = text_field.get_text_units().iter().filter(|&&u| u == '\n' as u16).count() as i32;
                        return count < max_newlines;
                    }
                    true
                })));
                a.set_max_length(max_text_length);
                dialog.cont.row();
                let aw = Rc::downgrade(&a);
                dialog
                    .cont
                    .label(Rc::new(move || format!("{} / {}", aw.upgrade().map_or(0, |a| a.get_text_units().len()), max_text_length)))
                    .color(&arc_core::graphics::color::Color::lightGray);
                let (b2, aw, dw) = (b.clone(), Rc::downgrade(&a), Rc::downgrade(&dialog));
                dialog
                    .buttons
                    .button("@ok", Some(Rc::new(move || {
                        if let Some(a) = aw.upgrade() {
                            let text = a.get_text();
                            if text.encode_utf16().collect::<Vec<_>>() != *Self::of(&*b2).message.borrow() {
                                b2.configure(Some(JObj::Str(text)));
                            }
                        }
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                    })))
                    .size_wh(130.0, 60.0);
                let (b3, dw) = (b.clone(), Rc::downgrade(&dialog));
                dialog.update(Rc::new(move || {
                    if !b3.tile().build().is_some_and(|x| Rc::ptr_eq(&x, &b3)) {
                        if let Some(d) = dw.upgrade() {
                            d.hide();
                        }
                    }
                }));
                dialog.close_on_back();
                dialog.show();
                b.deselect();
            }))
            .size(40.0);
    }

    /// `updateTableAlign(Table table)`
    pub fn update_table_align(this: &dyn Buildingc, table: &Rc<arc_core::scene::ui::layout::table::Table>) {
        use arc_core::scene::element::ElementExt;
        let pos = arc_core::core::Core::input().mouse_screen(this.x(), this.y() + (this.block().size.get() * Vars::tilesize) as f32 / 2.0 + 1.0);
        let scene = arc_core::core::Core::scene();
        table.set_position_align(pos.x - scene.margin_left.get(), pos.y - scene.margin_bottom.get(), arc_core::util::align::Align::bottom);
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
