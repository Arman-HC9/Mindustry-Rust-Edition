import arc.util.io.*;
import mindustry.io.*;
import mindustry.ui.builder.*;
import mindustry.ui.builder.UiBuilder.*;

import java.io.*;

/** The UI DSL: parser, writer, binary format of node trees and of menu results. */
public class UiBuilderOracle{
    static String hex(byte[] b){
        StringBuilder sb = new StringBuilder();
        for(byte x : b) sb.append(String.format("%02x", x));
        return sb.toString();
    }

    static void dsl(String name, String src){
        try{
            NodeBuilder<?> n = UiDslParser.parse(src);
            String text = n.toString();
            System.out.println(name + " text=" + text.replace("\n", "|"));
            ByteArrayOutputStream bo = new ByteArrayOutputStream();
            n.write(new Writes(new DataOutputStream(bo)));
            byte[] bytes = bo.toByteArray();
            System.out.println(name + " bytes=" + hex(bytes));
            NodeBuilder<?> back = NodeBuilder.read(new Reads(new DataInputStream(new ByteArrayInputStream(bytes))));
            System.out.println(name + " back=" + back.toString().replace("\n", "|"));
            System.out.println(name + " reparsed=" + UiDslParser.parse(text).toString().replace("\n", "|"));
        }catch(Throwable e){
            System.out.println(name + " error=" + e.getClass().getSimpleName() + ": " + e.getMessage());
        }
    }

    static void result(String name, MenuResult r){
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        TypeIO.writeMenuResult(new Writes(new DataOutputStream(bo)), r);
        byte[] bytes = bo.toByteArray();
        System.out.println(name + " bytes=" + hex(bytes));
        try{
            MenuResult back = TypeIO.readMenuResult(new Reads(new DataInputStream(new ByteArrayInputStream(bytes))));
            System.out.println(name + " back=" + back + " cancelled=" + back.wasCancelled());
        }catch(Throwable e){
            System.out.println(name + " error=" + e.getClass().getSimpleName() + ": " + e.getMessage());
        }
    }

    public static void main(String[] args){
        dsl("empty", "");
        dsl("simple", "label: \"Hello\"\nrow\nbutton: ok { clicked: go }");
        dsl("props", "width: 100\nheight: 12.5\nwrap: true\nbackground: black\nlabel \"x\"");
        dsl("nested", "table {\n  background: grayPanel\n  margin: 4\n  label: hi { color: ff0000 }\n  row\n  image: cat { scaling: fit }\n}\nslider { min: 0 max: 10 step: 2 id: s }\nfield: \"a b\" { id: f maxLength: 5 }\ncheck: \"c\" { checked: true group: g }\nspace\ndefaults { padLeft: 2 }\nbuttonTable { clicked: z label: inner }");
        dsl("comment", "// c\nlabel: \"a\\nb\\\"c\\\\\" // trailing\nrow");
        dsl("quoted", "label: \"true\"\nlabel: \"12\"\nlabel: \"//x\"\nlabel: \"\"\nlabel: a\\b");
        dsl("numbers", "pad: 1e3\npad: -2.5\npad: 0x10\npad: NaN\npad: Infinity\npad: .5\npad: 5.\nwidth: 16777217");
        dsl("unicode", "label: \"h\u00e9llo \ud83d\ude00\"\nlabel: \u00e9\u00e0");
        dsl("err1", "label: ");
        dsl("err2", "bogus: 1");
        dsl("err3", "table {\n label: a");
        dsl("err4", "\"x\"");
        dsl("err5", "label: \"abc");
        dsl("err6", "}");
        dsl("err7", "width {");
        dsl("err8", "width");
        dsl("err9", "\n\n  row }");

        NodeBuilder<?> built = UiBuilder.table().background("black").margin(3).wrap(true)
            .add(UiBuilder.label("Title").style("outlineLabel").labelAlign("center").growX().colspan(2).color("ffaa00"))
            .row()
            .add(UiBuilder.button("OK").clicked("ok").icon("ic").placeholder("error").group("g").checked(true).disabled(false).width(120f))
            .add(UiBuilder.imageButton("home").clicked("h").size(40f))
            .row()
            .add(UiBuilder.field("name").hint("type").maxLength(20).enter("go").id("nm"))
            .add(UiBuilder.slider(0, 5, 0.5f).defaultValue(2).id("sl"))
            .add(UiBuilder.check("flag").checked(true).id("fl"))
            .add(UiBuilder.image("cat").placeholder("p").scaling(arc.util.Scaling.fill))
            .add(UiBuilder.space().expand())
            .add(UiBuilder.defaults().pad(1f).fillX())
            .add(UiBuilder.pane().style("smallPane").add(UiBuilder.label("in")))
            .add(UiBuilder.stack().add(UiBuilder.label("a")).add(UiBuilder.image("b")))
            .add(UiBuilder.buttonTable().clicked("bt").margin(2).add(UiBuilder.label("x")));
        System.out.println("built text=" + built.toString().replace("\n", "|"));
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        built.write(new Writes(new DataOutputStream(bo)));
        System.out.println("built bytes=" + hex(bo.toByteArray()));
        NodeBuilder<?> back = TypeIO.readUiBuilder(new Reads(new DataInputStream(new ByteArrayInputStream(bo.toByteArray()))));
        System.out.println("built back=" + back.toString().replace("\n", "|"));

        MenuResult r = new MenuResult("ok");
        r.token = 123456789012L;
        r.values.put("a", 1.5f);
        r.values.put("b", true);
        r.values.put("name", "bob \u00e9");
        r.values.put("zz", false);
        r.values.put("slider", 0f);
        result("full", r);
        result("cancel", new MenuResult());
        MenuResult big = new MenuResult("x");
        for(int i = 0; i < 600; i++) big.values.put("k" + i, (float)i);
        result("big", big);
        MenuResult longstr = new MenuResult();
        longstr.values.put("v", "a".repeat(900));
        longstr.values.put("w", "b".repeat(900));
        longstr.values.put("x", "c".repeat(900));
        longstr.values.put("y", "d".repeat(900));
        longstr.values.put("z", "e".repeat(900));
        longstr.values.put("zz", "f".repeat(900));
        longstr.values.put("zzz", "g".repeat(900));
        result("longstr", longstr);
        System.out.println("mr " + r.getString("name") + " " + r.getString("a") + " " + r.getFloat("a") + " " + r.getFloat("nope") + " " + r.getBool("b") + " " + r.getBool("a", true) + " " + r.is("ok") + " " + r.is("no") + " " + r.getString("zz", "dflt"));
    }
}
