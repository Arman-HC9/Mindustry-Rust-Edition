import arc.struct.*;
import arc.util.serialization.*;
import arc.util.serialization.Json.*;
import arc.util.serialization.JsonWriter.OutputType;

public class JsonSerOracle{
    public enum Color{ red, green, blue }

    public static class Base implements AllowSerialization{
        public int a = 1;
        public float f = 2.5f;
        public String s = "def";
        public transient int t = 5;
        public static int st = 3;
    }

    public static class Inner implements AllowSerialization{
        public int x;
        public String name;
    }

    public static class Thing extends Base{
        public boolean b;
        public double d = 1.0;
        public long l = 7;
        public Color color = Color.red;
        public Seq<String> tags = new Seq<>();
        public ObjectMap<String, Integer> counts = new ObjectMap<>();
        public int[] arr = {1, 2};
        public Inner inner;
        public Object any;
        public IntSeq ints = new IntSeq();
        public char ch = 'x';
        public Seq<Inner> inners = new Seq<>();
        public short sh;
        public byte by;
    }

    public static class Custom implements JsonSerializable{
        public int v;
        public void write(Json json){
            json.writeValue("v", v);
            json.writeValue("doubled", v * 2);
        }
        public void read(Json json, JsonValue data){
            v = data.getInt("v", -1) + 100;
        }
    }

    static String err(Throwable e){
        StringBuilder sb = new StringBuilder("ERR " + e.getClass().getSimpleName() + ": " + e.getMessage());
        for(Throwable c = e.getCause(); c != null; c = c.getCause()) sb.append(" | cause ").append(c.getClass().getSimpleName()).append(": ").append(c.getMessage());
        return sb.toString().replace("\n", "\\n");
    }

    interface Run{ String run() throws Exception; }

    static void p(String label, Run r){
        String out;
        try{ out = r.run(); }catch(Throwable e){ out = err(e); }
        System.out.println(label + " " + (out == null ? "null" : out.replace("\n", "\\n").replace("\t", "\\t")));
    }

    static String canon(Object o){
        if(o == null) return "null";
        if(o instanceof Seq<?> s){ StringBuilder b = new StringBuilder("["); for(int i = 0; i < s.size; i++){ if(i > 0) b.append(", "); b.append(canon(s.get(i))); } return b.append("]").toString(); }
        if(o instanceof ObjectMap<?, ?> m){ StringBuilder b = new StringBuilder("{"); boolean f = true; for(var e : m){ if(!f) b.append(", "); f = false; b.append(canon(e.key)).append("=").append(canon(e.value)); } return b.append("}").toString(); }
        if(o instanceof IntMap<?> m){ StringBuilder b = new StringBuilder("{"); boolean f = true; for(var e : m){ if(!f) b.append(", "); f = false; b.append(e.key).append("=").append(canon(e.value)); } return b.append("}").toString(); }
        if(o instanceof Inner i) return "Inner:" + i.x + "/" + i.name;
        if(o instanceof int[] a) return java.util.Arrays.toString(a);
        if(o instanceof Object[] a){ StringBuilder b = new StringBuilder("["); for(int i = 0; i < a.length; i++){ if(i > 0) b.append(", "); b.append(canon(a[i])); } return b.append("]").toString(); }
        return o.getClass().getSimpleName() + ":" + o;
    }

    static String dump(Thing t){
        return "a=" + t.a + " f=" + t.f + " s=" + t.s + " t=" + t.t + " b=" + t.b + " d=" + t.d + " l=" + t.l + " color=" + t.color + " tags=" + canon(t.tags) + " counts=" + canon(t.counts)
            + " arr=" + java.util.Arrays.toString(t.arr) + " inner=" + (t.inner == null ? "null" : t.inner.x + "/" + t.inner.name) + " any=" + canon(t.any)
            + " ints=" + t.ints + " ch=" + t.ch + " inners=" + t.inners.size + (t.inners.isEmpty() ? "" : ":" + t.inners.first().x) + " sh=" + t.sh + " by=" + t.by;
    }

