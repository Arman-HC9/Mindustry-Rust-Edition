import arc.util.*;
import mindustry.graphics.*;

/** Trail.update/shorten/copy with fractional and large deltas (the points and the last state). */
public class TrailOracle{
    static void print(String step, Trail t){
        StringBuilder s = new StringBuilder(step).append(" size=").append(t.size()).append(" w=").append(t.width()).append(" pts=");
        try{
            var f = Trail.class.getDeclaredField("points"); f.setAccessible(true);
            var pts = (arc.struct.FloatSeq)f.get(t);
            for(int i = 0; i < pts.size; i++) s.append(pts.get(i)).append(',');
            for(String n : new String[]{"lastX", "lastY", "lastAngle", "counter", "lastW"}){
                var g = Trail.class.getDeclaredField(n); g.setAccessible(true);
                s.append(' ').append(n).append('=').append(g.getFloat(t));
            }
        }catch(Exception e){ throw new RuntimeException(e); }
        System.out.println(s);
    }

    public static void main(String[] args){
        Trail t = new Trail(6);
        float[] deltas = {1f, 0.4f, 0.7f, 2.5f, 1f, 3f, 0.25f, 1f, 9f, 1f, 1f};
        for(int i = 0; i < deltas.length; i++){
            Time.delta = deltas[i];
            t.update(i * 3.5f, i * -1.25f + (i % 3), 1f - i * 0.05f);
            print("u" + i, t);
        }
        Trail c = t.copy();
        print("copy", c);
        Time.delta = 2.6f;
        t.shorten(); print("s1", t);
        Time.delta = 0.5f;
        t.shorten(); print("s2", t);
        t.shorten(); print("s3", t);
        Time.delta = 1f;
        t.update(5f, 5f); print("u", t);
        t.clear(); print("clear", t);
    }
}
