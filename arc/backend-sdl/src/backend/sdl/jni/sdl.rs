// port of: Arc-160.8/backends/backend-sdl/src/arc/backend/sdl/jni/SDL.java

//! The SDL2 functions used by the backend. In Java these are JNI natives whose C bodies are written in comments (built into
//! the `sdl-arc` native library); here the same C bodies are direct FFI calls through `sdl2-sys`, linked against the system
//! SDL2 (the Java static initializer that extracts and loads the natives has no equivalent).
//!
//! Handles (`SDL_Window*`, `SDL_Surface*`, `SDL_Cursor*`, `SDL_GLContext`) are `long` (`i64`) like in Java; `int[]` out
//! parameters are `&mut [i32]`.

#![allow(clippy::missing_safety_doc)]

use std::ffi::{c_char, c_int, CStr, CString};

use sdl2_sys as sys;

pub const SDL_INIT_TIMER: i32 = 0x00000001;
pub const SDL_INIT_AUDIO: i32 = 0x00000010;
pub const SDL_INIT_VIDEO: i32 = 0x00000020;
pub const SDL_INIT_JOYSTICK: i32 = 0x00000200;
pub const SDL_INIT_HAPTIC: i32 = 0x00001000;
pub const SDL_INIT_GAMECONTROLLER: i32 = 0x00002000;
pub const SDL_INIT_EVENTS: i32 = 0x00004000;
pub const SDL_INIT_NOPARACHUTE: i32 = 0x00100000;
pub const SDL_INIT_EVERYTHING: i32 =
    SDL_INIT_TIMER | SDL_INIT_AUDIO | SDL_INIT_VIDEO | SDL_INIT_EVENTS | SDL_INIT_JOYSTICK | SDL_INIT_HAPTIC | SDL_INIT_GAMECONTROLLER;

pub const SDL_WINDOW_FULLSCREEN: i32 = 0x00000001;
pub const SDL_WINDOW_OPENGL: i32 = 0x00000002;
pub const SDL_WINDOW_SHOWN: i32 = 0x00000004;
pub const SDL_WINDOW_HIDDEN: i32 = 0x00000008;
pub const SDL_WINDOW_BORDERLESS: i32 = 0x00000010;
pub const SDL_WINDOW_RESIZABLE: i32 = 0x00000020;
pub const SDL_WINDOW_MINIMIZED: i32 = 0x00000040;
pub const SDL_WINDOW_MAXIMIZED: i32 = 0x00000080;
pub const SDL_WINDOW_INPUT_GRABBED: i32 = 0x00000100;
pub const SDL_WINDOW_INPUT_FOCUS: i32 = 0x00000200;
pub const SDL_WINDOW_MOUSE_FOCUS: i32 = 0x00000400;
pub const SDL_WINDOW_FULLSCREEN_DESKTOP: i32 = SDL_WINDOW_FULLSCREEN | 0x00001000;
pub const SDL_WINDOW_FOREIGN: i32 = 0x00000800;
pub const SDL_WINDOW_ALLOW_HIGHDPI: i32 = 0x00002000;

pub const SDL_WINDOWEVENT_NONE: i32 = 0;
pub const SDL_WINDOWEVENT_SHOWN: i32 = 1;
pub const SDL_WINDOWEVENT_HIDDEN: i32 = 2;
pub const SDL_WINDOWEVENT_EXPOSED: i32 = 3;
pub const SDL_WINDOWEVENT_MOVED: i32 = 4;
pub const SDL_WINDOWEVENT_RESIZED: i32 = 5;
pub const SDL_WINDOWEVENT_SIZE_CHANGED: i32 = 6;
pub const SDL_WINDOWEVENT_MINIMIZED: i32 = 7;
pub const SDL_WINDOWEVENT_MAXIMIZED: i32 = 8;
pub const SDL_WINDOWEVENT_RESTORED: i32 = 9;
pub const SDL_WINDOWEVENT_ENTER: i32 = 10;
pub const SDL_WINDOWEVENT_LEAVE: i32 = 11;
pub const SDL_WINDOWEVENT_FOCUS_GAINED: i32 = 12;
pub const SDL_WINDOWEVENT_FOCUS_LOST: i32 = 13;
pub const SDL_WINDOWEVENT_CLOSE: i32 = 14;

