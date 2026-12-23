// port of: Mindustry-160.8/core/src/mindustry/ui/fragments/ChatFragment.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::events::Events;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::font::Font;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::input_class::TextInput;
use arc_core::math::mathf::Mathf;
use arc_core::scene::element::{Element, ElementExt, ElementVt, new_element};
use arc_core::scene::ui::label::{Label, LabelStyle};
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::{TextField, TextFieldStyle};
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::core::ui::UI;
use crate::game::event_type::ClientChatEvent;
use crate::gen_::{Call, Iconc};
use crate::input::binding::Binding;
use crate::ui::fonts::Fonts;
use crate::vars::Vars;

const MESSAGES_SHOWN: i32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ChatMode {
    Normal,
    Team,
    Admin,
}

impl ChatMode {
    const ALL: [ChatMode; 3] = [ChatMode::Normal, ChatMode::Team, ChatMode::Admin];

    fn prefix(self) -> &'static str {
        match self {
            ChatMode::Normal => "",
            ChatMode::Team => "/t",
            ChatMode::Admin => "/a",
        }
    }

    fn next(self) -> ChatMode {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    fn normalized_prefix(self) -> String {
        if self.prefix().is_empty() { String::new() } else { format!("{} ", self.prefix()) }
    }

    fn is_valid(self) -> bool {
        match self {
            ChatMode::Admin => Vars::player().admin(),
            _ => true,
        }
    }
}

/// `ChatFragment`
pub struct ChatFragment {
    table: Table,
    messages: RefCell<Vec<String>>,
    fadetime: Cell<f32>,
    shown: Cell<bool>,
    chatfield: Rc<TextField>,
    fieldlabel: Rc<Label>,
    mode: Cell<ChatMode>,
    font: Rc<Font>,
    layout: RefCell<GlyphLayout>,
    offsetx: f32,
    offsety: f32,
    fontoffsetx: f32,
    chatspace: f32,
    shadow_color: Color,
    textspacing: f32,
    history: RefCell<Vec<String>>,
    history_pos: Cell<i32>,
    scroll_pos: Cell<i32>,
    last_frame_had_focus: Cell<bool>,
}

impl std::ops::Deref for ChatFragment {
    type Target = Table;

    fn deref(&self) -> &Table {
        &self.table
    }
}

arc_core::impl_element!(ChatFragment, table, ChatFragment::VT);

impl ChatFragment {
    const VT: ElementVt = ElementVt { class_name: "mindustry.ui.fragments.ChatFragment", draw: Self::draw, ..Table::VT };

