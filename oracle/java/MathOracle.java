import arc.math.*;
import arc.math.geom.*;
import arc.struct.*;

public class MathOracle{
    static void p(String s){ System.out.println(s); }
    static int fb(float f){ return Float.floatToIntBits(f); }

    public static void main(String[] args){
        //full sin table via sin()
        long h = 0;
        for(int i = 0; i < 16384; i++){
            float r = (i + 0.5f) / 16384f * Mathf.PI2;
            h = h * 31 + fb(Mathf.sin(r));
        }
        p("sinhash " + h);
        float[] vals = {0f, 0.5f, -0.5f, 1.5f, -1.5f, 2.5f, -2.5f, 123.456f, -987.654f, 1e-3f, 16000.7f, -16000.7f, 3.999999f};
        for(float v : vals){
            p("v " + fb(v) + " " + Mathf.floor(v) + " " + Mathf.ceil(v) + " " + Mathf.round(v) + " " + fb(Mathf.sin(v)) + " " + fb(Mathf.cos(v))
            + " " + fb(Mathf.sinDeg(v)) + " " + fb(Mathf.cosDeg(v)) + " " + fb(Mathf.atan2(v, 1.3f)) + " " + fb(Mathf.atan2(-2f, v))
            + " " + fb(Mathf.angle(v, 2f)) + " " + fb(Mathf.angleExact(v, -3f)) + " " + fb(Mathf.pow(Math.abs(v) + 0.1f, 1.7f))
            + " " + fb(Mathf.sqrt(Math.abs(v))) + " " + fb(Mathf.mod(v, 7f)) + " " + fb(Mathf.slerp(v, 350f, 0.3f))
            + " " + fb(Mathf.wrapAngleAroundZero(v)) + " " + fb(Mathf.log(3f, Math.abs(v) + 1f)) + " " + fb(Mathf.clamp(v, -1f, 1f))
            + " " + fb(Angles.angleDist(v, 200f)) + " " + fb(Angles.moveToward(v, 90f, 5f)) + " " + fb(Angles.angle(1f, 2f, v, 4f))
            + " " + fb(Interp.pow3.apply(Mathf.clamp(v))) + " " + fb(Interp.elastic.apply(Mathf.clamp(v))) + " " + fb(Interp.bounce.apply(Mathf.clamp(v)))
            + " " + fb(Interp.exp10.apply(Mathf.clamp(v))) + " " + fb(Interp.circle.apply(Mathf.clamp(v))) + " " + fb(Interp.swing.apply(Mathf.clamp(v))));
        }
        for(long s = 0; s < 20; s++){
            p("seed " + Mathf.randomSeed(s, 0, 100) + " " + fb(Mathf.randomSeed(s)) + " " + fb(Mathf.randomSeed(s, 2f, 9f)) + " " + fb(Mathf.randomSeedRange(s, 4f)));
        }
        Vec2 v = new Vec2(3f, 4f);
        v.rotate(33f).scl(1.5f).add(1f, -2f).limit(4f);
        p("vec " + fb(v.x) + " " + fb(v.y) + " " + fb(v.angle()) + " " + fb(v.len()) + " " + v);
        Vec3 v3 = new Vec3(1f, 2f, 3f);
        v3.rotate(Vec3.Z, 45f).nor().crs(new Vec3(0.3f, -1f, 2f));
        p("vec3 " + fb(v3.x) + " " + fb(v3.y) + " " + fb(v3.z) + " " + v3);
        final StringBuilder sb = new StringBuilder("rlv");
        Angles.randLenVectors(42, 5, 10f, (x, y) -> sb.append(' ').append(fb(x)).append(',').append(fb(y)));
        p(sb.toString());
        p("floats " + 1.0f + " " + 0.1f + " " + 1e-4f + " " + 12345678f + " " + (-0.0f) + " " + 3.4028235e38f + " " + 1.4e-45f + " " + 100f/3f);

        //collections iteration order
        ObjectMap<String, Integer> map = new ObjectMap<>();
        for(int i = 0; i < 200; i++) map.put("key" + (i * 7919 % 1000), i);
        for(int i = 0; i < 200; i += 3) map.remove("key" + (i * 7919 % 1000));
        StringBuilder ms = new StringBuilder("map");
        for(ObjectMap.Entry<String, Integer> e : map) ms.append(' ').append(e.key).append('=').append(e.value);
        p(ms.toString());
        ObjectSet<Integer> set = new ObjectSet<>();
        for(int i = -100; i < 300; i += 7) set.add(i * 31);
        for(int i = 0; i < 100; i += 5) set.remove(i * 31);
        StringBuilder ss = new StringBuilder("set");
        for(Integer i : set) ss.append(' ').append(i);
        p(ss.toString());
        IntMap<String> im = new IntMap<>();
        for(int i = -50; i < 150; i += 3) im.put(i * 13, "v" + i);
        StringBuilder is = new StringBuilder("intmap");
        for(IntMap.Entry<String> e : im) is.append(' ').append(e.key).append('=').append(e.value);
        p(is.toString());
        ObjectIntMap<String> oim = new ObjectIntMap<>();
        for(int i = 0; i < 60; i++) oim.increment("w" + (i % 17), i);
        StringBuilder os = new StringBuilder("oim");
        for(ObjectIntMap.Entry<String> e : oim) os.append(' ').append(e.key).append('=').append(e.value);
        p(os.toString());
        Seq<Integer> seq = new Seq<>(false, 16);
        for(int i = 0; i < 40; i++) seq.add(i * 3 % 17);
        seq.remove(3);
        seq.remove(Integer.valueOf(5));
        seq.removeAll(x -> x % 4 == 0);
        seq.insert(2, 99);
        p("seq " + seq);
        seq.ordered = true;
        seq.sort();
        p("sorted " + seq + " " + seq.hashCode());
        p("distinct " + seq.copy().distinct());
        ObjectMap<String, Integer> cp = new ObjectMap<>();
        cp.putAll(map);
        StringBuilder cs = new StringBuilder("putall");
        for(ObjectMap.Entry<String, Integer> e : cp) cs.append(' ').append(e.key);
        p(cs.toString());
        Seq<String> it = Seq.with("a", "bb", "c", "dd", "e", "ff");
        ObjectMap<String, Integer> m2 = new ObjectMap<>();
        for(String s : it) m2.put(s, s.length());
        java.util.Iterator<ObjectMap.Entry<String, Integer>> iter = m2.entries();
        StringBuilder rs = new StringBuilder("iterremove");
        while(iter.hasNext()){
            ObjectMap.Entry<String, Integer> e = iter.next();
            rs.append(' ').append(e.key);
            if(e.value == 2) iter.remove();
        }
        rs.append(" |");
        for(ObjectMap.Entry<String, Integer> e : m2) rs.append(' ').append(e.key);
        p(rs.toString());
    }
}