pub const SDL_SYSTEM_CURSOR_ARROW: i32 = 0;
pub const SDL_SYSTEM_CURSOR_IBEAM: i32 = 1;
pub const SDL_SYSTEM_CURSOR_WAIT: i32 = 2;
pub const SDL_SYSTEM_CURSOR_CROSSHAIR: i32 = 3;
pub const SDL_SYSTEM_CURSOR_WAITARROW: i32 = 4;
pub const SDL_SYSTEM_CURSOR_SIZENWSE: i32 = 5;
pub const SDL_SYSTEM_CURSOR_SIZENESW: i32 = 6;
pub const SDL_SYSTEM_CURSOR_SIZEWE: i32 = 7;
pub const SDL_SYSTEM_CURSOR_SIZENS: i32 = 8;
pub const SDL_SYSTEM_CURSOR_SIZEALL: i32 = 9;
pub const SDL_SYSTEM_CURSOR_NO: i32 = 10;
pub const SDL_SYSTEM_CURSOR_HAND: i32 = 11;
pub const SDL_NUM_SYSTEM_CURSORS: i32 = 12;

pub const SDL_MESSAGEBOX_ERROR: i32 = 0x00000010;
pub const SDL_MESSAGEBOX_WARNING: i32 = 0x00000020;
pub const SDL_MESSAGEBOX_INFORMATION: i32 = 0x00000040;

pub const SDL_BUTTON_LEFT: i32 = 1;
pub const SDL_BUTTON_MIDDLE: i32 = 2;
pub const SDL_BUTTON_RIGHT: i32 = 3;
pub const SDL_BUTTON_X1: i32 = 4;
pub const SDL_BUTTON_X2: i32 = 5;

pub const SDL_EVENT_QUIT: i32 = 0;
pub const SDL_EVENT_WINDOW: i32 = 1;
pub const SDL_EVENT_MOUSE_MOTION: i32 = 2;
pub const SDL_EVENT_MOUSE_BUTTON: i32 = 3;
pub const SDL_EVENT_MOUSE_WHEEL: i32 = 4;
pub const SDL_EVENT_KEYBOARD: i32 = 5;
pub const SDL_EVENT_TEXT_INPUT: i32 = 6;
pub const SDL_EVENT_TEXT_EDIT: i32 = 8;
pub const SDL_EVENT_OTHER: i32 = 7;

pub const SDL_GL_RED_SIZE: i32 = 0;
pub const SDL_GL_GREEN_SIZE: i32 = 1;
pub const SDL_GL_BLUE_SIZE: i32 = 2;
pub const SDL_GL_ALPHA_SIZE: i32 = 3;
pub const SDL_GL_BUFFER_SIZE: i32 = 4;
pub const SDL_GL_DOUBLEBUFFER: i32 = 5;
pub const SDL_GL_DEPTH_SIZE: i32 = 6;
pub const SDL_GL_STENCIL_SIZE: i32 = 7;
pub const SDL_GL_CONTEXT_MAJOR_VERSION: i32 = 17;
pub const SDL_GL_CONTEXT_MINOR_VERSION: i32 = 18;
pub const SDL_GL_MULTISAMPLEBUFFERS: i32 = 13;
pub const SDL_GL_MULTISAMPLESAMPLES: i32 = 14;
pub const SDL_GL_CONTEXT_PROFILE_CORE: i32 = 1;
pub const SDL_GL_CONTEXT_PROFILE_COMPATIBILITY: i32 = 2;
pub const SDL_GL_CONTEXT_PROFILE_MASK: i32 = 21;
pub const SDL_GL_CONTEXT_FLAGS: i32 = 20;

