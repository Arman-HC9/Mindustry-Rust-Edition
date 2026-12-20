// port of: Mindustry-160.8/core/src/mindustry/logic/LogicDialog.java

// PORT-INCOMPLETE: `ui.editor.isShown()` (editor).

//! The logic editor dialog.
//!
//! Port notes: composition (`LogicDialog extends BaseDialog`): the struct holds the `Rc<BaseDialog>` and a shared state. The
//! executor is passed as its variable list and its building (the Java dialog keeps the `LExecutor`).

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use arc_core::core::Core;
use arc_core::graphics::color::Color;
use arc_core::input::key_code::KeyCode;
use arc_core::scene::actions::actions::Actions;
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::button::Button;
use arc_core::scene::ui::image::Image;
use arc_core::scene::ui::label::Label;
use arc_core::scene::ui::layout::table::Table;
use arc_core::scene::ui::text_button::TextButtonStyle;
use arc_core::util::align::Align;
use arc_core::util::log::Log;
use arc_core::util::time::Time;

use crate::core::game_state::State;
use crate::gen_::{Buildingc, Icon, Tex};
use crate::graphics::pal::Pal;
use crate::logic::global_vars_dialog::GlobalVarsDialog;
use crate::logic::l_canvas::LCanvas;
use crate::logic::l_executor::{LExecutor, PrintI};
use crate::logic::l_statement::LStatement;
use crate::logic::l_statements::InvalidStatement;
use crate::logic::l_var::{LObj, LVar, LVarRef};
use crate::logic::logic_io::LogicIO;
use crate::ui::dialogs::base_dialog::BaseDialog;
use crate::ui::fonts::Fonts;
use crate::ui::styles::Styles;
use crate::vars::Vars;
use crate::world::blocks::logic::logic_block::{LogicBlock, LogicBuild};

/// the executor data the dialog keeps (`LExecutor executor`)
#[derive(Clone)]
struct ExecInfo {
    vars: Vec<LVarRef>,
    build: Option<Weak<dyn Buildingc>>,
}

struct S {
    canvas: Rc<LCanvas>,
    consumer: RefCell<Rc<dyn Fn(String)>>,
    privileged: Cell<bool>,
    executor: RefCell<Option<ExecInfo>>,
    globals_dialog: GlobalVarsDialog,
    was_rows: Cell<bool>,
    was_portrait: Cell<bool>,
    force_restart: Cell<bool>,
}

/// `LogicDialog`
pub struct LogicDialog {
    pub dialog: Rc<BaseDialog>,
    s: Rc<S>,
}

impl LogicDialog {
    /// `new LogicDialog()`
    pub fn new() -> LogicDialog {
        let dialog = BaseDialog::new("logic");

        dialog.dialog.self_ref().clear_children();

        let canvas = LCanvas::new();
        dialog.should_pause.set(true);
        let s = Rc::new(S {
            canvas: canvas.clone(),
            consumer: RefCell::new(Rc::new(|_| {})),
            privileged: Cell::new(false),
            executor: RefCell::new(None),
            globals_dialog: GlobalVarsDialog::new(),
            was_rows: Cell::new(false),
            was_portrait: Cell::new(false),
            force_restart: Cell::new(false),
        });

        dialog.add_close_listener();

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            dialog.shown(Rc::new(move || {
                if let Some(d) = dw.upgrade() {
                    Self::setup(&s2, &d);
                }
            }));
        }
        {
            let s2 = s.clone();
            dialog.shown(Rc::new(move || {
                s2.was_rows.set(LCanvas::is_compact());
                s2.was_portrait.set(Core::graphics().is_portrait());
            }));
        }
        {
            let s2 = s.clone();
            dialog.hidden(Rc::new(move || {
                let r = s2.canvas.save();
                let c = s2.consumer.borrow().clone();
                c(r);
            }));
        }
        {
            let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
            BaseDialog::on_resize(
                &dialog.dialog.self_ref(),
                Rc::new(move || {
                    let Some(d) = dw.upgrade() else { return };
                    if s2.was_rows.get() != LCanvas::is_compact() || s2.was_portrait.get() != Core::graphics().is_portrait() {
                        Self::setup(&s2, &d);
                        LCanvas::rebuild(&s2.canvas);
                        s2.was_portrait.set(Core::graphics().is_portrait());
                        s2.was_rows.set(LCanvas::is_compact());
                    }
                }),
            );
        }

