// port of: Mindustry-160.8/core/src/mindustry/ui/FileChooser.java

use std::cell::RefCell;
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::rt::throwable::{try_catch, Throwable};
use arc_core::files::fi::Fi;
use arc_core::util::strings::Strings;

use crate::ui::dialogs::file_chooser_dialog::FileChooserDialog;
use crate::vars::Vars;

/// `FileChooser.FileChooserParams`
pub struct FileChooserParams {
    pub open: RefCell<bool>,
    pub allow_multiple: RefCell<bool>,
    pub title: RefCell<Option<String>>,
    pub file_name: RefCell<Option<String>>,
    pub extensions: RefCell<Vec<String>>,
    pub handler: RefCell<Option<Rc<dyn Fn(Fi)>>>,
    pub multiple_handler: RefCell<Option<Rc<dyn Fn(Vec<Fi>)>>>,
}

impl Default for FileChooserParams {
    fn default() -> Self {
        FileChooserParams {
            open: RefCell::new(false),
            allow_multiple: RefCell::new(false),
            title: RefCell::new(None),
            file_name: RefCell::new(None),
            extensions: RefCell::new(Vec::new()),
            handler: RefCell::new(None),
            multiple_handler: RefCell::new(None),
        }
    }
}

impl FileChooserParams {
    /// `checkParams()`
    fn check_params(&self) {
        if self.extensions.borrow().is_empty() {
            panic!("IllegalArgumentException: Extension types must be defined.");
        }

        let title = self.title.borrow().clone();
        let open = *self.open.borrow();
        *self.title.borrow_mut() = Some(match title {
            None => Core::bundle().get(if open { "open" } else { "save" }),
            Some(t) if t.starts_with('@') => Core::bundle().get(&t[1..]),
            Some(t) => t,
        });

        if self.file_name.borrow().is_none() {
            *self.file_name.borrow_mut() = Some(format!("file.{}", self.extensions.borrow()[0]));
        }
        let n = Strings::sanitize_filename(self.file_name.borrow().as_ref().unwrap());
        *self.file_name.borrow_mut() = Some(n);
    }

    /// Submits the request to handle a single file.
    /// `submit(Cons<Fi> handler)`
    pub fn submit(self: &Rc<Self>, handler: Rc<dyn Fn(Fi)>) {
        self.check_params();
        *self.handler.borrow_mut() = Some(handler);
        Vars::platform().show_file_chooser(self.clone());
    }

    /// Submits the request to handle multiple files.
    /// `submitMulti(Cons<Fi[]> multipleHandler)`
    pub fn submit_multi(self: &Rc<Self>, multiple_handler: Rc<dyn Fn(Vec<Fi>)>) {
        self.check_params();
        if !*self.open.borrow() {
            panic!("IllegalArgumentException: Saving in a file chooser with multiple choices does not make sense.");
        }

        *self.multiple_handler.borrow_mut() = Some(multiple_handler);
        *self.allow_multiple.borrow_mut() = true;
        Vars::platform().show_file_chooser(self.clone());
    }

    /// `name(String fileName)`
    pub fn name(self: &Rc<Self>, file_name: &str) -> Rc<Self> {
        *self.file_name.borrow_mut() = Some(file_name.to_string());
        self.clone()
    }

    /// `extensions(String... extensions)`
    pub fn extensions(self: &Rc<Self>, extensions: &[&str]) -> Rc<Self> {
        *self.extensions.borrow_mut() = extensions.iter().map(|s| s.to_string()).collect();
        self.clone()
    }

    /// `open(boolean open)`
    pub fn open(self: &Rc<Self>, open: bool) -> Rc<Self> {
        *self.open.borrow_mut() = open;
        self.clone()
    }

    /// `title(String title)`
    pub fn title(self: &Rc<Self>, title: &str) -> Rc<Self> {
        *self.title.borrow_mut() = Some(title.to_string());
        self.clone()
    }

    /// `handleChooseResult(Fi... files)`
    pub fn handle_choose_result(&self, files: Vec<Fi>) {
        if files.is_empty() {
            return;
        }

        let handler = self.handler.borrow().clone();
        let multiple = self.multiple_handler.borrow().clone();
        if let Some(h) = handler {
            h(files[0].clone());
        } else if let Some(m) = multiple {
            m(files);
        }
    }
}

/// `FileChooser`
pub struct FileChooser;

impl FileChooser {
    /// `export(String name, String extension, FileWriter writer)`
    pub fn export(name: &str, extension: &str, writer: Rc<dyn Fn(&Fi) -> Result<(), String>>) {
        if !Vars::ios() {
            let file_name = if name.ends_with(&format!(".{extension}")) { name.to_string() } else { format!("{name}.{extension}") };
            Self::save(&[extension]).name(&file_name).submit(Rc::new(move |file| {
                let writer = writer.clone();
                Vars::ui().load_and(move || {
                    if let Err(e) = try_catch(|| writer(&file)).and_then(|r| r.map_err(Throwable::from)) {
                        arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                        Vars::ui().show_exception("", e);
                    }
                });
            }));
        } else {
            let (name, extension) = (name.to_string(), extension.to_string());
            Vars::ui().load_and(move || {
                let result = Core::files().local(&format!("{name}.{extension}"));
                match try_catch(|| writer(&result)).and_then(|r| r.map_err(Throwable::from)) {
                    Ok(()) => Vars::platform().share_file(&result),
                    Err(e) => {
                        arc_core::util::log::Log::err("@", &[&e.stack_trace_string()]);
                        Vars::ui().show_exception("", e);
                    }
                }
            });
        }
    }

    /// `open(String... extensions)`
    pub fn open(extensions: &[&str]) -> Rc<FileChooserParams> {
        Rc::new(FileChooserParams::default()).open(true).extensions(extensions)
    }

    /// `save(String... extensions)`
    pub fn save(extensions: &[&str]) -> Rc<FileChooserParams> {
        Rc::new(FileChooserParams::default()).open(false).extensions(extensions)
    }

    /// `createFallbackFileChooser(FileChooserParams params)`
    pub fn create_fallback_file_chooser(params: Rc<FileChooserParams>) -> FileChooserDialog {
        let exts = params.extensions.borrow().clone();
        let p2 = params.clone();
        FileChooserDialog::new(
            &params.title.borrow().clone().unwrap_or_default(),
            Rc::new(move |file: &Fi| exts.iter().any(|e| file.ext_equals(e))),
            *params.open.borrow(),
            Rc::new(move |file: Fi| {
                if !*p2.open.borrow() {
                    p2.handle_choose_result(vec![file.parent().child(&format!("{}.{}", file.name_without_extension(), p2.extensions.borrow()[0]))]);
                } else {
                    p2.handle_choose_result(vec![file]);
                }
            }),
        )
    }

    /// `showFallbackFileChooser(FileChooserParams params)`
    pub fn show_fallback_file_chooser(params: Rc<FileChooserParams>) {
        Self::create_fallback_file_chooser(params).show();
    }
}
