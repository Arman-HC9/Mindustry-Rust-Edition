//! Oracle for the UI DSL (golden: oracle/golden/UiBuilderOracle.txt): parser, writer, binary format of node trees and of menu results.
use arc_core::rt::jio::{DataInputStream, DataOutputStream};
use arc_core::rt::throwable::try_catch;
use arc_core::util::io::reads::Reads;
use arc_core::util::io::writes::Writes;
use arc_core::util::scaling::Scaling;
use mindustry::io::type_io::TypeIO;
use mindustry::ui::builder::menu_result::{MenuResult, MenuValue};
use mindustry::ui::builder::ui_builder::{self as ub, ContainerBuilderT, NodeBuilder, NodeBuilderT};
use mindustry::ui::builder::ui_dsl_parser::UiDslParser;

const GOLDEN: &str = include_str!("../../../oracle/golden/UiBuilderOracle.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn pipe(s: &str) -> String {
    s.replace('\n', "|")
}

fn write_node(n: &NodeBuilder) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        n.write(&mut w);
    }
    bytes
}

fn read_node(bytes: &[u8]) -> NodeBuilder {
    let mut r = Reads::new(DataInputStream::new(bytes));
    TypeIO::read_ui_builder(&mut r)
}

fn dsl(out: &mut Vec<String>, name: &str, src: &str) {
    let r = try_catch(|| {
        let n = UiDslParser::parse(src).0;
        let text = n.to_string();
        let mut lines = vec![format!("{name} text={}", pipe(&text))];
        let bytes = write_node(&n);
        lines.push(format!("{name} bytes={}", hex(&bytes)));
        let back = read_node(&bytes);
        lines.push(format!("{name} back={}", pipe(&back.to_string())));
        lines.push(format!("{name} reparsed={}", pipe(&UiDslParser::parse(&text).0.to_string())));
        lines
    });
    match r {
        Ok(lines) => out.extend(lines),
        Err(e) => out.push(format!("{name} error={}: {}", e.simple_name(), e.get_message().unwrap_or("null"))),
    }
}

fn result(out: &mut Vec<String>, name: &str, r: &MenuResult) {
    let mut bytes = Vec::new();
    {
        let mut w = Writes::new(DataOutputStream::new(&mut bytes));
        TypeIO::write_menu_result(&mut w, r);
    }
    out.push(format!("{name} bytes={}", hex(&bytes)));
    let back = try_catch(|| TypeIO::read_menu_result(&mut Reads::new(DataInputStream::new(&bytes[..]))));
    match back {
        Ok(back) => out.push(format!("{name} back={back} cancelled={}", back.was_cancelled())),
        Err(e) => out.push(format!("{name} error={}: {}", e.simple_name(), e.get_message().unwrap_or("null"))),
    }
}

