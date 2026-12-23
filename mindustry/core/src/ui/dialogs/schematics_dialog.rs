// port of: Mindustry-160.8/core/src/mindustry/ui/dialogs/SchematicsDialog.java

//! Port notes: the workshop buttons are deferred with the Steam integration. Composition. A `Schematic` is shared immutably (`Rc`), so the edits Java does in place (`labels`, `tags`, `s.save()`) go through
//! `Schematics::modify`, which swaps the shared schematic in the list; the info/edit dialogs track the current one in a cell.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use arc_core::core::Core;
use arc_core::files::fi::Fi;
use arc_core::graphics::color::Color;
use arc_core::graphics::g2d::draw::Draw;
use arc_core::graphics::g2d::lines::Lines;
use arc_core::graphics::g2d::texture_region::TextureRegion;
use arc_core::input::key_code::KeyCode;
use arc_core::math::mathf::Mathf;
use arc_core::rt::message_format::FmtArg;
use arc_core::rt::reflect::{self, DynList, Value};
use arc_core::graphics::texture::Texture;
use arc_core::scene::element::{new_element, Element, ElementExt, ElementRef, ElementVt};
use arc_core::scene::style::texture_region_drawable::TextureRegionDrawable;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::dialog::Dialog;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_field::TextField;
use arc_core::util::align::Align;
use arc_core::util::scaling::Scaling;
use arc_core::util::strings::Strings;

use crate::ctype::unlockable_content::UnlockableExt;
use crate::game::schematic::Schematic;
use crate::game::schematics::Schematics;
use crate::gen_::{Icon, Iconc, Tex};
use crate::graphics::pal::Pal;
use crate::input::binding::Binding;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::file_chooser::FileChooser;
use crate::ui::styles::Styles;
use crate::vars::Vars;

const TAGH: f32 = 42.0;

/// `ignoreSymbols` (`[`~!@#$%^&*()\-_=+{}|;:'",<.>/?]`)
fn strip_symbols(s: &str) -> String {
    s.chars().filter(|c| !"`~!@#$%^&*()-_=+{}|;:'\",<.>/?".contains(*c)).collect()
}

/// `SchematicImage`: the schematic preview over its tiled background, with a border.
pub struct SchematicImage {
    pub image: Image,
    pub scaling: Cell<f32>,
    pub thickness: Cell<f32>,
    pub border_color: Cell<Color>,
    schematic: Rc<Schematic>,
    last_texture: RefCell<Option<Rc<Texture>>>,
    set: Cell<bool>,
}

arc_core::impl_element!(SchematicImage, image, SchematicImage::VT);

impl SchematicImage {
    pub const VT: ElementVt = ElementVt { class_name: "mindustry.ui.dialogs.SchematicsDialog$SchematicImage", draw: Self::draw, ..Image::VT };

    /// `new SchematicImage(Schematic s)`
    pub fn new(s: &Rc<Schematic>) -> Rc<SchematicImage> {
        let i = new_element(SchematicImage {
            image: Image::new_part(),
            scaling: Cell::new(16.0),
            thickness: Cell::new(4.0),
            border_color: Cell::new(Pal::gray),
            schematic: s.clone(),
            last_texture: RefCell::new(None),
            set: Cell::new(false),
        });
        Image::init(&*i, Some(Tex::clear()), Scaling::stretch, Align::center);
        i.image.set_scaling(Scaling::fit);

        if Vars::schematics().has_preview(s) {
            i.set_preview();
            i.set.set(true);
        }
        i
    }

    /// `draw()`
    fn draw(this: &dyn Element) {
        let me = this.find_class::<SchematicImage>().expect("SchematicImage");
        let b = this.base();
        let checked = this.parent().and_then(|p| p.parent()).is_some_and(|p| p.find_class::<Button>().is_some_and(|b| b.is_over()));

        let mut was_set = me.set.get();
        if !me.set.get() {
            let weak = this.self_ref();
            arc_core::rt::main_post::post(move || {
                if let Some(me) = weak.find_class::<SchematicImage>() {
                    me.set_preview();
                }
            });
            me.set.set(true);
        } else if me.last_texture.borrow().as_ref().is_some_and(|t| t.is_disposed()) {
            was_set = false;
            me.set.set(false);
        }

        let (x, y, width, height) = (b.x.get(), b.y.get(), this.get_width(), this.get_height());
        let background = Core::assets().get_typed::<Texture>("sprites/schematic-background.png");
        let mut region = Draw::wrap(&background);
        let xr = width / me.scaling.get();
        let yr = height / me.scaling.get();
        region.set_u2(xr);
        region.set_v2(yr);
        Draw::color();
        Draw::alpha(b.parent_alpha.get());
        Draw::rect_wh(&region, x + width / 2.0, y + height / 2.0, width, height);

        if was_set {
            Image::draw(this);
        } else {
            let icon = Icon::refresh();
            let icon = icon.as_texture_region_drawable().and_then(|t| t.get_region()).expect("NullPointerException: region");
            Draw::rect_wh(&icon, x + width / 2.0, y + height / 2.0, width / 4.0, height / 4.0);
        }

        Draw::color_c(&if checked { Pal::accent } else { me.border_color.get() });
        Draw::alpha(b.parent_alpha.get());
        Lines::stroke(Scl::scl(me.thickness.get()));
        Lines::rect(x, y, width, height);
        Draw::reset();
    }

    /// `setPreview()`
    fn set_preview(&self) {
        let texture = Vars::schematics().get_preview(&self.schematic);
        *self.last_texture.borrow_mut() = Some(texture.clone());
        self.image.set_drawable(Some(Rc::new(TextureRegionDrawable::new_region(&TextureRegion::new_texture(&texture)))));
        self.image.set_scaling(Scaling::fit);
    }
}

struct State {
    dialog: RefCell<Option<Rc<BaseDialog>>>,
    info: SchematicInfoDialog,
    first_schematic: RefCell<Option<Rc<Schematic>>>,
    search: RefCell<String>,
    search_field: Rc<TextField>,
    rebuild_pane: RefCell<Rc<dyn Fn()>>,
    rebuild_tags: RefCell<Rc<dyn Fn()>>,
    tags: RefCell<Vec<String>>,
    selected_tags: RefCell<Vec<String>>,
    checked_tags: Cell<bool>,
}

/// `SchematicsDialog`
pub struct SchematicsDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<State>,
}