/// A Java `String` argument as a C string (an interior NUL truncates it, like `GetStringUTFChars` stops at the first NUL).
fn cstr(s: &str) -> CString {
    let end = s.find('\0').unwrap_or(s.len());
    CString::new(&s[..end]).unwrap()
}

/// `env->NewStringUTF(const char*)` (invalid UTF-8 is replaced).
fn jstring(p: *const c_char) -> Option<String> {
    if p.is_null() {
        None
    } else {
        Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
    }
}

fn sdl_bool(b: bool) -> sys::SDL_bool {
    if b { sys::SDL_bool::SDL_TRUE } else { sys::SDL_bool::SDL_FALSE }
}

pub struct SDL;

impl SDL {
    pub fn SDL_Init(flags: i32) -> i32 {
        unsafe { sys::SDL_Init(flags as u32) }
    }

    pub fn SDL_InitSubSystem(flags: i32) -> i32 {
        unsafe { sys::SDL_InitSubSystem(flags as u32) }
    }

    pub fn SDL_QuitSubSystem(flags: i32) {
        unsafe { sys::SDL_QuitSubSystem(flags as u32) }
    }

    pub fn SDL_WasInit(flags: i32) -> i32 {
        unsafe { sys::SDL_WasInit(flags as u32) as i32 }
    }

    pub fn SDL_Quit() {
        unsafe { sys::SDL_Quit() }
    }

    pub fn SDL_SetHint(name: &str, value: &str) -> bool {
        let (n, v) = (cstr(name), cstr(value));
        unsafe { sys::SDL_SetHint(n.as_ptr(), v.as_ptr()) == sys::SDL_bool::SDL_TRUE }
    }

    pub fn SDL_GetCompiledVersion(values: &mut [i32]) {
        values[0] = sys::SDL_MAJOR_VERSION as i32;
        values[1] = sys::SDL_MINOR_VERSION as i32;
        values[2] = sys::SDL_PATCHLEVEL as i32;
    }

    pub fn SDL_GetVersion(values: &mut [i32]) {
        let mut v = sys::SDL_version { major: 0, minor: 0, patch: 0 };
        unsafe { sys::SDL_GetVersion(&mut v) };
        values[0] = v.major as i32;
        values[1] = v.minor as i32;
        values[2] = v.patch as i32;
    }

    pub fn SDL_GetError() -> String {
        jstring(unsafe { sys::SDL_GetError() }).unwrap_or_default()
    }

    pub fn SDL_SetClipboardText(text: &str) -> i32 {
        let t = cstr(text);
        unsafe { sys::SDL_SetClipboardText(t.as_ptr()) }
    }

    pub fn SDL_GetClipboardText() -> Option<String> {
        let p = unsafe { sys::SDL_GetClipboardText() };
        // (the Java native does not free the returned buffer)
        jstring(p)
    }

    pub fn SDL_CreateWindow(title: &str, w: i32, h: i32, flags: i32) -> i64 {
        let t = cstr(title);
        let undefined = sys::SDL_WINDOWPOS_UNDEFINED_MASK as c_int;
        unsafe { sys::SDL_CreateWindow(t.as_ptr(), undefined, undefined, w, h, flags as u32) as i64 }
    }

    pub fn SDL_DestroyWindow(handle: i64) {
        unsafe { sys::SDL_DestroyWindow(handle as *mut sys::SDL_Window) }
    }

    pub fn SDL_SetWindowIcon(handle: i64, surface: i64) {
        unsafe { sys::SDL_SetWindowIcon(handle as *mut sys::SDL_Window, surface as *mut sys::SDL_Surface) }
    }

    pub fn SDL_RestoreWindow(handle: i64) {
        unsafe { sys::SDL_RestoreWindow(handle as *mut sys::SDL_Window) }
    }

    pub fn SDL_MaximizeWindow(handle: i64) {
        unsafe { sys::SDL_MaximizeWindow(handle as *mut sys::SDL_Window) }
    }

    pub fn SDL_MinimizeWindow(handle: i64) {
        unsafe { sys::SDL_MinimizeWindow(handle as *mut sys::SDL_Window) }
    }

