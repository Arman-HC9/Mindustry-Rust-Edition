import java.io.*;
import java.util.*;
import arc.util.serialization.*;
import arc.util.serialization.JsonValue.*;
import arc.util.serialization.JsonWriter.OutputType;

public class JsonOracle{
    static String esc(String s){
        if(s == null) return "<null>";
        return s.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", "\\t").replace("\r", "\\r");
    }

    interface Thrower{ Object get() throws Exception; }

    static String t(Thrower f){
        try{
            Object o = f.get();
            if(o instanceof Float) return "f" + o;
            if(o instanceof Character) return "c" + (int)(char)(Character)o;
            return String.valueOf(o);
        }catch(Exception e){
            return "E:" + e.getMessage();
        }
    }

    static void walk(JsonValue v){
        StringBuilder sb = new StringBuilder();
        sb.append("node ").append(esc(v.trace())).append(' ').append(v.type()).append(' ').append(v.size).append(' ').append(esc(v.name));
        if(v.isValue()){
            sb.append(" s=").append(esc(v.asString()));
            sb.append(" f=").append(t(v::asFloat)).append(" d=").append(t(v::asDouble)).append(" l=").append(t(v::asLong));
            sb.append(" i=").append(t(v::asInt)).append(" z=").append(t(v::asBoolean)).append(" b=").append(t(v::asByte));
            sb.append(" sh=").append(t(v::asShort)).append(" c=").append(t(v::asChar));
        }else{
            sb.append(" sa=").append(t(() -> Arrays.toString(v.asStringArray())));
            sb.append(" fa=").append(t(() -> Arrays.toString(v.asFloatArray())));
            sb.append(" ia=").append(t(() -> Arrays.toString(v.asIntArray())));
            sb.append(" za=").append(t(() -> Arrays.toString(v.asBooleanArray())));
            sb.append(" as=").append(t(v::asString));
        }
        sb.append(" str=").append(esc(v.toString()));
        System.out.println(sb);
        for(JsonValue c = v.child; c != null; c = c.next) walk(c);
    }