#[test]
fn ui_builder_matches_java() {
    let mut out: Vec<String> = Vec::new();
    dsl(&mut out, "empty", "");
    dsl(&mut out, "simple", "label: \"Hello\"\nrow\nbutton: ok { clicked: go }");
    dsl(&mut out, "props", "width: 100\nheight: 12.5\nwrap: true\nbackground: black\nlabel \"x\"");
    dsl(&mut out, "nested", "table {\n  background: grayPanel\n  margin: 4\n  label: hi { color: ff0000 }\n  row\n  image: cat { scaling: fit }\n}\nslider { min: 0 max: 10 step: 2 id: s }\nfield: \"a b\" { id: f maxLength: 5 }\ncheck: \"c\" { checked: true group: g }\nspace\ndefaults { padLeft: 2 }\nbuttonTable { clicked: z label: inner }");
    dsl(&mut out, "comment", "// c\nlabel: \"a\\nb\\\"c\\\\\" // trailing\nrow");
    dsl(&mut out, "quoted", "label: \"true\"\nlabel: \"12\"\nlabel: \"//x\"\nlabel: \"\"\nlabel: a\\b");
    dsl(&mut out, "numbers", "pad: 1e3\npad: -2.5\npad: 0x10\npad: NaN\npad: Infinity\npad: .5\npad: 5.\nwidth: 16777217");
    dsl(&mut out, "unicode", "label: \"h\u{e9}llo \u{1f600}\"\nlabel: \u{e9}\u{e0}");
    dsl(&mut out, "err1", "label: ");
    dsl(&mut out, "err2", "bogus: 1");
    dsl(&mut out, "err3", "table {\n label: a");
    dsl(&mut out, "err4", "\"x\"");
    dsl(&mut out, "err5", "label: \"abc");
    dsl(&mut out, "err6", "}");
    dsl(&mut out, "err7", "width {");
    dsl(&mut out, "err8", "width");
    dsl(&mut out, "err9", "\n\n  row }");

    let built = ub::table()
        .background("black")
        .margin(3.0)
        .wrap(true)
        .add(ub::label("Title").style("outlineLabel").label_align("center").grow_x().colspan(2).color_hex("ffaa00"))
        .row()
        .add(ub::button("OK").clicked("ok").icon("ic").placeholder("error").group("g").checked(true).disabled(false).width(120.0))
        .add(ub::image_button("home").clicked("h").size(40.0))
        .row()
        .add(ub::field("name").hint("type").max_length(20).enter("go").id("nm"))
        .add(ub::slider(0.0, 5.0, 0.5).default_value(2.0).id("sl"))
        .add(ub::check_text("flag").checked(true).id("fl"))
        .add(ub::image_region("cat").placeholder("p").scaling(Scaling::fill))
        .add(ub::space().expand())
        .add(ub::defaults().pad(1.0).fill_x())
        .add(ub::pane().style("smallPane").add(ub::label("in")))
        .add(ub::stack().add(ub::label("a")).add(ub::image_region("b")))
        .add(ub::button_table().clicked("bt").margin(2.0).add(ub::label("x")))
        .0;
    out.push(format!("built text={}", pipe(&built.to_string())));
    let bytes = write_node(&built);
    out.push(format!("built bytes={}", hex(&bytes)));
    out.push(format!("built back={}", pipe(&read_node(&bytes).to_string())));

    let mut r = MenuResult::new_result(Some("ok".to_string()));
    r.token = 123456789012;
    r.values.put("a".into(), MenuValue::Float(1.5));
    r.values.put("b".into(), MenuValue::Bool(true));
    r.values.put("name".into(), MenuValue::Str("bob \u{e9}".into()));
    r.values.put("zz".into(), MenuValue::Bool(false));
    r.values.put("slider".into(), MenuValue::Float(0.0));
    result(&mut out, "full", &r);
    result(&mut out, "cancel", &MenuResult::new());
    let mut big = MenuResult::new_result(Some("x".to_string()));
    for i in 0..600 {
        big.values.put(format!("k{i}"), MenuValue::Float(i as f32));
    }
    result(&mut out, "big", &big);
    let mut longstr = MenuResult::new();
    for (k, c) in [("v", 'a'), ("w", 'b'), ("x", 'c'), ("y", 'd'), ("z", 'e'), ("zz", 'f'), ("zzz", 'g')] {
        longstr.values.put(k.into(), MenuValue::Str(c.to_string().repeat(900)));
    }
    result(&mut out, "longstr", &longstr);
    out.push(format!(
        "mr {} {} {} {} {} {} {} {} {}",
        r.get_string("name").unwrap_or("null".into()),
        r.get_string("a").unwrap_or("null".into()),
        arc_core::rt::java::float_to_string(r.get_float("a")),
        arc_core::rt::java::float_to_string(r.get_float("nope")),
        r.get_bool("b"),
        r.get_bool_or("a", true),
        r.is("ok"),
        r.is("no"),
        r.get_string_or("zz", "dflt")
    ));

    let golden: Vec<&str> = GOLDEN.lines().collect();
    for (i, line) in out.iter().enumerate() {
        assert_eq!(Some(line.as_str()), golden.get(i).copied(), "line {i}");
    }
    assert_eq!(out.len(), golden.len());
}