    pub fn SDL_SetWindowFullscreen(handle: i64, flags: i32) -> i32 {
        unsafe { sys::SDL_SetWindowFullscreen(handle as *mut sys::SDL_Window, flags as u32) }
    }

    pub fn SDL_SetWindowBordered(handle: i64, bordered: bool) {
        unsafe { sys::SDL_SetWindowBordered(handle as *mut sys::SDL_Window, sdl_bool(bordered)) }
    }

    pub fn SDL_SetWindowSize(handle: i64, w: i32, h: i32) {
        unsafe { sys::SDL_SetWindowSize(handle as *mut sys::SDL_Window, w, h) }
    }

    pub fn SDL_SetWindowPosition(handle: i64, x: i32, y: i32) {
        unsafe { sys::SDL_SetWindowPosition(handle as *mut sys::SDL_Window, x, y) }
    }

    pub fn SDL_GetWindowDisplayIndex(handle: i64) -> i32 {
        unsafe { sys::SDL_GetWindowDisplayIndex(handle as *mut sys::SDL_Window) }
    }

    pub fn SDL_GetDisplayUsableBounds(display: i32, xywh: &mut [i32]) -> i32 {
        let mut bounds = sys::SDL_Rect { x: 0, y: 0, w: 0, h: 0 };
        let result = unsafe { sys::SDL_GetDisplayUsableBounds(display, &mut bounds) };
        xywh[0] = bounds.x;
        xywh[1] = bounds.y;
        xywh[2] = bounds.w;
        xywh[3] = bounds.h;
        result
    }

    pub fn SDL_GetDisplayBounds(display: i32, xywh: &mut [i32]) -> i32 {
        let mut bounds = sys::SDL_Rect { x: 0, y: 0, w: 0, h: 0 };
        let result = unsafe { sys::SDL_GetDisplayBounds(display, &mut bounds) };
        xywh[0] = bounds.x;
        xywh[1] = bounds.y;
        xywh[2] = bounds.w;
        xywh[3] = bounds.h;
        result
    }

    fn display_mode() -> sys::SDL_DisplayMode {
        sys::SDL_DisplayMode { format: 0, w: 0, h: 0, refresh_rate: 0, driverdata: std::ptr::null_mut() }
    }

    pub fn SDL_GetCurrentDisplayMode(display: i32, wh: &mut [i32]) -> i32 {
        let mut mode = Self::display_mode();
        let result = unsafe { sys::SDL_GetCurrentDisplayMode(display, &mut mode) };
        wh[0] = mode.w;
        wh[1] = mode.h;
        result
    }

    pub fn SDL_GetDesktopDisplayMode(display: i32, wh: &mut [i32]) -> i32 {
        let mut mode = Self::display_mode();
        let result = unsafe { sys::SDL_GetDesktopDisplayMode(display, &mut mode) };
        wh[0] = mode.w;
        wh[1] = mode.h;
        result
    }

    pub fn SDL_SetWindowAlwaysOnTop(handle: i64, on_top: bool) {
        unsafe { sys::SDL_SetWindowAlwaysOnTop(handle as *mut sys::SDL_Window, sdl_bool(on_top)) }
    }

    pub fn SDL_GetNumVideoDisplays() -> i32 {
        unsafe { sys::SDL_GetNumVideoDisplays() }
    }

    pub fn SDL_GetWindowFlags(handle: i64) -> i32 {
        unsafe { sys::SDL_GetWindowFlags(handle as *mut sys::SDL_Window) as i32 }
    }

    pub fn SDL_SetWindowTitle(handle: i64, title: &str) {
        let t = cstr(title);
        unsafe { sys::SDL_SetWindowTitle(handle as *mut sys::SDL_Window, t.as_ptr()) }
    }

    /// Expects RGBA format of bytes. The surface keeps a pointer to `bytes`, which must outlive it (a direct buffer in
    /// Java).
    pub fn SDL_CreateRGBSurfaceFrom(bytes: &mut [u8], width: i32, height: i32) -> i64 {
        unsafe { sys::SDL_CreateRGBSurfaceFrom(bytes.as_mut_ptr().cast(), width, height, 32, 4 * width, 0x000000ff, 0x0000ff00, 0x00ff0000, 0xff000000) as i64 }
    }