/// `SchematicInfoDialog`
struct SchematicInfoDialog {
    dialog: Rc<BaseDialog>,
}

fn dlg(s: &State) -> Rc<BaseDialog> {
    s.dialog.borrow().clone().expect("schematics dialog")
}

/// the label list of the current version of `schem` in the list (by identity, then by file)
fn labels_of(schem: &Rc<Schematic>) -> Vec<String> {
    schem.labels.clone()
}

impl SchematicsDialog {
    /// `new SchematicsDialog()`
    pub fn new() -> SchematicsDialog {
        let dialog = BaseDialog::new("@schematics");
        let info_dialog = BaseDialog::new("");
        info_dialog.set_fill_parent(true);
        info_dialog.add_close_listener();

        let tags = Self::read_tags();
        let search_field = TextField::new(None);
        let s = Rc::new(State {
            dialog: RefCell::new(Some(dialog.clone())),
            info: SchematicInfoDialog { dialog: info_dialog },
            first_schematic: RefCell::new(None),
            search: RefCell::new(String::new()),
            search_field: search_field.clone(),
            rebuild_pane: RefCell::new(Rc::new(|| {})),
            rebuild_tags: RefCell::new(Rc::new(|| {})),
            tags: RefCell::new(tags),
            selected_tags: RefCell::new(Vec::new()),
            checked_tags: Cell::new(false),
        });

        {
            let s2 = s.clone();
            search_field.changed(Rc::new(move || {
                *s2.search.borrow_mut() = s2.search_field.get_text();
                let r = s2.rebuild_pane.borrow().clone();
                r();
            }));
        }

        search_field.set_message_text(Some("@schematic.search"));
        {
            let s2 = s.clone();
            search_field.clicked_button(KeyCode::mouseRight, Rc::new(move || {
                if !s2.search.borrow().is_empty() {
                    s2.search.borrow_mut().clear();
                    s2.search_field.clear_text();
                    let r = s2.rebuild_pane.borrow().clone();
                    r();
                }
            }));
        }

        dialog.should_pause.set(true);
        dialog.add_close_button();
        {
            let s2 = s.clone();
            dialog.buttons.button_image("@schematic.import", Icon::download(), Rc::new(move || Self::show_import(&s2)));
        }
        dialog.make_button_overlay();
        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                s2.search.borrow_mut().clear();
                s2.search_field.set_text(Some(""));
                Self::setup(&s2);
            }));
        }
        {
            let s2 = s.clone();
            BaseDialog::on_resize(&dialog.dialog.self_ref(), Rc::new(move || Self::setup(&s2)));
        }

        SchematicsDialog { dialog, s }
    }

    fn read_tags() -> Vec<String> {
        let value = Core::settings().get_json_typed("schematic-tags", Some(&reflect::SEQ), Some(&reflect::STRING), || DynList::with_items(&reflect::SEQ, Vec::new()));
        let mut out = Vec::new();
        if let Value::Obj(o) = &value {
            if let Some(list) = o.borrow().downcast_ref::<DynList>() {
                for v in list.items.iter() {
                    if let Value::Str(s) = v {
                        out.push(s.to_string());
                    }
                }
            }
        }
        out
    }

    /// `show()`
    pub fn show(&self) {
        self.dialog.show();

        if Core::app().is_desktop() {
            Core::scene().set_keyboard_focus(Some(self.s.search_field.clone()));
        }
    }

    /// `toggle()`
    pub fn toggle(&self) {
        if self.dialog.is_shown() {
            self.dialog.hide();
        } else {
            self.show();
        }
    }

    /// `showInfo(Schematic schematic)`
    pub fn show_info(&self, schematic: &Rc<Schematic>) {
        Self::show_info_of(&self.s, schematic);
    }

    /// `importAndShow(Fi file)`
    pub fn import_and_show(&self, file: &Fi) {
        let s = &self.s;
        match Schematics::read_file(file) {
            Ok(mut sch) => {
                sch.tags.remove(&"steamid".to_string());
                let sch = Vars::schematics().add(sch);
                Self::check_tags_for(s, &sch);

                Self::setup(s);
                Self::show_info_of(s, &sch);
            }
            Err(e) => Vars::ui().show_exception("", e),
        }
    }

    /// `setup()`
    fn setup(s: &Rc<State>) {
        if !s.checked_tags.get() {
            Self::check_tags(s);
            s.checked_tags.set(true);
        }

        let dialog = dlg(s);
        dialog.cont.top();
        dialog.cont.clear();

        let s2 = s.clone();
        dialog
            .cont
            .table_cons(move |t| {
                t.left();
                t.image(Some(Icon::zoom()));
                t.add(s2.search_field.clone()).grow_x();
            })
            .fill_x()
            .pad_bottom(4.0);

        dialog.cont.row();

        let s2 = s.clone();
        dialog
            .cont
            .table_cons(move |in_| {
                in_.left();
                in_.add_str("@schematic.tags").pad_right(4.0);

                // tags (no scroll pane visible)
                let s3 = s2.clone();
                in_.pane_style_cons(Styles::no_bar_pane(), move |t| {
                    let (tw, s4) = (Rc::downgrade(t), s3.clone());
                    let rebuild: Rc<dyn Fn()> = Rc::new(move || {
                        let Some(t) = tw.upgrade() else { return };
                        t.clear_children();
                        t.left();

                        t.defaults().pad(2.0).height(TAGH);
                        let tags = s4.tags.borrow().clone();
                        for tag in tags {
                            let (s5, tg) = (s4.clone(), tag.clone());
                            let selected = s4.selected_tags.borrow().contains(&tag);
                            let b = t
                                .button_style(&tag, Styles::togglet(), Some(Rc::new(move || {
                                    {
                                        let mut sel = s5.selected_tags.borrow_mut();
                                        if let Some(i) = sel.iter().position(|x| *x == tg) {
                                            sel.remove(i);
                                        } else {
                                            sel.push(tg.clone());
                                        }
                                    }
                                    let r = s5.rebuild_pane.borrow().clone();
                                    r();
                                })))
                                .get();
                            b.set_checked(selected);
                            b.get_label().set_wrap(false);
                        }
                    });
                    *s3.rebuild_tags.borrow_mut() = rebuild.clone();
                    rebuild();
                })
                .fill_x()
                .height(TAGH)
                .scroll_y(false);

                let s3 = s2.clone();
                in_.button_icon(Some(Icon::pencilSmall()), Some(Rc::new(move || Self::show_all_tags(&s3)))).size(TAGH).pad(2.0).tooltip("@schematic.edittags");
            })
            .height(TAGH)
            .fill_x();

        dialog.cont.row();

        let s2 = s.clone();
        dialog
            .cont
            .pane_cons(move |t| {
                t.top();

                let s3 = s2.clone();
                t.update(Rc::new(move || {
                    if Core::input().key_tap_bind(&Binding::chat()) && Core::scene().get_keyboard_focus().is_some_and(|f| std::ptr::addr_eq(Rc::as_ptr(&f), Rc::as_ptr(&s3.search_field))) {
                        let first = s3.first_schematic.borrow().clone();
                        if let Some(first) = first {
                            if !Vars::state().rules.schematics_allowed {
                                Vars::ui().show_info("@schematic.disabled");
                            } else {
                                let input = Vars::control().input();
                                (input.vt.get().use_schematic)(&input, &first, true);
                                dlg(&s3).hide();
                            }
                        }
                    }
                }));

                let (tw, s3) = (Rc::downgrade(t), s2.clone());
                let rebuild: Rc<dyn Fn()> = Rc::new(move || {
                    let Some(t) = tw.upgrade() else { return };
                    let cols = ((Core::graphics().get_width() as f32 / Scl::scl(230.0)) as i32).max(1);

                    t.clear();
                    let mut i = 0;
                    let search = s3.search.borrow().clone();
                    let search_string = strip_symbols(&search.to_lowercase());

                    *s3.first_schematic.borrow_mut() = None;

                    for sch in Vars::schematics().all() {
                        // make sure *tags* fit
                        {
                            let sel = s3.selected_tags.borrow();
                            if !sel.is_empty() && !sel.iter().all(|x| sch.labels.contains(x)) {
                                continue;
                            }
                        }
                        // make sure search fits
                        if !search.is_empty() && !strip_symbols(&sch.name().to_lowercase()).contains(&search_string) {
                            continue;
                        }
                        if s3.first_schematic.borrow().is_none() {
                            *s3.first_schematic.borrow_mut() = Some(sch.clone());
                        }

                        let bw: Rc<RefCell<Option<std::rc::Weak<arc_core::scene::ui::button::Button>>>> = Rc::new(RefCell::new(None));
                        let (s4, sc2, bw2, bw3) = (s3.clone(), sch.clone(), bw.clone(), bw.clone());
                        let (s5, sc3) = (s3.clone(), sch.clone());
                        let button = t
                            .button_cons(
                                move |b| {
                                    b.top();
                                    b.margin(0.0);
                                    let (s6, sc4) = (s5.clone(), sc3.clone());
                                    let sc4c = sc4.clone();
                                    b.table_cons(move |buttons| {
                                        buttons.left();
                                        buttons.defaults().size(50.0);

                                        let style = Styles::emptyi();

                                        let (s7, sc5) = (s6.clone(), sc4.clone());
                                        buttons.button_icon_style(Icon::info(), style.clone(), Rc::new(move || Self::show_info_of(&s7, &sc5))).tooltip("@info.title");
                                        let (s7, sc5) = (s6.clone(), sc4.clone());
                                        buttons.button_icon_style(Icon::upload(), style.clone(), Rc::new(move || Self::show_export(&s7, &sc5))).tooltip("@editor.export");
                                        let (s7, sc5) = (s6.clone(), sc4.clone());
                                        buttons.button_icon_style(Icon::pencil(), style.clone(), Rc::new(move || Self::show_edit(&s7, &sc5))).tooltip("@schematic.edit");

                                        // (`s.hasSteamID()`: the workshop link; the schematics of mods have such a tag too, `platform.viewListing` does nothing)
                                        if sc4.get_steam_id().is_some() {
                                            buttons.button_icon_style(Icon::link(), style, Rc::new(|| {})).tooltip("@view.workshop");
                                            return;
                                        }
                                        let (s7, sc5) = (s6.clone(), sc4.clone());
                                        buttons
                                            .button_icon_style(Icon::trash(), style, Rc::new(move || {
                                                if let Some(m) = &sc5.mod_ {
                                                    Vars::ui().show_info(&Core::bundle().format("mod.item.remove", &[FmtArg::from(m.meta.display_name.clone().unwrap_or_default())]));
                                                    return;
                                                }
                                                let (s8, sc6) = (s7.clone(), sc5.clone());
                                                Vars::ui().show_confirm("@confirm", "@schematic.delete.confirm", Rc::new(move || {
                                                    Vars::schematics().remove(&sc6);
                                                    let r = s8.rebuild_pane.borrow().clone();
                                                    r();
                                                }));
                                            }))
                                            .tooltip("@save.delete");
                                    })
                                    .grow_x()
                                    .height(50.0);
                                    b.row();
                                    let img = SchematicImage::new(&sc4c);
                                    img.image.set_scaling(Scaling::fit);
                                    let sc5 = sc4c.clone();
                                    let name_table = Table::create_cons(move |n| {
                                        n.top();
                                        n.table_background_cons(Some(Styles::black3()), move |c| {
                                            let label = c.add_str(&sc5.name()).style_label(&Styles::outline_label()).color(&Color::white).top().grow_x().max_width(200.0 - 8.0).get();
                                            label.set_ellipsis(true);
                                            label.set_alignment(Align::center);
                                        })
                                        .grow_x()
                                        .margin(1.0)
                                        .pad(4.0)
                                        .max_width(Scl::scl(200.0 - 8.0))
                                        .pad_bottom(0.0);
                                    });
                                    b.stack(vec![img as ElementRef, name_table as ElementRef]).size(200.0);
                                },
                                Rc::new(move || {
                                    if bw2.borrow().as_ref().and_then(|w| w.upgrade()).is_some_and(|b| b.children_pressed()) {
                                        return;
                                    }
                                    if Vars::state().is_menu() {
                                        Self::show_info_of(&s4, &sc2);
                                    } else if !Vars::state().rules.schematics_allowed {
                                        Vars::ui().show_info("@schematic.disabled");
                                    } else {
                                        let input = Vars::control().input();
                                        (input.vt.get().use_schematic)(&input, &sc2, true);
                                        dlg(&s4).hide();
                                    }
                                }),
                            )
                            .pad(4.0)
                            .get();
                        *bw3.borrow_mut() = Some(Rc::downgrade(&button));

                        i += 1;
                        if i % cols == 0 {
                            t.row();
                        }
                    }

                    if s3.first_schematic.borrow().is_none() {
                        if !search_string.is_empty() || !s3.selected_tags.borrow().is_empty() {
                            t.add_str("@none.found");
                        } else {
                            t.add_str("@none").color(&Color::lightGray);
                        }
                    }
                });
                *s2.rebuild_pane.borrow_mut() = rebuild.clone();
                rebuild();
            })
            .grow()
            .scroll_x(false);
    }

    /// `showImport()`
    fn show_import(s: &Rc<State>) {
        let dialog = BaseDialog::new("@editor.import");
        let (s2, d2) = (s.clone(), dialog.clone());
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            let (s3, d3) = (s2.clone(), d2.clone());
            p.table_background_cons(Some(Tex::button()), move |t| {
                let style = Styles::flatt();
                t.defaults().size_wh(280.0, 60.0).left();
                t.row();
                let (s4, d4) = (s3.clone(), d3.clone());
                t.button_image_style("@load.clipboard", Icon::copy(), style.clone(), Rc::new(move || {
                    d4.hide();
                    let text = Core::app().get_clipboard_text().unwrap_or_default();
                    match arc_core::rt::throwable::try_catch(|| Schematics::read_base64(&text)) {
                        Ok(mut sch) => {
                            sch.tags.remove(&"steamid".to_string());
                            let sch = Vars::schematics().add(sch);
                            Self::setup(&s4);
                            Vars::ui().show_info_fade("@schematic.saved");
                            Self::check_tags_for(&s4, &sch);
                            Self::show_info_of(&s4, &sch);
                        }
                        Err(e) => Vars::ui().show_exception("", e),
                    }
                }))
                .margin_left(12.0)
                .disabled_by(|_| !Core::app().get_clipboard_text().is_some_and(|c| c.starts_with(Vars::schematicBaseStart)));
                t.row();
                let (s4, d4) = (s3.clone(), d3.clone());
                t.button_image_style("@import.file", Icon::download(), style, Rc::new(move || {
                    let (s5, d5) = (s4.clone(), d4.clone());
                    FileChooser::open(&[Vars::schematicExtension]).submit_multi(Rc::new(move |files: Vec<Fi>| {
                        d5.hide();

                        let mut last: Option<Rc<Schematic>> = None;

                        for file in files {
                            match Schematics::read_file(&file) {
                                Ok(mut sch) => {
                                    sch.tags.remove(&"steamid".to_string());
                                    let sch = Vars::schematics().add(sch);
                                    Self::check_tags_for(&s5, &sch);
                                    last = Some(sch);
                                }
                                Err(e) => Vars::ui().show_exception("", e),
                            }
                        }

                        if let Some(last) = last {
                            Self::show_info_of(&s5, &last);
                        }

                        Self::setup(&s5);
                    }));
                }))
                .margin_left(12.0);
                t.row();
                // (`if(steam)`: "@workshop.browse")
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// `showExport(Schematic s)`
    fn show_export(_s: &Rc<State>, sch: &Rc<Schematic>) {
        let dialog = BaseDialog::new("@editor.export");
        let (d2, sch2) = (dialog.clone(), sch.clone());
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            p.table_background_cons(Some(Tex::button()), move |t| {
                let style = Styles::flatt();
                t.defaults().size_wh(280.0, 60.0).left();
                // (`if(steam && !s.hasSteamID())`: "@workshop.share")
                let (d3, sc3) = (d2.clone(), sch2.clone());
                t.button_image_style("@copy.clipboard", Icon::copy(), style.clone(), Rc::new(move || {
                    d3.hide();
                    Vars::ui().show_info_fade("@copied");
                    let mut copy = sc3.copy_data();
                    Core::app().set_clipboard_text(&Vars::schematics().write_base64(&mut copy));
                }))
                .margin_left(12.0);
                t.row();
                let (d3, sc3) = (d2.clone(), sch2.clone());
                t.button_image_style("@export.file", Icon::export(), style, Rc::new(move || {
                    d3.hide();
                    let sc4 = sc3.clone();
                    FileChooser::export(&sc3.name(), Vars::schematicExtension, Rc::new(move |file: &Fi| {
                        let mut copy = sc4.copy_data();
                        Schematics::write_file(&mut copy, file).map_err(|e| e.to_string())
                    }));
                }))
                .margin_left(12.0);
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// `showEdit(Schematic s)`
    fn show_edit(s: &Rc<State>, sch: &Rc<Schematic>) {
        let dialog = BaseDialog::new("@schematic.edit");
        dialog.set_fill_parent(true);
        dialog.add_close_listener();

        dialog.cont.margin(30.0);

        // the current version of the schematic (the tags edits replace it)
        let current = Rc::new(RefCell::new(sch.clone()));

        dialog.cont.add_str("@schematic.tags").pad_right(6.0);
        {
            let (s2, cur) = (s.clone(), current.clone());
            dialog.cont.table_cons(move |tags| Self::build_tags(&s2, &cur, tags, false)).max_width(400.0).fill_x().left().row();
        }

        dialog.cont.margin(30.0).add_str("@name").pad_right(6.0);
        let name_field = dialog.cont.field(Some(&sch.name()), None).size_wh(400.0, 55.0).left().get();

        dialog.cont.row();

        dialog.cont.margin(30.0).add_str("@editor.description").pad_right(6.0);
        let desc_field = dialog.cont.area_style(Some(&sch.description()), Styles::area_field(), Rc::new(|_| {})).size_wh(400.0, 140.0).left().get();

        let accept: Rc<dyn Fn()> = {
            let (s2, cur, nf, df, dw) = (s.clone(), current.clone(), name_field.clone(), desc_field.clone(), Rc::downgrade(&dialog));
            Rc::new(move || {
                let (name, desc) = (nf.get_text(), df.get_text());
                let target = cur.borrow().clone();
                let new = Vars::schematics().modify(&target, |sc| {
                    sc.tags.put("name".to_string(), name);
                    sc.tags.put("description".to_string(), desc);
                });
                *cur.borrow_mut() = new;
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
                let r = s2.rebuild_pane.borrow().clone();
                r();
            })
        };

        dialog.buttons.defaults().size_wh(210.0, 64.0).pad(4.0);
        {
            let (acc, nf) = (accept.clone(), name_field.clone());
            dialog.buttons.button_image("@ok", Icon::ok(), Rc::new(move || acc())).disabled_by(move |_| nf.get_text().is_empty());
        }
        {
            let dw = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@cancel", Icon::cancel(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }));
        }

        {
            let (acc, nf, df) = (accept.clone(), name_field.clone(), desc_field.clone());
            dialog.key_down(move |key: KeyCode| {
                if key == KeyCode::enter && !nf.get_text().is_empty() && !Core::scene().get_keyboard_focus().is_some_and(|f| std::ptr::addr_eq(Rc::as_ptr(&f), Rc::as_ptr(&df))) {
                    acc();
                }
            });
        }
        dialog.show();
    }

    /// `checkTags()`: adds all new tags to the global list of tags
    fn check_tags(s: &Rc<State>) {
        let mut tags = s.tags.borrow_mut();
        for sch in Vars::schematics().all() {
            for tag in &sch.labels {
                if !tags.contains(tag) {
                    tags.push(tag.clone());
                }
            }
        }
    }

    /// `checkTags(Schematic s)`: adds any new tags found to the global tag list
    fn check_tags_for(s: &Rc<State>, sch: &Rc<Schematic>) {
        let mut any = false;
        for tag in &sch.labels {
            if !s.tags.borrow().contains(tag) {
                s.tags.borrow_mut().push(tag.clone());
                any = true;
            }
        }
        if any {
            let r = s.rebuild_tags.borrow().clone();
            r();
        }
    }

    /// `tagsChanged()`
    fn tags_changed(s: &Rc<State>) {
        let r = s.rebuild_tags.borrow().clone();
        r();
        if !s.selected_tags.borrow().is_empty() {
            let r = s.rebuild_pane.borrow().clone();
            r();
        }

        let items: Vec<Value> = s.tags.borrow().iter().map(|t| Value::str(t)).collect();
        Core::settings().put_json_typed("schematic-tags", Some(&reflect::STRING), &DynList::with_items(&reflect::SEQ, items));
    }

    /// `addTag(Schematic s, String tag)`
    fn add_tag(s: &Rc<State>, cur: &Rc<RefCell<Rc<Schematic>>>, tag: &str) {
        let target = cur.borrow().clone();
        let tag = tag.to_string();
        let new = Vars::schematics().modify(&target, |sc| sc.labels.push(tag));
        *cur.borrow_mut() = new;
        Self::tags_changed(s);
    }

    /// `removeTag(Schematic s, String tag)`
    fn remove_tag(s: &Rc<State>, cur: &Rc<RefCell<Rc<Schematic>>>, tag: &str) {
        let target = cur.borrow().clone();
        let tag = tag.to_string();
        let new = Vars::schematics().modify(&target, |sc| sc.labels.retain(|x| *x != tag));
        *cur.borrow_mut() = new;
        Self::tags_changed(s);
    }

    /// `showNewTag(Cons<String> result)`: a dialog for creating a new tag
    fn show_new_tag(s: &Rc<State>, result: Rc<dyn Fn(String)>) {
        let s2 = s.clone();
        Vars::ui().show_text_input("@schematic.addtag", "", "", Rc::new(move |out: String| {
            if s2.tags.borrow().contains(&out) {
                Vars::ui().show_info("@schematic.tagexists");
            } else {
                s2.tags.borrow_mut().push(out.clone());
                Self::tags_changed(&s2);
                result(out);
            }
        }));
    }

    /// `showNewIconTag(Cons<String> cons)`
    fn show_new_icon_tag(s: &Rc<State>, cons: Rc<dyn Fn(String)>) {
        let dialog = Dialog::new("");
        dialog.close_on_back();
        dialog.set_fill_parent(true);

        // TODO: use IconSelectDialog
        let (s2, dw, cons2) = (s.clone(), Rc::downgrade(&dialog), cons);
        let dialog2 = dialog.clone();
        dialog.cont.pane_cons(move |t| {
            let (tw, s3, dw, cons) = (Rc::downgrade(t), s2.clone(), dw.clone(), cons2.clone());
            dialog2.resized_invoke(
                true,
                Rc::new(move || {
                    let Some(t) = tw.upgrade() else { return };
                    t.clear_children();
                    t.margin_right(19.0).margin_left(12.0);
                    t.defaults().size(48.0);

                    let cols = (20.0f32).min(Core::graphics().get_width() as f32 / Scl::scl(52.0)) as i32;

                    let mut i = 0;
                    for icon in Vars::accessibleIcons {
                        let code = Iconc::codes().get(&icon.to_string());
                        let out = char::from_u32(code as u32).map(|c| c.to_string()).unwrap_or_default();
                        if s3.tags.borrow().contains(&out) {
                            continue;
                        }

                        let Some(drawable) = Icon::icons().get(&icon.to_string()).cloned() else { continue };
                        let (s4, dw2, cons2, out2) = (s3.clone(), dw.clone(), cons.clone(), out.clone());
                        t.button_icon_style_size(Some(drawable), Styles::flati(), Vars::iconMed, Rc::new(move || {
                            s4.tags.borrow_mut().push(out2.clone());
                            Self::tags_changed(&s4);
                            cons2(out2.clone());
                            if let Some(d) = dw2.upgrade() {
                                d.hide();
                            }
                        }));

                        i += 1;
                        if i % cols == 0 {
                            t.row();
                        }
                    }

                    for ctype in Vars::defaultContentIcons {
                        let all: Vec<&'static dyn crate::ctype::unlockable_content::UnlockableT> = Vars::content()
                            .get_by(*ctype)
                            .iter()
                            .filter_map(|c| c.as_unlockable())
                            .filter(|u| !u.is_hidden() && u.unlocked_now() && u.has_emoji())
                            .collect();

                        t.row();
                        if all.iter().any(|u| !s3.tags.borrow().contains(&u.emoji())) {
                            t.image_empty().colspan(cols).grow_x().width(f32::NEG_INFINITY).height(3.0).color(&Pal::accent);
                        }
                        t.row();

                        i = 0;
                        for u in all {
                            if s3.tags.borrow().contains(&u.emoji()) {
                                continue;
                            }
                            let Some(icon) = u.ui_icon.borrow().clone() else { continue };
                            let (s4, dw2, cons2, u2) = (s3.clone(), dw.clone(), cons.clone(), u);
                            t.button_icon_style_size(Some(Rc::new(TextureRegionDrawable::new_region(&icon))), Styles::flati(), Vars::iconMed, Rc::new(move || {
                                let out = u2.emoji();

                                s4.tags.borrow_mut().push(out.clone());
                                Self::tags_changed(&s4);
                                cons2(out);

                                if let Some(d) = dw2.upgrade() {
                                    d.hide();
                                }
                            }))
                            .tooltip(&u.localized_name.borrow().clone());

                            i += 1;
                            if i % cols == 0 {
                                t.row();
                            }
                        }
                    }
                }),
            );
        })
        .scroll_x(false);
        {
            let dw = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }))
            .size_wh(210.0, 64.0);
        }
        dialog.show();
    }

    /// `showAllTags()`
    fn show_all_tags(s: &Rc<State>) {
        let dialog = BaseDialog::new("@schematic.edittags");
        dialog.add_close_button();
        let (s2, dialog2) = (s.clone(), dialog.clone());
        dialog.cont.pane_cons(move |p| {
            let rebuild_cell: Rc<RefCell<Rc<dyn Fn()>>> = Rc::new(RefCell::new(Rc::new(|| {})));
            let (pw, s3, rc, dw) = (Rc::downgrade(p), s2.clone(), rebuild_cell.clone(), Rc::downgrade(&dialog2));
            let rebuild: Rc<dyn Fn()> = Rc::new(move || {
                let Some(p) = pw.upgrade() else { return };
                p.clear_children();
                p.margin(12.0).defaults().fill_x().left();

                let mut sum = 0.0f32;
                let mut current = Table::create();
                current.left();

                let tags = s3.tags.borrow().clone();
                for tag in tags {
                    let si = 40.0;

                    let (s4, rc2, dw2, tg) = (s3.clone(), rc.clone(), dw.clone(), tag.clone());
                    let next = Table::create_background_cons(Some(Tex::whiteui()), move |n| {
                        n.set_color(&Pal::gray);
                        n.margin(5.0);

                        let (s5, rc3, tg2) = (s4.clone(), rc2.clone(), tg.clone());
                        n.table_cons(move |mv| {
                            // move up
                            let (s6, rc4, tg3) = (s5.clone(), rc3.clone(), tg2.clone());
                            mv.button_icon_style(Icon::upOpen(), Styles::emptyi(), Rc::new(move || {
                                let idx = s6.tags.borrow().iter().position(|x| *x == tg3);
                                if let Some(idx) = idx.filter(|i| *i > 0) {
                                    s6.tags.borrow_mut().swap(idx, idx - 1);
                                    Self::tags_changed(&s6);
                                    let r = rc4.borrow().clone();
                                    r();
                                }
                            }))
                            .size(si)
                            .tooltip("@editor.moveup")
                            .row();
                            // move down
                            let (s6, rc4, tg3) = (s5.clone(), rc3.clone(), tg2.clone());
                            mv.button_icon_style(Icon::downOpen(), Styles::emptyi(), Rc::new(move || {
                                let idx = s6.tags.borrow().iter().position(|x| *x == tg3);
                                let len = s6.tags.borrow().len();
                                if let Some(idx) = idx.filter(|i| *i + 1 < len) {
                                    s6.tags.borrow_mut().swap(idx, idx + 1);
                                    Self::tags_changed(&s6);
                                    let r = rc4.borrow().clone();
                                    r();
                                }
                            }))
                            .size(si)
                            .tooltip("@editor.movedown");
                        })
                        .fill_y();

                        let (s5, dw3, tg2) = (s4.clone(), dw2.clone(), tg.clone());
                        n.table_cons(move |t| {
                            t.add_str(&tg2).left().row();
                            let count = Vars::schematics().all().iter().filter(|x| x.labels.contains(&tg2)).count();
                            let l = t.add_str(&Core::bundle().format("schematic.tagged", &[FmtArg::Long(count as i64)])).left().get();
                            let lw = Rc::downgrade(&l);
                            l.update(Rc::new(move || {
                                if let Some(b) = lw.upgrade() {
                                    b.set_color(&if b.has_mouse() { Pal::accent } else { Color::lightGray });
                                }
                            }));
                            let (s6, dw4, tg3) = (s5.clone(), dw3.clone(), tg2.clone());
                            l.clicked(Rc::new(move || {
                                if let Some(d) = dw4.upgrade() {
                                    d.hide();
                                }
                                *s6.selected_tags.borrow_mut() = vec![tg3.clone()];
                                let r = s6.rebuild_tags.borrow().clone();
                                r();
                                let r = s6.rebuild_pane.borrow().clone();
                                r();
                            }));
                        })
                        .grow_x()
                        .fill_y();

                        let (s5, rc3, tg2) = (s4.clone(), rc2.clone(), tg.clone());
                        n.table_cons(move |b| {
                            b.margin(2.0);

                            // rename tag
                            let (s6, rc4, tg3) = (s5.clone(), rc3.clone(), tg2.clone());
                            b.button_icon_style(Icon::pencil(), Styles::emptyi(), Rc::new(move || {
                                let (s7, rc5, tg4) = (s6.clone(), rc4.clone(), tg3.clone());
                                Vars::ui().show_text_input("@schematic.renametag", "@name", &tg3, Rc::new(move |result: String| {
                                    // same tag, nothing was renamed
                                    if result == tg4 {
                                        return;
                                    }

                                    if s7.tags.borrow().contains(&result) {
                                        Vars::ui().show_info("@schematic.tagexists");
                                    } else {
                                        for sch in Vars::schematics().all() {
                                            if !sch.labels.is_empty() {
                                                let (from, to) = (tg4.clone(), result.clone());
                                                Vars::schematics().modify(&sch, move |sc| {
                                                    for l in sc.labels.iter_mut() {
                                                        if *l == from {
                                                            *l = to.clone();
                                                        }
                                                    }
                                                });
                                            }
                                        }
                                        for l in s7.selected_tags.borrow_mut().iter_mut() {
                                            if *l == tg4 {
                                                *l = result.clone();
                                            }
                                        }
                                        for l in s7.tags.borrow_mut().iter_mut() {
                                            if *l == tg4 {
                                                *l = result.clone();
                                            }
                                        }
                                        Self::tags_changed(&s7);
                                        let r = rc5.borrow().clone();
                                        r();
                                    }
                                }));
                            }))
                            .size(si)
                            .tooltip("@schematic.renametag")
                            .row();
                            // delete tag
                            let (s6, rc4, tg3) = (s5.clone(), rc3.clone(), tg2.clone());
                            b.button_icon_style(Icon::trash(), Styles::emptyi(), Rc::new(move || {
                                let (s7, rc5, tg4) = (s6.clone(), rc4.clone(), tg3.clone());
                                Vars::ui().show_confirm_text("@schematic.tagdelconfirm", Rc::new(move || {
                                    for sch in Vars::schematics().all() {
                                        if !sch.labels.is_empty() {
                                            let t = tg4.clone();
                                            Vars::schematics().modify(&sch, move |sc| sc.labels.retain(|x| *x != t));
                                        }
                                    }
                                    s7.selected_tags.borrow_mut().retain(|x| *x != tg4);
                                    s7.tags.borrow_mut().retain(|x| *x != tg4);
                                    Self::tags_changed(&s7);
                                    let r = s7.rebuild_pane.borrow().clone();
                                    r();
                                    let r = rc5.borrow().clone();
                                    r();
                                }));
                            }))
                            .size(si)
                            .tooltip("@save.delete");
                        })
                        .fill_y();
                    });

                    next.pack();
                    let w = next.get_width() + Scl::scl(9.0);

                    if w * 2.0 + sum >= Core::graphics().get_width() as f32 * 0.9 {
                        p.add(current.clone()).row();
                        current = Table::create();
                        current.left();
                        sum = 0.0;
                    }

                    current.add(next).min_width(210.0).pad(4.0);

                    sum += w;
                }

                if sum > 0.0 {
                    p.add(current).row();
                }

                let (s4, rc2) = (s3.clone(), rc.clone());
                p.table_cons(move |t| {
                    t.left().defaults().fill_x().height(TAGH).pad(2.0);

                    let (s5, rc3) = (s4.clone(), rc2.clone());
                    t.button_image("@schematic.texttag", Icon::add(), Rc::new(move || {
                        let rc4 = rc3.clone();
                        Self::show_new_tag(&s5, Rc::new(move |_| {
                            let r = rc4.borrow().clone();
                            r();
                        }));
                    }))
                    .wrap_label(false)
                    .get()
                    .get_label_cell()
                    .map(|c| c.pad_left(5.0));
                    let (s5, rc3) = (s4.clone(), rc2.clone());
                    t.button_image("@schematic.icontag", Icon::add(), Rc::new(move || {
                        let rc4 = rc3.clone();
                        Self::show_new_icon_tag(&s5, Rc::new(move |_| {
                            let r = rc4.borrow().clone();
                            r();
                        }));
                    }))
                    .wrap_label(false)
                    .get()
                    .get_label_cell()
                    .map(|c| c.pad_left(5.0));
                });
            });
            *rebuild_cell.borrow_mut() = rebuild.clone();
            // (`resized` of the schematics dialog itself, as in Java)
            dlg(&s2).resized_invoke(true, rebuild);
        })
        .scroll_x(false);
        dialog.show();
    }

    /// `buildTags(Schematic schem, Table t, boolean name)`
    fn build_tags(s: &Rc<State>, cur: &Rc<RefCell<Rc<Schematic>>>, t: &Rc<Table>, name: bool) {
        t.clear_children();

        // sort by order in the main target array. the complexity of this is probably awful
        {
            let target = cur.borrow().clone();
            let order = s.tags.borrow().clone();
            let mut labels = labels_of(&target);
            labels.sort_by_key(|l| order.iter().position(|x| x == l).map(|i| i as i32).unwrap_or(-1));
            if labels != target.labels {
                let new = Vars::schematics().modify(&target, move |sc| sc.labels = labels);
                *cur.borrow_mut() = new;
            }
        }

        if name {
            t.add_str("@schematic.tags").pad_right(4.0);
        }
        let (s2, cur2, t2) = (s.clone(), cur.clone(), t.clone());
        t.pane_cons(move |sp| {
            sp.left();
            sp.defaults().pad(3.0).height(TAGH);
            let labels = cur2.borrow().labels.clone();
            for tag in labels {
                let (s3, cur3, t3, tg) = (s2.clone(), cur2.clone(), t2.clone(), tag.clone());
                sp.table_background_cons(Some(Tex::button()), move |i| {
                    i.add_str(&tg).pad_right(4.0).height(TAGH).label_align(Align::center);
                    let (s4, cur4, t4, tg2) = (s3.clone(), cur3.clone(), t3.clone(), tg.clone());
                    i.button_icon_style(Icon::cancelSmall(), Styles::emptyi(), Rc::new(move || {
                        Self::remove_tag(&s4, &cur4, &tg2);
                        Self::build_tags(&s4, &cur4, &t4, name);
                    }))
                    .size(TAGH)
                    .pad_right(-9.0)
                    .pad_left(-9.0);
                });
            }
        })
        .fill_x()
        .left()
        .height(TAGH)
        .scroll_y(false);

        let (s2, cur2, t2) = (s.clone(), cur.clone(), t.clone());
        t.button_icon(Some(Icon::addSmall()), Some(Rc::new(move || {
            let dialog = BaseDialog::new("@schematic.addtag");
            dialog.add_close_button();
            let (s3, cur3, t3, dialog2) = (s2.clone(), cur2.clone(), t2.clone(), dialog.clone());
            dialog.cont.pane_cons(move |p| {
                let (pw, s4, cur4, t4, dw) = (Rc::downgrade(p), s3.clone(), cur3.clone(), t3.clone(), Rc::downgrade(&dialog2));
                dlg(&s3).resized_invoke(
                    true,
                    Rc::new(move || {
                        let Some(p) = pw.upgrade() else { return };
                        p.clear_children();
                        p.defaults().fill_x().left();

                        let mut sum = 0.0f32;
                        let mut current = Table::create();
                        current.left();
                        let tags = s4.tags.borrow().clone();
                        for tag in tags {
                            if cur4.borrow().labels.contains(&tag) {
                                continue;
                            }

                            let (s5, cur5, t5, dw2, tg) = (s4.clone(), cur4.clone(), t4.clone(), dw.clone(), tag.clone());
                            let next = arc_core::scene::utils::elem::Elem::new_button(&tag, Some(Rc::new(move || {
                                Self::add_tag(&s5, &cur5, &tg);
                                Self::build_tags(&s5, &cur5, &t5, name);
                                if let Some(d) = dw2.upgrade() {
                                    d.hide();
                                }
                            })));
                            next.get_label().set_wrap(false);

                            next.pack();
                            let w = next.get_pref_width() + Scl::scl(6.0);

                            if w + sum >= Core::graphics().get_width() as f32 * (if Core::graphics().is_portrait() { 1.0 } else { 0.8 }) {
                                p.add(current.clone()).row();
                                current = Table::create();
                                current.left();
                                current.add(next).height(TAGH).pad(2.0);
                                sum = 0.0;
                            } else {
                                current.add(next).height(TAGH).pad(2.0);
                            }

                            sum += w;
                        }

                        if sum > 0.0 {
                            p.add(current).row();
                        }

                        let (s5, cur5, t5, dw2) = (s4.clone(), cur4.clone(), t4.clone(), dw.clone());
                        let handle_tag: Rc<dyn Fn(String)> = Rc::new(move |res: String| {
                            if let Some(d) = dw2.upgrade() {
                                d.hide();
                            }
                            Self::add_tag(&s5, &cur5, &res);
                            Self::build_tags(&s5, &cur5, &t5, name);
                        });

                        p.row();

                        let (s5, h1, h2) = (s4.clone(), handle_tag.clone(), handle_tag);
                        p.table_cons(move |v| {
                            v.left().defaults().fill_x().height(TAGH).pad(2.0);
                            let (s6, h) = (s5.clone(), h1.clone());
                            v.button_image("@schematic.texttag", Icon::add(), Rc::new(move || Self::show_new_tag(&s6, h.clone()))).wrap_label(false).get().get_label_cell().map(|c| c.pad_left(4.0));
                            let (s6, h) = (s5.clone(), h2.clone());
                            v.button_image("@schematic.icontag", Icon::add(), Rc::new(move || Self::show_new_icon_tag(&s6, h.clone()))).wrap_label(false).get().get_label_cell().map(|c| c.pad_left(4.0));
                        });
                    }),
                );
            });
            dialog.show();
        })))
        .size(TAGH)
        .tooltip("@schematic.addtag");
    }

    /// `SchematicInfoDialog.show(Schematic schem)`
    fn show_info_of(s: &Rc<State>, schem: &Rc<Schematic>) {
        let dialog = s.info.dialog.clone();
        dialog.cont.clear();
        dialog.title.set_text(&format!("[[{}] {}", Core::bundle().get("schematic"), schem.name()));

        let cur = Rc::new(RefCell::new(schem.clone()));

        let inner = Table::create();

        inner.add_str(&Core::bundle().format("schematic.info", &[FmtArg::Long(schem.width as i64), FmtArg::Long(schem.height as i64), FmtArg::Long(schem.tiles.len() as i64)])).color(&Color::lightGray).row();
        {
            let (s2, cur2) = (s.clone(), cur.clone());
            inner.table_cons(move |tags| Self::build_tags(&s2, &cur2, tags, true)).fill_x().pad(6.0).row();
        }
        inner.add(SchematicImage::new(schem)).max_size(800.0).row();

        let arr = schem.requirements();
        inner
            .table_cons(move |r| {
                let mut i = 0;
                for st in arr.iter() {
                    if let Some(icon) = st.item.ui_icon.borrow().clone() {
                        r.image_region(&icon).left().size(Vars::iconMed);
                    }
                    let st = st.clone();
                    r.label(Rc::new(move || {
                        let player = Vars::player();
                        let core = player.core();
                        let state = Vars::state();
                        let items = core.as_ref().and_then(|c| c.items().clone());
                        if core.is_none() || state.is_menu() || state.rules.infinite_resources || items.as_ref().is_some_and(|it| it.has_amount(st.item, st.amount)) {
                            return format!("[lightgray]{}", st.amount);
                        }
                        let have = items.as_ref().map_or(0, |it| it.get(st.item));
                        format!("{}{}[lightgray]/{}", if items.as_ref().is_some_and(|it| it.has_amount(st.item, st.amount)) { "[lightgray]" } else { "[scarlet]" }, have.min(st.amount), st.amount)
                    }))
                    .pad_left(2.0)
                    .left()
                    .pad_right(4.0);

                    i += 1;
                    if i % 4 == 0 {
                        r.row();
                    }
                }
            })
            .pad(6.0)
            .row();
        let (cons, prod) = (schem.power_consumption() * 60.0, schem.power_production() * 60.0);
        if !Mathf::zero(cons) || !Mathf::zero(prod) {
            inner
                .table_cons(move |t| {
                    if !Mathf::zero(prod) {
                        t.image(Some(Icon::powerSmall())).color(&Pal::powerLight).pad_right(3.0);
                        t.add_str(&format!("+{}", Strings::auto_fixed(prod, 2))).color(&Pal::powerLight).left();

                        if !Mathf::zero(cons) {
                            t.add_empty().width(15.0);
                        }
                    }

                    if !Mathf::zero(cons) {
                        t.image(Some(Icon::powerSmall())).color(&Pal::remove).pad_right(3.0);
                        t.add_str(&format!("-{}", Strings::auto_fixed(cons, 2))).color(&Pal::remove).left();
                    }
                })
                .row();
        }

        if !schem.description().is_empty() {
            inner.add_str(&format!("[lightgray]{}", schem.description())).wrap().pad_top(20.0).grow_x().max_width(500.0).pad_left(8.0).pad_right(8.0).row();
        }

        let inner2 = inner.clone();
        dialog.cont.pane_cons(move |p| {
            p.add(inner2).grow_x();
        })
        .grow()
        .scroll_x(false)
        .scroll_y(true);

        dialog.buttons.clear_children();
        dialog.buttons.defaults().size_wh(if Core::graphics().is_portrait() { 150.0 } else { 210.0 }, 64.0);
        {
            let dw = Rc::downgrade(&dialog);
            dialog.buttons.button_image("@back", Icon::left(), Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    d.hide();
                }
            }));
        }
        {
            let (s2, cur2) = (s.clone(), cur.clone());
            dialog.buttons.button_image("@editor.export", Icon::upload(), Rc::new(move || Self::show_export(&s2, &cur2.borrow())));
        }
        {
            let (s2, cur2) = (s.clone(), cur.clone());
            dialog.buttons.button_image("@edit", Icon::edit(), Rc::new(move || Self::show_edit(&s2, &cur2.borrow())));
        }

        dialog.show();
    }
}

impl Default for SchematicsDialog {
    fn default() -> Self {
        Self::new()
    }
}