    /// `new ChatFragment()`
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> Rc<ChatFragment> {
        let font = Fonts::def();

        let fieldlabel = Label::new(">");
        let mut style = LabelStyle::copy(&fieldlabel.get_style().expect("label style"));
        style.font = Some(font.clone());
        fieldlabel.set_style(Rc::new(style));

        let mut style = TextFieldStyle::copy(&Core::scene().get_style::<TextFieldStyle>());
        style.background = None;
        style.font_color = Some(Color::white);
        let chatfield = TextField::new_style(Some(""), Rc::new(style));

        let this = new_element(ChatFragment {
            table: Table::new(),
            messages: RefCell::new(Vec::new()),
            fadetime: Cell::new(0.0),
            shown: Cell::new(false),
            chatfield,
            fieldlabel,
            mode: Cell::new(ChatMode::Normal),
            font,
            layout: RefCell::new(GlyphLayout::new()),
            offsetx: Scl::scl(4.0),
            offsety: Scl::scl(4.0),
            fontoffsetx: Scl::scl(2.0),
            chatspace: Scl::scl(50.0),
            shadow_color: Color::rgbaf(0.0, 0.0, 0.0, 0.5),
            textspacing: Scl::scl(10.0),
            history: RefCell::new(Vec::new()),
            history_pos: Cell::new(0),
            scroll_pos: Cell::new(0),
            last_frame_had_focus: Cell::new(false),
        });
        Table::init(&*this);

        this.set_fill_parent(true);

        let t = Rc::downgrade(&this);
        this.visible_by(Rc::new(move || {
            let Some(this) = t.upgrade() else { return false };
            if !Vars::net().active() && !this.messages.borrow().is_empty() {
                this.clear_messages();

                if this.shown.get() {
                    this.hide();
                }
            }

            Vars::net().active() && Vars::ui().hudfrag.borrow().as_ref().is_some_and(|h| h.shown())
        }));

        let t = Rc::downgrade(&this);
        this.update(Rc::new(move || {
            let Some(this) = t.upgrade() else { return };
            let scene = Core::scene();
            let input = Core::input();
            let has_other_focus =
                (scene.get_keyboard_focus().is_some() && !this.chatfield.has_keyboard()) && !(Vars::ui().minimapfrag.borrow().as_ref().is_some_and(|m| m.shown()) && !scene.has_field());

            if Vars::net().active() && input.key_tap_bind(&Binding::chat()) && !has_other_focus && !this.last_frame_had_focus.get() && !Vars::ui().console_shown() {
                this.toggle();
            }

            if this.shown.get() {
                if input.key_tap_bind(&Binding::chat_history_prev()) && this.history_pos.get() < this.history.borrow().len() as i32 - 1 {
                    if this.history_pos.get() == 0 {
                        this.history.borrow_mut()[0] = this.chatfield.get_text();
                    }
                    this.history_pos.set(this.history_pos.get() + 1);
                    this.update_chat();
                }
                if input.key_tap_bind(&Binding::chat_history_next()) && this.history_pos.get() > 0 {
                    this.history_pos.set(this.history_pos.get() - 1);
                    this.update_chat();
                }
                if input.key_tap_bind(&Binding::chat_mode()) {
                    this.next_mode();
                }
                let max = 0.max(this.messages.borrow().len() as i32 - MESSAGES_SHOWN);
                this.scroll_pos.set(Mathf::clamp(this.scroll_pos.get() as f32 + input.axis_bind(&Binding::chat_scroll()), 0.0, max as f32) as i32);
            }

            this.last_frame_had_focus.set(has_other_focus);
        }));

        this.history.borrow_mut().insert(0, String::new());
        this.setup();
        this
    }

    /// `build(Group parent)`
    pub fn build(&self, _parent: &dyn Element) {
        Core::scene().add((self as &dyn Element).self_ref());
    }

    /// `clearMessages()`
    pub fn clear_messages(&self) {
        self.messages.borrow_mut().clear();
        *self.history.borrow_mut() = vec![String::new()];
    }

    /// `setup()`
    fn setup(&self) {
        let (offsetx, offsety) = (self.offsetx, self.offsety);
        self.chatfield.set_max_length(Vars::maxTextLength);
        self.chatfield.typed(Rc::new(Self::handle_type(Rc::downgrade(&self.chatfield))));

        self.table.bottom().left().margin_bottom(offsety).margin_left(offsetx * 2.0).add(self.fieldlabel.clone()).pad_bottom(6.0);

        self.table.add(self.chatfield.clone()).pad_bottom(offsety).pad_left(offsetx).grow_x().pad_right(offsetx).height(28.0);

        if Vars::mobile() {
            self.table.margin_bottom(105.0);
            self.table.margin_right(240.0);
        }
    }

