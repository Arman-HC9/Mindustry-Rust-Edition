// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/SdlInput.java

//! Input of the SDL backend: decodes the events of `SDL.SDL_PollEvent` into an `InputEventQueue`, drained into the input
//! multiplexer at the start of each frame, and handles IME composition (text editing events) for text fields.
//!
//! Port notes: the state is shared (`Rc`) between the handle installed as `Core.input` and the one the application keeps
//! (`SdlInput` is a cheap clone). The IME check "text modified externally" compares the text by value (Java compares the
//! `String` references, which stay identical while the field keeps the text it was given).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::input::input_event_queue::InputEventQueue;
use arc_core::input::input_processor::{InputProcessor, InputProcessorRef};
use arc_core::input::key_code::KeyCode;
use arc_core::input_class::{Input, InputBase};
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::text_field::TextField;
use arc_core::struct_::seq::Seq;

use super::jni::sdl::*;
use super::sdl_scanmap::SdlScanmap;

struct EditEvent {
    start: i32,
    length: i32,
    text: String,
}

/// The IME composition state stored in `TextField.imeData`.
struct ImeData {
    last_set_text: RefCell<String>,
    real_text: String,
    cursor: i32,
}

struct Inner {
    base: InputBase,
    queue: RefCell<InputEventQueue>,
    event_time: Rc<Cell<i64>>,
    mouse_x: Cell<i32>,
    mouse_y: Cell<i32>,
    delta_x: Cell<i32>,
    delta_y: Cell<i32>,
    mouse_pressed: Cell<i32>,
    strcpy: RefCell<[u8; 32]>,
    string_edit_events: RefCell<Seq<Rc<EditEvent>>>,
}

#[derive(Clone)]
pub struct SdlInput(Rc<Inner>);

impl Default for SdlInput {
    fn default() -> Self {
        Self::new()
    }
}

impl SdlInput {
    pub fn new() -> SdlInput {
        let queue = InputEventQueue::new();
        let event_time = queue.current_event_time_cell();
        SdlInput(Rc::new(Inner {
            base: InputBase::default(),
            queue: RefCell::new(queue),
            event_time,
            mouse_x: Cell::new(0),
            mouse_y: Cell::new(0),
            delta_x: Cell::new(0),
            delta_y: Cell::new(0),
            mouse_pressed: Cell::new(0),
            strcpy: RefCell::new([0; 32]),
            string_edit_events: RefCell::new(Seq::new()),
        }))
    }

