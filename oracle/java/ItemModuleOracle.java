import arc.util.io.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.io.*;
import mindustry.type.*;
import mindustry.world.modules.*;

import java.io.*;

/** ItemModule (save format, take rotation, toString) and ItemSeq (JSON). */
public class ItemModuleOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Items.load();

        ItemModule m = new ItemModule();
        m.add(Items.copper, 5);
        m.add(Items.lead, 3);
        m.add(Items.silicon, 10);
        m.add(Items.dormantCyst, 2);
        m.remove(Items.lead, 7);
        m.set(Items.sand, 4);
        System.out.println(m + " " + m.total() + " " + m.has(Items.copper, 5) + " " + m.has(Items.copper, 6) + " " + m.first());
        StringBuilder taken = new StringBuilder();
        for(int i = 0; i < 6; i++) taken.append(m.take()).append(' ');
        System.out.println(taken + "" + m.total());

        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        m.write(new Writes(new DataOutputStream(bytes)));
        System.out.println(hex(bytes.toByteArray()));
        ItemModule r = new ItemModule();
        r.read(new Reads(new DataInputStream(new ByteArrayInputStream(bytes.toByteArray()))));
        System.out.println(r + " " + r.total());

        byte[] legacy = {2, 3, 0, 0, 0, 9, 1, 0, 0, 1, 0};
        ItemModule l = new ItemModule();
        l.read(new Reads(new DataInputStream(new ByteArrayInputStream(legacy))), true);
        System.out.println(l + " " + l.total());

        ItemSeq s = new ItemSeq();
        s.add(Items.copper, 3);
        s.add(Items.sand, 4);
        s.remove(Items.copper, 1);
        s.add(Items.graphite);
        String json = JsonIO.write(s);
        System.out.println(json + " " + s.total);
        ItemSeq back = JsonIO.read(ItemSeq.class, json);
        System.out.println(back.toSeq() + " " + back.total + " " + back.has(s) + " " + s.has(Items.sand, 5));
        System.out.println(s.toString().replace("\n", "|"));
    }
}