    /// `handleType(char c)` (no mobile support)
    fn handle_type(field: std::rc::Weak<TextField>) -> impl Fn(u16) {
        move |c: u16| {
            let Some(chatfield) = field.upgrade() else { return };
            let cursor = chatfield.get_cursor_position();
            if c == ':' as u16 {
                let text16: Vec<u16> = chatfield.get_text().encode_utf16().collect();
                let from = (cursor - 2).max(-1);
                let index = if from >= 0 { text16[..=(from as usize).min(text16.len().saturating_sub(1))].iter().rposition(|u| *u == ':' as u16).map(|i| i as i32).unwrap_or(-1) } else { -1 };
                if index >= 0 && index < cursor {
                    let text = String::from_utf16_lossy(&text16[(index + 1) as usize..(cursor - 1) as usize]);
                    let mut uni = Fonts::get_unicode_str(&text);
                    if uni.is_empty() && Iconc::codes().contains_key(&text) {
                        uni = char::from_u32(Iconc::codes().get(&text) as u32).map(|c| c.to_string()).unwrap_or_default();
                    }
                    if !uni.is_empty() {
                        let new_text = format!("{}{}{}", String::from_utf16_lossy(&text16[..index as usize]), uni, String::from_utf16_lossy(&text16[cursor as usize..]));
                        chatfield.set_text(Some(&new_text));
                        chatfield.set_cursor_position(index + uni.encode_utf16().count() as i32);
                    }
                }
            }
        }
    }
    fn rect(x: f32, y: f32, w: f32, h: f32) {
        // prevents texture bindings; the string lookup is irrelevant as it is only called <10 times per frame, and maps are very fast anyway
        Draw::rect_name_wh("whiteui", x + w / 2.0, y + h / 2.0, w, h);
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        let c = this.find_class::<ChatFragment>().unwrap();
        let scene = Core::scene();
        let opacity = Core::settings().get_int("chatopacity") as f32 / 100.0;
        let text_width = (Core::graphics().get_width() as f32 / 1.5).min(Scl::scl(700.0));
        let (offsetx, offsety, shadow_color) = (c.offsetx, c.offsety, c.shadow_color);

        Draw::color_c(&shadow_color);

        if c.shown.get() {
            Self::rect(offsetx, c.chatfield.base().y.get() + scene.margin_bottom.get(), c.chatfield.get_width() + 15.0, c.chatfield.get_height() - 1.0);
        }

        (Table::VT.draw)(this);

        let spacing = c.chatspace;

        c.chatfield.base().visible.set(c.shown.get());
        c.fieldlabel.base().visible.set(c.shown.get());

        Draw::color_c(&shadow_color);
        Draw::alpha(shadow_color.a * opacity);

        let mut theight = offsety + spacing + c.table.get_margin_bottom() + scene.margin_bottom.get();
        let messages = c.messages.borrow();
        let mut layout = c.layout.borrow_mut();
        let scroll_pos = c.scroll_pos.get();
        let fadetime = c.fadetime.get();
        let mut i = scroll_pos;
        while i < messages.len() as i32 && i < MESSAGES_SHOWN + scroll_pos && ((i as f32) < fadetime || c.shown.get()) {
            let message = &messages[i as usize];

            layout.set_text_wrap(&c.font, message, &Color::white, text_width, Align::bottomLeft, true);
            theight += layout.height + c.textspacing;
            if i - scroll_pos == 0 {
                theight -= c.textspacing + 1.0;
            }

            {
                let mut cache = c.font.get_cache();
                cache.clear();
                cache.set_color(&Color::white);
                cache.add_text_wrap(message, c.fontoffsetx + offsetx, offsety + theight, text_width, Align::bottomLeft, true);

                if !c.shown.get() && fadetime - (i as f32) < 1.0 && fadetime - i as f32 >= 0.0 {
                    cache.set_alphas((fadetime - i as f32) * opacity);
                    Draw::color_rgba(0.0, 0.0, 0.0, shadow_color.a * (fadetime - i as f32) * opacity);
                } else {
                    cache.set_alphas(opacity);
                }
            }

            Self::rect(offsetx, theight - layout.height - 2.0, text_width + Scl::scl(4.0), layout.height + c.textspacing);
            Draw::color_c(&shadow_color);
            Draw::alpha(opacity * shadow_color.a);

            c.font.get_cache().draw();
            i += 1;
        }

        Draw::color();

        if fadetime > 0.0 && !c.shown.get() {
            c.fadetime.set(fadetime - Time::get().delta / 180.0);
        }
    }

    /// ping format: "x,y [text]"
    fn check_ping(message: &str) {
        if let Some(comma) = message.find(',') {
            let mut space = message[comma + 1..].find(' ').map(|i| i + comma + 1);
            // handle a space after the comma
            let mut extra = false;
            if space == Some(comma + 1) {
                extra = true;
                space = message[comma + 2..].find(' ').map(|i| i + comma + 2);
            }
            if let Some(space) = space {
                let x = Strings::parse_int_radix(&message[..comma], 10, -1);
                let y = Strings::parse_int_radix(&message[comma + 1 + usize::from(extra)..space], 10, -1);
                if Vars::world().tiles().in_(x, y) {
                    Call::ping_location(Some(Vars::player()), x as f32 * Vars::tilesize as f32, y as f32 * Vars::tilesize as f32, Some(message[space..].trim().to_string()));
                }
            }
        }
    }

