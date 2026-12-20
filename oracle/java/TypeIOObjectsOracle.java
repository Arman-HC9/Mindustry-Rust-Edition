import arc.math.geom.*;
import arc.struct.*;
import arc.util.io.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.io.*;
import mindustry.logic.*;

import java.io.*;
import java.util.*;

/** TypeIO.writeObject bytes for every object kind, and readObject of those bytes (boxed). */
public class TypeIOObjectsOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    static String desc(Object o){
        if(o == null) return "null";
        if(o instanceof int[] a) return "ints" + Arrays.toString(a);
        if(o instanceof byte[] a) return "bytes" + Arrays.toString(a);
        if(o instanceof boolean[] a) return "bools" + Arrays.toString(a);
        if(o instanceof Point2[] a){ StringBuilder s = new StringBuilder("points["); for(Point2 p : a) s.append(p.x).append(',').append(p.y).append(';'); return s + "]"; }
        if(o instanceof Vec2[] a){ StringBuilder s = new StringBuilder("vecs["); for(Vec2 p : a) s.append(p.x).append(',').append(p.y).append(';'); return s + "]"; }
        if(o instanceof Object[] a){ StringBuilder s = new StringBuilder("objs["); for(Object p : a) s.append(desc(p)).append(';'); return s + "]"; }
        if(o instanceof IntSeq a) return "intseq" + a;
        if(o instanceof Point2 p) return "point" + p.x + "," + p.y;
        if(o instanceof Vec2 p) return "vec" + p.x + "," + p.y;
        if(o instanceof Team t) return "team" + t.id;
        if(o instanceof TypeIO.BuildingBox b) return "buildingbox" + b.pos;
        if(o instanceof TypeIO.UnitBox b) return "unitbox" + b.id;
        if(o instanceof UnitCommand c) return "command" + c.id;
        if(o instanceof mindustry.ctype.Content c) return "content" + c.getContentType() + c.id;
        if(o instanceof Float f) return "float" + f;
        if(o instanceof Double d) return "double" + d;
        return o.getClass().getSimpleName() + ":" + o;
    }

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        UnitCommand.loadAll();
        Items.load();
        Object[] objs = {null, 42, -7L, 1.5f, "héllo", Items.copper, IntSeq.with(1, -2, 300), new Point2(3, -4),
            new Point2[]{new Point2(1, 2), new Point2(-5, 7)}, true, 2.25, new TypeIO.BuildingBox(12345), LAccess.health,
            new byte[]{1, -2, 3}, new boolean[]{true, false, true}, new TypeIO.UnitBox(99), new Vec2[]{new Vec2(1, 2), new Vec2(-0.5f, 3)},
            new Vec2(7.25f, -1), Team.crux, new int[]{5, 6, -7}, new Object[]{1, "a", null, Team.sharded}, UnitCommand.mineCommand};
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        Writes w = new Writes(new DataOutputStream(bo));
        for(Object o : objs) TypeIO.writeObject(w, o);
        System.out.println(hex(bo.toByteArray()));
        Reads r = new Reads(new DataInputStream(new ByteArrayInputStream(bo.toByteArray())));
        for(int i = 0; i < objs.length; i++) System.out.println(desc(TypeIO.readObjectBoxed(r, true)));
    }
}
