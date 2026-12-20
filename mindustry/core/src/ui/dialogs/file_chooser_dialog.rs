// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/FileChooserDialog.java

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::g2d::glyph_layout::GlyphLayout;
use arc_core::input::key_code::KeyCode;
use arc_core::rt::global::Global;
use arc_core::scene::element::ElementExt;
use arc_core::scene::event::touchable::Touchable;
use arc_core::scene::ui::button_group::ButtonGroup;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::image_button::ImageButton;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::scroll_pane::ScrollPane;
use arc_core::scene::ui::text_button::TextButton;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::align::Align;

use crate::gen_::Icon;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;

static LAST_DIRECTORY: Global<Option<Fi>> = Global::lazy(|| None);

fn home_directory() -> Fi {
    Core::files().absolute(&Core::files().get_external_storage_path())
}

/// `String.CASE_INSENSITIVE_ORDER.compare(a, b)`
fn compare_ignore_case(a: &str, b: &str) -> std::cmp::Ordering {
    let (mut x, mut y) = (a.encode_utf16(), b.encode_utf16());
    loop {
        match (x.next(), y.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (Some(c1), Some(c2)) => {
                if c1 != c2 {
                    let up = |c: u16| char::from_u32(c as u32).map(|ch| ch.to_uppercase().next().unwrap_or(ch) as u32).unwrap_or(c as u32);
                    let (u1, u2) = (up(c1), up(c2));
                    if u1 != u2 {
                        let lo = |c: u32| char::from_u32(c).map(|ch| ch.to_lowercase().next().unwrap_or(ch) as u32).unwrap_or(c);
                        let (l1, l2) = (lo(u1), lo(u2));
                        if l1 != l2 {
                            return l1.cmp(&l2);
                        }
                    }
                }
            }
        }
    }
}

/// `FileChooserDialog.FileHistory`
#[derive(Default)]
struct FileHistory {
    history: Vec<Fi>,
    index: usize,
}

impl FileHistory {
    fn push(&mut self, file: Fi) {
        if self.index != self.history.len() {
            self.history.truncate(self.index);
        }
        self.history.push(file);
        self.index += 1;
    }

    fn can_forward(&self) -> bool {
        self.index < self.history.len()
    }

    fn can_back(&self) -> bool {
        self.index != 1 && self.index > 0
    }
}

struct State {
    directory: RefCell<Fi>,
    files: RefCell<Option<Rc<Table>>>,
    pane: RefCell<Option<Rc<ScrollPane>>>,
    navigation: RefCell<Option<Rc<TextField>>>,
    filefield: RefCell<Option<Rc<TextField>>>,
    ok: RefCell<Option<Rc<TextButton>>>,
    stack: RefCell<FileHistory>,
    filter: Rc<dyn Fn(&Fi) -> bool>,
    select_listener: Option<Rc<dyn Fn(Fi)>>,
    open: bool,
    _unused: Cell<()>,
}

/// `FileChooserDialog`
pub struct FileChooserDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