    public static void main(String[] args) throws Exception{
        String[] inputs = {
            "{a:1,b:[1,2,3],c:{d:\"x y\",e:null,f:true}}",
            "[1, 2.5, -3e2, 1e400, 0x10, +5, 007, \"str\", true, false, null, -, 1e, .5, 5., 99999999999999999999]",
            "{\"name\":\"va\\\"lue\\\\n\",\"u\":\"\\u00e9\\uD83D\\uDE00\",\"t\":\"tab\\there\", \"s\": \"a\\/b\\b\\f\\r\"}",
            "// comment\n{a: hello world , b: /*c*/ 2\n c: x // trailing\n}",
            "{a:[{b:1},{c:[]}],d:{}}",
            "{key with spaces: value with spaces, 'q': 'single'}",
            "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30]",
            "[1.5,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30, \"x\"]",
            "{a:1,b:2,c:3,d:4,e:5,f:6,g:7}",
            "{a:{b:{c:{d:[1,[2,[3]]]}}}}",
            "\"just a string\"",
            "42",
            "",
            "   ",
            "{a:1",
            "[1,2",
            "{a:\"\\q\"}",
            "{a:\"\\u00zz\"}",
            "{a:b:c}",
            "{\"x.y\": [ {z: 1} ], \"q\\\"\": {}}",
            "[ \"line1\\nline2\", \"trailing \", \" leading\", \"a,b\", \"a}b\", \"//x\", \"true\", \"\", \"a:b\", \"/*\" ]",
            "{ a : -0.0 , b: 1.0, c: 1.5e-7, d: 123456789012345678901234567890, e: 1E5, f: -12 }",
            "{\"key//x\": 1, \"k:y\": 2, \" sp\": 3, \"$ok_1\": 4, \"1bad\": 5, \"tab\\tname\": 6}",
            "[true, \"TRUE\", 0, 1, 0.0, \"yes\", \"FaLsE\"]",
            "{a: [1, 2], a: 3, A: 4}",
            "/* unterminated",
            "{a:1}}",
            "[\"\\u0041\\u00\"]",
            "{\n\ta: 1\r\n\tb: \"2\"\r\n}",
        };
        for(String in : inputs){
            System.out.println("IN " + esc(in));
            JsonValue root;
            try{
                root = new JsonReader().parse(in);
            }catch(SerializationException e){
                System.out.println("ERR " + esc(e.getMessage()));
                continue;
            }
            if(root == null){
                System.out.println("NULL");
                continue;
            }
            for(OutputType ot : OutputType.values()){
                System.out.println("json " + ot + " " + esc(t(() -> root.toJson(ot))));
                System.out.println("pp " + ot + " " + esc(t(() -> root.prettyPrint(ot, 0))));
                System.out.println("pp60 " + ot + " " + esc(t(() -> root.prettyPrint(ot, 60))));
                PrettyPrintSettings set = new PrettyPrintSettings();
                set.outputType = ot; set.singleLineColumns = 40; set.wrapNumericArrays = true;
                System.out.println("ppw " + ot + " " + esc(t(() -> root.prettyPrint(set))));
                StringWriter sw = new StringWriter();
                System.out.println("ppwriter " + ot + " " + esc(t(() -> { root.prettyPrint(ot, sw); return sw.toString(); })));
            }
            walk(root);
            System.out.println("get " + root.get(0) + " | " + root.get(2) + " | " + root.get(99) + " | " + root.get("A") + " | " + root.has("b") + " | " + root.hasChild("a") + " | " + root.getChild("a"));
            System.out.println("getters " + t(() -> root.getString("a", "def")) + " " + t(() -> root.getFloat("a", 7f)) + " " + t(() -> root.getInt("zz", 9)) + " " + t(() -> root.getString("zz")) + " " + t(() -> root.getInt(1)) + " " + t(() -> root.getString(50)) + " " + t(() -> root.require("nope")) + " " + t(() -> root.require(77)) + " " + t(() -> root.getBoolean("a", false)));
        }

        JsonValue r = new JsonReader().parse("{a:1,b:2,c:3,d:4}");
        System.out.println("remove " + r.remove("B") + " " + r.remove(0) + " " + r.remove("zz") + " " + r.toJson(OutputType.json) + " " + r.size);
        JsonValue.JsonIterator it = r.iterator();
        it.next(); it.remove();
        System.out.println("iterremove " + r.toJson(OutputType.json) + " " + r.size + " " + r.child.prev + " " + r.child.trace());
        JsonValue built = new JsonValue(ValueType.object);
        built.addChild("x", new JsonValue(1.25));
        built.addChild("y", new JsonValue("s t"));
        JsonValue arr = new JsonValue(ValueType.array);
        arr.addChild(new JsonValue(true));
        arr.addChild(new JsonValue((String)null));
        arr.addChild(new JsonValue(5L, "005"));
        built.addChild("z.w", arr);
        System.out.println("built " + built.toJson(OutputType.minimal) + " " + built.size + " " + arr.child.next.next.trace() + " " + arr.child.next.next.asString() + " " + built);

        for(OutputType ot : OutputType.values()){
            for(boolean quoteLong : new boolean[]{false, true}){
                StringWriter sw = new StringWriter();
                JsonWriter w = new JsonWriter(sw);
                w.setOutputType(ot);
                w.setQuoteLongValues(quoteLong);
                w.object();
                w.set("int", 5); w.set("dbl", 2.0); w.set("dblf", 2.5); w.set("flt", 1.5f); w.set("big", 1e20); w.set("nan", Double.NaN);
                w.set("long", 123L); w.set("str", "hello world"); w.set("q", "a\"b\\c\nd\te"); w.set("t", "true"); w.set("n", null);
                w.set("b", true); w.set("ch", 'x'); w.set("sp", "end "); w.set("br", "a]b"); w.set("emp", ""); w.set("sh", (short)3); w.set("by", (byte)-4);
                w.array("arr"); w.value(1); w.value("two"); w.object(); w.set("k", "v"); w.pop(); w.array(); w.pop(); w.pop();
                w.object("nested name"); w.set("weird:name", 1); w.pop();
                String err1, err2, err3;
                try{ w.value(1); err1 = "none"; }catch(IllegalStateException e){ err1 = e.getMessage(); }
                try{ w.name("x"); w.pop(); err2 = "none"; }catch(IllegalStateException e){ err2 = e.getMessage(); }
                w.value(0);
                w.close();
                try{ new JsonWriter(new StringWriter()).array().name("x"); err3 = "none"; }catch(IllegalStateException e){ err3 = e.getMessage(); }
                System.out.println("writer " + ot + " " + quoteLong + " " + esc(sw.toString()) + " | " + err1 + " | " + err2 + " | " + err3);
            }
        }
        for(OutputType ot : OutputType.values()){
            for(String s : new String[]{"abc", "a b", "true", "null", "1", "$x", "_9", "9a", "a//b", "a/*b", "/x", "x/", " x", "x ", "a:b", "a}b", "a]b", "a,b", "{x", "[x", "\"x", "a\nb", "é", ""}){
                System.out.println("quote " + ot + " " + esc(s) + " -> " + esc(ot.quoteName(s)) + " | " + esc(ot.quoteValue(s)));
            }
        }
    }
}
