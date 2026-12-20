//! The tinyfiledialogs native is compiled and linked (the dialogs themselves are interactive: they only open when
//! `ARC_FILEDIALOGS_INTERACTIVE` is set).
use arc_ext_filedialogs::filedialogs::file_dialogs::FileDialogs;

#[test]
fn natives_link() {
    assert!(FileDialogs::load_natives().is_ok());
    if std::env::var_os("ARC_FILEDIALOGS_INTERACTIVE").is_some() {
        println!("{:?}", FileDialogs::open_file_dialog(Some("Open"), Some(""), Some(&["*.png"]), Some("images"), false));
        println!("{:?}", FileDialogs::save_file_dialog(Some("Save"), Some("out.png"), None, None));
    }
}