impl FileChooserDialog {
    /// `new FileChooserDialog(String title, Boolf<Fi> filter, boolean open, Cons<Fi> result)`
    pub fn new(title: &str, filter: Rc<dyn Fn(&Fi) -> bool>, open: bool, result: Rc<dyn Fn(Fi)>) -> FileChooserDialog {
        let dialog = BaseDialog::new(title);
        dialog.dialog.set_fill_parent(true);
        let s = Rc::new(State {
            directory: RefCell::new(Self::get_last_directory()),
            files: RefCell::new(None),
            pane: RefCell::new(None),
            navigation: RefCell::new(None),
            filefield: RefCell::new(None),
            ok: RefCell::new(None),
            stack: RefCell::new(FileHistory::default()),
            filter,
            select_listener: Some(result),
            open,
            _unused: Cell::new(()),
        });

        {
            let (d, s2) = (Rc::downgrade(&dialog), s.clone());
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    if let Some(d) = d.upgrade() {
                        d.cont.clear();
                        Self::setup_widgets(&d, &s2);
                    }
                }),
            );
        }
        {
            let (d, s2) = (Rc::downgrade(&dialog), s.clone());
            dialog.shown(Rc::new(move || {
                if let Some(d) = d.upgrade() {
                    d.cont.clear();
                    Self::setup_widgets(&d, &s2);
                }
            }));
        }
        {
            let s2 = s.clone();
            dialog.dialog.self_ref().key_down_key(
                KeyCode::enter,
                Rc::new(move || {
                    if let Some(ok) = s2.ok.borrow().clone() {
                        ok.fire_click();
                    }
                }),
            );
        }

        dialog.add_close_listener();
        FileChooserDialog { dialog, s }
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();
    }

    fn setup_widgets(dialog: &Rc<BaseDialog>, s: &Rc<State>) {
        dialog.cont.margin(-10.0);

        let content = Table::create();

        let filefield = TextField::new_empty();
        filefield.set_only_font_chars(false);
        if !s.open {
            filefield.add_input_dialog();
        }
        filefield.set_disabled(s.open);

        let ok = TextButton::new(if s.open { "@load" } else { "@save" });
        {
            let (okw, s2, d, ff) = (Rc::downgrade(&ok), s.clone(), Rc::downgrade(dialog), filefield.clone());
            ok.clicked(Rc::new(move || {
                let Some(ok) = okw.upgrade() else { return };
                if ok.is_disabled() {
                    return;
                }
                if let Some(l) = &s2.select_listener {
                    l(s2.directory.borrow().child(&ff.get_text()));
                }
                if let Some(d) = d.upgrade() {
                    d.hide();
                }
            }));
        }

        {
            let (okw, ff) = (Rc::downgrade(&ok), filefield.clone());
            filefield.changed(Rc::new(move || {
                if let Some(ok) = okw.upgrade() {
                    ok.set_disabled(ff.get_text().replace(' ', "").is_empty());
                }
            }));
        }

        filefield.change();

        let cancel = TextButton::new("@cancel");
        {
            let d = Rc::downgrade(dialog);
            cancel.clicked(Rc::new(move || {
                if let Some(d) = d.upgrade() {
                    d.hide();
                }
            }));
        }

        let navigation = TextField::new(Some(""));
        navigation.set_touchable(Touchable::disabled);

        let files = Table::create();
        files.margin_right(10.0);
        files.margin_left(3.0);

        let pane = ScrollPane::new(Some(files.clone()));
        pane.set_overscroll(false, false);
        pane.set_fade_scroll_bars(false);

        *s.files.borrow_mut() = Some(files);
        *s.pane.borrow_mut() = Some(pane.clone());
        *s.navigation.borrow_mut() = Some(navigation);
        *s.filefield.borrow_mut() = Some(filefield.clone());
        *s.ok.borrow_mut() = Some(ok.clone());

        Self::update_files(s, true);

        let icontable = Table::create();

        let up = ImageButton::new_icon(Some(Icon::upOpen()));
        {
            let s2 = s.clone();
            up.clicked(Rc::new(move || {
                let parent = s2.directory.borrow().parent();
                *s2.directory.borrow_mut() = parent;
                Self::update_files(&s2, true);
            }));
        }

        let back = ImageButton::new_icon(Some(Icon::left()));
        let forward = ImageButton::new_icon(Some(Icon::right()));

        {
            let s2 = s.clone();
            forward.clicked(Rc::new(move || Self::forward(&s2)));
            let s2 = s.clone();
            back.clicked(Rc::new(move || Self::back(&s2)));
            let s2 = s.clone();
            forward.set_disabled_by(Some(Rc::new(move || !s2.stack.borrow().can_forward())));
            let s2 = s.clone();
            back.set_disabled_by(Some(Rc::new(move || !s2.stack.borrow().can_back())));
        }

        let home = ImageButton::new_icon(Some(Icon::home()));
        {
            let s2 = s.clone();
            home.clicked(Rc::new(move || {
                *s2.directory.borrow_mut() = home_directory();
                Self::set_last_directory(&s2.directory.borrow());
                Self::update_files(&s2, true);
            }));
        }

        icontable.defaults().height(60.0).grow_x().pad_top(5.0).uniform();
        icontable.add(home);
        icontable.add(back);
        icontable.add(forward);
        icontable.add(up);

        let fieldcontent = Table::create();
        fieldcontent.bottom().left().add(Label::new("@filename"));
        fieldcontent.add(filefield).height(40.0).fill_x().expand_x().pad_left(10.0);

        let buttons = Table::create();
        buttons.defaults().grow_x().height(60.0);
        buttons.add(cancel);
        buttons.add(ok);

        content.top().left();
        content.add(icontable).expand_x().fill_x();
        content.row();

        content.center().add(pane).colspan(3).grow();
        content.row();

        if !s.open {
            content.bottom().left().add(fieldcontent).colspan(3).grow().pad_top(-2.0).pad_bottom(2.0);
            content.row();
        }

        content.add(buttons).grow_x();

        dialog.cont.add(content).grow();
    }

    fn update_file_field_status(s: &Rc<State>) {
        let (Some(ok), Some(ff)) = (s.ok.borrow().clone(), s.filefield.borrow().clone()) else { return };
        if !s.open {
            ok.set_disabled(ff.get_text().replace(' ', "").is_empty());
        } else {
            let f = s.directory.borrow().child(&ff.get_text());
            ok.set_disabled(!f.exists() || f.is_directory());
        }
    }

    fn get_file_names(s: &Rc<State>) -> Vec<Fi> {
        let mut handles = s.directory.borrow().list_file_filter(&|f| !f.get_name().starts_with('.'));

        handles.sort_by(|a, b| {
            if a.is_directory() && !b.is_directory() {
                return std::cmp::Ordering::Less;
            }
            if !a.is_directory() && b.is_directory() {
                return std::cmp::Ordering::Greater;
            }
            compare_ignore_case(&a.name(), &b.name())
        });
        handles
    }

    fn update_files(s: &Rc<State>, push: bool) {
        let (Some(files), Some(navigation), Some(filefield), Some(pane)) = (s.files.borrow().clone(), s.navigation.borrow().clone(), s.filefield.borrow().clone(), s.pane.borrow().clone()) else { return };
        if push {
            s.stack.borrow_mut().push(s.directory.borrow().clone());
        }
        navigation.set_text(Some(&s.directory.borrow().to_string()));

        let mut layout = GlyphLayout::new();

        layout.set_text(&Fonts::def(), &navigation.get_text());

        if layout.width < navigation.get_width() {
            navigation.set_cursor_position(0);
        } else {
            navigation.set_cursor_position(navigation.get_text().chars().count() as i32);
        }

        files.clear_children();
        files.top().left();
        let names = Self::get_file_names(s);

        let upimage = Image::new_drawable(Some(Icon::upOpen()));
        let upbutton = TextButton::new_style(&format!("..{}", s.directory.borrow()), Styles::flat_togglet());
        {
            let s2 = s.clone();
            upbutton.clicked(Rc::new(move || {
                let parent = s2.directory.borrow().parent();
                *s2.directory.borrow_mut() = parent;
                Self::set_last_directory(&s2.directory.borrow());
                Self::update_files(&s2, true);
            }));
        }

        upbutton.left().add(upimage).pad_right(4.0).pad_left(4.0);
        upbutton.get_label().set_alignment(Align::left);
        upbutton.get_cells().reverse();

        files.add(upbutton).align(Align::topLeft).fill_x().expand_x().height(50.0).pad(2.0).colspan(2);
        files.row();

        let group: Rc<ButtonGroup<TextButton>> = ButtonGroup::new();
        group.set_min_check_count(0);

        for file in names {
            if !file.is_directory() && !(s.filter)(&file) {
                continue; // skip non-filtered files
            }

            let filename = file.name();

            let button = TextButton::new_style(&filename.replace('[', "[["), Styles::flat_togglet());
            button.get_label().set_wrap(false);
            button.get_label().set_ellipsis(true);
            group.add(button.clone());

            {
                let (s2, file, filename, ff) = (s.clone(), file.clone(), filename.clone(), filefield.clone());
                button.clicked(Rc::new(move || {
                    if !file.is_directory() {
                        ff.set_text(Some(&filename));
                        Self::update_file_field_status(&s2);
                    } else {
                        let d = s2.directory.borrow().child(&filename);
                        *s2.directory.borrow_mut() = d;
                        Self::set_last_directory(&s2.directory.borrow());
                        Self::update_files(&s2, true);
                    }
                }));
            }

            {
                let (bw, filename, ff) = (Rc::downgrade(&button), filename.clone(), filefield.clone());
                filefield.changed(Rc::new(move || {
                    if let Some(b) = bw.upgrade() {
                        b.set_checked(filename == ff.get_text());
                    }
                }));
            }

            let image = Image::new_drawable(Some(if file.is_directory() { Icon::folder() } else { Icon::fileText() }));

            button.add(image).pad_right(4.0).pad_left(4.0);
            button.get_cells().reverse();
            files.top().left().add(button.clone()).align(Align::topLeft).fill_x().expand_x().height(50.0).pad(2.0).pad_top(0.0).pad_bottom(0.0).colspan(2);
            button.get_label().set_alignment(Align::left);
            files.row();
        }

        pane.set_scroll_y(0.0);
        Self::update_file_field_status(s);

        if s.open {
            filefield.clear_text();
        }
    }

    fn back(s: &Rc<State>) {
        let target = {
            let mut st = s.stack.borrow_mut();
            if !st.can_back() {
                return;
            }
            st.index -= 1;
            st.history[st.index - 1].clone()
        };
        *s.directory.borrow_mut() = target;
        Self::set_last_directory(&s.directory.borrow());
        Self::update_files(s, false);
    }

    fn forward(s: &Rc<State>) {
        let target = {
            let mut st = s.stack.borrow_mut();
            if !st.can_forward() {
                return;
            }
            let t = st.history[st.index].clone();
            st.index += 1;
            t
        };
        *s.directory.borrow_mut() = target;
        Self::set_last_directory(&s.directory.borrow());
        Self::update_files(s, false);
    }

    /// `setLastDirectory(Fi directory)`
    pub fn set_last_directory(directory: &Fi) {
        *LAST_DIRECTORY.get() = Some(directory.clone());
        Core::settings().put("lastDirectory", directory.absolute_path());
    }

    /// `getLastDirectory()`
    pub fn get_last_directory() -> Fi {
        let slot = LAST_DIRECTORY.get();
        if slot.is_none() {
            let home = home_directory();
            let dir = Core::settings().get_string_or("lastDirectory", Some(&home.absolute_path())).unwrap_or_else(|| home.absolute_path());
            *slot = Some(Core::files().absolute(&dir));
        }
        if !slot.as_ref().unwrap().exists() {
            *slot = Some(home_directory());
        }
        slot.clone().unwrap()
    }
}