        // show add instruction on shift+enter
        {
            let s2 = s.clone();
            dialog.key_down_key(
                KeyCode::enter,
                Rc::new(move || {
                    if Core::input().shift() {
                        Self::show_add_dialog(&s2, -1);
                    }
                }),
            );
        }

        dialog.table.add(canvas.clone()).grow().name("canvas");

        dialog.table.row();

        dialog.table.add(dialog.buttons.clone()).grow_x().name("canvas");

        // the canvas' `+` buttons open the add dialog through this hook (`ui.logic.showAddDialog`)
        {
            let s2 = s.clone();
            LCanvas::set_add_dialog(Rc::new(move |pos| Self::show_add_dialog(&s2, pos)));
        }

        LogicDialog { dialog, s }
    }

    pub fn canvas(&self) -> Rc<LCanvas> {
        self.s.canvas.clone()
    }

    /// `privileged`
    pub fn privileged(&self) -> bool {
        self.s.privileged.get()
    }

    /// `isShown()`
    pub fn is_shown(&self) -> bool {
        self.dialog.is_shown()
    }

    /// `typeColor(LVar s, Color color)`
    pub fn type_color(s: &LVar) -> Color {
        if !s.isobj {
            return Pal::place;
        }
        match &s.objval {
            None => Color::darkGray,
            Some(LObj::Str(_)) => Pal::ammo,
            Some(LObj::Content(_)) => Pal::logicOperations,
            Some(LObj::Building(_)) => Pal::logicBlocks,
            Some(LObj::Entity(_)) => Pal::logicUnits,
            Some(LObj::Team(_)) => Pal::logicUnits,
            Some(LObj::Other(_)) => Pal::logicIo,
        }
    }

    /// `typeName(LVar s)`
    pub fn type_name(s: &LVar) -> &'static str {
        if !s.isobj {
            return "number";
        }
        match &s.objval {
            None => "null",
            Some(LObj::Str(_)) => "string",
            Some(LObj::Content(_)) => "content",
            Some(LObj::Building(_)) => "building",
            Some(LObj::Team(_)) => "team",
            Some(LObj::Entity(_)) => "unit",
            Some(LObj::Other(_)) => "enum",
        }
    }

    /// `shouldShowVariables()`
    fn should_show_variables(s: &S) -> bool {
        s.executor.borrow().as_ref().is_some_and(|e| !e.vars.is_empty()) && !Vars::state().is_menu()
    }

    /// `setup()`
    fn setup(s: &Rc<S>, dialog: &Rc<BaseDialog>) {
        let buttons = dialog.buttons.clone();
        buttons.clear_children();
        buttons.defaults().size_wh(160.0, 64.0);
        {
            let dw = Rc::downgrade(dialog);
            buttons
                .button_image("@back", Icon::left(), Rc::new(move || {
                    if let Some(d) = dw.upgrade() {
                        d.hide();
                    }
                }))
                .name("back");
        }

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(dialog));
            buttons
                .button_image("@edit", Icon::edit(), Rc::new(move || {
                    let (s3, dw2) = (s2.clone(), dw.clone());
                    Self::show_edit_menu(&s3, &dw2);
                }))
                .name("edit");
        }

        if Core::graphics().is_portrait() {
            buttons.row();
        }

        {
            let (s2, dw) = (s.clone(), Rc::downgrade(dialog));
            let (s3, dw3) = (s.clone(), Rc::downgrade(dialog));
            let b = buttons
                .button_image("@variables", Icon::menu(), Rc::new(move || {
                    // in the editor, it should display the global variables only (the button text is different)
                    if !Self::should_show_variables(&s2) {
                        s2.globals_dialog.show();
                        return;
                    }
                    Self::show_variables(&s2, &dw);
                }))
                .name("variables")
                .get();
            let bw = Rc::downgrade(&b);
            b.update(Rc::new(move || {
                let Some(b) = bw.upgrade() else { return };
                if Self::should_show_variables(&s3) {
                    b.set_text("@variables");
                } else {
                    b.set_text("@logic.globals");
                }
                let _ = &dw3;
            }));
        }

        {
            let s2 = s.clone();
            let s3 = s.clone();
            buttons
                .button_image("@add", Icon::add(), Rc::new(move || Self::show_add_dialog(&s2, -1)))
                .disabled_by(move |_| s3.canvas.statements().get_children().len() as i32 >= LExecutor::max_instructions());
        }

        let cw = Rc::downgrade(&s.canvas);
        arc_core::rt::main_post::post(move || {
            if let Some(c) = cw.upgrade() {
                LCanvas::rebuild(&c);
            }
        });
    }

    /// the `@edit` popup
    fn show_edit_menu(s: &Rc<S>, dw: &Weak<BaseDialog>) {
        let dialog = BaseDialog::new("@editor.export");
        let (s2, dw2, dlg) = (s.clone(), dw.clone(), Rc::downgrade(&dialog));
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0);
            let (s3, dw3, dlg3) = (s2.clone(), dw2.clone(), dlg.clone());
            p.table_background_cons(Some(Tex::button()), move |t| {
                let style = Styles::flatt();
                t.defaults().size_wh(280.0, 60.0).left();

                let hide_dlg = {
                    let dlg = dlg3.clone();
                    move || {
                        if let Some(d) = dlg.upgrade() {
                            d.hide();
                        }
                    }
                };

                let has_build = s3.executor.borrow().as_ref().and_then(|e| e.build.as_ref().and_then(|b| b.upgrade())).is_some();
                if s3.privileged.get() && has_build {
                    let (s4, hide) = (s3.clone(), hide_dlg.clone());
                    t.button_image_style("@editor.worldprocessors.editname", Icon::edit(), style.clone(), Rc::new(move || {
                        let build = s4.executor.borrow().as_ref().and_then(|e| e.build.as_ref().and_then(|b| b.upgrade()));
                        let cur = build.as_ref().and_then(|b| b.find_class::<LogicBuild>()).and_then(|l| l.tag.borrow().clone()).unwrap_or_default();
                        let s5 = s4.clone();
                        Vars::ui().show_text_input_full(
                            "",
                            "@editor.name",
                            LogicBlock::maxNameLength,
                            &cur,
                            false,
                            false,
                            Rc::new(move |tag| {
                                let build = s5.executor.borrow().as_ref().and_then(|e| e.build.as_ref().and_then(|b| b.upgrade()));
                                if let (true, Some(build)) = (s5.privileged.get(), build) {
                                    build.configure(Some(crate::io::type_io::JObj::Str(tag.clone())));
                                    // just in case of privilege shenanigans...
                                    if let Some(l) = build.find_class::<LogicBuild>() {
                                        *l.tag.borrow_mut() = Some(tag);
                                    }
                                }
                            }),
                            Rc::new(|| {}),
                        );
                        hide();
                    }))
                    .margin_left(12.0)
                    .row();
                }

                {
                    let (s4, hide) = (s3.clone(), hide_dlg.clone());
                    t.button_image_style("@clear", Icon::cancel(), style.clone(), Rc::new(move || {
                        let s5 = s4.clone();
                        Vars::ui().show_confirm("@logic.clear.confirm", "", Rc::new(move || s5.canvas.clear_statements()));
                        hide();
                    }))
                    .margin_left(12.0)
                    .row();
                }

                {
                    let (s4, hide) = (s3.clone(), hide_dlg.clone());
                    t.button_image_style("@copy.clipboard", Icon::copy(), style.clone(), Rc::new(move || {
                        hide();
                        Core::app().set_clipboard_text(&s4.canvas.save());
                    }))
                    .margin_left(12.0)
                    .row();
                }

                {
                    let (s4, hide) = (s3.clone(), hide_dlg.clone());
                    t.button_image_style("@load.clipboard", Icon::download(), style.clone(), Rc::new(move || {
                        hide();
                        let text = Core::app().get_clipboard_text();
                        if let Some(text) = text {
                            let c = s4.canvas.clone();
                            if let Err(e) = arc_core::rt::throwable::try_catch(move || c.load(&text)) {
                                Vars::ui().show_exception("", &format!("{e:?}"), "");
                            }
                        }
                    }))
                    .margin_left(12.0)
                    .disabled_by(|_| Core::app().get_clipboard_text().is_none())
                    .row();
                }

                {
                    let (s4, hide, dw4) = (s3.clone(), hide_dlg.clone(), dw3.clone());
                    t.button_image_style("@logic.restart", Icon::refresh(), style.clone(), Rc::new(move || {
                        s4.force_restart.set(true);
                        hide();
                        if let Some(d) = dw4.upgrade() {
                            d.hide();
                        }
                    }))
                    .margin_left(12.0);
                }
            });
        });

        dialog.add_close_button();
        dialog.show();
    }

    /// the variables popup
    fn show_variables(s: &Rc<S>, dw: &Weak<BaseDialog>) {
        let dialog = BaseDialog::new("@variables");
        let was_paused = dw.upgrade().is_some_and(|d| d.was_paused.get());
        {
            dialog.hidden(Rc::new(move || {
                if !was_paused && !Vars::net().active() && !Vars::state().is_menu() {
                    Vars::state().set(State::paused);
                }
            }));
            dialog.shown(Rc::new(move || {
                if !was_paused && !Vars::net().active() && !Vars::state().is_menu() {
                    Vars::state().set(State::playing);
                }
            }));
        }

        let vars: Vec<LVarRef> = s.executor.borrow().as_ref().map(|e| e.vars.clone()).unwrap_or_default();
        dialog.cont.pane_cons(move |p| {
            p.margin(10.0).margin_right(16.0);
            let vars = vars.clone();
            p.table_background_cons(Some(Tex::button()), move |t| {
                t.defaults().fill_x().height(45.0);
                for sv in &vars {
                    if sv.borrow().constant {
                        continue;
                    }

                    let var_color = Pal::gray;
                    let (stub, mul, pad) = (8.0, 0.5, 4.0);
                    let name = sv.borrow().name.clone();

                    let mut dark = var_color;
                    dark.mul_f(mul);
                    t.add(Image::new_drawable_color(Some(Tex::whiteui()), &dark)).width(stub);
                    let label = Label::new_style(Some(&format!(" {name} ")), Some(&Styles::outline_label()));
                    label.set_color(&Pal::accent);
                    t.stack(vec![Image::new_drawable_color(Some(Tex::whiteui()), &var_color) as _, label as _]).pad_right(pad);

                    t.add(Image::new_drawable_color(Some(Tex::whiteui()), &dark)).width(stub);
                    let sv2 = sv.clone();
                    t.table_background_cons(Some(Tex::pane()), move |out| {
                        let period = 15.0;
                        let counter = Rc::new(Cell::new(-1.0f32));
                        let label = out.add_str("").style_label(&Styles::outline_label()).pad_left(4.0).pad_right(4.0).width(140.0).wrap().get();
                        let (lw, sv3, counter2) = (Rc::downgrade(&label), sv2.clone(), counter.clone());
                        let tick: Rc<dyn Fn()> = Rc::new(move || {
                            let Some(label) = lw.upgrade() else { return };
                            let c = counter2.get();
                            let fire = if c < 0.0 {
                                true
                            } else {
                                counter2.set(c + Time::get().delta);
                                c + Time::get().delta >= period
                            };
                            if fire {
                                let v = sv3.borrow();
                                let text = if v.isobj {
                                    PrintI::to_string(v.objval.as_ref())
                                } else if (v.numval - v.numval.round()).abs() < 0.00001 {
                                    format!("{}", v.numval.round() as i64)
                                } else {
                                    arc_core::rt::java::double_to_string(v.numval)
                                };
                                if !label.text_equals(&text) {
                                    label.set_text(&text);
                                    if counter2.get() >= 0.0 {
                                        label.actions(vec![Actions::color(&Pal::accent) as _, Actions::color_duration(&Color::white, 0.2) as _]);
                                    }
                                }
                                counter2.set(0.0);
                            }
                        });
                        label.update(tick);
                        label.act(1.0);
                    })
                    .pad_right(pad);

                    let sv4 = sv.clone();
                    let mut c = LogicDialog::type_color(&sv.borrow());
                    c.mul_f(mul);
                    let img = Image::new_drawable_color(Some(Tex::whiteui()), &c);
                    {
                        let (iw, sv5) = (Rc::downgrade(&img), sv4.clone());
                        img.update(Rc::new(move || {
                            if let Some(i) = iw.upgrade() {
                                let mut c = LogicDialog::type_color(&sv5.borrow());
                                c.mul_f(mul);
                                i.set_color(&c);
                            }
                        }));
                    }
                    t.add(img).width(stub);

                    let img2 = Image::new_drawable_color(Some(Tex::whiteui()), &LogicDialog::type_color(&sv.borrow()));
                    {
                        let (iw, sv5) = (Rc::downgrade(&img2), sv4.clone());
                        img2.update(Rc::new(move || {
                            if let Some(i) = iw.upgrade() {
                                i.set_color(&LogicDialog::type_color(&sv5.borrow()));
                            }
                        }));
                    }
                    let sv6 = sv4.clone();
                    let tl = Label::new_prov(Rc::new(move || format!(" {} ", LogicDialog::type_name(&sv6.borrow()))));
                    tl.set_style(Styles::outline_label());
                    t.stack(vec![img2 as _, tl as _]).min_width(120.0);

                    t.row();

                    t.add_empty().grow_x().colspan(6).height(4.0).row();
                }
            });
        });

        dialog.add_close_button();
        {
            let s2 = s.clone();
            dialog.buttons.button_image("@logic.globals", Icon::list(), Rc::new(move || s2.globals_dialog.show())).size_wh(210.0, 64.0);
        }

        dialog.show();
    }

    /// `showAddDialog(int position)`
    fn show_add_dialog(s: &Rc<S>, position: i32) {
        let dialog = BaseDialog::new("@add");
        let (s2, dw) = (s.clone(), Rc::downgrade(&dialog));
        dialog
            .cont
            .table_cons(move |table| {
                let search_text = Rc::new(RefCell::new(String::new()));
                let matched: Rc<RefCell<Option<fn() -> Box<dyn LStatement>>>> = Rc::new(RefCell::new(None));
                let rebuild: Rc<RefCell<Rc<dyn Fn()>>> = Rc::new(RefCell::new(Rc::new(|| {})));

                table.set_background(Some(Tex::button()));

                {
                    let (st, rb, matched2, s3, dw2) = (search_text.clone(), rebuild.clone(), matched.clone(), s2.clone(), dw.clone());
                    table
                        .table_cons(move |sub| {
                            sub.image(Some(Icon::zoom())).pad_right(8.0);
                            let (st2, rb2) = (st.clone(), rb.clone());
                            let search = sub
                                .field(
                                    None,
                                    Some(Rc::new(move |text: String| {
                                        *st2.borrow_mut() = text;
                                        let r = rb2.borrow().clone();
                                        r();
                                    })),
                                )
                                .grow_x()
                                .get();
                            search.set_message_text(Some("@players.search"));

                            // auto add first match on enter key
                            if !Vars::mobile() {
                                // don't focus on mobile (it may cause issues with a popup keyboard)
                                let sw = Rc::downgrade(&search);
                                arc_core::rt::main_post::post(move || {
                                    if let Some(s) = sw.upgrade() {
                                        s.request_keyboard();
                                    }
                                });

                                let (st3, matched3, s4, dw3) = (st.clone(), matched2.clone(), s3.clone(), dw2.clone());
                                search.key_down_key(
                                    KeyCode::enter,
                                    Rc::new(move || {
                                        let m = *matched3.borrow();
                                        if !st3.borrow().is_empty() {
                                            if let Some(prov) = m {
                                                let at = if position == -1 { s4.canvas.statements().get_children().len() as i32 } else { position };
                                                LCanvas::add_at(&s4.canvas, at, prov());
                                                if let Some(d) = dw3.upgrade() {
                                                    d.hide();
                                                }
                                            }
                                        }
                                    }),
                                );
                            }
                        })
                        .grow_x()
                        .pad_bottom(4.0)
                        .row();
                }

                {
                    let (st, rb, matched2, s3, dw2) = (search_text.clone(), rebuild.clone(), matched.clone(), s2.clone(), dw.clone());
                    table
                        .pane_cons(move |t| {
                            let tw = Rc::downgrade(t);
                            let run: Rc<dyn Fn()> = {
                                let (st, matched, s4, dw3) = (st.clone(), matched2.clone(), s3.clone(), dw2.clone());
                                Rc::new(move || {
                                    let Some(t) = tw.upgrade() else { return };
                                    t.clear();

                                    let text = st.borrow().to_lowercase();
                                    *matched.borrow_mut() = None;
                                    let privileged = s4.privileged.get();
                                    let mut cats: std::collections::HashMap<String, Rc<Table>> = std::collections::HashMap::new();

                                    for prov in LogicIO::all_statements() {
                                        let example = prov();
                                        if example.as_any().is::<InvalidStatement>()
                                            || example.hidden()
                                            || (example.privileged() && !privileged)
                                            || (example.non_privileged() && privileged)
                                            || (!text.is_empty() && !example.localized_name().to_lowercase().contains(&text) && !example.type_name().to_lowercase().contains(&text))
                                            || (!privileged && !Vars::state().rules.logic_unit_control && std::ptr::eq(example.category(), crate::logic::l_category::LCategory::unit()))
                                        {
                                            continue;
                                        }

                                        if matched.borrow().is_none() {
                                            *matched.borrow_mut() = Some(prov);
                                        }

                                        let category = example.category();
                                        let cat = match cats.get(&category.name) {
                                            Some(c) => c.clone(),
                                            None => {
                                                t.table_cons(|s| {
                                                    if let Some(icon) = category.icon() {
                                                        s.image_color(Some(icon), Pal::darkishGray).left().size(15.0).pad_right(10.0);
                                                    }
                                                    s.add_str(&category.localized()).color(&Pal::darkishGray).left().tooltip(&category.description());
                                                    s.image_color(Some(Tex::whiteui()), Pal::darkishGray).left().height(5.0).grow_x().pad_left(10.0);
                                                })
                                                .grow_x()
                                                .pad(5.0)
                                                .pad_top(10.0);

                                                t.row();

                                                let c = t
                                                    .table_cons(|c| {
                                                        c.top().left();
                                                    })
                                                    .name(&category.name)
                                                    .top()
                                                    .left()
                                                    .grow_x()
                                                    .fill_y()
                                                    .get();
                                                t.row();
                                                cats.insert(category.name.clone(), c.clone());
                                                c
                                            }
                                        };

                                        let mut style = TextButtonStyle::copy(&Styles::flatt());
                                        style.font_color = Some(category.color);
                                        style.font = Some(Fonts::outline());

                                        let (s5, dw4) = (s4.clone(), dw3.clone());
                                        let c = cat
                                            .button_style(&example.localized_name(), Rc::new(style), Some(Rc::new(move || {
                                                let at = if position == -1 { s5.canvas.statements().get_children().len() as i32 } else { position };
                                                LCanvas::add_at(&s5.canvas, at, prov());
                                                if let Some(d) = dw4.upgrade() {
                                                    d.hide();
                                                }
                                            })))
                                            .size_wh(130.0, 50.0)
                                            .top()
                                            .left();
                                        LCanvas::tooltip(&c, &format!("lst.{}", example.statement_key()));

                                        if cat.get_children().len() % 3 == 0 {
                                            cat.row();
                                        }
                                    }
                                })
                            };
                            *rb.borrow_mut() = run.clone();
                            run();
                        })
                        .grow();
                }
            })
            .fill()
            .max_height(Core::graphics().get_height() as f32 * 0.8);
        dialog.add_close_button();
        dialog.show();
    }

    /// `showAddDialog()`
    pub fn show_add_dialog_default(&self) {
        Self::show_add_dialog(&self.s, -1);
    }

    /// `show(String code, LExecutor executor, boolean privileged, Cons<String> modified)`
    pub fn show(&self, code: &str, vars: Vec<LVarRef>, build: Option<Weak<dyn Buildingc>>, privileged: bool, modified: Rc<dyn Fn(String)>) {
        let s = &self.s;
        *s.executor.borrow_mut() = Some(ExecInfo { vars, build });
        s.privileged.set(privileged);
        s.force_restart.set(false);
        s.canvas.statements().clear_children();
        if let Some(p) = s.canvas.pane.borrow().as_ref() {
            p.set_scroll_y_force(0.0);
        }
        LCanvas::rebuild(&s.canvas);
        s.canvas.privileged.set(privileged);
        let (c, code2) = (s.canvas.clone(), code.to_string());
        if let Err(e) = arc_core::rt::throwable::try_catch(move || c.load(&code2)) {
            Log::err(&format!("{e:?}"), &[]);
            s.canvas.load("");
        }
        let (s2, code) = (s.clone(), code.to_string());
        *s.consumer.borrow_mut() = Rc::new(move |result: String| {
            if s2.force_restart.get() || result != code {
                modified(result);
            }
        });

        self.dialog.show();
        let _ = Button::new;
        let _ = Align::center;
    }
}

impl Default for LogicDialog {
    fn default() -> Self {
        Self::new()
    }
}
