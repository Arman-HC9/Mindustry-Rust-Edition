// port of: Mindustry-160.8/core/src/mindustry/logic/LStatements.java

use std::rc::Rc;

use crate::ctype::content_type::ContentType;
use crate::enum_field_token;
use crate::logic::condition_op::ConditionOp;
use crate::logic::l_assembler::LAssembler;
use crate::logic::l_category::LCategory;
use crate::logic::l_executor::*;
use crate::logic::l_statement::LStatement;
use crate::logic::cutscene_action::CutsceneAction;
use crate::logic::fetch_type::FetchType;
use crate::logic::logic_rule::LogicRule;
use crate::logic::message_type::MessageType;
use crate::logic::query_shape::QueryShape;
use crate::logic::query_type::QueryType;
use crate::world::blocks::logic::logic_display::GraphicsType;
use crate::logic::l_access::LAccess;
use crate::logic::l_locate::LLocate;
use crate::logic::tile_layer::TileLayer;
use crate::logic::l_unit_control::LUnitControl;
use crate::logic::logic_op::LogicOp;
use crate::logic::radar_sort::RadarSort;
use crate::logic::radar_target::RadarTarget;
use crate::world::meta::block_flag::BlockFlag;
use crate::logic::l_marker_control::LMarkerControl;
use crate::stmt_io;
use crate::set_str;
use crate::vars::Vars;
use crate::logic::l_canvas::{LCanvas, StatementCtx};
use crate::logic::l_statement::{bundle, col, field, field_align_select, fields, fields_desc, fields_desc_after, param, show_select, show_select_table, TableHandle};
use arc_core::scene::element::ElementExt;
use arc_core::scene::ui::layout::scl::Scl;
use arc_core::scene::ui::layout::table::Table;
use crate::gen_::Icon;
use crate::ui::styles::Styles;
use arc_core::util::align::Align;
use arc_core::core::Core;

crate::selectable_enum!(ContentType, CutsceneAction, LogicRule, MessageType, QueryShape, QueryType, GraphicsType, LAccess, RadarTarget, RadarSort, LUnitControl, LLocate, BlockFlag, TileLayer, FetchType, LMarkerControl);
crate::selectable_symbol_enum!(LogicOp, ConditionOp);
enum_field_token!(CutsceneAction, LogicRule, MessageType, QueryShape, QueryType, GraphicsType, LAccess, LogicOp, ConditionOp, ContentType, RadarTarget, RadarSort, LUnitControl, LLocate, BlockFlag, TileLayer, FetchType, LMarkerControl);

/// `LStatements.CommentStatement` (broken and not registered in Java: it is never produced by the parser)
#[derive(Default)]
pub struct CommentStatement {
    pub comment: String,
}

impl LStatement for CommentStatement {
    stmt_io!("#", comment);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.area(Some(&self.comment), set_str!(ctx, CommentStatement, comment)).grow_x().height(90.0).pad_left(2.0).pad_right(6.0).color(&table.color());
    }

    fn build(&self, _b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        None
    }
}

/// `LStatements.InvalidStatement`
#[derive(Default)]
pub struct InvalidStatement {}


impl LStatement for InvalidStatement {
    stmt_io!("noop");

    fn build(&self, _b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(NoopI))
    }
}

/// `LStatements.ReadStatement`
pub struct ReadStatement {
    pub output: String,
    pub target: String,
    pub address: String,
}

impl Default for ReadStatement {
    fn default() -> Self {
        ReadStatement {
            output: "result".to_string(),
            target: "cell1".to_string(),
            address: "0".to_string(),
        }
    }
}

impl LStatement for ReadStatement {
    stmt_io!("read", output, target, address);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("read")).pad_left(3.0);

        field(table, &self.output, set_str!(ctx, ReadStatement, output));

        table.add_str(" = ");

        field(table, &self.target, set_str!(ctx, ReadStatement, target));

        table.add_str(&bundle("at"));

        field(table, &self.address, set_str!(ctx, ReadStatement, address));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(ReadI::new(b.var(&self.target), b.var(&self.address), b.var(&self.output))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::io()
    }
}

/// `LStatements.WriteStatement`
pub struct WriteStatement {
    pub input: String,
    pub target: String,
    pub address: String,
}

impl Default for WriteStatement {
    fn default() -> Self {
        WriteStatement {
            input: "result".to_string(),
            target: "cell1".to_string(),
            address: "0".to_string(),
        }
    }
}

impl LStatement for WriteStatement {
    stmt_io!("write", input, target, address);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("write")).pad_left(3.0);

        field(table, &self.input, set_str!(ctx, WriteStatement, input));

        table.add_str(&bundle("to"));

        field(table, &self.target, set_str!(ctx, WriteStatement, target));

        table.add_str(&bundle("at"));

        field(table, &self.address, set_str!(ctx, WriteStatement, address));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(WriteI::new(b.var(&self.target), b.var(&self.address), b.var(&self.input))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::io()
    }
}

/// `LStatements.PrintStatement`
pub struct PrintStatement {
    pub value: String,
}

impl Default for PrintStatement {
    fn default() -> Self {
        PrintStatement {
            value: "\"frog\"".to_string(),
        }
    }
}

