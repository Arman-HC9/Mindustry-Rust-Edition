// port of: Mindustry-160.8/core/src/mindustry/ui/builder/UiHotReload.java

use std::cell::Cell;
use std::rc::Rc;

use arc_core::files::fi::Fi;
use arc_core::scene::element::ElementExt;
use arc_core::util::align::Align;
use arc_core::util::strings::Strings;
use arc_core::util::time::Time;

use crate::ui::builder::ui_builder;
use crate::ui::builder::ui_tree_builder::UiTreeBuilder;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::vars::Vars;

/// Utility class for showing a MSUI dialog box that automatically reloads changes for a certain file.
/// Desktop only. Usage: Just run UiHotReload.show() in the JS console.
pub struct UiHotReload;

impl UiHotReload {
    /// Shows a file picker for the dialog box.
    /// `show()`
    pub fn show() {
        FileChooser::open(&["msui"]).submit(Rc::new(|file: Fi| {
            let last_update = Rc::new(Cell::new(file.last_modified()));
            let debounce_time = Rc::new(Cell::new(0i64));
            let modified = Rc::new(Cell::new(false));

            let dialog = BaseDialog::new("Mindustry DSL Preview");
            let (file2, weak) = (file.clone(), Rc::downgrade(&dialog));
            dialog.update(Rc::new(move || {
                if last_update.get() != file2.last_modified() {
                    last_update.set(file2.last_modified());
                    modified.set(true);
                    debounce_time.set(Time::millis());
                }

                if modified.get() && Time::time_since_millis(debounce_time.get()) > 100 {
                    modified.set(false);
                    if let Some(d) = weak.upgrade() {
                        Self::reload(&file2, &d);
                    }
                }
            }));
            Self::reload(&file, &dialog);
            dialog.add_close_button();
            dialog.show();
        }));
    }

    /// `reload(Fi file, BaseDialog dialog)`
    fn reload(file: &Fi, dialog: &Rc<BaseDialog>) {
        let result = arc_core::rt::throwable::try_catch(|| {
            dialog.cont.clear();
            dialog.cont.background(None);
            UiTreeBuilder::build_listener(
                &dialog.cont,
                &ui_builder::parse(&file.read_string()).0,
                Some(Rc::new(|result| {
                    Vars::ui().show_info(&result.to_string());
                })),
            );
        });
        if let Err(e) = result {
            dialog.cont.clear_children();
            let message = e.get_message().map(str::to_string);
            if let Some(message) = message.as_deref().filter(|m| m.contains("line ")) {
                let _ = arc_core::rt::throwable::try_catch(|| {
                    let text = file.read_string();
                    let actual_line = Strings::parse_int(&message[message.find("line ").unwrap() + 5..]);
                    if actual_line > 0 {
                        let lines = arc_core::rt::java::split_char(&text, '\n');
                        if (actual_line as usize) < lines.len() {
                            dialog.cont.add_str(&format!("[red]Error:[] {}\n\nLine: [red]{}", message, lines[actual_line as usize - 1].trim()));
                        }
                    }
                });
            }
            if dialog.cont.get_children().is_empty() {
                dialog.cont.add_str(&format!("[red]Error reading file![] \n{}", Strings::get_stack_trace(&e))).center().label_align(Align::center);
            }
        }
    }
}
