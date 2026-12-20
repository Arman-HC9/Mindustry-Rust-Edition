// port of: Arc-160.8/extensions/filedialogs/src/arc/filedialogs/FileDialogs.java

//! Native open/save file dialogs (tinyfiledialogs).
//!
//! Port notes: the JNI bodies (`/*MANUAL … */`) are reproduced: UTF-8 strings (Java passes modified UTF-8, identical
//! except for NUL and supplementary characters) everywhere but Windows, which uses the UTF-16 `…W` functions. A null
//! Java string argument (which would crash the JNI code) is passed as a null pointer, which tinyfiledialogs accepts.

#[cfg(not(windows))]
use std::ffi::{c_char, c_int, CStr, CString};

#[cfg(not(windows))]
unsafe extern "C" {
    fn tinyfd_saveFileDialog(
        a_title: *const c_char,
        a_default_path_and_or_file: *const c_char,
        a_num_of_filter_patterns: c_int,
        a_filter_patterns: *const *const c_char,
        a_single_filter_description: *const c_char,
    ) -> *mut c_char;

    fn tinyfd_openFileDialog(
        a_title: *const c_char,
        a_default_path_and_or_file: *const c_char,
        a_num_of_filter_patterns: c_int,
        a_filter_patterns: *const *const c_char,
        a_single_filter_description: *const c_char,
        a_allow_multiple_selects: c_int,
    ) -> *mut c_char;
}

#[cfg(windows)]
unsafe extern "C" {
    fn tinyfd_saveFileDialogW(
        a_title: *const u16,
        a_default_path_and_or_file: *const u16,
        a_num_of_filter_patterns: i32,
        a_filter_patterns: *const *const u16,
        a_single_filter_description: *const u16,
    ) -> *const u16;

    fn tinyfd_openFileDialogW(
        a_title: *const u16,
        a_default_path_and_or_file: *const u16,
        a_num_of_filter_patterns: i32,
        a_filter_patterns: *const *const u16,
        a_single_filter_description: *const u16,
        a_allow_multiple_selects: i32,
    ) -> *const u16;
}

pub struct FileDialogs;

#[cfg(not(windows))]
fn c_string(s: Option<&str>) -> Option<CString> {
    s.map(|s| CString::new(s.replace('\0', "")).unwrap())
}

#[cfg(not(windows))]
fn ptr(s: &Option<CString>) -> *const c_char {
    s.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())
}

#[cfg(not(windows))]
fn result(p: *const c_char) -> Option<String> {
    if p.is_null() {
        None
    } else {
        // SAFETY: tinyfiledialogs returns a NUL-terminated static buffer.
        Some(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
    }
}

#[cfg(windows)]
fn wide(s: Option<&str>) -> Option<Vec<u16>> {
    s.map(|s| s.encode_utf16().chain(std::iter::once(0)).collect())
}

#[cfg(windows)]
fn wptr(s: &Option<Vec<u16>>) -> *const u16 {
    s.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())
}

#[cfg(windows)]
fn wresult(p: *const u16) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let mut len = 0;
    // SAFETY: tinyfiledialogs returns a NUL-terminated static buffer.
    unsafe {
        while *p.add(len) != 0 {
            len += 1;
        }
        Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)))
    }
}

impl FileDialogs {
    /// `loadNatives()`: the library is linked statically, nothing to load.
    pub fn load_natives() -> Result<(), String> {
        Ok(())
    }

    //note: windows versions have to manually use UTF-16 versions of string because windows sucks

    /// `saveFileDialog(String title, String defaultPathAndFile, String[] patterns, String filterDescription)`
    pub fn save_file_dialog(title: Option<&str>, default_path_and_file: Option<&str>, patterns: Option<&[&str]>, filter_description: Option<&str>) -> Option<String> {
        #[cfg(not(windows))]
        {
            let (t, d, f) = (c_string(title), c_string(default_path_and_file), c_string(filter_description));
            let params: Vec<CString> = patterns.unwrap_or(&[]).iter().map(|p| c_string(Some(p)).unwrap()).collect();
            let param_ptrs: Vec<*const c_char> = params.iter().map(|p| p.as_ptr()).collect();
            // SAFETY: every pointer is valid (or null) for the duration of the call.
            result(unsafe { tinyfd_saveFileDialog(ptr(&t), ptr(&d), param_ptrs.len() as c_int, param_ptrs.as_ptr(), ptr(&f)) })
        }
        #[cfg(windows)]
        {
            let (t, d, f) = (wide(title), wide(default_path_and_file), wide(filter_description));
            let params: Vec<Vec<u16>> = patterns.unwrap_or(&[]).iter().map(|p| wide(Some(p)).unwrap()).collect();
            let param_ptrs: Vec<*const u16> = params.iter().map(|p| p.as_ptr()).collect();
            // SAFETY: every pointer is valid (or null) for the duration of the call.
            wresult(unsafe { tinyfd_saveFileDialogW(wptr(&t), wptr(&d), param_ptrs.len() as i32, param_ptrs.as_ptr(), wptr(&f)) })
        }
    }

    /// `openFileDialog(String title, String defaultPathAndFile, String[] patterns, String filterDescription, boolean
    /// allowMultipleSelects)`
    pub fn open_file_dialog(
        title: Option<&str>,
        default_path_and_file: Option<&str>,
        patterns: Option<&[&str]>,
        filter_description: Option<&str>,
        allow_multiple_selects: bool,
    ) -> Option<String> {
        #[cfg(not(windows))]
        {
            let (t, d, f) = (c_string(title), c_string(default_path_and_file), c_string(filter_description));
            let params: Vec<CString> = patterns.unwrap_or(&[]).iter().map(|p| c_string(Some(p)).unwrap()).collect();
            let param_ptrs: Vec<*const c_char> = params.iter().map(|p| p.as_ptr()).collect();
            // SAFETY: every pointer is valid (or null) for the duration of the call.
            result(unsafe {
                tinyfd_openFileDialog(ptr(&t), ptr(&d), param_ptrs.len() as c_int, param_ptrs.as_ptr(), ptr(&f), allow_multiple_selects as c_int)
            })
        }
        #[cfg(windows)]
        {
            let (t, d, f) = (wide(title), wide(default_path_and_file), wide(filter_description));
            let params: Vec<Vec<u16>> = patterns.unwrap_or(&[]).iter().map(|p| wide(Some(p)).unwrap()).collect();
            let param_ptrs: Vec<*const u16> = params.iter().map(|p| p.as_ptr()).collect();
            // SAFETY: every pointer is valid (or null) for the duration of the call.
            wresult(unsafe {
                tinyfd_openFileDialogW(wptr(&t), wptr(&d), param_ptrs.len() as i32, param_ptrs.as_ptr(), wptr(&f), allow_multiple_selects as i32)
            })
        }
    }
}
