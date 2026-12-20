import java.util.*;
import arc.util.serialization.*;
import arc.util.serialization.Jval.*;

public class JvalOracle{
    static String esc(String s){
        if(s == null) return "<null>";
        return s.replace("\\", "\\\\").replace("\n", "\\n").replace("\t", "\\t").replace("\r", "\\r");
    }

    interface Thrower{ Object get() throws Exception; }

    static String t(Thrower f){
        try{
            Object o = f.get();
            if(o instanceof Float) return "f" + o;
            return String.valueOf(o);
        }catch(Exception e){
            return "E:" + e.getClass().getSimpleName() + ":" + e.getMessage();
        }
    }

    static void walk(String path, Jval v){
        System.out.println("node " + esc(path) + " " + v.getType() + " str=" + esc(v.toString()) + " s=" + esc(t(v::asString)) + " i=" + t(v::asInt) + " l=" + t(v::asLong) + " f=" + t(v::asFloat) + " d=" + t(v::asDouble) + " b=" + t(v::asByte) + " sh=" + t(v::asShort) + " z=" + t(v::asBool));
        if(v.isObject()){
            for(var e : v.asObject()) walk(path + "." + e.key, e.value);
        }else if(v.isArray()){
            for(int i = 0; i < v.asArray().size; i++) walk(path + "[" + i + "]", v.asArray().get(i));
        }
    }

    public static void main(String[] args){
        String[] inputs = {
            "{a:1,b:[1,2,3],c:{d:\"x y\",e:null,f:true}}",
            "a: 1\nb: hello world\nc: [1, 2.5, -3e2, 1e400, 007, 0, -0, 1.0, 1E5, 99999999999999999999]\n",
            "// comment\n# hash\n/* block */ name: value # trailing\nother: 'single quoted'\n",
            "text:\n  '''\n  multi\n    line\n  string\n  '''\nafter: x",
            "{\"q\": \"esc \\\" \\\\ \\/ \\b \\f \\n \\r \\t \\u00e9 \\u0041\"}",
            "[true, false, null, \"true\", tru, nulls, falsey, -, -1, 1., .5, 1e, 0x10]",
            "{a: b, c, d: e}",
            "[a, b c, d]",
            "[[1,2],[3,[4]], {x: [5]}]",
            "42",
            "\"str\"",
            "true",
            "",
            "   ",
            "{a:1",
            "[1,2",
            "{a b: 1}",
            "{: 1}",
            "{a: }",
            "{a: 1} extra",
            "{a: \"\\q\"}",
            "{a: \"\\u00zz\"}",
            "a: ''''''",
            "{a: '''x'''}",
            "{a: [1,2] b: 3}",
            "{x.y: 1, \"sp ace\": 2, \"\": 3, 'q\"': 4, \"a//b\": 5, \"a/*\": 6, \"/x\": 7}",
            "[\" lead\", \"trail \", \"#h\", \"//c\", \"/*c\", \"{p\", \"true\", \"true,\", \"null x\", \"12\", \"12 x\", \"a,b\", \"a]b\", \"tab\\there\", \"nl\\nline\", \"q\\\"uote\", \"   \", \"x'''y\\nz\", \"back\\\\slash\", \"cr\\r\\nlf\", \"\\n\"]",
            "{\n  a: 1\n  b: {\n    c: [\n      x\n      y\n    ]\n  }\n}",
            "{a: 1, a: 2}",
            "a: 1,\nb: 2,",
            "x: [1\n2\n3]",
            "x: 'unterminated",
            "{a: \"unterminated}",
            "x: 5 # c\ny: -5.25e-3 // c\nz: 0.1, w: 1.0e+2",
        };
        for(String in : inputs){
            System.out.println("IN " + esc(in));
            Jval v;
            try{
                v = Jval.read(in);
            }catch(Exception e){
                System.out.println("ERR " + e.getClass().getSimpleName() + " " + esc(e.getMessage()));
                continue;
            }
            for(Jformat f : Jformat.values()){
                System.out.println("fmt " + f + " " + esc(t(() -> v.toString(f))));
            }
            walk("", v);
            if(v.isObject()){
                System.out.println("get " + v.get("a") + " | " + v.get("zz") + " | " + v.has("b") + " | " + t(() -> v.getInt("a", 7)) + " | " + v.getInt("zz", 7) + " | " + t(() -> v.getString("a")) + " | " + v.getString("zz") + " | " + v.getString("zz", null) + " | " + t(() -> v.getFloat("a", 1f)) + " | " + t(() -> v.getBool("a", false)));
            }
        }

        Jval o = Jval.newObject();
        o.put("int", 5).put("long", 5L).put("float", 1.5f).put("float1", 1f).put("double", 2.0).put("big", 1e20).put("small", 1.5e-7).put("nan", Double.NaN).put("inf", Float.POSITIVE_INFINITY);
        o.put("s", "str").put("nulls", (String)null).put("b", true).put("j", Jval.valueOf("x"));
        o.add("added", (String)null);
        Jval arr = Jval.newArray();
        arr.add(1).add("two").add(true).add(Jval.newObject()).add(Jval.newArray()).add(3.25f).add(-0.0);
        o.put("arr", arr);
        for(Jformat f : Jformat.values()) System.out.println("built " + f + " " + esc(o.toString(f)));
        System.out.println("built str " + esc(o.toString()) + " " + o.remove("int") + " " + o.remove("zz") + " " + o.has("int"));
        System.out.println("eq " + Jval.valueOf(1).equals(Jval.valueOf(1L)) + " " + Jval.valueOf(1L).equals(Jval.read("1")) + " " + Jval.read("{a:[1]}").equals(Jval.read("{a:[1]}")) + " " + Jval.valueOf(Double.NaN).equals(Jval.valueOf(Double.NaN)) + " " + Jval.NULL.equals(Jval.read("null")) + " " + Jval.read("{a:1,b:2}").equals(Jval.read("{b:2,a:1}")));
        System.out.println("errs " + t(() -> Jval.valueOf(1).asObject()) + " " + t(() -> Jval.TRUE.asInt()) + " " + t(() -> Jval.NULL.asString()) + " " + t(() -> Jval.valueOf("1.5").asInt()) + " " + t(() -> arr.asBool()));
    }
}