    pub fn SDL_CreateColorCursor(surface: i64, hotx: i32, hoty: i32) -> i64 {
        unsafe { sys::SDL_CreateColorCursor(surface as *mut sys::SDL_Surface, hotx, hoty) as i64 }
    }

    pub fn SDL_CreateSystemCursor(type_: i32) -> i64 {
        // SAFETY: SDL_SystemCursor is a C enum (`(SDL_SystemCursor)type` in the Java native); values are 0..SDL_NUM_SYSTEM_CURSORS.
        let cursor: sys::SDL_SystemCursor = unsafe { std::mem::transmute(type_ as u32) };
        unsafe { sys::SDL_CreateSystemCursor(cursor) as i64 }
    }

    pub fn SDL_SetCursor(handle: i64) {
        unsafe { sys::SDL_SetCursor(handle as *mut sys::SDL_Cursor) }
    }

    pub fn SDL_FreeCursor(handle: i64) {
        unsafe { sys::SDL_FreeCursor(handle as *mut sys::SDL_Cursor) }
    }

    pub fn SDL_FreeSurface(handle: i64) {
        unsafe { sys::SDL_FreeSurface(handle as *mut sys::SDL_Surface) }
    }

    pub fn SDL_ShowSimpleMessageBox(flags: i32, title: &str, message: &str) -> i32 {
        let (t, m) = (cstr(title), cstr(message));
        unsafe { sys::SDL_ShowSimpleMessageBox(flags as u32, t.as_ptr(), m.as_ptr(), std::ptr::null_mut()) }
    }

    pub fn SDL_StartTextInput() {
        unsafe { sys::SDL_StartTextInput() }
    }

    pub fn SDL_StopTextInput() {
        unsafe { sys::SDL_StopTextInput() }
    }

    pub fn SDL_SetTextInputRect(x: i32, y: i32, w: i32, h: i32) {
        let rect = sys::SDL_Rect { x, y, w, h };
        unsafe { sys::SDL_SetTextInputRect(&rect) }
    }

    fn SDL_IsTextInputActive() -> bool {
        unsafe { sys::SDL_IsTextInputActive() == sys::SDL_bool::SDL_TRUE }
    }

    /// Since passing in or returning a class here would be a pain, I have to resort to an int array.
    /// @return whether the event was processed.
    /// If true is returned, the input data array is filled with the event data.
    // (`c_char` is unsigned on some targets: the `as i8` keeps C's signed `char` everywhere)
    #[allow(clippy::unnecessary_cast)]
    pub fn SDL_PollEvent(data: &mut [i32]) -> bool {
        let mut e = std::mem::MaybeUninit::<sys::SDL_Event>::uninit();
        if unsafe { sys::SDL_PollEvent(e.as_mut_ptr()) } == 0 {
            return false;
        }
        // SAFETY: SDL_PollEvent returned 1 and filled the event.
        let e = unsafe { e.assume_init() };
        use sys::SDL_EventType as T;
        let type_ = unsafe { e.type_ };
        unsafe {
            if type_ == T::SDL_QUIT as u32 {
                data[0] = 0;
            } else if type_ == T::SDL_WINDOWEVENT as u32 {
                data[0] = 1;
                data[1] = e.window.event as i32;
                data[2] = e.window.data1;
                data[3] = e.window.data2;
            } else if type_ == T::SDL_MOUSEMOTION as u32 {
                data[0] = 2;
                data[1] = e.motion.x;
                data[2] = e.motion.y;
            } else if type_ == T::SDL_MOUSEBUTTONDOWN as u32 || type_ == T::SDL_MOUSEBUTTONUP as u32 {
                data[0] = 3;
                data[1] = (type_ == T::SDL_MOUSEBUTTONDOWN as u32) as i32;
                data[2] = e.button.x;
                data[3] = e.button.y;
                data[4] = e.button.button as i32;
            } else if type_ == T::SDL_MOUSEWHEEL as u32 {
                data[0] = 4;
                data[1] = e.wheel.x;
                data[2] = e.wheel.y;
            } else if type_ == T::SDL_KEYDOWN as u32 || type_ == T::SDL_KEYUP as u32 {
                data[0] = 5;
                data[1] = (type_ == T::SDL_KEYDOWN as u32) as i32;
                data[2] = e.key.keysym.sym;
                data[3] = e.key.repeat as i32;
                data[4] = e.key.keysym.scancode as i32;
                data[5] = e.key.keysym.mod_ as i32;
                data[6] = e.key.timestamp as i32;
            } else if type_ == T::SDL_TEXTINPUT as u32 {
                data[0] = 6;
                for i in 0..32 {
                    // `char` is signed: UTF-8 bytes above 127 are negative, as in the C code
                    data[i + 1] = e.text.text[i] as i8 as i32;
                    if e.text.text[i] == 0 {
                        break;
                    }
                }
            } else if type_ == T::SDL_TEXTEDITING as u32 {
                data[0] = 8;
                data[1] = e.edit.start;
                data[2] = e.edit.length;
                for i in 0..32 {
                    data[i + 3] = e.edit.text[i] as i8 as i32;
                    if e.edit.text[i] == 0 {
                        break;
                    }
                }
            } else {
                data[0] = 7;
            }
        }
        true
    }