    /// `sendMessage()`
    fn send_message(&self) {
        let message = self.chatfield.get_text().trim().to_string();
        self.clear_chat_input();

        // avoid sending prefix-empty messages
        let prefix = self.mode.get().prefix();
        if message.is_empty() || (message.starts_with(prefix) && message[prefix.len()..].is_empty()) {
            return;
        }

        {
            let mut history = self.history.borrow_mut();
            if history.len() < 2 || history[1] != message {
                history.insert(1, message.clone());
            }
        }

        let message = UI::format_icons(&message);

        Self::check_ping(&message);

        Events::fire(&ClientChatEvent { message: message.clone() });

        Call::send_chat_message(Some(message));
    }

    fn weak(&self) -> std::rc::Weak<ChatFragment> {
        let this: Rc<dyn std::any::Any> = (self as &dyn Element).self_ref();
        Rc::downgrade(&this.downcast::<ChatFragment>().unwrap_or_else(|_| panic!("ClassCastException: ChatFragment")))
    }

    /// `toggle()`
    pub fn toggle(&self) {
        let this = self.weak();
        if !self.shown.get() {
            Core::scene().set_keyboard_focus(Some(self.chatfield.clone()));
            self.shown.set(true);
            if Vars::mobile() {
                let (accepted, canceled) = (this.clone(), this);
                Core::input().get_text_input(TextInput {
                    max_length: Vars::maxTextLength,
                    accepted: Rc::new(move |text: String| {
                        let Some(this) = accepted.upgrade() else { return };
                        this.chatfield.set_text(Some(&text));
                        this.send_message();
                        this.hide();
                        Core::input().set_onscreen_keyboard_visible(false);
                    }),
                    canceled: Rc::new(move || {
                        if let Some(this) = canceled.upgrade() {
                            this.hide();
                        }
                    }),
                    ..TextInput::default()
                });
            } else {
                self.chatfield.fire_click();
            }
        } else {
            // sending chat has a delay; workaround for issue #1943
            Time::run_task(2.0, move || {
                let Some(this) = this.upgrade() else { return };
                Core::scene().set_keyboard_focus(None);
                this.shown.set(false);
                this.scroll_pos.set(0);
                this.send_message();
            });
        }
    }

    /// `hide()`
    pub fn hide(&self) {
        Core::scene().set_keyboard_focus(None);
        self.shown.set(false);
        self.clear_chat_input();
    }

    /// `updateChat()`
    pub fn update_chat(&self) {
        let text = format!("{}{}", self.mode.get().normalized_prefix(), self.history.borrow()[self.history_pos.get() as usize]);
        self.chatfield.set_text(Some(&text));
        self.update_cursor();
    }

    /// `nextMode()`
    pub fn next_mode(&self) {
        let prev = self.mode.get();

        loop {
            self.mode.set(self.mode.get().next());
            if self.mode.get().is_valid() {
                break;
            }
        }

        let (text, prefix) = (self.chatfield.get_text(), self.mode.get().normalized_prefix());
        match text.strip_prefix(&prev.normalized_prefix()) {
            Some(rest) => self.chatfield.set_text(Some(&format!("{prefix}{rest}"))),
            None => self.chatfield.set_text(Some(&prefix)),
        };

        self.update_cursor();
    }

    /// `clearChatInput()`
    pub fn clear_chat_input(&self) {
        self.history_pos.set(0);
        self.history.borrow_mut()[0] = String::new();
        self.chatfield.set_text(Some(&self.mode.get().normalized_prefix()));
        self.update_cursor();
    }

    /// `updateCursor()`
    pub fn update_cursor(&self) {
        self.chatfield.set_cursor_position(self.chatfield.get_text().encode_utf16().count() as i32);
    }

    /// `shown()`
    pub fn shown(&self) -> bool {
        self.shown.get()
    }

    /// `addMessage(String message)`
    pub fn add_message(&self, message: Option<&str>) {
        let Some(message) = message else { return };
        self.messages.borrow_mut().insert(0, message.to_string());

        self.fadetime.set(self.fadetime.get() + 1.0);
        self.fadetime.set(self.fadetime.get().min(MESSAGES_SHOWN as f32) + 1.0);

        if self.scroll_pos.get() > 0 {
            self.scroll_pos.set(self.scroll_pos.get() + 1);
        }
    }
}