impl LStatement for PrintStatement {
    stmt_io!("print", value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.value, set_str!(ctx, PrintStatement, value)).width(LCanvas::get_target_width() - Scl::scl(20.0)).pad_right(3.0);
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(PrintI::new(b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::io()
    }
}

/// `LStatements.PrintCharStatement`
pub struct PrintCharStatement {
    pub value: String,
}

impl Default for PrintCharStatement {
    fn default() -> Self {
        PrintCharStatement {
            value: "65".to_string(),
        }
    }
}

impl LStatement for PrintCharStatement {
    stmt_io!("printchar", value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("char")).pad_left(3.0);
        let field = field(table, &self.value, set_str!(ctx, PrintCharStatement, value)).get();
        let ctx = ctx.clone();
        table
            .button_cons_style(
                move |b| {
                    b.image(Some(Icon::pencilSmall()));
                    let (ctx, field, bw) = (ctx.clone(), field.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (ctx, field) = (ctx.clone(), field.clone());
                        show_select_table(
                            &b,
                            Rc::new(move |t, hide| {
                                t.row();
                                let (ctx, field, hide) = (ctx.clone(), field.clone(), hide.clone());
                                t.table_cons(move |i| {
                                    i.left();
                                    let mut c = 0;
                                    for j in 32u8..127 {
                                        let chr = j as i32;
                                        let (ctx, field, hide) = (ctx.clone(), field.clone(), hide.clone());
                                        i.button_style(&(j as char).to_string(), Styles::flatt(), Some(Rc::new(move || {
                                            let v = chr.to_string();
                                            ctx.with::<PrintCharStatement, _>(|s| s.value = v.clone());
                                            field.set_text(Some(&v));
                                            hide();
                                        })))
                                        .size(32.0);
                                        c += 1;
                                        if c % 8 == 0 {
                                            i.row();
                                        }
                                    }
                                });
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size(40.0)
            .pad_left(-2.0)
            .color(&table.color());
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(PrintCharI::new(b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::io()
    }
}

/// `LStatements.FormatStatement`
pub struct FormatStatement {
    pub value: String,
}

impl Default for FormatStatement {
    fn default() -> Self {
        FormatStatement {
            value: "\"frog\"".to_string(),
        }
    }
}

impl LStatement for FormatStatement {
    stmt_io!("format", value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.value, set_str!(ctx, FormatStatement, value)).width(LCanvas::get_target_width() - Scl::scl(20.0)).pad_right(3.0);
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(FormatI::new(b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::io()
    }
}

/// `LStatements.PrintFlushStatement`
pub struct PrintFlushStatement {
    pub target: String,
}

impl Default for PrintFlushStatement {
    fn default() -> Self {
        PrintFlushStatement {
            target: "message1".to_string(),
        }
    }
}

impl LStatement for PrintFlushStatement {
    stmt_io!("printflush", target);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("to"));
        field(table, &self.target, set_str!(ctx, PrintFlushStatement, target));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(PrintFlushI::new(b.var(&self.target))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::block()
    }
}

/// `LStatements.GetLinkStatement`
pub struct GetLinkStatement {
    pub output: String,
    pub address: String,
}

impl Default for GetLinkStatement {
    fn default() -> Self {
        GetLinkStatement {
            output: "result".to_string(),
            address: "0".to_string(),
        }
    }
}

impl LStatement for GetLinkStatement {
    stmt_io!("getlink", output, address);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.output, set_str!(ctx, GetLinkStatement, output));

        table.add_str(" = ");

        table.add_str(&bundle("linknum"));

        field(table, &self.address, set_str!(ctx, GetLinkStatement, address));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(GetLinkI::new(b.var(&self.output), b.var(&self.address))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::block()
    }
}

/// `LStatements.SensorStatement`
pub struct SensorStatement {
    pub to: String,
    pub from: String,
    pub type_: String,
}

impl Default for SensorStatement {
    fn default() -> Self {
        SensorStatement {
            to: "result".to_string(),
            from: "block1".to_string(),
            type_: "@copper".to_string(),
        }
    }
}

impl LStatement for SensorStatement {
    stmt_io!("sensor", to, from, type_);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.to, set_str!(ctx, SensorStatement, to));

        table.add_str(" = ");

        let tf = field(table, &self.type_, set_str!(ctx, SensorStatement, type_)).width(if LCanvas::is_compact() { 140.0 } else { 180.0 }).pad_right(0.0).get();

        let selected = Rc::new(std::cell::Cell::new(0usize));
        let (ctx3, tf3) = (ctx.clone(), tf.clone());
        table
            .button_cons_style(
                move |b| {
                    b.image(Some(Icon::pencilSmall()));
                    let (ctx4, tf4, sel, bw) = (ctx3.clone(), tf3.clone(), selected.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (ctx5, tf5, sel) = (ctx4.clone(), tf4.clone(), sel.clone());
                        show_select_table(
                            &b,
                            Rc::new(move |t, hide| {
                                let pick: Rc<dyn Fn(String)> = {
                                    let (ctx6, tf6) = (ctx5.clone(), tf5.clone());
                                    Rc::new(move |text: String| {
                                        tf6.set_text(Some(&text));
                                        ctx6.with::<SensorStatement, _>(|s| s.type_ = text);
                                    })
                                };
                                let entries_i = crate::logic::l_statement::unlocked_entries(Vars::content().items(), |_| true);
                                let entries_l = crate::logic::l_statement::unlocked_entries(Vars::content().liquids(), |_| true);
                                let mut entries_u = crate::logic::l_statement::unlocked_entries(Vars::content().units(), |_| true);
                                entries_u.extend(crate::logic::l_statement::unlocked_entries(Vars::content().blocks(), |_| true));
                                let privileged = LCanvas::canvas().is_some_and(|c| c.privileged.get());
                                let sensors = if privileged { LAccess::senseable_privileged() } else { LAccess::senseable() };

                                let grid = |entries: Vec<(arc_core::graphics::g2d::texture_region::TextureRegion, String)>| {
                                    let (pick, hide) = (pick.clone(), hide.clone());
                                    Table::create_cons(move |i| {
                                        i.left();
                                        let mut c = 0;
                                        crate::logic::l_statement::icon_grid(i, &entries, pick.clone(), hide.clone(), &mut c);
                                    })
                                };
                                let tables = vec![
                                    grid(entries_i),
                                    grid(entries_l),
                                    grid(entries_u),
                                    {
                                        let (pick, hide) = (pick.clone(), hide.clone());
                                        Table::create_cons(move |i| {
                                            crate::logic::l_statement::property_buttons(i, sensors.clone(), pick.clone(), hide.clone());
                                        })
                                    },
                                ];
                                crate::logic::l_statement::tabbed_popup(t, sel.clone(), vec![Icon::r#box(), Icon::liquid(), Icon::units(), Icon::tree()], tables);
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size(40.0)
            .pad_left(-1.0)
            .color(&table.color());

        param("sensor", &table.add_str(&bundle("in")).pad_left(6.0).pad_right(6.0));

        field(table, &self.from, set_str!(ctx, SensorStatement, from));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SenseI::new(b.var(&self.from), b.var(&self.to), b.var(&self.type_))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::block()
    }
}

/// `LStatements.SetStatement`
pub struct SetStatement {
    pub to: String,
    pub from: String,
}

impl Default for SetStatement {
    fn default() -> Self {
        SetStatement {
            to: "result".to_string(),
            from: "0".to_string(),
        }
    }
}

impl LStatement for SetStatement {
    stmt_io!("set", to, from);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.to, set_str!(ctx, SetStatement, to));

        table.add_str(" = ");

        field(table, &self.from, set_str!(ctx, SetStatement, from));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetI::new(b.var(&self.from), b.var(&self.to))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::operation()
    }
}

/// `LStatements.OperationStatement`
pub struct OperationStatement {
    pub op: LogicOp,
    pub dest: String,
    pub a: String,
    pub b: String,
}

impl Default for OperationStatement {
    fn default() -> Self {
        OperationStatement {
            op: LogicOp::add,
            dest: "result".to_string(),
            a: "a".to_string(),
            b: "b".to_string(),
        }
    }
}

impl LStatement for OperationStatement {
    stmt_io!("op", op, dest, a, b);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(OpI::new(self.op, b.var(&self.a), b.var(&self.b), b.var(&self.dest))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::operation()
    }
}

/// `LStatements.SelectStatement`
pub struct SelectStatement {
    pub result: String,
    pub op: ConditionOp,
    pub comp0: String,
    pub comp1: String,
    pub a: String,
    pub b: String,
}

impl Default for SelectStatement {
    fn default() -> Self {
        SelectStatement {
            result: "result".to_string(),
            op: ConditionOp::notEqual,
            comp0: "x".to_string(),
            comp1: "false".to_string(),
            a: "a".to_string(),
            b: "b".to_string(),
        }
    }
}

impl LStatement for SelectStatement {
    stmt_io!("select", result, op, comp0, comp1, a, b);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SelectI::new(self.op, b.var(&self.result), b.var(&self.comp0), b.var(&self.comp1), b.var(&self.a), b.var(&self.b))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::operation()
    }
}

/// `LStatements.WaitStatement`
pub struct WaitStatement {
    pub value: String,
}

impl Default for WaitStatement {
    fn default() -> Self {
        WaitStatement {
            value: "0.5".to_string(),
        }
    }
}

impl LStatement for WaitStatement {
    stmt_io!("wait", value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.value, set_str!(ctx, WaitStatement, value));
        table.add_str(&bundle("seconds"));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(WaitI::new(b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::control()
    }
}

/// `LStatements.StopStatement`
#[derive(Default)]
pub struct StopStatement {}


impl LStatement for StopStatement {
    stmt_io!("stop");

    fn build(&self, _b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(StopI))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::control()
    }
}

/// `LStatements.LookupStatement`
pub struct LookupStatement {
    pub type_: ContentType,
    pub result: String,
    pub id: String,
}

impl Default for LookupStatement {
    fn default() -> Self {
        LookupStatement {
            type_: ContentType::item,
            result: "result".to_string(),
            id: "0".to_string(),
        }
    }
}

impl LStatement for LookupStatement {
    stmt_io!("lookup", type_, result, id);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields(table, &self.result, set_str!(ctx, LookupStatement, result)).width(120.0);

        table.add_str(&bundle("-lookup"));

        let c = ctx.clone();
        let ty = self.type_;
        table
            .button_cons_style(
                move |b| {
                    let c2 = c.clone();
                    b.label(Rc::new(move || c2.read::<LookupStatement, _>(|s| crate::logic::l_statement::bundle_enum("ContentType", s.type_.name(), None)).unwrap_or_default()));
                    let (c, bw) = (c.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let c2 = c.clone();
                        crate::logic::l_statement::show_select_default(&b, &crate::logic::global_vars::GlobalVars::lookableContent, &c.read::<LookupStatement, _>(|s| s.type_).unwrap_or(ty), Rc::new(move |o| {
                            c2.with::<LookupStatement, _>(|s| s.type_ = o);
                        }));
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size_wh(64.0, 40.0)
            .pad(4.0)
            .color(&table.color());

        table.add_str(" # ");

        fields(table, &self.id, set_str!(ctx, LookupStatement, id));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(LookupI::new(b.var(&self.result), b.var(&self.id), self.type_)))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::operation()
    }
}

/// `LStatements.PackColorStatement`
pub struct PackColorStatement {
    pub result: String,
    pub r: String,
    pub g: String,
    pub b: String,
    pub a: String,
}

impl Default for PackColorStatement {
    fn default() -> Self {
        PackColorStatement {
            result: "result".to_string(),
            r: "1".to_string(),
            g: "0".to_string(),
            b: "0".to_string(),
            a: "1".to_string(),
        }
    }
}

impl LStatement for PackColorStatement {
    stmt_io!("packcolor", result, r, g, b, a);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields(table, &self.result, set_str!(ctx, PackColorStatement, result));

        table.add_str(" = ");
        table.add_str(&bundle("pack"));

        fields(table, &self.r, set_str!(ctx, PackColorStatement, r));
        fields(table, &self.g, set_str!(ctx, PackColorStatement, g));
        fields(table, &self.b, set_str!(ctx, PackColorStatement, b));
        fields(table, &self.a, set_str!(ctx, PackColorStatement, a));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(PackColorI::new(b.var(&self.result), b.var(&self.r), b.var(&self.g), b.var(&self.b), b.var(&self.a))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::operation()
    }
}

/// `LStatements.UnpackColorStatement`
pub struct UnpackColorStatement {
    pub r: String,
    pub g: String,
    pub b: String,
    pub a: String,
    pub value: String,
}

impl Default for UnpackColorStatement {
    fn default() -> Self {
        UnpackColorStatement {
            r: "r".to_string(),
            g: "g".to_string(),
            b: "b".to_string(),
            a: "a".to_string(),
            value: "color".to_string(),
        }
    }
}

impl LStatement for UnpackColorStatement {
    stmt_io!("unpackcolor", r, g, b, a, value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields(table, &self.r, set_str!(ctx, UnpackColorStatement, r));
        fields(table, &self.g, set_str!(ctx, UnpackColorStatement, g));
        fields(table, &self.b, set_str!(ctx, UnpackColorStatement, b));
        fields(table, &self.a, set_str!(ctx, UnpackColorStatement, a));

        table.add_str(" = ");
        table.add_str(&bundle("unpack"));

        fields(table, &self.value, set_str!(ctx, UnpackColorStatement, value));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(UnpackColorI::new(b.var(&self.r), b.var(&self.g), b.var(&self.b), b.var(&self.a), b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::operation()
    }
}

/// `LStatements.EndStatement`
#[derive(Default)]
pub struct EndStatement {}


impl LStatement for EndStatement {
    stmt_io!("end");

    fn build(&self, _b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(EndI))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::control()
    }
}

/// `LStatements.GetFlagStatement`
pub struct GetFlagStatement {
    pub result: String,
    pub flag: String,
}

impl Default for GetFlagStatement {
    fn default() -> Self {
        GetFlagStatement {
            result: "result".to_string(),
            flag: "\"flag\"".to_string(),
        }
    }
}

impl LStatement for GetFlagStatement {
    stmt_io!("getflag", result, flag);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        let width = if LCanvas::is_compact() { 100.0 } else { 190.0 };
        fields(table, &self.result, set_str!(ctx, GetFlagStatement, result)).width(width);
        table.add_str(" = ");
        table.add_str(&bundle("flag"));
        fields(table, &self.flag, set_str!(ctx, GetFlagStatement, flag)).width(width);
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(GetFlagI::new(b.var(&self.result), b.var(&self.flag))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }

    fn privileged(&self) -> bool {
        true
    }
}

/// `LStatements.JumpStatement`
pub struct JumpStatement {
    /// `dest` (transient)
    pub dest: Option<std::rc::Weak<crate::logic::l_canvas::StatementElem>>,
    pub dest_index: i32,
    pub op: ConditionOp,
    pub value: String,
    pub compare: String,
}

impl Default for JumpStatement {
    fn default() -> Self {
        JumpStatement { dest: None, dest_index: 0, op: ConditionOp::notEqual, value: "x".to_string(), compare: "false".to_string() }
    }
}

impl LStatement for JumpStatement {
    stmt_io!("jump", dest_index, op, value, compare);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("if")).pad_left(4.0);

        JUMP_LAST_COLOR.with(|c| c.set(table.color()));
        {
            let ctx = ctx.clone();
            table.table_cons(move |t| ctx.read::<JumpStatement, _>(|s| s.rebuild(&ctx, t)).unwrap_or(()));
        }

        table.add_empty().grow_x();
        {
            let (c1, c2) = (ctx.clone(), ctx.clone());
            let getter: Rc<dyn Fn() -> Option<Rc<crate::logic::l_canvas::StatementElem>>> = Rc::new(move || c1.read::<JumpStatement, _>(|s| s.dest.as_ref().and_then(|d| d.upgrade())).flatten());
            let setter: Rc<dyn Fn(Option<Rc<crate::logic::l_canvas::StatementElem>>)> = Rc::new(move |e| {
                c2.with::<JumpStatement, _>(|s| s.dest = e.map(|e| Rc::downgrade(&e)));
            });
            table.add(crate::logic::l_canvas::JumpButton::new(getter, setter, ctx.elem.clone())).size(30.0).right().pad_right(-8.0);
        }

        let name = self.localized_name();

        // hack way of finding the title label...
        if let Some(title) = ctx.elem.upgrade().and_then(|e| e.title.borrow().clone()) {
            let ctx = ctx.clone();
            let tw = Rc::downgrade(&title);
            title.update(Rc::new(move || {
                let Some(title) = tw.upgrade() else { return };
                let dest = ctx.read::<JumpStatement, _>(|s| s.dest.as_ref().and_then(|d| d.upgrade())).flatten();
                title.set_text(&match dest {
                    Some(d) => format!("{} -> {}", name, d.index.get()),
                    None => name.clone(),
                });
            }));
        }
    }

    fn setup_ui(&mut self, elem: &Rc<crate::logic::l_canvas::StatementElem>) {
        if self.dest_index >= 0 {
            if let Some(parent) = elem.parent() {
                let children = parent.get_children();
                if (self.dest_index as usize) < children.len() {
                    self.dest = crate::logic::l_canvas::StatementElem::from_ref(&children[self.dest_index as usize]).map(|e| Rc::downgrade(&e));
                }
            }
        }
    }

    fn save_ui(&mut self, elem: &Rc<crate::logic::l_canvas::StatementElem>) {
        let _ = elem;
        self.dest_index = match self.dest.as_ref().and_then(|d| d.upgrade()) {
            None => -1,
            Some(d) => d.parent().map_or(-1, |p| p.get_children().iter().position(|c| crate::logic::l_canvas::StatementElem::from_ref(c).is_some_and(|e| Rc::ptr_eq(&e, &d))).map_or(-1, |i| i as i32)),
        };
    }

    fn use_wrapping(&self) -> bool {
        false
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(JumpI::new(self.op, b.var(&self.value), b.var(&self.compare), self.dest_index)))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::control()
    }
}

/// `LStatements.RadarStatement`
pub struct RadarStatement {
    pub target1: RadarTarget,
    pub target2: RadarTarget,
    pub target3: RadarTarget,
    pub sort: RadarSort,
    pub radar: String,
    pub sort_order: String,
    pub output: String,
}

impl Default for RadarStatement {
    fn default() -> Self {
        RadarStatement {
            target1: RadarTarget::enemy,
            target2: RadarTarget::any,
            target3: RadarTarget::any,
            sort: RadarSort::distance,
            radar: "turret1".to_string(),
            sort_order: "1".to_string(),
            output: "result".to_string(),
        }
    }
}

impl LStatement for RadarStatement {
    stmt_io!("radar", target1, target2, target3, sort, radar, sort_order, output);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.defaults().left();

        fields(table, &self.output, set_str!(ctx, RadarStatement, output));

        table.add_str(" = ");

        // (`buildFrom()` is true)
        fields_desc("radar", table, "from", &self.radar, set_str!(ctx, RadarStatement, radar));

        let inner = Table::create();
        inner.set_color(&table.color());
        table.add(inner.clone()).pad_left(2.0);

        for fi in 0..3usize {
            let (c1, c2) = (ctx.clone(), ctx.clone());
            let init = [self.target1, self.target2, self.target3][fi];
            crate::logic::l_statement::select_button(
                &inner,
                Rc::new(move || c1.read::<RadarStatement, _>(|s| [s.target1, s.target2, s.target3][fi]).unwrap_or(init)),
                Rc::new(|| RadarTarget::all.to_vec()),
                Rc::new(move |t| {
                    c2.with::<RadarStatement, _>(|s| match fi {
                        0 => s.target1 = t,
                        1 => s.target2 = t,
                        _ => s.target3 = t,
                    });
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(110.0, 50.0);
                }),
            )
            .size_wh(110.0, 40.0)
            .color(&table.color())
            .left();
        }

        fields_desc("radar", table, "order", &self.sort_order, set_str!(ctx, RadarStatement, sort_order));

        let (ctx, tcolor, sort0) = (ctx.clone(), table.color(), self.sort);
        table.table_cons(move |t| {
            t.set_color(&tcolor);
            if !LCanvas::is_compact() {
                param("radar", &t.add_str(&bundle("sort")).pad_right(4.0));
            }

            let (c1, c2) = (ctx.clone(), ctx.clone());
            crate::logic::l_statement::select_button(
                t,
                Rc::new(move || c1.read::<RadarStatement, _>(|s| s.sort).unwrap_or(sort0)),
                Rc::new(|| RadarSort::all.to_vec()),
                Rc::new(move |sr| {
                    c2.with::<RadarStatement, _>(|s| s.sort = sr);
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(100.0, 50.0);
                }),
            )
            .size_wh(180.0, 40.0)
            .color(&tcolor);

            if LCanvas::is_compact() {
                param("radar", &t.add_str(&bundle("sort")).pad_left(4.0));
            }
        });
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(RadarI::new(self.target1, self.target2, self.target3, self.sort, b.var(&self.radar), b.var(&self.sort_order), b.var(&self.output))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::block()
    }
}

/// `LStatements.UnitRadarStatement` (extends `RadarStatement`)
pub struct UnitRadarStatement {
    pub target1: RadarTarget,
    pub target2: RadarTarget,
    pub target3: RadarTarget,
    pub sort: RadarSort,
    pub radar: String,
    pub sort_order: String,
    pub output: String,
}

impl Default for UnitRadarStatement {
    fn default() -> Self {
        UnitRadarStatement { radar: "0".to_string(), ..unit_radar_base() }
    }
}

fn unit_radar_base() -> UnitRadarStatement {
    let r = RadarStatement::default();
    UnitRadarStatement { target1: r.target1, target2: r.target2, target3: r.target3, sort: r.sort, radar: r.radar, sort_order: r.sort_order, output: r.output }
}

impl LStatement for UnitRadarStatement {
    stmt_io!("uradar", target1, target2, target3, sort, radar, sort_order, output);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.defaults().left();

        fields(table, &self.output, set_str!(ctx, UnitRadarStatement, output));

        table.add_str(" = ");

        // (`buildFrom()` is false: do not build the "from" section)

        let inner = Table::create();
        inner.set_color(&table.color());
        table.add(inner.clone()).pad_left(2.0);

        for fi in 0..3usize {
            let (c1, c2) = (ctx.clone(), ctx.clone());
            let init = [self.target1, self.target2, self.target3][fi];
            crate::logic::l_statement::select_button(
                &inner,
                Rc::new(move || c1.read::<UnitRadarStatement, _>(|s| [s.target1, s.target2, s.target3][fi]).unwrap_or(init)),
                Rc::new(|| RadarTarget::all.to_vec()),
                Rc::new(move |t| {
                    c2.with::<UnitRadarStatement, _>(|s| match fi {
                        0 => s.target1 = t,
                        1 => s.target2 = t,
                        _ => s.target3 = t,
                    });
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(110.0, 50.0);
                }),
            )
            .size_wh(110.0, 40.0)
            .color(&table.color())
            .left();
        }

        fields_desc("unitradar", table, "order", &self.sort_order, set_str!(ctx, UnitRadarStatement, sort_order));

        let (ctx, tcolor, sort0) = (ctx.clone(), table.color(), self.sort);
        table.table_cons(move |t| {
            t.set_color(&tcolor);
            if !LCanvas::is_compact() {
                param("unitradar", &t.add_str(&bundle("sort")).pad_right(4.0));
            }

            let (c1, c2) = (ctx.clone(), ctx.clone());
            crate::logic::l_statement::select_button(
                t,
                Rc::new(move || c1.read::<UnitRadarStatement, _>(|s| s.sort).unwrap_or(sort0)),
                Rc::new(|| RadarSort::all.to_vec()),
                Rc::new(move |sr| {
                    c2.with::<UnitRadarStatement, _>(|s| s.sort = sr);
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(100.0, 50.0);
                }),
            )
            .size_wh(180.0, 40.0)
            .color(&tcolor);

            if LCanvas::is_compact() {
                param("unitradar", &t.add_str(&bundle("sort")).pad_left(4.0));
            }
        });
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(RadarI::new(self.target1, self.target2, self.target3, self.sort, b.var("@unit"), b.var(&self.sort_order), b.var(&self.output))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::unit()
    }
}

/// `LStatements.UnitBindStatement`
pub struct UnitBindStatement {
    pub type_: String,
}

impl Default for UnitBindStatement {
    fn default() -> Self {
        UnitBindStatement { type_: "@poly".to_string() }
    }
}

impl LStatement for UnitBindStatement {
    stmt_io!("ubind", type_);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("type")).pad_left(3.0);

        let tf = field(table, &self.type_, set_str!(ctx, UnitBindStatement, type_)).get();

        let ctx = ctx.clone();
        table
            .button_cons_style(
                move |b| {
                    b.image(Some(Icon::pencilSmall()));
                    let (ctx, tf, bw) = (ctx.clone(), tf.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (ctx, tf) = (ctx.clone(), tf.clone());
                        show_select_table(
                            &b,
                            Rc::new(move |t, hide| {
                                t.row();
                                let (ctx, tf, hide) = (ctx.clone(), tf.clone(), hide.clone());
                                t.table_cons(move |i| {
                                    i.left();
                                    let mut c = 0;
                                    let entries = crate::logic::l_statement::unlocked_entries(Vars::content().units(), |u| u.unit_type().logic_controllable.get());
                                    let (ctx, tf) = (ctx.clone(), tf.clone());
                                    crate::logic::l_statement::icon_grid(
                                        i,
                                        &entries,
                                        Rc::new(move |name| {
                                            let v = format!("@{name}");
                                            ctx.with::<UnitBindStatement, _>(|s| s.type_ = v.clone());
                                            tf.set_text(Some(&v));
                                        }),
                                        hide,
                                        &mut c,
                                    );
                                })
                                .colspan(3)
                                .width(240.0)
                                .left();
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size(40.0)
            .pad_left(-2.0)
            .color(&table.color());
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(UnitBindI::new(b.var(&self.type_))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::unit()
    }
}

/// `LStatements.UnitControlStatement`
pub struct UnitControlStatement {
    pub type_: LUnitControl,
    pub p1: String,
    pub p2: String,
    pub p3: String,
    pub p4: String,
    pub p5: String,
}

impl Default for UnitControlStatement {
    fn default() -> Self {
        UnitControlStatement { type_: LUnitControl::r#move, p1: "0".to_string(), p2: "0".to_string(), p3: "0".to_string(), p4: "0".to_string(), p5: "0".to_string() }
    }
}

impl LStatement for UnitControlStatement {
    stmt_io!("ucontrol", type_, p1, p2, p3, p4, p5);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, th1) = (ctx.clone(), th.clone());
            let ty = self.type_;
            crate::logic::l_statement::select_button(
                table,
                {
                    let c = ctx.clone();
                    Rc::new(move || c.read::<UnitControlStatement, _>(|s| s.type_).unwrap_or(ty))
                },
                Rc::new(|| {
                    let rules = &Vars::state().rules;
                    LUnitControl::all
                        .iter()
                        .copied()
                        .filter(|t| match t {
                            LUnitControl::build => rules.logic_unit_build,
                            LUnitControl::deconstruct => rules.logic_unit_deconstruct,
                            _ => true,
                        })
                        .collect()
                }),
                Rc::new(move |t| {
                    c1.with::<UnitControlStatement, _>(|s| s.type_ = t);
                    th1.with(|table| {
                        let c2 = c1.clone();
                        // `build(table)`
                        c1.st.borrow().build_ui(&c2, table);
                    });
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(120.0, 50.0);
                }),
            )
            .size_wh(180.0, 40.0)
            .color(&table.color())
            .left()
            .pad_left(2.0);
        }

        if LCanvas::is_compact() {
            table.add_empty().width(200.0);
        }

        // Q: why don't you just use arrays for this?
        // A: arrays aren't as easy to serialize so the code generator doesn't handle them
        let params = self.type_.params();
        for (i, p) in params.iter().enumerate() {
            let value = [&self.p1, &self.p2, &self.p3, &self.p4, &self.p5][i.min(4)];
            let c = ctx.clone();
            let setter: Rc<dyn Fn(String)> = Rc::new(move |v| {
                c.with::<UnitControlStatement, _>(|s| match i {
                    0 => s.p1 = v,
                    1 => s.p2 = v,
                    2 => s.p3 = v,
                    3 => s.p4 = v,
                    _ => s.p5 = v,
                });
            });
            fields_desc("unitcontrol", table, p, value, setter);
        }
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(UnitControlI::new(self.type_, b.var(&self.p1), b.var(&self.p2), b.var(&self.p3), b.var(&self.p4), b.var(&self.p5))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::unit()
    }
}

/// `LStatements.UnitLocateStatement`
pub struct UnitLocateStatement {
    pub locate: LLocate,
    pub flag: BlockFlag,
    pub enemy: String,
    pub ore: String,
    pub out_x: String,
    pub out_y: String,
    pub out_found: String,
    pub out_build: String,
}

impl Default for UnitLocateStatement {
    fn default() -> Self {
        UnitLocateStatement {
            locate: LLocate::building,
            flag: BlockFlag::core,
            enemy: "true".to_string(),
            ore: "@copper".to_string(),
            out_x: "outx".to_string(),
            out_y: "outy".to_string(),
            out_found: "found".to_string(),
            out_build: "building".to_string(),
        }
    }
}

impl LStatement for UnitLocateStatement {
    stmt_io!("ulocate", locate, flag, enemy, ore, out_x, out_y, out_found, out_build);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        param("unitlocate", &table.add_str(&bundle("find")).left());

        let locate0 = self.locate;
        {
            let (c1, c2, th1) = (ctx.clone(), ctx.clone(), th.clone());
            crate::logic::l_statement::select_button(
                table,
                Rc::new(move || c1.read::<UnitLocateStatement, _>(|s| s.locate).unwrap_or(locate0)),
                Rc::new(|| LLocate::all.to_vec()),
                Rc::new(move |t| {
                    c2.with::<UnitLocateStatement, _>(|s| s.locate = t);
                    let (c3, th2) = (c2.clone(), th1.clone());
                    th2.with(|table| {
                        c3.read::<UnitLocateStatement, _>(|s| s.build_ui(&c3, table));
                    });
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(110.0, 50.0);
                }),
            )
            .size_wh(110.0, 40.0)
            .color(&table.color())
            .left()
            .pad_left(2.0);
        }

        match self.locate {
            LLocate::building => {
                param("unitlocate", &table.add_str(&bundle("group")).left());

                let (c1, c2) = (ctx.clone(), ctx.clone());
                let flag0 = self.flag;
                crate::logic::l_statement::select_button(
                    table,
                    Rc::new(move || c1.read::<UnitLocateStatement, _>(|s| s.flag).unwrap_or(flag0)),
                    Rc::new(|| BlockFlag::allLogic.to_vec()),
                    Rc::new(move |t| {
                        c2.with::<UnitLocateStatement, _>(|s| s.flag = t);
                    }),
                    2,
                    Rc::new(|c| {
                        c.size_wh(120.0, 50.0);
                    }),
                )
                .size_wh(120.0, 40.0)
                .color(&table.color())
                .left()
                .pad_left(2.0);

                fields_desc("unitlocate", table, "enemy", &self.enemy, set_str!(ctx, UnitLocateStatement, enemy));
            }
            LLocate::ore => {
                let (ctx2, th2, ore, tcolor) = (ctx.clone(), th.clone(), self.ore.clone(), table.color());
                table.table_cons(move |ts| {
                    ts.set_color(&tcolor);
                    fields_desc("unitlocate", ts, "ore", &ore, set_str!(ctx2, UnitLocateStatement, ore));
                    let (ctx3, th3) = (ctx2.clone(), th2.clone());
                    ts.button_cons_style(
                        move |b| {
                            b.image(Some(Icon::pencilSmall()));
                            let (ctx4, th4, bw) = (ctx3.clone(), th3.clone(), Rc::downgrade(b));
                            b.clicked(Rc::new(move || {
                                let Some(b) = bw.upgrade() else { return };
                                let (ctx5, th5) = (ctx4.clone(), th4.clone());
                                show_select_table(
                                    &b,
                                    Rc::new(move |t, hide| {
                                        t.row();
                                        let (ctx6, th6, hide) = (ctx5.clone(), th5.clone(), hide.clone());
                                        t.table_cons(move |i| {
                                            i.left();
                                            let mut c = 0;
                                            let entries = crate::logic::l_statement::content_entries(Vars::content().items(), |item| crate::ctype::unlockable_content::UnlockableExt::unlocked_now(item));
                                            let (ctx7, th7) = (ctx6.clone(), th6.clone());
                                            crate::logic::l_statement::icon_grid(
                                                i,
                                                &entries,
                                                Rc::new(move |name| {
                                                    ctx7.with::<UnitLocateStatement, _>(|s| s.ore = format!("@{name}"));
                                                    let (c8, th8) = (ctx7.clone(), th7.clone());
                                                    th8.with(|table| {
                                                        c8.read::<UnitLocateStatement, _>(|s| s.build_ui(&c8, table));
                                                    });
                                                }),
                                                hide,
                                                &mut c,
                                            );
                                        })
                                        .colspan(3)
                                        .width(240.0)
                                        .left();
                                    }),
                                );
                            }));
                        },
                        Rc::new(Styles::logict().button.clone()),
                        Rc::new(|| {}),
                    )
                    .size(40.0)
                    .pad_left(-2.0)
                    .color(&tcolor);
                });
            }
            _ => {}
        }

        fields_desc("unitlocate", table, "outX", &self.out_x, set_str!(ctx, UnitLocateStatement, out_x));
        fields_desc("unitlocate", table, "outY", &self.out_y, set_str!(ctx, UnitLocateStatement, out_y));
        fields_desc("unitlocate", table, "found", &self.out_found, set_str!(ctx, UnitLocateStatement, out_found));
        if self.locate != LLocate::ore {
            fields_desc("unitlocate", table, "building", &self.out_build, set_str!(ctx, UnitLocateStatement, out_build));
        }
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(UnitLocateI::new(self.locate, self.flag, b.var(&self.enemy), b.var(&self.ore), b.var(&self.out_x), b.var(&self.out_y), b.var(&self.out_found), b.var(&self.out_build))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::unit()
    }
}

/// `LStatements.GetBlockStatement`
pub struct GetBlockStatement {
    pub layer: TileLayer,
    pub result: String,
    pub x: String,
    pub y: String,
}

impl Default for GetBlockStatement {
    fn default() -> Self {
        GetBlockStatement { layer: TileLayer::block, result: "result".to_string(), x: "0".to_string(), y: "0".to_string() }
    }
}

impl LStatement for GetBlockStatement {
    stmt_io!("getblock", layer, result, x, y);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields_desc_after("getblock", table, " =", true, &self.result, set_str!(ctx, GetBlockStatement, result));
        let (c1, c2, layer0) = (ctx.clone(), ctx.clone(), self.layer);
        let tcolor = table.color();
        table.table_cons(move |t| {
            crate::logic::l_statement::select_button_default(
                t,
                Rc::new(move || c1.read::<GetBlockStatement, _>(|s| s.layer).unwrap_or(layer0)),
                Rc::new(|| TileLayer::all.to_vec()),
                Rc::new(move |o| {
                    c2.with::<GetBlockStatement, _>(|s| s.layer = o);
                }),
            )
            .size_wh(120.0, 40.0)
            .pad(4.0)
            .color(&tcolor);
        });
        fields_desc("getblock", table, "x", &self.x, set_str!(ctx, GetBlockStatement, x));
        fields_desc("getblock", table, "y", &self.y, set_str!(ctx, GetBlockStatement, y));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(GetBlockI::new(b.var(&self.x), b.var(&self.y), b.var(&self.result), self.layer)))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SetBlockStatement`
pub struct SetBlockStatement {
    pub layer: TileLayer,
    pub block: String,
    pub x: String,
    pub y: String,
    pub team: String,
    pub rotation: String,
}

impl Default for SetBlockStatement {
    fn default() -> Self {
        SetBlockStatement { layer: TileLayer::block, block: "@air".to_string(), x: "0".to_string(), y: "0".to_string(), team: "@derelict".to_string(), rotation: "0".to_string() }
    }
}

impl LStatement for SetBlockStatement {
    stmt_io!("setblock", layer, block, x, y, team, rotation);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetBlockI::new(b.var(&self.x), b.var(&self.y), b.var(&self.block), b.var(&self.team), b.var(&self.rotation), self.layer)))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SpawnUnitStatement`
pub struct SpawnUnitStatement {
    pub type_: String,
    pub x: String,
    pub y: String,
    pub rotation: String,
    pub team: String,
    pub result: String,
    pub effect: String,
}

impl Default for SpawnUnitStatement {
    fn default() -> Self {
        SpawnUnitStatement {
            type_: "@dagger".to_string(),
            x: "10".to_string(),
            y: "10".to_string(),
            rotation: "90".to_string(),
            team: "@sharded".to_string(),
            result: "result".to_string(),
            effect: "true".to_string(),
        }
    }
}

impl LStatement for SpawnUnitStatement {
    stmt_io!("spawn", type_, x, y, rotation, team, result, effect);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields_desc_after("spawnunit", table, "-spawn", true, &self.result, set_str!(ctx, SpawnUnitStatement, result));
        fields_desc("spawnunit", table, "type", &self.type_, set_str!(ctx, SpawnUnitStatement, type_));
        fields_desc("spawnunit", table, "x", &self.x, set_str!(ctx, SpawnUnitStatement, x));
        fields_desc("spawnunit", table, "y", &self.y, set_str!(ctx, SpawnUnitStatement, y));
        fields_desc("spawnunit", table, "team", &self.team, set_str!(ctx, SpawnUnitStatement, team));
        fields_desc("spawnunit", table, "angle", &self.rotation, set_str!(ctx, SpawnUnitStatement, rotation));
        fields_desc("spawnunit", table, "effect", &self.effect, set_str!(ctx, SpawnUnitStatement, effect));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SpawnUnitI::new(b.var(&self.type_), b.var(&self.x), b.var(&self.y), b.var(&self.rotation), b.var(&self.team), b.var(&self.result), b.var(&self.effect))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.FetchStatement`
pub struct FetchStatement {
    pub type_: FetchType,
    pub result: String,
    pub team: String,
    pub index: String,
    pub extra: String,
}

impl Default for FetchStatement {
    fn default() -> Self {
        FetchStatement { type_: FetchType::unit, result: "result".to_string(), team: "@sharded".to_string(), index: "0".to_string(), extra: "@conveyor".to_string() }
    }
}

impl LStatement for FetchStatement {
    stmt_io!("fetch", type_, result, team, index, extra);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(FetchI::new(self.type_, b.var(&self.result), b.var(&self.team), b.var(&self.extra), b.var(&self.index))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.ApplyStatusStatement`
pub struct ApplyStatusStatement {
    pub clear: bool,
    pub effect: String,
    pub unit: String,
    pub duration: String,
}

impl Default for ApplyStatusStatement {
    fn default() -> Self {
        ApplyStatusStatement {
            clear: false,
            effect: "@status-wet".to_string(),
            unit: "unit".to_string(),
            duration: "10".to_string(),
        }
    }
}

impl LStatement for ApplyStatusStatement {
    stmt_io!("status", clear, effect, unit, duration);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, th1) = (ctx.clone(), th.clone());
            table
                .button_style(
                    &bundle(if self.clear { "clear" } else { "apply" }),
                    Styles::logict(),
                    Some(Rc::new(move || {
                        c1.with::<ApplyStatusStatement, _>(|s| s.clear = !s.clear);
                        let c2 = c1.clone();
                        th1.with(|table| {
                            c2.read::<ApplyStatusStatement, _>(|s| s.build_ui(&c2, table));
                        });
                    })),
                )
                .size_wh(80.0, 40.0)
                .pad(4.0)
                .color(&table.color());
        }

        let tf = {
            let (c1, th1) = (ctx.clone(), th.clone());
            field(
                table,
                &self.effect,
                Rc::new(move |s| {
                    c1.with::<ApplyStatusStatement, _>(|st| st.effect = s);
                    let c2 = c1.clone();
                    th1.with(|table| {
                        c2.read::<ApplyStatusStatement, _>(|s| s.build_ui(&c2, table));
                    });
                }),
            )
            .width(240.0)
            .wrap()
            .get()
        };
        {
            let (ctx, th) = (ctx.clone(), th.clone());
            table
                .button_cons_style(
                    move |b| {
                        b.image(Some(Icon::pencilSmall()));
                        let (ctx, th, tf, bw) = (ctx.clone(), th.clone(), tf.clone(), Rc::downgrade(b));
                        b.clicked(Rc::new(move || {
                            let Some(b) = bw.upgrade() else { return };
                            let (ctx, th, tf) = (ctx.clone(), th.clone(), tf.clone());
                            show_select_table(
                                &b,
                                Rc::new(move |t, hide| {
                                    t.left();
                                    for status in Vars::content().status_effects() {
                                        if std::ptr::eq(status, crate::content::status_effects::StatusEffects::none()) {
                                            continue;
                                        }
                                        let u = crate::ctype::unlockable_content::UnlockableT::unlockable(status);
                                        let err = arc_core::core::Core::atlas().find("error");
                                        let icon: arc_core::scene::style::drawable::DrawableRef = match u.ui_icon.borrow().clone() {
                                            Some(r) if !(r.texture.as_ref().zip(err.texture.as_ref()).is_some_and(|(a, b)| Rc::ptr_eq(a, b)) && r.u == err.u && r.v == err.v) => Rc::new(arc_core::scene::style::texture_region_drawable::TextureRegionDrawable::new_region(&r)),
                                            _ => Icon::effect(),
                                        };
                                        let (ctx, th, tf, hide) = (ctx.clone(), th.clone(), tf.clone(), hide.clone());
                                        let name = u.name.clone();
                                        t.button_image_style_size(&u.localized_name.borrow(), icon, Styles::flatt(), Vars::iconSmall, Rc::new(move || {
                                            let v = format!("@status-{name}");
                                            ctx.with::<ApplyStatusStatement, _>(|s| s.effect = v.clone());
                                            let (c2, th2) = (ctx.clone(), th.clone());
                                            th2.with(|table| {
                                                c2.read::<ApplyStatusStatement, _>(|s| s.build_ui(&c2, table));
                                            });
                                            tf.set_text(Some(&v));
                                            hide();
                                        }))
                                        .size_wh(240.0, 40.0)
                                        .margin_left(5.0)
                                        .pad_left(-1.0)
                                        .row();
                                    }
                                }),
                            );
                        }));
                    },
                    Rc::new(Styles::logict().button.clone()),
                    Rc::new(|| {}),
                )
                .size(40.0)
                .pad_left(-2.0)
                .color(&table.color());
        }

        fields_desc("applystatus", table, "target", &self.unit, set_str!(ctx, ApplyStatusStatement, unit)).left();

        if !self.clear && !self.is_permanent() {
            fields_desc("applystatus", table, "seconds", &self.duration, set_str!(ctx, ApplyStatusStatement, duration)).left();
        }
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(ApplyEffectI::new(self.clear, b.var(&self.effect), b.var(&self.unit), b.var(&self.duration))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SpawnWaveStatement`
pub struct SpawnWaveStatement {
    pub x: String,
    pub y: String,
    pub natural: String,
}

impl Default for SpawnWaveStatement {
    fn default() -> Self {
        SpawnWaveStatement {
            x: "10".to_string(),
            y: "10".to_string(),
            natural: "false".to_string(),
        }
    }
}

impl LStatement for SpawnWaveStatement {
    stmt_io!("spawnwave", x, y, natural);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields_desc("spawnwave", table, "natural", &self.natural, set_str!(ctx, SpawnWaveStatement, natural));
        fields_desc("spawnwave", table, "x", &self.x, set_str!(ctx, SpawnWaveStatement, x));
        fields_desc("spawnwave", table, "y", &self.y, set_str!(ctx, SpawnWaveStatement, y));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SpawnWaveI::new(b.var(&self.natural), b.var(&self.x), b.var(&self.y))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.ExplosionStatement`
pub struct ExplosionStatement {
    pub team: String,
    pub x: String,
    pub y: String,
    pub radius: String,
    pub damage: String,
    pub air: String,
    pub ground: String,
    pub pierce: String,
    pub effect: String,
}

impl Default for ExplosionStatement {
    fn default() -> Self {
        ExplosionStatement {
            team: "@crux".to_string(),
            x: "0".to_string(),
            y: "0".to_string(),
            radius: "5".to_string(),
            damage: "50".to_string(),
            air: "true".to_string(),
            ground: "true".to_string(),
            pierce: "false".to_string(),
            effect: "true".to_string(),
        }
    }
}

impl LStatement for ExplosionStatement {
    stmt_io!("explosion", team, x, y, radius, damage, air, ground, pierce, effect);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields_desc("explosion", table, "team", &self.team, set_str!(ctx, ExplosionStatement, team));
        fields_desc("explosion", table, "x", &self.x, set_str!(ctx, ExplosionStatement, x));
        fields_desc("explosion", table, "y", &self.y, set_str!(ctx, ExplosionStatement, y));
        fields_desc("explosion", table, "radius", &self.radius, set_str!(ctx, ExplosionStatement, radius));
        fields_desc("explosion", table, "damage", &self.damage, set_str!(ctx, ExplosionStatement, damage));
        fields_desc("explosion", table, "air", &self.air, set_str!(ctx, ExplosionStatement, air));
        fields_desc("explosion", table, "ground", &self.ground, set_str!(ctx, ExplosionStatement, ground));
        fields_desc("explosion", table, "pierce", &self.pierce, set_str!(ctx, ExplosionStatement, pierce));
        fields_desc("explosion", table, "effect", &self.effect, set_str!(ctx, ExplosionStatement, effect));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(ExplosionI::new(b.var(&self.team), b.var(&self.x), b.var(&self.y), b.var(&self.radius), b.var(&self.damage), b.var(&self.air), b.var(&self.ground), b.var(&self.pierce), b.var(&self.effect))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SetFlagStatement`
pub struct SetFlagStatement {
    pub flag: String,
    pub value: String,
}

impl Default for SetFlagStatement {
    fn default() -> Self {
        SetFlagStatement {
            flag: "\"flag\"".to_string(),
            value: "true".to_string(),
        }
    }
}

impl LStatement for SetFlagStatement {
    stmt_io!("setflag", flag, value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        let width = if LCanvas::is_compact() { 100.0 } else { 190.0 };
        fields(table, &self.flag, set_str!(ctx, SetFlagStatement, flag)).width(width);
        table.add_str(" = ");
        fields(table, &self.value, set_str!(ctx, SetFlagStatement, value)).width(width);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetFlagI::new(b.var(&self.flag), b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.ControlStatement`
pub struct ControlStatement {
    pub type_: LAccess,
    pub target: String,
    pub p1: String,
    pub p2: String,
    pub p3: String,
    pub p4: String,
}

impl Default for ControlStatement {
    fn default() -> Self {
        ControlStatement { type_: LAccess::enabled, target: "block1".to_string(), p1: "0".to_string(), p2: "0".to_string(), p3: "0".to_string(), p4: "0".to_string() }
    }
}

impl LStatement for ControlStatement {
    stmt_io!("control", type_, target, p1, p2, p3, p4);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(ControlI::new(self.type_, b.var(&self.target), b.var(&self.p1), b.var(&self.p2), b.var(&self.p3), b.var(&self.p4))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::block()
    }
}

/// `LStatements.SetRateStatement`
pub struct SetRateStatement {
    pub amount: String,
}

impl Default for SetRateStatement {
    fn default() -> Self {
        SetRateStatement { amount: "10".to_string() }
    }
}

impl LStatement for SetRateStatement {
    stmt_io!("setrate", amount);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields_desc("setrate", table, "ipt = ", &self.amount, set_str!(ctx, SetRateStatement, amount));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetRateI::new(b.var(&self.amount))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::control()
    }
}

/// `LStatements.DrawStatement`
pub struct DrawStatement {
    pub type_: GraphicsType,
    pub x: String,
    pub y: String,
    pub p1: String,
    pub p2: String,
    pub p3: String,
    pub p4: String,
}

impl Default for DrawStatement {
    fn default() -> Self {
        DrawStatement { type_: GraphicsType::clear, x: "0".to_string(), y: "0".to_string(), p1: "0".to_string(), p2: "0".to_string(), p3: "0".to_string(), p4: "0".to_string() }
    }
}

impl LStatement for DrawStatement {
    stmt_io!("draw", type_, x, y, p1, p2, p3, p4);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn after_read(&mut self) {
        // 0 constant alpha for colors is not allowed
        if self.type_ == GraphicsType::color && self.p2 == "0" {
            self.p2 = "255".to_string();
        }

        if self.type_ == GraphicsType::print && crate::logic::l_statement::name_to_align_get(&self.p1).is_some() {
            self.p1 = format!("@{}", self.p1);
        }
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(DrawI::new(self.type_.ordinal() as i8, b.var(&self.x), b.var(&self.y), b.var(&self.p1), b.var(&self.p2), b.var(&self.p3), b.var(&self.p4))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::io()
    }
}

/// `LStatements.DrawFlushStatement`
pub struct DrawFlushStatement {
    pub target: String,
}

impl Default for DrawFlushStatement {
    fn default() -> Self {
        DrawFlushStatement { target: "display1".to_string() }
    }
}

impl LStatement for DrawFlushStatement {
    stmt_io!("drawflush", target);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("to")).pad_left(3.0);
        field(table, &self.target, set_str!(ctx, DrawFlushStatement, target));
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(DrawFlushI::new(b.var(&self.target))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::block()
    }
}

/// `LStatements.QueryStatement`
pub struct QueryStatement {
    pub shape: QueryShape,
    pub type_: QueryType,
    pub team: String,
    pub x: String,
    pub y: String,
    pub w: String,
    pub h: String,
}

impl Default for QueryStatement {
    fn default() -> Self {
        QueryStatement { shape: QueryShape::circle, type_: QueryType::unit, team: "null".to_string(), x: "0".to_string(), y: "0".to_string(), w: "10".to_string(), h: "10".to_string() }
    }
}

impl LStatement for QueryStatement {
    stmt_io!("query", shape, type_, team, x, y, w, h);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, th1) = (ctx.clone(), th.clone());
            table
                .button_style(
                    &if self.shape == QueryShape::circle { bundle("circle") } else { bundle("rect") },
                    Styles::logict(),
                    Some(Rc::new(move || {
                        c1.with::<QueryStatement, _>(|s| s.shape = if s.shape == QueryShape::circle { QueryShape::rect } else { QueryShape::circle });
                        let c2 = c1.clone();
                        th1.with(|table| {
                            c2.read::<QueryStatement, _>(|s| s.build_ui(&c2, table));
                        });
                    })),
                )
                .size_wh(80.0, 40.0)
                .pad(4.0)
                .color(&table.color());
        }
        {
            let (c1, c2, th1, ty) = (ctx.clone(), ctx.clone(), th.clone(), self.type_);
            crate::logic::l_statement::select_button(
                table,
                Rc::new(move || c1.read::<QueryStatement, _>(|s| s.type_).unwrap_or(ty)),
                Rc::new(|| QueryType::queryable.to_vec()),
                Rc::new(move |o| {
                    c2.with::<QueryStatement, _>(|s| s.type_ = o);
                    let c3 = c2.clone();
                    th1.with(|table| {
                        c3.read::<QueryStatement, _>(|s| s.build_ui(&c3, table));
                    });
                }),
                4,
                Rc::new(|c| {
                    c.width(100.0);
                }),
            )
            .size_wh(100.0, 40.0)
            .pad(4.0)
            .color(&table.color());
        }

        fields_desc("query", table, "team", &self.team, set_str!(ctx, QueryStatement, team));
        fields_desc("query", table, "x", &self.x, set_str!(ctx, QueryStatement, x));
        fields_desc("query", table, "y", &self.y, set_str!(ctx, QueryStatement, y));

        if self.shape == QueryShape::circle {
            fields_desc("query", table, "radius", &self.w, set_str!(ctx, QueryStatement, w));
        } else {
            fields_desc("query", table, "width", &self.w, set_str!(ctx, QueryStatement, w));
            fields_desc("query", table, "height", &self.h, set_str!(ctx, QueryStatement, h));
        }
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(QueryI::new(self.shape, self.type_, b.var(&self.team), b.var(&self.x), b.var(&self.y), b.var(&self.w), b.var(&self.h))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SpawnBulletStatement`
pub struct SpawnBulletStatement {
    pub result: String,
    pub from: String,
    pub index: String,
    pub x: String,
    pub y: String,
    pub rotation: String,
    pub team: String,
    pub owner: String,
    pub damage: String,
    pub velocity_scl: String,
    pub life_scl: String,
    pub aim_x: String,
    pub aim_y: String,
}

impl Default for SpawnBulletStatement {
    fn default() -> Self {
        let d = |s: &str| s.to_string();
        SpawnBulletStatement {
            result: d("result"),
            from: d("@dagger"),
            index: d("0"),
            x: d("x"),
            y: d("y"),
            rotation: d("angle"),
            team: d("null"),
            owner: d("null"),
            damage: d("-1"),
            velocity_scl: d("1"),
            life_scl: d("1"),
            aim_x: d("-1"),
            aim_y: d("-1"),
        }
    }
}

impl LStatement for SpawnBulletStatement {
    stmt_io!("bullet", result, from, index, x, y, rotation, team, owner, damage, velocity_scl, life_scl, aim_x, aim_y);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields_desc_after("spawnbullet", table, "-bullet", true, &self.result, set_str!(ctx, SpawnBulletStatement, result));
        fields_desc("spawnbullet", table, "from", &self.from, set_str!(ctx, SpawnBulletStatement, from));
        fields_desc("spawnbullet", table, "index", &self.index, set_str!(ctx, SpawnBulletStatement, index));
        fields_desc("spawnbullet", table, "x", &self.x, set_str!(ctx, SpawnBulletStatement, x));
        fields_desc("spawnbullet", table, "y", &self.y, set_str!(ctx, SpawnBulletStatement, y));
        fields_desc("spawnbullet", table, "rotation", &self.rotation, set_str!(ctx, SpawnBulletStatement, rotation));
        fields_desc("spawnbullet", table, "team", &self.team, set_str!(ctx, SpawnBulletStatement, team));
        fields_desc("spawnbullet", table, "owner", &self.owner, set_str!(ctx, SpawnBulletStatement, owner));
        fields_desc("spawnbullet", table, "damage", &self.damage, set_str!(ctx, SpawnBulletStatement, damage));
        fields_desc("spawnbullet", table, "velocityScl", &self.velocity_scl, set_str!(ctx, SpawnBulletStatement, velocity_scl));
        fields_desc("spawnbullet", table, "lifeScl", &self.life_scl, set_str!(ctx, SpawnBulletStatement, life_scl));
        fields_desc("spawnbullet", table, "aimX", &self.aim_x, set_str!(ctx, SpawnBulletStatement, aim_x));
        fields_desc("spawnbullet", table, "aimY", &self.aim_y, set_str!(ctx, SpawnBulletStatement, aim_y));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SpawnBulletI::new(
            b.var(&self.result),
            b.var(&self.from),
            b.var(&self.index),
            b.var(&self.x),
            b.var(&self.y),
            b.var(&self.rotation),
            b.var(&self.team),
            b.var(&self.owner),
            b.var(&self.damage),
            b.var(&self.velocity_scl),
            b.var(&self.life_scl),
            b.var(&self.aim_x),
            b.var(&self.aim_y),
        )))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SetRuleStatement`
pub struct SetRuleStatement {
    pub rule: LogicRule,
    pub value: String,
    pub p1: String,
    pub p2: String,
    pub p3: String,
    pub p4: String,
}

impl Default for SetRuleStatement {
    fn default() -> Self {
        SetRuleStatement {
            rule: LogicRule::waveSpacing,
            value: "10".to_string(),
            p1: "0".to_string(),
            p2: "0".to_string(),
            p3: "100".to_string(),
            p4: "100".to_string(),
        }
    }
}

impl LStatement for SetRuleStatement {
    stmt_io!("setrule", rule, value, p1, p2, p3, p4);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetRuleI::new(self.rule, b.var(&self.value), b.var(&self.p1), b.var(&self.p2), b.var(&self.p3), b.var(&self.p4))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.FlushMessageStatement`
pub struct FlushMessageStatement {
    pub type_: MessageType,
    pub duration: String,
    pub out_success: String,
}

impl Default for FlushMessageStatement {
    fn default() -> Self {
        FlushMessageStatement {
            type_: MessageType::announce,
            duration: "3".to_string(),
            out_success: "@wait".to_string(),
        }
    }
}

impl LStatement for FlushMessageStatement {
    stmt_io!("message", type_, duration, out_success);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, c2, ty, th1) = (ctx.clone(), ctx.clone(), self.type_, th.clone());
            crate::logic::l_statement::select_button_wrap(
                table,
                Rc::new(move || c1.read::<FlushMessageStatement, _>(|s| s.type_).unwrap_or(ty)),
                Rc::new(|| MessageType::all.to_vec()),
                Rc::new(move |o| {
                    c2.with::<FlushMessageStatement, _>(|s| s.type_ = o);
                    let c3 = c2.clone();
                    th1.with(|table| {
                        c3.read::<FlushMessageStatement, _>(|s| s.build_ui(&c3, table));
                    });
                }),
                2,
                Rc::new(|c| {
                    c.width(150.0);
                }),
            )
            .size_wh(160.0, 40.0)
            .pad_left(2.0)
            .color(&table.color());
        }

        if LCanvas::is_compact() {
            table.add_empty().width(200.0);
        }

        if matches!(self.type_, MessageType::announce | MessageType::toast) {
            fields_desc("flushmessage", table, "duration", &self.duration, set_str!(ctx, FlushMessageStatement, duration));
        }

        fields_desc("flushmessage", table, "success", &self.out_success, set_str!(ctx, FlushMessageStatement, out_success));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(FlushMessageI::new(self.type_, b.var(&self.duration), b.var(&self.out_success))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SyncStatement`
pub struct SyncStatement {
    pub variable: String,
}

impl Default for SyncStatement {
    fn default() -> Self {
        SyncStatement {
            variable: "var".to_string(),
        }
    }
}

impl LStatement for SyncStatement {
    stmt_io!("sync", variable);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        fields(table, &self.variable, set_str!(ctx, SyncStatement, variable)).width(190.0);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SyncI::new(b.var(&self.variable))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SetPropStatement`
pub struct SetPropStatement {
    pub type_: String,
    pub of: String,
    pub value: String,
}

impl Default for SetPropStatement {
    fn default() -> Self {
        SetPropStatement {
            type_: "@copper".to_string(),
            of: "block1".to_string(),
            value: "0".to_string(),
        }
    }
}

impl LStatement for SetPropStatement {
    stmt_io!("setprop", type_, of, value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str(&bundle("set")).pad_left(6.0);
        let tf = field(table, &self.type_, set_str!(ctx, SetPropStatement, type_)).pad_right(0.0).get();

        let selected = Rc::new(std::cell::Cell::new(0usize));
        let (ctx3, tf3) = (ctx.clone(), tf.clone());
        table
            .button_cons_style(
                move |b| {
                    b.image(Some(Icon::pencilSmall()));
                    let (ctx4, tf4, sel, bw) = (ctx3.clone(), tf3.clone(), selected.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (ctx5, tf5, sel) = (ctx4.clone(), tf4.clone(), sel.clone());
                        show_select_table(
                            &b,
                            Rc::new(move |t, hide| {
                                let pick: Rc<dyn Fn(String)> = {
                                    let (ctx6, tf6) = (ctx5.clone(), tf5.clone());
                                    Rc::new(move |text: String| {
                                        tf6.set_text(Some(&text));
                                        ctx6.with::<SetPropStatement, _>(|s| s.type_ = text);
                                    })
                                };
                                let entries_i = crate::logic::l_statement::content_entries(Vars::content().items(), |item| !crate::ctype::unlockable_content::UnlockableExt::is_hidden(item));
                                let entries_l = crate::logic::l_statement::unlocked_entries(Vars::content().liquids(), |_| true);

                                let grid = |entries: Vec<(arc_core::graphics::g2d::texture_region::TextureRegion, String)>| {
                                    let (pick, hide) = (pick.clone(), hide.clone());
                                    Table::create_cons(move |i| {
                                        i.left();
                                        let mut c = 0;
                                        crate::logic::l_statement::icon_grid(i, &entries, pick.clone(), hide.clone(), &mut c);
                                    })
                                };
                                let tables = vec![
                                    grid(entries_i),
                                    grid(entries_l),
                                    {
                                        let (pick, hide) = (pick.clone(), hide.clone());
                                        Table::create_cons(move |i| {
                                            i.left();
                                            crate::logic::l_statement::status_buttons(i, true, pick.clone(), hide.clone());
                                        })
                                    },
                                    {
                                        let (pick, hide) = (pick.clone(), hide.clone());
                                        Table::create_cons(move |i| {
                                            crate::logic::l_statement::property_buttons(i, LAccess::settable.to_vec(), pick.clone(), hide.clone());
                                        })
                                    },
                                ];
                                crate::logic::l_statement::tabbed_popup(t, sel.clone(), vec![Icon::r#box(), Icon::liquid(), Icon::effect(), Icon::tree()], tables);
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size(40.0)
            .pad_left(-1.0)
            .color(&table.color());

        param("setprop", &table.add_str(&bundle("of")));

        field(table, &self.of, set_str!(ctx, SetPropStatement, of)).width(if LCanvas::is_compact() { 170.0 } else { 180.0 });

        table.add_str(&bundle("to"));

        field(table, &self.value, set_str!(ctx, SetPropStatement, value)).width(if LCanvas::is_compact() { 170.0 } else { 180.0 });
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetPropI::new(b.var(&self.type_), b.var(&self.of), b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.EffectStatement`
pub struct EffectStatement {
    pub type_: String,
    pub x: String,
    pub y: String,
    pub sizerot: String,
    pub color: String,
    pub data: String,
}

impl Default for EffectStatement {
    fn default() -> Self {
        EffectStatement {
            type_: "warn".to_string(),
            x: "0".to_string(),
            y: "0".to_string(),
            sizerot: "2".to_string(),
            color: "%ffaaff".to_string(),
            data: "".to_string(),
        }
    }
}

impl LStatement for EffectStatement {
    stmt_io!("effect", type_, x, y, sizerot, color, data);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, th1, t0) = (ctx.clone(), th.clone(), self.type_.clone());
            table
                .button_cons_style(
                    move |b| {
                        let c2 = c1.clone();
                        let t0 = t0.clone();
                        b.label(Rc::new(move || bundle(&c2.read::<EffectStatement, _>(|s| s.type_.clone()).unwrap_or(t0.clone())))).grow_x().wrap().label_align(Align::center);
                        let (c3, th3) = (c1.clone(), th1.clone());
                        b.clicked(Rc::new(move || {
                            let (c4, th4) = (c3.clone(), th3.clone());
                            if let Some(e) = Vars::ui().effects.borrow().as_ref() {
                                e.show_listener(Rc::new(move |entry| {
                                    c4.with::<EffectStatement, _>(|s| s.type_ = entry.name.clone());
                                    let c5 = c4.clone();
                                    th4.with(|table| {
                                        c5.read::<EffectStatement, _>(|s| s.build_ui(&c5, table));
                                    });
                                }));
                            }
                        }));
                    },
                    Rc::new(Styles::logict().button.clone()),
                    Rc::new(|| {}),
                )
                .size_wh(150.0, 40.0)
                .margin(5.0)
                .pad(4.0)
                .color(&table.color())
                .colspan(2);
        }

        if LCanvas::is_compact() {
            table.add_empty().width(200.0);
        }

        let entry = crate::logic::logic_fx::LogicFx::get(&self.type_);

        fields_desc("effect", table, "x", &self.x, set_str!(ctx, EffectStatement, x));
        fields_desc("effect", table, "y", &self.y, set_str!(ctx, EffectStatement, y));

        if let Some(entry) = entry {
            if entry.color {
                fields_desc("effect", table, "color", &self.color, set_str!(ctx, EffectStatement, color)).width(120.0);
                let (c2, th2) = (ctx.clone(), th.clone());
                col(
                    table,
                    &self.color,
                    Rc::new(move |res| {
                        let text = res.to_string();
                        c2.with::<EffectStatement, _>(|s| s.color = format!("%{}", &text[..if res.a >= 1.0 { 6 } else { 8 }]));
                        let c3 = c2.clone();
                        th2.with(|table| {
                            c3.read::<EffectStatement, _>(|s| s.build_ui(&c3, table));
                        });
                    }),
                );
            }

            if entry.size || entry.rotate {
                fields_desc("effect", table, if entry.size { "size" } else { "rotation" }, &self.sizerot, set_str!(ctx, EffectStatement, sizerot));
            }

            if entry.data {
                fields_desc("effect", table, "data", &self.data, set_str!(ctx, EffectStatement, data));
            }
        }
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(EffectI::new(crate::logic::logic_fx::LogicFx::get(&self.type_), b.var(&self.x), b.var(&self.y), b.var(&self.sizerot), b.var(&self.color), b.var(&self.data))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.ClientDataStatement`
pub struct ClientDataStatement {
    pub channel: String,
    pub value: String,
    pub reliable: String,
}

impl Default for ClientDataStatement {
    fn default() -> Self {
        ClientDataStatement { channel: "\"frog\"".to_string(), value: "\"bar\"".to_string(), reliable: "0".to_string() }
    }
}

impl LStatement for ClientDataStatement {
    stmt_io!("clientdata", channel, value, reliable);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.add_str("send ");
        fields(table, &self.value, set_str!(ctx, ClientDataStatement, value));
        table.add_str(" on ");
        fields(table, &self.channel, set_str!(ctx, ClientDataStatement, channel));
        table.add_str(", reliable ");
        fields(table, &self.reliable, set_str!(ctx, ClientDataStatement, reliable));
    }

    fn hidden(&self) -> bool {
        true
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        if !crate::vars::Vars::state().rules.allow_logic_data {
            return None;
        }
        Some(Rc::new(ClientDataI::new(b.var(&self.channel), b.var(&self.value), b.var(&self.reliable))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.CutsceneStatement`
pub struct CutsceneStatement {
    pub action: CutsceneAction,
    pub p1: String,
    pub p2: String,
    pub p3: String,
    pub p4: String,
}

impl Default for CutsceneStatement {
    fn default() -> Self {
        CutsceneStatement {
            action: CutsceneAction::pan,
            p1: "100".to_string(),
            p2: "100".to_string(),
            p3: "0.06".to_string(),
            p4: "0".to_string(),
        }
    }
}

impl LStatement for CutsceneStatement {
    stmt_io!("cutscene", action, p1, p2, p3, p4);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(CutsceneI::new(self.action, b.var(&self.p1), b.var(&self.p2), b.var(&self.p3), b.var(&self.p4))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.PlaySoundStatement`
pub struct PlaySoundStatement {
    pub positional: bool,
    pub id: String,
    pub volume: String,
    pub pitch: String,
    pub pan: String,
    pub x: String,
    pub y: String,
    pub limit: String,
}

impl Default for PlaySoundStatement {
    fn default() -> Self {
        PlaySoundStatement {
            positional: false,
            id: "@sfx-shoot".to_string(),
            volume: "1".to_string(),
            pitch: "1".to_string(),
            pan: "0".to_string(),
            x: "@thisx".to_string(),
            y: "@thisy".to_string(),
            limit: "true".to_string(),
        }
    }
}

impl LStatement for PlaySoundStatement {
    stmt_io!("playsound", positional, id, volume, pitch, pan, x, y, limit);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, th1) = (ctx.clone(), th.clone());
            table
                .button_style(
                    &bundle(if self.positional { "positional" } else { "global" }),
                    Styles::logict(),
                    Some(Rc::new(move || {
                        c1.with::<PlaySoundStatement, _>(|s| s.positional = !s.positional);
                        let c2 = c1.clone();
                        th1.with(|table| {
                            c2.read::<PlaySoundStatement, _>(|s| s.build_ui(&c2, table));
                        });
                    })),
                )
                .size_wh(160.0, 40.0)
                .pad(4.0)
                .color(&table.color());
        }
        {
            let (ctx2, th2, id, tcolor) = (ctx.clone(), th.clone(), self.id.clone(), table.color());
            table.table_cons(move |t| {
                t.set_color(&tcolor);
                field(t, &id, set_str!(ctx2, PlaySoundStatement, id)).pad_right(0.0);
                let (ctx3, th3) = (ctx2.clone(), th2.clone());
                t.button_cons_style(
                    move |b| {
                        b.image(Some(Icon::pencilSmall()));
                        let (ctx4, th4, bw) = (ctx3.clone(), th3.clone(), Rc::downgrade(b));
                        b.clicked(Rc::new(move || {
                            if let Some(b) = bw.upgrade() {
                                PlaySoundStatement::show_sound_select(&b, &ctx4, &th4);
                            }
                        }));
                    },
                    Rc::new(Styles::logict().button.clone()),
                    Rc::new(|| {}),
                )
                .size(40.0)
                .color(&tcolor)
                .left()
                .pad_left(-1.0);
            });
        }

        fields_desc("playsound", table, &bundle("volume"), &self.volume, set_str!(ctx, PlaySoundStatement, volume));
        fields_desc("playsound", table, &bundle("pitch"), &self.pitch, set_str!(ctx, PlaySoundStatement, pitch));

        if self.positional {
            fields_desc("playsound", table, "x", &self.x, set_str!(ctx, PlaySoundStatement, x));
            fields_desc("playsound", table, "y", &self.y, set_str!(ctx, PlaySoundStatement, y));
        } else {
            fields_desc("playsound", table, &bundle("pan"), &self.pan, set_str!(ctx, PlaySoundStatement, pan));
        }

        fields_desc("playsound", table, &bundle("limit"), &self.limit, set_str!(ctx, PlaySoundStatement, limit));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(PlaySoundI::new(self.positional, b.var(&self.id), b.var(&self.volume), b.var(&self.pitch), b.var(&self.pan), b.var(&self.x), b.var(&self.y), b.var(&self.limit))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.PlayMusicStatement`
pub struct PlayMusicStatement {
    pub name: String,
    pub interrupt: String,
}

impl Default for PlayMusicStatement {
    fn default() -> Self {
        PlayMusicStatement {
            name: "\"game1\"".to_string(),
            interrupt: "true".to_string(),
        }
    }
}

impl LStatement for PlayMusicStatement {
    stmt_io!("playmusic", name, interrupt);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        let width = if LCanvas::is_compact() { 100.0 } else { 190.0 };
        fields_desc("playmusic", table, "music", &self.name, set_str!(ctx, PlayMusicStatement, name)).width(width);
        fields_desc("playmusic", table, "interrupt", &self.interrupt, set_str!(ctx, PlayMusicStatement, interrupt)).width(width);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(PlayMusicI::new(b.var(&self.name), b.var(&self.interrupt))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.LocalePrintStatement`
pub struct LocalePrintStatement {
    pub value: String,
}

impl Default for LocalePrintStatement {
    fn default() -> Self {
        LocalePrintStatement {
            value: "\"name\"".to_string(),
        }
    }
}

impl LStatement for LocalePrintStatement {
    stmt_io!("localeprint", value);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.value, set_str!(ctx, LocalePrintStatement, value)).width(LCanvas::get_target_width() - Scl::scl(20.0)).pad_right(3.0);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(LocalePrintI::new(b.var(&self.value))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.WeatherSenseStatement`
pub struct WeatherSenseStatement {
    pub to: String,
    pub weather: String,
}

impl Default for WeatherSenseStatement {
    fn default() -> Self {
        WeatherSenseStatement {
            to: "result".to_string(),
            weather: "@rain".to_string(),
        }
    }
}

impl LStatement for WeatherSenseStatement {
    stmt_io!("weathersense", to, weather);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        field(table, &self.to, set_str!(ctx, WeatherSenseStatement, to));

        table.add_str(" = ");

        table.add_str(&bundle("weather"));

        let tf = field(table, &self.weather, set_str!(ctx, WeatherSenseStatement, weather)).pad_right(0.0).get();
        let (ctx2, tf2) = (ctx.clone(), tf.clone());
        table
            .button_cons_style(
                move |b| {
                    b.image(Some(Icon::pencilSmall()));
                    let (ctx3, tf3, bw) = (ctx2.clone(), tf2.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (ctx4, tf4) = (ctx3.clone(), tf3.clone());
                        show_select_table(
                            &b,
                            Rc::new(move |t, hide| {
                                t.row();
                                let (ctx5, tf5, hide) = (ctx4.clone(), tf4.clone(), hide.clone());
                                t.table_cons(move |i| {
                                    i.left();
                                    let mut c = 0;
                                    for w in Vars::content().get_by(crate::ctype::content_type::ContentType::weather).iter() {
                                        let name = w.as_mappable().expect("name").name.clone();
                                        let (ctx6, tf6, hide) = (ctx5.clone(), tf5.clone(), hide.clone());
                                        let n2 = name.clone();
                                        i.button_style(&bundle(&name), Styles::flatt(), Some(Rc::new(move || {
                                            let v = format!("@{n2}");
                                            ctx6.with::<WeatherSenseStatement, _>(|s| s.weather = v.clone());
                                            tf6.set_text(Some(&v));
                                            hide();
                                        })))
                                        .height(40.0)
                                        .uniform_x()
                                        .wrap_label(false)
                                        .grow_x();
                                        c += 1;
                                        if c % 2 == 0 {
                                            i.row();
                                        }
                                    }
                                })
                                .left();
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size(40.0)
            .pad_left(-1.0)
            .color(&table.color());
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SenseWeatherI::new(b.var(&self.weather), b.var(&self.to))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.WeatherSetStatement`
pub struct WeatherSetStatement {
    pub weather: String,
    pub state: String,
}

impl Default for WeatherSetStatement {
    fn default() -> Self {
        WeatherSetStatement {
            weather: "@rain".to_string(),
            state: "true".to_string(),
        }
    }
}

impl LStatement for WeatherSetStatement {
    stmt_io!("weatherset", weather, state);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        let tf = field(table, &self.weather, set_str!(ctx, WeatherSetStatement, weather)).pad_right(0.0).get();
        let (ctx2, tf2) = (ctx.clone(), tf.clone());
        table
            .button_cons_style(
                move |b| {
                    b.image(Some(Icon::pencilSmall()));
                    let (ctx3, tf3, bw) = (ctx2.clone(), tf2.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (ctx4, tf4) = (ctx3.clone(), tf3.clone());
                        show_select_table(
                            &b,
                            Rc::new(move |t, hide| {
                                t.row();
                                let (ctx5, tf5, hide) = (ctx4.clone(), tf4.clone(), hide.clone());
                                t.table_cons(move |i| {
                                    i.left();
                                    let mut c = 0;
                                    for w in Vars::content().get_by(crate::ctype::content_type::ContentType::weather).iter() {
                                        let name = w.as_mappable().expect("name").name.clone();
                                        let (ctx6, tf6, hide) = (ctx5.clone(), tf5.clone(), hide.clone());
                                        let n2 = name.clone();
                                        i.button_style(&bundle(&name), Styles::flatt(), Some(Rc::new(move || {
                                            let v = format!("@{n2}");
                                            ctx6.with::<WeatherSetStatement, _>(|s| s.weather = v.clone());
                                            tf6.set_text(Some(&v));
                                            hide();
                                        })))
                                        .height(40.0)
                                        .uniform_x()
                                        .wrap_label(false)
                                        .grow_x();
                                        c += 1;
                                        if c % 2 == 0 {
                                            i.row();
                                        }
                                    }
                                })
                                .left();
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size(40.0)
            .pad_left(-1.0)
            .color(&table.color());

        fields_desc("weatherset", table, "state", &self.state, set_str!(ctx, WeatherSetStatement, state));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetWeatherI::new(b.var(&self.weather), b.var(&self.state))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.SetMarkerStatement`
pub struct SetMarkerStatement {
    pub type_: LMarkerControl,
    pub id: String,
    pub p1: String,
    pub p2: String,
    pub p3: String,
}

impl Default for SetMarkerStatement {
    fn default() -> Self {
        SetMarkerStatement { type_: LMarkerControl::pos, id: "0".to_string(), p1: "0".to_string(), p2: "0".to_string(), p3: "0".to_string() }
    }
}

impl LStatement for SetMarkerStatement {
    stmt_io!("setmarker", type_, id, p1, p2, p3);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        self.rebuild(ctx, table);
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(SetMarkerI::new(self.type_, b.var(&self.id), b.var(&self.p1), b.var(&self.p2), b.var(&self.p3))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}

/// `LStatements.MakeMarkerStatement`
pub struct MakeMarkerStatement {
    pub type_: String,
    pub id: String,
    pub x: String,
    pub y: String,
    pub replace: String,
}

impl Default for MakeMarkerStatement {
    fn default() -> Self {
        MakeMarkerStatement { type_: "shape".to_string(), id: "0".to_string(), x: "0".to_string(), y: "0".to_string(), replace: "true".to_string() }
    }
}

impl LStatement for MakeMarkerStatement {
    stmt_io!("makemarker", type_, id, x, y, replace);

    fn build_ui(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        {
            let (c1, c2, t0, th1) = (ctx.clone(), ctx.clone(), self.type_.clone(), th.clone());
            crate::logic::l_statement::select_button(
                table,
                Rc::new(move || c1.read::<MakeMarkerStatement, _>(|s| s.type_.clone()).unwrap_or(t0.clone())),
                Rc::new(crate::game::map_objectives::MapObjectives::all_marker_type_names),
                Rc::new(move |t| {
                    c2.with::<MakeMarkerStatement, _>(|s| s.type_ = t);
                    let c3 = c2.clone();
                    th1.with(|table| {
                        c3.read::<MakeMarkerStatement, _>(|s| s.build_ui(&c3, table));
                    });
                }),
                2,
                Rc::new(|c| {
                    c.size_wh(160.0, 50.0);
                }),
            )
            .size_wh(180.0, 40.0)
            .color(&table.color())
            .left()
            .pad_left(2.0);
        }

        fields_desc("makemarker", table, "id", &self.id, set_str!(ctx, MakeMarkerStatement, id));
        fields_desc("makemarker", table, "x", &self.x, set_str!(ctx, MakeMarkerStatement, x));
        fields_desc("makemarker", table, "y", &self.y, set_str!(ctx, MakeMarkerStatement, y));
        fields_desc("makemarker", table, &bundle("replace"), &self.replace, set_str!(ctx, MakeMarkerStatement, replace));
    }

    fn privileged(&self) -> bool {
        true
    }

    fn build(&self, b: &LAssembler) -> Option<Rc<dyn LInstruction>> {
        Some(Rc::new(MakeMarkerI::new(self.type_.clone(), b.var(&self.id), b.var(&self.x), b.var(&self.y), b.var(&self.replace))))
    }

    fn category(&self) -> &'static LCategory {
        LCategory::world()
    }
}


// ---------------------------------------------------------------------------------------------------------------
// the editor UI of the statements with a `rebuild`

macro_rules! rebuild_closure {
    ($ctx:expr, $th:expr, $t:ty) => {{
        let (ctx, th) = ($ctx.clone(), $th.clone());
        move || {
            let ctx2 = ctx.clone();
            th.with(|table| {
                ctx.read::<$t, _>(|s| s.rebuild(&ctx2, table));
            });
        }
    }};
}

impl ControlStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);

        table.left();

        table.add_str(&bundle("set")).pad_left(3.0);

        {
            let (ctx, th) = (ctx.clone(), th.clone());
            let ty = self.type_;
            table
                .button_cons_style(
                    move |b| {
                        let ctx2 = ctx.clone();
                        b.label(Rc::new(move || ctx2.read::<ControlStatement, _>(|s| crate::logic::l_statement::bundle_enum("LAccess", s.type_.name(), None)).unwrap_or_default())).label_align(Align::center).grow().wrap();
                        let (ctx, th, bw) = (ctx.clone(), th.clone(), Rc::downgrade(b));
                        b.clicked(Rc::new(move || {
                            let Some(b) = bw.upgrade() else { return };
                            let (ctx, th) = (ctx.clone(), th.clone());
                            show_select(
                                &b,
                                &LAccess::controls(),
                                &ctx.read::<ControlStatement, _>(|s| s.type_).unwrap_or(ty),
                                Rc::new(move |t| {
                                    ctx.with::<ControlStatement, _>(|s| s.type_ = t);
                                    rebuild_closure!(ctx, th, ControlStatement)();
                                }),
                                2,
                                Rc::new(|c| {
                                    c.size_wh(110.0, 50.0);
                                }),
                            );
                        }));
                    },
                    Rc::new(Styles::logict().button.clone()),
                    Rc::new(|| {}),
                )
                .size_wh(110.0, 40.0)
                .color(&table.color())
                .left()
                .pad_left(2.0);
        }

        param("control", &table.add_str(&bundle("of")));

        field(table, &self.target, set_str!(ctx, ControlStatement, target));

        // Q: why don't you just use arrays for this?
        // A: arrays aren't as easy to serialize so the code generator doesn't handle them
        let params = self.type_.params();
        for (i, p) in params.iter().enumerate() {
            let value = match i {
                0 => &self.p1,
                1 => &self.p2,
                2 => &self.p3,
                _ => &self.p4,
            };
            let c = ctx.clone();
            let setter: Rc<dyn Fn(String)> = Rc::new(move |v| {
                c.with::<ControlStatement, _>(|s| match i {
                    0 => s.p1 = v,
                    1 => s.p2 = v,
                    2 => s.p3 = v,
                    _ => s.p4 = v,
                });
            });
            fields_desc_after("control", table, p, params.len() > 1 && LCanvas::is_compact(), value, setter);
        }
    }
}

impl DrawStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);

        table.left();

        {
            let (ctx, th) = (ctx.clone(), th.clone());
            let ty = self.type_;
            table
                .button_cons_style(
                    move |b| {
                        let ctx2 = ctx.clone();
                        b.label(Rc::new(move || ctx2.read::<DrawStatement, _>(|s| crate::logic::l_statement::bundle_enum("GraphicsType", s.type_.name(), None)).unwrap_or_default()));
                        let (ctx, th, bw) = (ctx.clone(), th.clone(), Rc::downgrade(b));
                        b.clicked(Rc::new(move || {
                            let Some(b) = bw.upgrade() else { return };
                            let (ctx, th) = (ctx.clone(), th.clone());
                            show_select(
                                &b,
                                GraphicsType::all,
                                &ctx.read::<DrawStatement, _>(|s| s.type_).unwrap_or(ty),
                                Rc::new(move |t| {
                                    ctx.with::<DrawStatement, _>(|s| {
                                        s.type_ = t;
                                        if s.type_ == GraphicsType::color {
                                            s.p2 = "255".to_string();
                                        }

                                        if s.type_ == GraphicsType::image {
                                            s.p1 = "@copper".to_string();
                                            s.p2 = "32".to_string();
                                            s.p3 = "0".to_string();
                                        }

                                        if s.type_ == GraphicsType::print {
                                            s.p1 = "@bottomLeft".to_string();
                                        }
                                    });

                                    rebuild_closure!(ctx, th, DrawStatement)();
                                }),
                                2,
                                Rc::new(|c| {
                                    c.size_wh(120.0, 50.0);
                                }),
                            );
                        }));
                    },
                    Rc::new(Styles::logict().button.clone()),
                    Rc::new(|| {}),
                )
                .size_wh(120.0, 40.0)
                .color(&table.color())
                .left()
                .pad_left(2.0);
        }

        if LCanvas::is_compact() {
            table.add_empty().width(200.0);
        }

        let fs = |desc: &str, value: &str, setter: Rc<dyn Fn(String)>| fields_desc("draw", table, desc, value, setter);
        macro_rules! f {
            ($d:expr, $v:ident) => {
                fs($d, &self.$v, set_str!(ctx, DrawStatement, $v))
            };
        }

        use GraphicsType as G;
        match self.type_ {
            G::clear => {
                f!("r", x);
                f!("g", y);
                f!("b", p1);
            }
            G::color => {
                f!("r", x);
                f!("g", y);
                f!("b", p1);
                f!("a", p2);
            }
            G::col => {
                f!("color", x).width(144.0);
                let (c2, th2) = (ctx.clone(), th.clone());
                col(
                    table,
                    &self.x,
                    Rc::new(move |res| {
                        let text = res.to_string();
                        let len = if res.a >= 1.0 { 6 } else { 8 };
                        c2.with::<DrawStatement, _>(|s| s.x = format!("%{}", &text[..len]));
                        // `build(table)`
                        let (c3, th3) = (c2.clone(), th2.clone());
                        th3.with(|t| {
                            c3.read::<DrawStatement, _>(|s| s.rebuild(&c3, t));
                        });
                    }),
                );
            }
            G::stroke => {
                table.add_empty().width(4.0);
                crate::logic::l_statement::fields(table, &self.x, set_str!(ctx, DrawStatement, x));
            }
            G::line => {
                f!("x", x);
                f!("y", y);
                f!("x2", p1);
                f!("y2", p2);
            }
            G::rect | G::lineRect => {
                f!("x", x);
                f!("y", y);
                f!("width", p1);
                f!("height", p2);
            }
            G::poly | G::linePoly => {
                f!("x", x);
                f!("y", y);
                f!("sides", p1);
                f!("radius", p2);
                f!("rotation", p3);
            }
            G::triangle => {
                f!("x", x);
                f!("y", y);
                f!("x2", p1);
                f!("y2", p2);
                f!("x3", p3);
                f!("y3", p4);
            }
            G::image => {
                f!("x", x);
                f!("y", y);
                f!("image", p1);
                f!("size", p2);
                f!("rotation", p3);
            }
            G::print => {
                f!("x", x);
                f!("y", y);

                f!("align", p1).width(170.0);
                let (c1, c2, th2) = (ctx.clone(), ctx.clone(), th.clone());
                field_align_select(
                    table,
                    Rc::new(move || c1.read::<DrawStatement, _>(|s| s.p1.clone()).unwrap_or_default()),
                    Rc::new(move |v| {
                        c2.with::<DrawStatement, _>(|s| s.p1 = v);
                        rebuild_closure!(c2, th2, DrawStatement)();
                    }),
                    true,
                    true,
                );
            }
            G::translate | G::scale => {
                f!("x", x);
                f!("y", y);
            }
            G::rotate => {
                f!("angle", p1);
            }
            _ => {}
        }
    }
}

thread_local! {
    /// `JumpStatement.last`
    static JUMP_LAST_COLOR: std::cell::Cell<arc_core::graphics::color::Color> = const { std::cell::Cell::new(arc_core::graphics::color::Color::white) };
}

impl JumpStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        table.set_color(&JUMP_LAST_COLOR.with(|c| c.get()));
        let th = TableHandle::of(table);

        let c1 = ctx.clone();
        Self::add_op(
            "jump",
            table,
            self.op,
            Rc::new(move |o| {
                c1.with::<JumpStatement, _>(|s| s.op = o);
                rebuild_closure!(c1, th, JumpStatement)();
            }),
            &self.value,
            set_str!(ctx, JumpStatement, value),
            &self.compare,
            set_str!(ctx, JumpStatement, compare),
        );
    }

    /// `addOp(LStatement st, Table t, ConditionOp op, Cons<ConditionOp> getter, String comp0, Cons<String> set0, String comp1, Cons<String> set2)`
    #[allow(clippy::too_many_arguments)]
    pub fn add_op(st_name: &str, t: &Table, op: ConditionOp, getter: Rc<dyn Fn(ConditionOp)>, comp0: &str, set0: Rc<dyn Fn(String)>, comp1: &str, set2: Rc<dyn Fn(String)>) {
        let _ = st_name;
        let w = if !LCanvas::is_compact() { 180.0 } else { 140.0 };

        if op != ConditionOp::always {
            field(t, comp0, set0).width(w);
        }

        t.button_cons_style(
            move |b| {
                b.add_str(&crate::logic::l_statement::select_translate(op.symbol()));
                let (getter, bw) = (getter.clone(), Rc::downgrade(b));
                b.clicked(Rc::new(move || {
                    let Some(b) = bw.upgrade() else { return };
                    show_select(&b, ConditionOp::all, &op, getter.clone(), 3, Rc::new(|c| {
                        c.width(95.0);
                    }));
                }));
            },
            Rc::new(Styles::logict().button.clone()),
            Rc::new(|| {}),
        )
        .size_wh(if op == ConditionOp::always { 90.0 } else { 48.0 }, 40.0)
        .pad(4.0)
        .color(&t.color());

        if op != ConditionOp::always {
            field(t, comp1, set2).width(w);
        }
    }
}

impl SelectStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        table.left();
        let th = TableHandle::of(table);

        let t = table;

        field(t, &self.result, set_str!(ctx, SelectStatement, result));
        t.add_str(" = ");
        t.add_str(&bundle("if"));

        let c1 = ctx.clone();
        JumpStatement::add_op(
            "select",
            t,
            self.op,
            Rc::new(move |o| {
                c1.with::<SelectStatement, _>(|s| s.op = o);
                rebuild_closure!(c1, th, SelectStatement)();
            }),
            &self.comp0,
            set_str!(ctx, SelectStatement, comp0),
            &self.comp1,
            set_str!(ctx, SelectStatement, comp1),
        );

        t.add_str(&bundle("then"));
        field(t, &self.a, set_str!(ctx, SelectStatement, a)).width(130.0);
        t.add_str(&bundle("else"));
        field(t, &self.b, set_str!(ctx, SelectStatement, b)).width(130.0);
    }
}

impl OperationStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();

        field(table, &self.dest, set_str!(ctx, OperationStatement, dest));

        table.add_str(" = ");

        if self.op.unary() {
            self.op_button(ctx, table);

            field(table, &self.a, set_str!(ctx, OperationStatement, a));
        } else if self.op.func() {
            // "function"-type operations have the name at the left and arguments on the right
            self.op_button(ctx, table);

            field(table, &self.a, set_str!(ctx, OperationStatement, a));

            field(table, &self.b, set_str!(ctx, OperationStatement, b));
        } else {
            field(table, &self.a, set_str!(ctx, OperationStatement, a));

            self.op_button(ctx, table);

            field(table, &self.b, set_str!(ctx, OperationStatement, b));
        }
    }

    fn op_button(&self, ctx: &StatementCtx, table: &Table) {
        let (ctx, th, op) = (ctx.clone(), TableHandle::of(table), self.op);
        table
            .button_cons_style(
                move |b| {
                    let c2 = ctx.clone();
                    b.label(Rc::new(move || crate::logic::l_statement::select_translate(c2.read::<OperationStatement, _>(|s| s.op.symbol()).unwrap_or(op.symbol()))));
                    let (ctx, th, bw) = (ctx.clone(), th.clone(), Rc::downgrade(b));
                    b.clicked(Rc::new(move || {
                        let Some(b) = bw.upgrade() else { return };
                        let (c2, th2) = (ctx.clone(), th.clone());
                        show_select(
                            &b,
                            LogicOp::all,
                            &ctx.read::<OperationStatement, _>(|s| s.op).unwrap_or(op),
                            Rc::new(move |o| {
                                c2.with::<OperationStatement, _>(|s| s.op = o);
                                rebuild_closure!(c2, th2, OperationStatement)();
                            }),
                            4,
                            Rc::new(|c| {
                                c.width(64.0);
                            }),
                        );
                    }));
                },
                Rc::new(Styles::logict().button.clone()),
                Rc::new(|| {}),
            )
            .size_wh(64.0, 40.0)
            .pad(4.0)
            .color(&table.color());
    }
}

impl SetBlockStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        table.add_str(&bundle("set")).pad_right(4.0).pad_left(6.0);

        {
            let (c1, c2, layer0, th1) = (ctx.clone(), ctx.clone(), self.layer, th.clone());
            crate::logic::l_statement::select_button_default(
                table,
                Rc::new(move || c1.read::<SetBlockStatement, _>(|s| s.layer).unwrap_or(layer0)),
                Rc::new(|| TileLayer::settable.to_vec()),
                Rc::new(move |o| {
                    c2.with::<SetBlockStatement, _>(|s| s.layer = o);
                    rebuild_closure!(c2, th1, SetBlockStatement)();
                }),
            )
            .size_wh(100.0, 40.0)
            .pad(4.0)
            .color(&table.color());
        }

        if LCanvas::is_compact() {
            table.add_empty().width(200.0);
        }

        fields_desc("setblock", table, "x", &self.x, set_str!(ctx, SetBlockStatement, x));
        fields_desc("setblock", table, "y", &self.y, set_str!(ctx, SetBlockStatement, y));
        fields_desc("setblock", table, "block", &self.block, set_str!(ctx, SetBlockStatement, block));
        if self.layer == TileLayer::block {
            fields_desc("setblock", table, "team", &self.team, set_str!(ctx, SetBlockStatement, team));
            fields_desc("setblock", table, "rotation", &self.rotation, set_str!(ctx, SetBlockStatement, rotation));
        }
    }
}

impl ApplyStatusStatement {
    fn is_permanent(&self) -> bool {
        let Some(name) = self.effect.strip_prefix("@status-") else { return false };
        match Vars::content().get_by_name(crate::ctype::content_type::ContentType::status, Some(name)) {
            None => false,
            Some(c) => c.find_class::<crate::type_::status_effect::StatusEffect>().is_some_and(|s| s.permanent.get()),
        }
    }
}

impl SetRuleStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);

        {
            let (c1, c2, rule0, th1) = (ctx.clone(), ctx.clone(), self.rule, th.clone());
            crate::logic::l_statement::select_button_wrap(
                table,
                Rc::new(move || c1.read::<SetRuleStatement, _>(|s| s.rule).unwrap_or(rule0)),
                Rc::new(|| LogicRule::all.to_vec()),
                Rc::new(move |o| {
                    c2.with::<SetRuleStatement, _>(|s| s.rule = o);
                    rebuild_closure!(c2, th1, SetRuleStatement)();
                }),
                2,
                Rc::new(|c| {
                    c.width(150.0);
                }),
            )
            .size_wh(160.0, 40.0)
            .margin(5.0)
            .pad(4.0)
            .color(&table.color());
        }

        use LogicRule as R;
        match self.rule {
            R::mapArea => {
                table.add_str(" = ");
                fields_desc("setrule", table, "x", &self.p1, set_str!(ctx, SetRuleStatement, p1));
                fields_desc("setrule", table, "y", &self.p2, set_str!(ctx, SetRuleStatement, p2));
                fields_desc("setrule", table, "w", &self.p3, set_str!(ctx, SetRuleStatement, p3));
                fields_desc("setrule", table, "h", &self.p4, set_str!(ctx, SetRuleStatement, p4));
            }
            R::buildSpeed | R::unitHealth | R::unitBuildSpeed | R::unitMineSpeed | R::unitCost | R::unitDamage | R::blockHealth | R::blockDamage | R::rtsMinSquad | R::rtsMinWeight => {
                let mut p1 = self.p1.clone();
                if p1 == "0" {
                    p1 = "@sharded".to_string();
                    // `p1 = "@sharded"` mutates the statement itself in Java
                    ctx.defer_with::<SetRuleStatement>(|s| s.p1 = "@sharded".to_string());
                }
                fields_desc("setrule", table, "of", &p1, set_str!(ctx, SetRuleStatement, p1));
                table.add_str(" = ");
                field(table, &self.value, set_str!(ctx, SetRuleStatement, value));
            }
            R::ban | R::unban => {
                table.add_str(&bundle("block-unit"));
                fields(table, &self.value, set_str!(ctx, SetRuleStatement, value));
            }
            _ => {
                table.add_str(" = ");
                field(table, &self.value, set_str!(ctx, SetRuleStatement, value));
            }
        }
    }
}

impl CutsceneStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);

        {
            let (c1, c2, a0, th1) = (ctx.clone(), ctx.clone(), self.action, th.clone());
            crate::logic::l_statement::select_button_wrap(
                table,
                Rc::new(move || c1.read::<CutsceneStatement, _>(|s| s.action).unwrap_or(a0)),
                Rc::new(|| CutsceneAction::all.to_vec()),
                Rc::new(move |o| {
                    c2.with::<CutsceneStatement, _>(|s| s.action = o);
                    rebuild_closure!(c2, th1, CutsceneStatement)();
                }),
                3,
                Rc::new(|c| {
                    c.size_wh(120.0, 40.0);
                }),
            )
            .size_wh(120.0, 40.0)
            .pad_left(2.0)
            .color(&table.color());
        }

        if LCanvas::is_compact() {
            table.add_empty().width(200.0);
        }

        use CutsceneAction as A;
        match self.action {
            A::active | A::getHud => {
                fields_desc("cutscene", table, "result", &self.p1, set_str!(ctx, CutsceneStatement, p1));
            }
            A::pan => {
                fields_desc("cutscene", table, "x", &self.p1, set_str!(ctx, CutsceneStatement, p1));
                fields_desc("cutscene", table, "y", &self.p2, set_str!(ctx, CutsceneStatement, p2));
                fields_desc("cutscene", table, "speed", &self.p3, set_str!(ctx, CutsceneStatement, p3));
            }
            A::zoom => {
                fields_desc("cutscene", table, "level", &self.p1, set_str!(ctx, CutsceneStatement, p1));
            }
            A::shake => {
                fields_desc("cutscene", table, "amount", &self.p1, set_str!(ctx, CutsceneStatement, p1));
                fields_desc("cutscene", table, "duration", &self.p2, set_str!(ctx, CutsceneStatement, p2));
            }
            A::setHud => {
                fields_desc("cutscene", table, "shown", &self.p1, set_str!(ctx, CutsceneStatement, p1));
            }
            _ => {}
        }
    }
}

impl FetchStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        fields(table, &self.result, set_str!(ctx, FetchStatement, result));

        table.add_str(" = ");

        {
            let (c1, c2, t0, th1) = (ctx.clone(), ctx.clone(), self.type_, th.clone());
            crate::logic::l_statement::select_button_wrap(
                table,
                Rc::new(move || c1.read::<FetchStatement, _>(|s| s.type_).unwrap_or(t0)),
                Rc::new(|| FetchType::all.to_vec()),
                Rc::new(move |o| {
                    c2.with::<FetchStatement, _>(|s| s.type_ = o);
                    rebuild_closure!(c2, th1, FetchStatement)();
                }),
                2,
                Rc::new(|c| {
                    c.width(150.0);
                }),
            )
            .size_wh(160.0, 40.0)
            .margin(5.0)
            .pad(4.0)
            .color(&table.color());
        }

        fields_desc("fetch", table, "team", &self.team, set_str!(ctx, FetchStatement, team));

        if self.type_ != FetchType::coreCount && self.type_ != FetchType::playerCount && self.type_ != FetchType::unitCount && self.type_ != FetchType::buildCount {
            fields_desc("fetch", table, "#", &self.index, set_str!(ctx, FetchStatement, index));
        }

        if self.type_ == FetchType::buildCount || self.type_ == FetchType::build {
            fields_desc("fetch", table, "block", &self.extra, set_str!(ctx, FetchStatement, extra));
        }

        if self.type_ == FetchType::unitCount || self.type_ == FetchType::unit {
            fields_desc("fetch", table, "unit", &self.extra, set_str!(ctx, FetchStatement, extra));
        }
    }
}

impl SetMarkerStatement {
    fn rebuild(&self, ctx: &StatementCtx, table: &Table) {
        table.clear_children();
        let th = TableHandle::of(table);
        table.add_str(&bundle("set")).pad_left(6.0);

        {
            let (c1, c2, t0, th1) = (ctx.clone(), ctx.clone(), self.type_, th.clone());
            crate::logic::l_statement::select_button(
                table,
                Rc::new(move || c1.read::<SetMarkerStatement, _>(|s| s.type_).unwrap_or(t0)),
                Rc::new(|| LMarkerControl::all.to_vec()),
                Rc::new(move |t| {
                    c2.with::<SetMarkerStatement, _>(|s| s.type_ = t);
                    rebuild_closure!(c2, th1, SetMarkerStatement)();
                }),
                3,
                Rc::new(|c| {
                    c.size_wh(140.0, 50.0);
                }),
            )
            .size_wh(190.0, 40.0)
            .color(&table.color())
            .left()
            .pad_left(2.0);
        }

        let desc = bundle("id");
        fields_desc("setmarker", table, &desc, &self.id, set_str!(ctx, SetMarkerStatement, id));

        // Q: why don't you just use arrays for this?
        // A: arrays aren't as easy to serialize so the code generator doesn't handle them
        let params = self.type_.params();
        for (f, p) in params.iter().enumerate() {
            let value = [&self.p1, &self.p2, &self.p3][f.min(2)];
            let c = ctx.clone();
            let setter: Rc<dyn Fn(String)> = Rc::new(move |v| {
                c.with::<SetMarkerStatement, _>(|s| match f {
                    0 => s.p1 = v,
                    1 => s.p2 = v,
                    _ => s.p3 = v,
                });
            });
            fields_desc("setmarker", table, p, value, setter.clone());
            if self.type_ == LMarkerControl::color || (self.type_ == LMarkerControl::colori && f == 1) {
                let (setter, th2, c2) = (setter.clone(), th.clone(), ctx.clone());
                col(
                    table,
                    value,
                    Rc::new(move |res| {
                        let text = res.to_string();
                        setter(format!("%{}", &text[..if res.a >= 1.0 { 6 } else { 8 }]));
                        rebuild_closure!(c2, th2, SetMarkerStatement)();
                    }),
                );
            } else if self.type_ == LMarkerControl::drawLayer {
                let (c2, th2) = (ctx.clone(), th.clone());
                table
                    .button_cons_style(
                        move |b| {
                            b.image(Some(Icon::pencilSmall()));
                            let (c3, th3, bw) = (c2.clone(), th2.clone(), Rc::downgrade(b));
                            b.clicked(Rc::new(move || {
                                let Some(b) = bw.upgrade() else { return };
                                let (c4, th4) = (c3.clone(), th3.clone());
                                show_select_table(
                                    &b,
                                    Rc::new(move |o, hide| {
                                        o.row();
                                        let (c5, th5, hide) = (c4.clone(), th4.clone(), hide.clone());
                                        o.table_cons(move |s| {
                                            s.left();
                                            for (name, layer) in crate::graphics::layer::Layer::FIELDS {
                                                let (c6, th6, hide) = (c5.clone(), th5.clone(), hide.clone());
                                                s.button_style(&format!("{name} = {}", arc_core::rt::java::float_to_string(layer)), Styles::logic_togglet(), Some(Rc::new(move || {
                                                    c6.with::<SetMarkerStatement, _>(|st| st.p1 = arc_core::rt::java::float_to_string(layer));
                                                    rebuild_closure!(c6, th6, SetMarkerStatement)();
                                                    hide();
                                                })))
                                                .size_wh(240.0, 40.0)
                                                .row();
                                            }
                                        })
                                        .width(240.0)
                                        .left();
                                    }),
                                );
                            }));
                        },
                        Rc::new(Styles::logict().button.clone()),
                        Rc::new(|| {}),
                    )
                    .size(40.0)
                    .pad_left(-11.0)
                    .color(&table.color());
            } else if self.type_ == LMarkerControl::textAlign || self.type_ == LMarkerControl::lineAlign {
                let (c1, c2, th2) = (ctx.clone(), ctx.clone(), th.clone());
                field_align_select(
                    table,
                    Rc::new(move || c1.read::<SetMarkerStatement, _>(|s| s.p1.clone()).unwrap_or_default()),
                    Rc::new(move |v| {
                        c2.with::<SetMarkerStatement, _>(|s| s.p1 = v);
                        rebuild_closure!(c2, th2, SetMarkerStatement)();
                    }),
                    true,
                    self.type_ != LMarkerControl::lineAlign,
                );
            }
        }
    }
}

thread_local! {
    /// `PlaySoundStatement.lastPreview`
    static LAST_PREVIEW: RefCell<Option<std::sync::Arc<arc_core::audio::sound::Sound>>> = const { RefCell::new(None) };
}

use std::cell::RefCell;

/// `PlaySoundStatement.SoundChoice`
#[derive(Clone)]
struct SoundChoice {
    category: String,
    name: String,
    sound: std::sync::Arc<arc_core::audio::sound::Sound>,
}

/// `soundCategory(String entryName)`
fn sound_category(entry_name: &str) -> String {
    let normalized = entry_name.replace('\\', "/");
    let Some(end) = normalized.rfind('/') else { return "data patch".to_string() };
    let start = if end == 0 { None } else { normalized[..end].rfind('/') };
    normalized[start.map_or(0, |s| s + 1)..end].to_string()
}

/// `previewSound(Sound sound)`
fn preview_sound(sound: &std::sync::Arc<arc_core::audio::sound::Sound>) {
    use crate::gen_::Sounds;
    if std::sync::Arc::ptr_eq(sound, &Sounds::none()) {
        return;
    }
    let audio = arc_core::core::Core::audio();
    let last = LAST_PREVIEW.with(|l| l.borrow().clone());
    if let Some(last) = &last {
        if audio.count_playing(&**last) > 0 && !std::sync::Arc::ptr_eq(last, &Sounds::uiButton()) {
            audio.stop(&**last);
            if std::sync::Arc::ptr_eq(last, sound) {
                return; // double tap = stop
            }
        }
    }
    LAST_PREVIEW.with(|l| *l.borrow_mut() = Some(sound.clone()));
    // don't play the button sound every time
    if !std::sync::Arc::ptr_eq(sound, &Sounds::uiButton()) {
        audio.stop(&*Sounds::uiButton());
    }
    // play sound on the UI bus as the main one is paused
    sound.play_full(1.0, 1.0, 0.0, false, true, Some(&Vars::control().sound.ui_bus));
}

impl PlaySoundStatement {
    /// `showSoundSelect(Button button, Table table)`
    fn show_sound_select(button: &Rc<arc_core::scene::ui::button::Button>, ctx: &StatementCtx, th: &TableHandle) {
        use crate::gen_::Sounds;
        use arc_core::assets::asset_descriptor::AssetType;
        use arc_core::scene::ui::button_group::ButtonGroup;

        let mut entries = arc_core::struct_::seq::Seq::new();
        Core::assets().get_all_entries(AssetType::of::<std::sync::Arc<arc_core::audio::sound::Sound>>(), &mut entries);
        let mut choices: Vec<SoundChoice> = Vec::new();
        for (key, obj) in entries.iter() {
            let Ok(sound) = obj.clone().downcast::<std::sync::Arc<arc_core::audio::sound::Sound>>() else { continue };
            let sound: std::sync::Arc<arc_core::audio::sound::Sound> = (*sound).clone();
            if std::sync::Arc::ptr_eq(&sound, &Sounds::none()) || sound.file.read().unwrap().is_none() {
                continue;
            }
            let name = arc_core::util::strings::Strings::get_file_name_without_extension(key);
            let category = sound_category(key);
            choices.push(SoundChoice { category, name, sound });
        }

        if choices.is_empty() {
            return;
        }

        choices.sort_by(|a, b| a.category.cmp(&b.category).then(a.name.cmp(&b.name)));

        let mut category_names: Vec<String> = choices.iter().map(|c| c.category.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        category_names.insert(0, "all".to_string());

        let id = ctx.read::<PlaySoundStatement, _>(|s| s.id.clone()).unwrap_or_default();
        let current = id.strip_prefix("@sfx-").unwrap_or(&id).to_string();
        let mut current_category = "all".to_string();
        for choice in &choices {
            if choice.name == current {
                current_category = choice.category.clone();
                break;
            }
        }
        let selected_category = Rc::new(RefCell::new(if category_names.contains(&current_category) { current_category } else { "all".to_string() }));

        let (ctx, th, choices, category_names) = (ctx.clone(), th.clone(), Rc::new(choices), Rc::new(category_names));
        crate::logic::l_statement::show_select_table_cb(
            button,
            Rc::new(move |root, hide| {
                root.left().top();
                let sound_list = Table::create();
                let tab_group = ButtonGroup::<arc_core::scene::ui::button::Button>::new();

                let rebuild: Rc<dyn Fn()> = {
                    let (sound_list, selected_category, choices, ctx, th, hide, current) = (sound_list.clone(), selected_category.clone(), choices.clone(), ctx.clone(), th.clone(), hide.clone(), current.clone());
                    Rc::new(move || {
                        sound_list.clear_children();
                        sound_list.defaults().left().pad(2.0);
                        sound_list.top();

                        let sel = selected_category.borrow().clone();
                        let visible: Vec<SoundChoice> = if sel == "all" { choices.to_vec() } else { choices.iter().filter(|c| c.category == sel).cloned().collect() };

                        if visible.is_empty() {
                            sound_list.add_str("@none.found").pad(8.0);
                            return;
                        }

                        for choice in visible {
                            let (ctx, th, hide, current, sel) = (ctx.clone(), th.clone(), hide.clone(), current.clone(), sel.clone());
                            sound_list
                                .table_cons(move |row| {
                                    row.left().top();
                                    row.defaults().left();
                                    let snd = choice.sound.clone();
                                    let button = row
                                        .button_icon_style_size(Some(Icon::play()), Styles::cleari(), 28.0, Rc::new(move || preview_sound(&snd)))
                                        .size(40.0)
                                        .pad_right(6.0)
                                        .get();
                                    {
                                        let (bw, snd) = (Rc::downgrade(&button), choice.sound.clone());
                                        button.update(Rc::new(move || {
                                            let Some(b) = bw.upgrade() else { return };
                                            let is_last = LAST_PREVIEW.with(|l| l.borrow().as_ref().is_some_and(|l| std::sync::Arc::ptr_eq(l, &snd)));
                                            let playing = is_last && Core::audio().count_playing(&*snd) > 0;
                                            b.change_style(|st| st.image_up = Some(if playing { Icon::pause() } else { Icon::play() }));
                                        }));
                                    }
                                    let label = if sel == "all" { format!("{}/{}", bundle(&choice.category), choice.name) } else { choice.name.clone() };
                                    let name = choice.name.clone();
                                    let cell = row
                                        .button_style(&label, Styles::logic_togglet(), Some(Rc::new(move || {
                                            ctx.with::<PlaySoundStatement, _>(|s| s.id = format!("@sfx-{name}"));
                                            // `build(table)`
                                            let c2 = ctx.clone();
                                            th.with(|table| {
                                                c2.read::<PlaySoundStatement, _>(|s| s.build_ui(&c2, table));
                                            });
                                            hide();
                                        })))
                                        .grow_x()
                                        .height(40.0)
                                        .left()
                                        .checked(choice.name == current)
                                        .pad_right(4.0);
                                    cell.get().get_label_cell().map(|lc| lc.grow_x().left().label_align(Align::left).pad_left(10.0));
                                })
                                .grow_x()
                                .height(40.0)
                                .pad_bottom(3.0)
                                .row();
                        }
                    })
                };

                {
                    let (names, selected_category, rebuild, tab_group, rootw) = (category_names.clone(), selected_category.clone(), rebuild.clone(), tab_group.clone(), Rc::downgrade(root));
                    root.table_cons(move |tabs| {
                        tabs.left().top();
                        tabs.defaults().size_wh(140.0, 34.0).left();
                        for category in names.iter() {
                            let (cat, sc, rb, rw) = (category.clone(), selected_category.clone(), rebuild.clone(), rootw.clone());
                            tabs.button_style(&bundle(category), Styles::logic_togglet(), Some(Rc::new(move || {
                                *sc.borrow_mut() = cat.clone();
                                rb();
                                // fixes flickering
                                if let Some(parent) = rw.upgrade().and_then(|r| r.parent()).and_then(|p| p.parent()) {
                                    parent.pack();
                                    parent.act(0.0);
                                }
                            })))
                            .checked(*selected_category.borrow() == *category)
                            .group(&tab_group)
                            .grow_x()
                            .row();
                        }
                    })
                    .top()
                    .left()
                    .width(160.0);
                }
                root.add(sound_list).top().width((Core::graphics().get_width() as f32 / Scl::scl(1.0) * 0.9).min(450.0));
                rebuild();
            }),
            Rc::new(|| {
                if let Some(last) = LAST_PREVIEW.with(|l| l.borrow().clone()) {
                    Core::audio().stop(&*last);
                }
            }),
        );
    }
}
