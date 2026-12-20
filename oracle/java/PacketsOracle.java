import arc.struct.*;
import arc.util.io.*;
import mindustry.net.Packets.*;

import java.io.*;

/** Byte formats of ConnectPacket, StreamBegin and StreamChunk, and ConnectPacket read back. */
public class PacketsOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    public static void main(String[] args) throws Exception{
        ConnectPacket c = new ConnectPacket();
        c.versionType = "official";
        c.name = "Hé ŝomeone\u0000";
        c.locale = "fr";
        c.usid = null;
        c.uuid = "AQIDBAUGBwg=";
        c.mobile = true;
        c.color = 0xffd37fff;
        c.mods = Seq.with("mod-a", null, "日本");
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        c.write(new Writes(new DataOutputStream(bo)));
        System.out.println("connect " + hex(bo.toByteArray()));

        ConnectPacket r = new ConnectPacket();
        r.read(new Reads(new DataInputStream(new ByteArrayInputStream(bo.toByteArray()))));
        System.out.println("read " + r.version + " " + r.versionType + " " + r.name + " " + r.locale + " " + r.usid + " " + r.uuid + " " + r.mobile + " " + r.color + " " + r.mods);

        StreamBegin b = new StreamBegin();
        b.id = 7; b.total = 123456; b.type = 2;
        bo = new ByteArrayOutputStream();
        b.write(new Writes(new DataOutputStream(bo)));
        System.out.println("begin " + hex(bo.toByteArray()));

        StreamChunk ch = new StreamChunk();
        ch.id = 7; ch.data = new byte[]{1, 2, 3, -1, -128};
        bo = new ByteArrayOutputStream();
        ch.write(new Writes(new DataOutputStream(bo)));
        System.out.println("chunk " + hex(bo.toByteArray()));
    }
}
