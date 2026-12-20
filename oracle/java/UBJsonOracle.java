import java.io.*;
import arc.util.serialization.*;
import arc.util.serialization.JsonWriter.OutputType;

public class UBJsonOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x & 0xff));
        return s.toString();
    }

    static String t(java.util.concurrent.Callable<Object> f){
        try{ return String.valueOf(f.call()); }catch(Exception e){ return "E:" + e.getClass().getSimpleName() + ":" + e.getMessage(); }
    }

    public static void main(String[] args) throws Exception{
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        UBJsonWriter w = new UBJsonWriter(bo);
        w.object();
        w.set("b", (byte)-5); w.set("s", (short)1234); w.set("i", 123456789); w.set("l", -9876543210L);
        w.set("f", 1.5f); w.set("d", Math.PI); w.set("t", true); w.set("ch", 'Z'); w.set("str", "héllo");
        w.set("long", "x".repeat(200)); w.set("nul");
        w.set("ba", new byte[]{1, -2, 3}); w.set("sa", new short[]{-1, 2}); w.set("ia", new int[]{7, -8}); w.set("la", new long[]{1L << 40});
        w.set("fa", new float[]{0.25f, Float.NaN}); w.set("da", new double[]{-0.0}); w.set("za", new boolean[]{true, false});
        w.set("ca", new char[]{'a', 'é'}); w.set("stra", new String[]{"x", "yy", ""});
        w.set("obj", (Object)Integer.valueOf(9));
        w.array("arr"); w.value(1); w.value("two"); w.object(); w.set("k", 1L); w.pop(); w.pop();
        w.object("empty"); w.pop();
        w.name(new String(new char[130]).replace('\0', 'n')).value(false);
        String err1 = t(() -> { w.value(1); return "none"; });
        w.close();
        byte[] bytes = bo.toByteArray();
        System.out.println("write " + hex(bytes) + " | " + err1);
        JsonValue v = new UBJsonReader().parse(new ByteArrayInputStream(bytes));
        System.out.println("read " + v.toJson(OutputType.json));
        System.out.println("readtypes " + v.get("ba").child.type() + " " + v.get("fa").child.type() + " " + v.get("ch").type() + " " + v.get("ca").child.next.asLong() + " " + v.get("stra").size);

        JsonValue src = new JsonReader().parse("{a:1,b:[1.5,true,null,\"s\"],c:{d:{}},e:[]}");
        ByteArrayOutputStream bo2 = new ByteArrayOutputStream();
        UBJsonWriter w2 = new UBJsonWriter(bo2);
        w2.value(src);
        w2.close();
        System.out.println("jsonvalue " + hex(bo2.toByteArray()) + " " + new UBJsonReader().parse(new ByteArrayInputStream(bo2.toByteArray())).toJson(OutputType.json));

        String[] raw = {
            "5b2369035a5446", // [#i3 Z T F
            "5b246c23690200000001ffffffff", // [$l#i2
            "7b2369016901616c00000005", // {#i1 a:l5
            "7b24692369026901616901620102", // {$i#i2 a:1 b:2  -> wait check
            "4113690101", // a? no: 'A' typed
            "61690301020355", // a i 3
            "53490003616263", // S I 3 abc
            "735503616263", // s ? 
            "4380ff", // C
            "5530", // U
            "4280", // B
            "58", // unknown
            "5b", // truncated array
            "7b6901", // truncated
            "5b5d", // []
            "7b7d", // {}
            "5b2369005d", // [#i0
            "4c0000000000000001",
            "6400000000",
            "44400921fb54442d18",
            "7b5369036b6579695f7d", // S-key without i? 
        };
        for(String r : raw){
            byte[] b = new byte[r.length() / 2];
            for(int i = 0; i < b.length; i++) b[i] = (byte)Integer.parseInt(r.substring(i * 2, i * 2 + 2), 16);
            System.out.println("raw " + r + " -> " + t(() -> new UBJsonReader().parse(new ByteArrayInputStream(b)).toJson(OutputType.json)));
        }

        byte[][] datas = {new byte[0], {1}, {1, 2}, {1, 2, 3}, {-1, -2, -3, -4}, "Hello, World!".getBytes("UTF-8"), new byte[100]};
        for(int i = 0; i < 100; i++) datas[6][i] = (byte)(i * 37);
        for(byte[] d : datas){
            System.out.println("b64 " + hex(d) + " " + new String(Base64Coder.encode(d)) + " " + new String(Base64Coder.encode(d, true)) + " " + Base64Coder.encodeLines(d).replace("\n", "|") + " " + hex(Base64Coder.decode(new String(Base64Coder.encode(d)))));
        }
        System.out.println("b64s " + Base64Coder.encodeString("héllo wörld?>") + " " + Base64Coder.encodeString("héllo wörld?>", true) + " " + Base64Coder.decodeString("aMOpbGxvIHfDtnJsZD8+") + " " + Base64Coder.decodeString("aMOpbGxvIHfDtnJsZD8-", true) + " " + hex(Base64Coder.decodeLines(" AQ ID\nBA==\r\n")));
        System.out.println("b64e " + t(() -> hex(Base64Coder.decode("abc"))) + " " + t(() -> hex(Base64Coder.decode("ab$d"))) + " " + t(() -> hex(Base64Coder.decode("abé="))) + " " + t(() -> hex(Base64Coder.decode("A==="))) + " " + t(() -> hex(Base64Coder.decode("===="))) + " " + t(() -> Base64Coder.encodeLines(new byte[]{1}, 0, 1, 1, "\n", Base64Coder.regularMap)));
    }
}
