import arc.graphics.*;
import arc.struct.*;
import arc.util.*;

public class UtilOracle{
    static void p(String s){ System.out.println(s); }
    static int fb(float f){ return Float.floatToIntBits(f); }

    public static void main(String[] args){
        String[] nums = {"12", "-7", "+3", "abc", "", "-", "2147483647", "2147483648", "-2147483648", "1.5", "1e3", "-2.25e-2", ".5", "5.", "3f", "1.2.3", "0x10", "  4", "123456789012345678901234", "1.0000001", "99999999999999999999.5", "-0", "7e", "1e400"};
        for(String s : nums){
            p("num '" + s + "' " + Strings.parseInt(s) + " " + Strings.parseLong(s, -1L) + " " + Double.doubleToLongBits(Strings.parseDouble(s, -1.5)) + " " + fb(Strings.parseFloat(s)) + " " + Strings.canParseInt(s) + " " + Strings.canParseFloat(s));
        }
        float[] fx = {0f, 1f, -1f, 0.5f, 0.123456f, -3.14159f, 1234.5678f, 0.001f, 99.999f, 2.675f, 1e-5f, 100f};
        for(float f : fx){
            StringBuilder sb = new StringBuilder("fixed " + fb(f));
            for(int d = 0; d <= 4; d++) sb.append(' ').append(Strings.fixed(f, d));
            for(int d = 0; d <= 4; d++) sb.append(' ').append(Strings.autoFixed(f, d));
            p(sb.toString());
        }
        long[] bytes = {0, 999, 1000, 1500, 999_949, 999_950, 1_234_567, -5_000_000, 12_345_678_901L, Long.MAX_VALUE};
        for(long b : bytes) p("bytes " + Strings.formatByteCount(b) + " | " + Strings.formatMillis(b));
        String[] texts = {"[red]hello[] world", "[[escaped", "[#ff00ff]x[#abc]y[#12]z", "[unknown]a", "[scarlet]b[]", "plain", "[", "a[]b", "gh"};
        for(String t : texts) p("strip " + Strings.stripColors(t) + "|" + Strings.stripGlyphs(t));
        String[] names = {"con", "CON.msch", "com1.txt", "LPT9", "comx", "a/b:c*?", ".", "..", "nul.", "aux.x\ny", "ok'name!"};
        for(String n : names) p("file " + Strings.sanitizeFilename(n) + " " + Strings.isSafeFilename(n));
        String[] words = {"kebab-case_word", "CamelCaseWord", "Space Separated", "test_string", "aBc", ""};
        for(String w : words) p("case " + Strings.kebabToCamel(w) + "|" + Strings.camelToKebab(w) + "|" + Strings.capitalize(w) + "|" + Strings.insertSpaces(w) + "|" + Strings.camelize(w));
        p("lev " + Strings.levenshtein("kitten", "sitting") + " " + fb(Strings.biasedLevenshtein("Copper", "copper wall")) + " " + fb(Strings.biasedLevenshtein("abc", "xbz")) + " " + fb(Strings.biasedLevenshtein("lead", "plead x")));
        p("enc " + Strings.encode("a b&c=d/é~*._-"));
        p("fmt " + Strings.format("@ + @ = @ @", 1, 2.5f, "x"));
        p("ver " + java.util.Arrays.toString(Strings.sanitizeVersion("v1.2.3-beta")) + " " + java.util.Arrays.toString(Strings.sanitizeVersion("146")) + " " + Strings.sanitizeVersion("1.2.3.4.5") + " " + Strings.checkNewerSemver("v2.0", "1.9.9") + " " + Strings.checkNewerSemver("abc", "abd"));
        p("hex " + Strings.bytesToHex(Strings.sha256("mindustry")));
        p("deflate " + Strings.bytesToHex(Strings.deflate("hello hello hello hello world, deflate me please")));
        p("count " + Strings.count("aXbXXc", "X") + " " + Strings.count("abababa", "aba") + " " + Strings.truncate("abcdef", 3) + " " + Strings.truncate("ab", 3, "..."));
        p("anim " + Strings.animated(17.5f, 4, 2f, "ab"));

        //colors
        Color c = Color.valueOf("38d667");
        p("color " + c + " " + c.hashCode() + " " + fb(c.toFloatBits()) + " " + c.abgr() + " " + fb(c.hue()) + " " + fb(c.saturation()) + " " + fb(c.value()));
        c.shiftHue(77f).mul(0.8f).lerp(Color.royal, 0.3f);
        p("color2 " + c + " " + c.rgba() + " " + java.util.Arrays.toString(Color.RGBtoHSV(c)));
        Color h = Color.HSVtoRGB(200f, 50f, 80f);
        p("hsv " + h + " " + new Color().fromHsv(123f, 0.4f, 0.9f) + " " + Color.muli(0x80ff40c0, 0x40ff80ff) + " " + Color.muli(0x80ff40c0, 1.7f) + " " + fb(Color.whiteFloatBits) + " " + Color.floatToIntColor(Color.whiteFloatBits));
        StringBuilder cs = new StringBuilder("colors");
        for(ObjectMap.Entry<String, Color> e : Colors.getColors()) cs.append(' ').append(e.key).append('=').append(e.value);
        p(cs.toString());
        p("parsecolor " + Strings.parseColor("#ff8000") + " " + Strings.parseColor("scarlet") + " " + Strings.parseColor("zzz") + " " + Strings.parseColorOrNull(new Color(), "12345"));

        //bits
        Bits bits = new Bits(10);
        bits.set(3); bits.set(70); bits.set(5, 68); bits.flip(6); bits.clear(40);
        Bits o = new Bits();
        o.set(1); o.set(200);
        Bits b2 = new Bits(); b2.set(3); b2.set(9);
        p("bits " + bits.length() + " " + bits.numBits() + " " + bits.nextSetBit(7) + " " + bits.nextClearBit(5) + " " + bits.hashCode() + " " + bits.intersects(o) + " " + bits.containsAll(b2) + " " + bits.getAndSet(3) + " " + bits.getAndClear(70));
        bits.or(o);
        p("bits2 " + bits.length() + " " + bits.numBits() + " " + bits.hashCode() + " " + bits.equals(o));
        bits.and(b2);
        p("bits3 " + bits.length() + " " + bits.numBits() + " " + bits.hashCode() + " " + bits.isEmpty());

        //primitive maps
        IntSet is = new IntSet();
        for(int i = -30; i < 70; i += 3) is.add(i * 17);
        is.remove(0); is.remove(51); is.add(0);
        p("intset " + is + " " + is.hashCode() + " " + is.first() + " " + is.size);
        IntIntMap iim = new IntIntMap();
        for(int i = 0; i < 50; i++) iim.put(i * 7 - 50, i * i);
        iim.remove(-8);
        p("intint " + iim + " " + iim.hashCode() + " " + iim.get(-1) + " " + iim.get(13, 77) + " " + iim.findKey(49, -999));
        IntFloatMap ifm = new IntFloatMap();
        for(int i = 0; i < 30; i++) ifm.put(i * 1000, i / 7f);
        p("intfloat " + ifm + " " + ifm.hashCode());
        LongMap<String> lm = new LongMap<>();
        for(long i = 0; i < 40; i++) lm.put(i * 0x1_0000_0001L - 300, "v" + i);
        StringBuilder ls = new StringBuilder("longmap");
        for(LongMap.Entry<String> e : lm) ls.append(' ').append(e.key);
        p(ls.toString() + " " + lm.hashCode());
        OrderedMap<String, Integer> om = new OrderedMap<>();
        for(int i = 0; i < 20; i++) om.put("k" + (i * 13 % 20), i);
        om.remove("k5"); om.alter("k7", "seven"); om.removeIndex(2);
        p("ordered " + om + " " + om.hashCode());
        OrderedSet<String> os = new OrderedSet<>();
        for(int i = 0; i < 15; i++) os.add("s" + (i * 4 % 15));
        os.remove("s8"); os.add("snew", 0); os.alterIndex(3, "three");
        p("oset " + os + " " + os.hashCode());
        GridMap<String> gm = new GridMap<>();
        gm.put(-3, 5, "a"); gm.put(100000, -2, "b"); gm.put(0, 0, "c");
        StringBuilder gs = new StringBuilder("grid");
        for(String v : gm.values()) gs.append(' ').append(v);
        p(gs.toString());
        StringMap sm = StringMap.of("a", 1, "b", "2.5", "c", true, "d", 99999999999L);
        p("smap " + sm.getInt("a") + " " + fb(sm.getFloat("b")) + " " + sm.getBool("c") + " " + sm.getLong("d") + " " + sm.getInt("zz", 4));
    }
}