    fn queue(&self) -> std::cell::RefMut<'_, InputEventQueue> {
        self.0.queue.borrow_mut()
    }

    /// The UTF-8 text of an event (`new String(strcpy, 0, length, UTF-8)`), from `input[from..]` up to the NUL.
    fn event_text(&self, input: &[i32], from: usize) -> String {
        let mut length = 0;
        for i in 0..32 {
            let c = input[i + from] as u16;
            if c == 0 {
                length = i;
                break;
            }
        }
        let mut strcpy = self.0.strcpy.borrow_mut();
        for i in 0..length {
            strcpy[i] = input[i + from] as u8;
        }
        String::from_utf8_lossy(&strcpy[..length]).into_owned()
    }

    /// Handles encoded input data.
    pub(crate) fn handle_input(&self, input: &[i32]) {
        let type_ = input[0];

        if type_ == SDL_EVENT_KEYBOARD {
            let down = input[1] == 1;
            let keycode = input[4];
            let key = SdlScanmap::get_code(keycode);

            //only process non-repeats
            if input[3] == 0 {
                if down {
                    self.queue().key_down(key);
                } else {
                    self.queue().key_up(key);
                }
            }

            //special keys
            if down {
                if key == KeyCode::backspace {
                    self.queue().key_typed(8);
                }
                if key == KeyCode::tab {
                    self.queue().key_typed(b'\t' as u16);
                }
                if key == KeyCode::enter {
                    self.queue().key_typed(13);
                }
                if key == KeyCode::forwardDel || key == KeyCode::del {
                    self.queue().key_typed(127);
                }
            }
        } else if type_ == SDL_EVENT_MOUSE_BUTTON {
            let down = input[1] == 1;
            let keycode = input[4];
            let x = input[2];
            let y = Core::graphics().get_height() - input[3];
            let key = match keycode {
                SDL_BUTTON_LEFT => Some(KeyCode::mouseLeft),
                SDL_BUTTON_RIGHT => Some(KeyCode::mouseRight),
                SDL_BUTTON_MIDDLE => Some(KeyCode::mouseMiddle),
                SDL_BUTTON_X1 => Some(KeyCode::mouseBack),
                SDL_BUTTON_X2 => Some(KeyCode::mouseForward),
                _ => None,
            };

            if let Some(key) = key {
                if down {
                    self.0.mouse_pressed.set(self.0.mouse_pressed.get() + 1);
                    self.queue().touch_down(x, y, 0, key);
                } else {
                    self.0.mouse_pressed.set((self.0.mouse_pressed.get() - 1).max(0));
                    self.queue().touch_up(x, y, 0, key);
                }
            }
        } else if type_ == SDL_EVENT_MOUSE_MOTION {
            let x = input[1];
            let y = Core::graphics().get_height() - input[2];
            self.0.delta_x.set(x - self.0.mouse_x.get());
            self.0.delta_y.set(y - self.0.mouse_y.get());
            self.0.mouse_x.set(x);
            self.0.mouse_y.set(y);

            if self.0.mouse_pressed.get() > 0 {
                self.queue().touch_dragged(x, y, 0);
            } else {
                self.queue().mouse_moved(x, y);
            }
        } else if type_ == SDL_EVENT_MOUSE_WHEEL {
            let sx = input[1];
            let sy = input[2];
            self.queue().scrolled(-sx as f32, -sy as f32);
        } else if type_ == SDL_EVENT_TEXT_INPUT {
            let s = self.event_text(input, 1);
            for c in s.encode_utf16() {
                self.queue().key_typed(c);
            }
        } else if type_ == SDL_EVENT_TEXT_EDIT {
            //defer string edits after string completions
            let text = self.event_text(input, 3);
            self.0.string_edit_events.borrow_mut().add(Rc::new(EditEvent { start: input[1], length: input[2], text }));
        }
    }

    /// Note: start and length parameters seem useless, ignore those.
    fn handle_field_candidate(&self, e: &EditEvent) {
        let _ = (e.start, e.length);
        let text = e.text.as_str();
        if !Core::has_scene() {
            return;
        }
        let Some(focus) = Core::scene().get_keyboard_focus() else { return };
        let Some(field) = focus.find_class::<TextField>() else { return };

        let ime = field.ime_data.borrow().clone();
        if let Some(data) = ime.as_ref().and_then(|d| (d.clone() as Rc<dyn Any>).downcast::<ImeData>().ok()) {
            //text modified externally, which means this data is invalid, kill it
            if *data.last_set_text.borrow() != field.get_text() {
                *field.ime_data.borrow_mut() = None;
            } else if text.is_empty() {
                //cancel or end composition
                *field.ime_data.borrow_mut() = None;
                field.set_text(Some(&data.real_text));
                field.clear_selection();
                field.set_cursor_position(data.cursor);
            }
        }

        //there seem to be stray IME events with zero length, ignore those?
        if text.is_empty() {
            return;
        }

        //re-initialize when invalidated or just beginning
        if field.ime_data.borrow().is_none() {
            let data: Rc<dyn Any> = Rc::new(ImeData { last_set_text: RefCell::new(String::new()), real_text: field.get_text(), cursor: field.get_cursor_position() });
            *field.ime_data.borrow_mut() = Some(data);
        }

        let data = field.ime_data.borrow().clone().unwrap().downcast::<ImeData>().ok().unwrap_or_else(|| panic!("ClassCastException: imeData"));
        let target_text: Vec<u16> = data.real_text.encode_utf16().collect();
        let insert_pos = data.cursor;
        let at = (insert_pos as usize).min(target_text.len());
        let inserted: Vec<u16> = text.encode_utf16().collect();
        let mut new_text = target_text[..at].to_vec();
        new_text.extend_from_slice(&inserted);
        new_text.extend_from_slice(&target_text[at..]);
        field.set_text_units(&new_text);
        field.set_selection(insert_pos, insert_pos + inserted.len() as i32);
        //fixme: setCursor will clearSelection, but IME cursor can inside selection.
        //  And TextField seems not support that.
        //field.setCursorPosition(insertPos+e.start);
        *data.last_set_text.borrow_mut() = field.get_text();
    }

    /// Called before main loop.
    pub(crate) fn update(&self) {
        let processor: InputProcessorRef = self.0.base.input_multiplexer.clone();
        {
            // (listeners only read the event time while the queue drains, through the shared cell)
            let mut queue = self.queue();
            queue.set_processor(Some(processor));
            queue.drain();
        }
        let events: Vec<Rc<EditEvent>> = self.0.string_edit_events.borrow().iter().cloned().collect();
        for e in events {
            self.handle_field_candidate(&e);
        }
        self.0.string_edit_events.borrow_mut().clear();
    }

    /// Called after main loop.
    pub(crate) fn post_update(&self) {
        self.0.base.keyboard.borrow_mut().post_update();
        self.0.delta_x.set(0);
        self.0.delta_y.set(0);
    }
}

impl Input for SdlInput {
    fn base(&self) -> &InputBase {
        &self.0.base
    }

    fn mouse_x(&self) -> i32 {
        self.0.mouse_x.get()
    }

    fn mouse_x_pointer(&self, pointer: i32) -> i32 {
        if pointer == 0 { self.0.mouse_x.get() } else { 0 }
    }

    fn delta_x(&self) -> i32 {
        self.0.delta_x.get()
    }

    fn delta_x_pointer(&self, pointer: i32) -> i32 {
        if pointer == 0 { self.0.delta_x.get() } else { 0 }
    }

    fn mouse_y(&self) -> i32 {
        self.0.mouse_y.get()
    }

    fn mouse_y_pointer(&self, pointer: i32) -> i32 {
        if pointer == 0 { self.0.mouse_y.get() } else { 0 }
    }

    fn delta_y(&self) -> i32 {
        self.0.delta_y.get()
    }

    fn delta_y_pointer(&self, pointer: i32) -> i32 {
        if pointer == 0 { self.0.delta_y.get() } else { 0 }
    }

    fn is_touched(&self) -> bool {
        self.key_down(KeyCode::mouseLeft) || self.key_down(KeyCode::mouseRight)
    }

    fn just_touched(&self) -> bool {
        self.key_tap(KeyCode::mouseLeft) || self.key_tap(KeyCode::mouseRight)
    }

    fn is_touched_pointer(&self, _pointer: i32) -> bool {
        false
    }

    fn get_current_event_time(&self) -> i64 {
        self.0.event_time.get()
    }
}
