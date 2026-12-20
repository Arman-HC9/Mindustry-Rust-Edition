import arc.math.geom.*;
import arc.struct.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.game.Schematic.*;

import java.io.*;
import java.util.zip.*;

/** Schematics: the four loadouts read from base64, and a schematic with configs written (inflated payload). */
public class SchematicsOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    static String desc(Object o){
        if(o == null) return "null";
        if(o instanceof Point2 p) return "point" + p.x + "," + p.y;
        if(o instanceof Point2[] a){ StringBuilder s = new StringBuilder("points["); for(Point2 p : a) s.append(p.x).append(',').append(p.y).append(';'); return s + "]"; }
        if(o instanceof mindustry.ctype.MappableContent c) return "content:" + c.name;
        return o.getClass().getSimpleName() + ":" + o;
    }

    static void print(Schematic s){
        StringBuilder tags = new StringBuilder();
        for(var e : s.tags) tags.append(e.key).append('=').append(e.value).append(';');
        System.out.println("schematic " + s.width + "x" + s.height + " tags=" + tags + " labels=" + s.labels + " tiles=" + s.tiles.size);
        for(Stile t : s.tiles) System.out.println("  " + t.block.name + " " + t.x + "," + t.y + " " + desc(t.config) + " r" + t.rotation);
    }

    public static void main(String[] args) throws Exception{
        Vars.headless = true;
        Vars.content = new ContentLoader();
        mindustry.ai.UnitCommand.loadAll(); Items.load(); mindustry.ai.UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        String[] loadouts = {
            "bXNjaAF4nGNgZmBmZmDJS8xNZZDJKCkpKLbS16/MLy0p1UtK1XcNi/Q3cKwwyqkyYOBOSS1OLsosKMnMz2NgYGDLSUxKzSlmYIqOZWTgSs4vStUtzkgsSgFKMYIQkAAAhSEXTA==",
            "bXNjaAF4nGNgYWBhZmDJS8xNZWBNSk3MK2bgTkktTi7KLCjJzM9jYGBgy0lMSs0pZmCKjmVk4E/OL0rVTcsvzUtJhMozghCQAACx6RHB",
            "bXNjaAF4nA3CwQ2AIBAEwAXFjxRBA1ZkfCDcgwh3BiTG7iUzMDATZvaFYGOK7pPuLpYXa6QWarqfJAxVsGR/Um7Q+6Fgg1TauIdMvQFQgB7wAza8E4M=",
            "bXNjaAF4nGNgYWBhZmDJS8xNZWBNzMsEUtwpqcXJRZkFJZn5eQyClfmlCin5Cnn5JQqpFZnFJVwMbDmJSak5xQxM0bGMDDzJ+UWpukmJxWDVDAyMIAQkACMdFqE="
        };
        for(String l : loadouts) print(Schematics.readBase64(l));

        Seq<Stile> tiles = Seq.with(
            new Stile(Blocks.sorter, 0, 0, Items.copper, (byte)0),
            new Stile(Blocks.itemBridge, 1, 0, new Point2(3, 0), (byte)0),
            new Stile(Blocks.powerNode, 2, 1, new Point2[]{new Point2(1, 1), new Point2(-2, 0)}, (byte)0),
            new Stile(Blocks.conveyor, 3, 2, null, (byte)3),
            new Stile(Blocks.unloader, 4, 2, Items.silicon, (byte)0),
            new Stile(Blocks.liquidSource, 5, 2, Liquids.water, (byte)0),
            new Stile(Blocks.conveyor, 6, 2, null, (byte)1)
        );
        StringMap tags = new StringMap();
        tags.put("name", "Test schematic");
        tags.put("description", "a \"quoted\" description");
        Schematic s = new Schematic(tiles, tags, 7, 3);
        s.labels.add("logistics");
        s.labels.add("two words");
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        Schematics.write(s, bo);
        byte[] all = bo.toByteArray();
        System.out.println("header " + hex(java.util.Arrays.copyOf(all, 5)));
        InflaterInputStream in = new InflaterInputStream(new ByteArrayInputStream(all, 5, all.length - 5));
        System.out.println("payload " + hex(in.readAllBytes()));
        print(Schematics.read(new ByteArrayInputStream(all)));
    }
}