    public static void main(String[] args){
        Json json = new Json();
        p("default", () -> json.toJson(new Thing()));
        Thing t = new Thing();
        t.a = 5; t.f = 0.1f; t.s = "hello world"; t.t = 9; t.b = true; t.d = 1e20; t.l = -3; t.color = Color.blue;
        t.tags.add("x", "y z"); t.counts.put("k1", 1); t.counts.put("k2", 22); t.arr = new int[]{3}; t.inner = new Inner(); t.inner.x = 4; t.inner.name = "in";
        t.any = new Inner(); t.ints.add(5, 6); t.ch = 'q'; Inner i2 = new Inner(); i2.x = 8; t.inners.add(i2); t.sh = 300; t.by = -2;
        for(OutputType ot : OutputType.values()){
            json.setOutputType(ot);
            p("thing " + ot, () -> json.toJson(t));
        }
        json.setOutputType(OutputType.minimal);
        String text = json.toJson(t);
        p("roundtrip", () -> dump(json.fromJson(Thing.class, text)));
        p("known-object", () -> json.toJson(t, Object.class));
        p("known-base", () -> json.toJson(t, Base.class));
        p("noproto", () -> { Json j = new Json(); j.setUsePrototypes(false); return j.toJson(new Inner()); });
        p("typename-null", () -> { Json j = new Json(); j.setTypeName(null); return j.toJson(t, Object.class); });
        p("tag", () -> { Json j = new Json(); j.addClassTag("inner", Inner.class); return j.toJson(t, Object.class) + " | " + ((Inner)j.fromJson(Object.class, "{class:inner,x:3}")).x; });
        p("read-partial", () -> dump(json.fromJson(Thing.class, "{a:2, s:null, color:green, tags:[a,b], counts:{q:5}, arr:[9,8,7], inner:{x:1}, any:{class:JsonSerOracle$Inner,x:2}, ints:[1,2], ch:z, inners:[{x:3}], sh:\"12\", by:7, d:\"2.5\", l:1.9, f:\"1.5f\", unknown:1}")));
        p("read-number-as-string", () -> dump(json.fromJson(Thing.class, "{s:12, b:\"true\", a:\"7\"}")));
        p("read-bad-int", () -> dump(json.fromJson(Thing.class, "{a:hello}")));
        p("read-bad-enum", () -> dump(json.fromJson(Thing.class, "{color:purple}")));
        p("read-bad-nested", () -> dump(json.fromJson(Thing.class, "{inners:[{x:oops}]}")));
        p("read-unknown-strict", () -> { Json j = new Json(); j.setIgnoreUnknownFields(false); return dump(j.fromJson(Thing.class, "{a:1, zzz:2}")); });
        p("read-space-name", () -> { Json j = new Json(); return ((Inner)j.fromJson(Inner.class, "{\"x\":1,\"name\":n}")).name; });
        p("read-badclass", () -> canon(json.fromJson(Object.class, "{class:java.lang.Thread}")));
        p("read-noclass", () -> canon(json.fromJson(Object.class, "{class:does.not.Exist}")));
        p("read-untyped", () -> canon(json.fromJson(null, "{a:1,b:[1,2]}")));
        p("read-seq", () -> canon(json.fromJson(Seq.class, Integer.class, "[1,2,3]")));
        p("read-seq-untyped", () -> canon(json.fromJson(Seq.class, "[1,b,true,null,2.5]")));
        p("read-array", () -> canon(json.fromJson(int[].class, "[1,2,3]")) + " " + canon(json.fromJson(String[].class, "[a,b]")));
        p("read-map", () -> canon(json.fromJson(ObjectMap.class, Integer.class, "{a:1,b:2}")));
        p("read-intmap", () -> canon(json.fromJson(IntMap.class, String.class, "{1:a,2:b}")));
        p("read-set", () -> json.fromJson(ObjectSet.class, String.class, "{values:[a,b,a]}").size + "");
        p("read-wrapped", () -> canon(json.fromJson(Object.class, "{class:java.lang.Integer,value:5}")) + " " + canon(json.fromJson(Object.class, "{class:java.lang.String,value:hi}")));
        p("read-enum", () -> canon(json.fromJson(Color.class, "green")) + " " + canon(json.fromJson(Color.class, "{value:blue}")));
        p("read-prims", () -> canon(json.fromJson(float.class, "1.5")) + " " + canon(json.fromJson(int.class, "2.9")) + " " + canon(json.fromJson(String.class, "3")) + " " + canon(json.fromJson(null, "4")) + " " + canon(json.fromJson(boolean.class, "true")) + " " + canon(json.fromJson(String.class, "true")) + " " + canon(json.fromJson(char.class, "\"c\"")) + " " + canon(json.fromJson(long.class, "\"12\"")) + " " + canon(json.fromJson(short.class, "x")));
        p("read-bad-convert", () -> canon(json.fromJson(int[].class, "\"x\"")));
        p("read-bad-array", () -> canon(json.fromJson(Inner.class, "[1]")));
        p("write-prims", () -> json.toJson(5) + " " + json.toJson("s") + " " + json.toJson(Color.green) + " " + json.toJson(Color.green, Color.class) + " " + json.toJson(1.5f, Object.class) + " " + json.toJson(null));
        p("write-colls", () -> {
            Seq<Object> s = new Seq<>(); s.add(1, "a", Color.red); s.add(new Inner());
            ObjectSet<String> set = new ObjectSet<>(); set.add("only");
            IntMap<String> im = new IntMap<>(); im.put(3, "c");
            ObjectIntMap<String> oim = new ObjectIntMap<>(); oim.put("z", 26);
            ArrayMap<String, Integer> am = new ArrayMap<>(); am.put("k", 1);
            IntSet is = new IntSet(); is.add(42);
            return json.toJson(s) + " | " + json.toJson(set) + " | " + json.toJson(im) + " | " + json.toJson(oim) + " | " + json.toJson(am) + " | " + json.toJson(is) + " | " + json.toJson(new int[]{1, 2}) + " | " + json.toJson(new String[]{"a"}, Object.class);
        });
        p("custom", () -> { Custom c = new Custom(); c.v = 21; return json.toJson(c) + " | " + json.toJson(c, Object.class) + " | " + json.fromJson(Custom.class, "{v:4}").v + " | " + json.fromJson(Custom.class, "[1]").v; });
        p("serializer", () -> {
            Json j = new Json();
            j.setSerializer(Inner.class, new Serializer<Inner>(){
                public void write(Json json, Inner object, Class knownType){ json.writeValue("I" + object.x); }
                public Inner read(Json json, JsonValue jsonData, Class type){ Inner i = new Inner(); i.x = Integer.parseInt(jsonData.asString().substring(1)); return i; }
            });
            return j.toJson(t) + " | " + dump(j.fromJson(Thing.class, "{inner:I77, inners:[I1]}"));
        });
        p("pretty", () -> json.prettyPrint(t));
        p("pretty-json", () -> new Json(OutputType.json).prettyPrint("{a:1,b:[1,2,{c:d}]}", 20));
        p("copy", () -> { Thing c = new Thing(); json.copyFields(t, c); return dump(c); });
        p("writefield", () -> {
            java.io.StringWriter sw = new java.io.StringWriter();
            json.setWriter(new JsonWriter(sw));
            json.writeObjectStart();
            json.writeField(t, "a");
            json.writeField(t, "tags", "renamed");
            json.writeValue("extra", t.inner, Inner.class);
            json.writeObjectEnd();
            String r = sw.toString();
            try{ json.writeField(t, "nope"); }catch(SerializationException e){ r += " | " + err(e); }
            return r;
        });
        p("readfield", () -> {
            Thing c = new Thing();
            JsonValue v = new JsonReader().parse("{a:42, renamed:[q], bad:x}");
            json.readField(c, "a", v);
            json.readField(c, "tags", "renamed", v);
            String r = dump(c);
            try{ json.readField(c, "a", "bad", null, v); }catch(SerializationException e){ r += " | " + err(e); }
            return r;
        });
    }
}