    pub fn SDL_GL_SetAttribute(attribute: i32, value: i32) -> i32 {
        // SAFETY: SDL_GLattr is a C enum (`(SDL_GLattr)attribute` in the Java native).
        let attr: sys::SDL_GLattr = unsafe { std::mem::transmute(attribute as u32) };
        unsafe { sys::SDL_GL_SetAttribute(attr, value) }
    }

    pub fn SDL_GL_ExtensionSupported(exte: &str) -> bool {
        let e = cstr(exte);
        unsafe { sys::SDL_GL_ExtensionSupported(e.as_ptr()) == sys::SDL_bool::SDL_TRUE }
    }

    pub fn SDL_GL_CreateContext(window: i64) -> i64 {
        unsafe { sys::SDL_GL_CreateContext(window as *mut sys::SDL_Window) as i64 }
    }

    pub fn SDL_GL_SetSwapInterval(on: i32) -> i32 {
        unsafe { sys::SDL_GL_SetSwapInterval(on) }
    }

    pub fn SDL_GL_SwapWindow(window: i64) {
        unsafe { sys::SDL_GL_SwapWindow(window as *mut sys::SDL_Window) }
    }

    pub fn SDL_GL_GetDrawableSize(window: i64, values: &mut [i32]) {
        let (mut w, mut h): (c_int, c_int) = (0, 0);
        unsafe { sys::SDL_GL_GetDrawableSize(window as *mut sys::SDL_Window, &mut w, &mut h) };
        values[0] = w;
        values[1] = h;
    }

    /// `SDL_GetWindowSize` (port addition: some window managers maximize the window without sending a size event)
    pub fn SDL_GetWindowSize(window: i64, values: &mut [i32]) {
        let (mut w, mut h): (c_int, c_int) = (0, 0);
        unsafe { sys::SDL_GetWindowSize(window as *mut sys::SDL_Window, &mut w, &mut h) };
        values[0] = w;
        values[1] = h;
    }

    /// `SDL_GL_GetProcAddress`: used by `SDLGL` to load the GL entry points (the Java natives link glew statically).
    pub fn SDL_GL_GetProcAddress(name: &str) -> *const std::ffi::c_void {
        let n = cstr(name);
        unsafe { sys::SDL_GL_GetProcAddress(n.as_ptr()) as *const std::ffi::c_void }
    }

    /// `SDL_IsTextInputActive()` (private in Java).
    pub(crate) fn is_text_input_active() -> bool {
        Self::SDL_IsTextInputActive()
    }
}
