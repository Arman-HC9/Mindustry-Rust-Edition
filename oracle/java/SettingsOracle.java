import java.io.*;
import arc.*;
import arc.files.*;
import arc.struct.*;

public class SettingsOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x & 0xff));
        return s.toString();
    }

    static void fill(Settings s, int n){
        for(int i = 0; i < n; i++){
            String key = "key" + i;
            switch(i % 6){
                case 0: s.put(key, i * 31 - 7); break;
                case 1: s.put(key, i % 4 == 1); break;
                case 2: s.put(key, (long)i * 1234567891011L); break;
                case 3: s.put(key, i / 7f); break;
                case 4: s.put(key, "str\u0000é€" + i); break;
                default: s.put(key, new byte[]{(byte)i, (byte)(i * 7), (byte)200}); break;
            }
        }
    }

    public static void main(String[] args) throws Exception{
        arc.util.Log.logger = (level, text) -> {};
        Fi dir = Fi.tempDirectory("settingsoracle");
        Settings s = new Settings();
        s.setDataDirectory(dir);
        s.setAutosave(false);
        s.load();
        s.defaults("dflt", 5, "dfltf", 2.5f, "dfltb", true, "dflts", "d");
        //colliding keys ("Aa"/"BB", "AaAa"/"BBBB"/"AaBB"/"BBAa")
        s.put("Aa", 1);
        s.put("BB", 2);
        s.put("AaAa", "x");
        s.put("BBBB", "y");
        s.put("AaBB", "z");
        s.put("BBAa", "w");
        fill(s, 40);
        s.remove("key7");
        s.remove("AaAa");
        s.put("AaAa", "again");
        s.put("key3", 99);
        s.putJson("json-seq", String.class, Seq.with("a", "b", "c"));
        s.putJson("json-str", "text");
        s.putJson("json-int", 42);
        s.forceSave();
        System.out.println("plain " + hex(dir.child("settings.bin").readBytes()));
        System.out.println("keys " + String.join(",", s.keys()) + " size=" + s.keySize());
        System.out.println("get " + s.getInt("dflt") + " " + s.getFloat("dfltf") + " " + s.getBool("dfltb") + " " + s.getString("dflts") + " "
            + s.getInt("key0") + " " + s.getBool("key1", false) + " " + s.getLong("key2", 0) + " " + s.getFloat("key9", 0f) + " " + s.getString("key4")
            + " " + hex(s.getBytes("key5")) + " " + s.getBool("key0", true) + " " + s.getString("nokey") + " " + s.has("key7") + " " + s.getLong("nolong"));
        try{
            s.getFloat("key0", 1f);
            System.out.println("cast ok");
        }catch(ClassCastException e){
            System.out.println("cast ClassCastException");
        }
        System.out.println("json " + s.getJson("json-seq", Seq.class, String.class, Seq::new) + " " + s.getJson("json-str", String.class, () -> "def")
            + " " + s.getJson("json-int", Integer.class, () -> -1) + " " + s.getJson("missing", String.class, () -> "def"));

        //clear keeps the table size: re-inserting gives another order than a fresh map
        s.clear();
        s.put("b", 1);
        s.put("a", 2);
        s.put("key20", 3);
        s.put("zzzz", 4);
        s.forceSave();
        System.out.println("cleared " + hex(dir.child("settings.bin").readBytes()));

        //reload from disk
        Settings r = new Settings();
        r.setDataDirectory(dir);
        r.load();
        System.out.println("reload " + String.join(",", r.keys()) + " " + r.getInt("a", 0));

        //compressed: the bytes depend on zlib, only the reading is compared
        Settings c = new Settings();
        Fi cdir = dir.child("compressed");
        c.setDataDirectory(cdir);
        c.setCompressed(true);
        c.load();
        fill(c, 10);
        c.forceSave();
        byte[] cb = cdir.child("settings.bin").readBytes();
        System.out.println("compressed " + hex(cb));
        Settings cr = new Settings();
        cr.setDataDirectory(cdir);
        cr.load();
        System.out.println("creload " + String.join(",", cr.keys()) + " " + cr.getString("key4") + " " + cr.getFloat("key3", 0));

        //corrupt file: the backup is loaded instead
        Fi bdir = dir.child("backup");
        bdir.child("settings_backup.bin").writeBytes(cdir.child("settings.bin").readBytes());
        bdir.child("settings.bin").writeBytes(new byte[]{0, 0, 0, 0});
        Settings b = new Settings();
        b.setDataDirectory(bdir);
        b.load();
        System.out.println("backup " + b.keySize() + " " + hex(bdir.child("settings.bin").readBytes()).equals(hex(cb)));

        //errors
        Fi edir = dir.child("errors");
        String[] bad = {"00000001000161" + "07", "000000020001610100000001", "00000001000161010000000100", ""};
        for(String h : bad){
            byte[] data = new byte[h.length() / 2];
            for(int i = 0; i < data.length; i++) data[i] = (byte)Integer.parseInt(h.substring(i * 2, i * 2 + 2), 16);
            edir.child("settings.bin").writeBytes(data);
            Settings e = new Settings();
            e.setDataDirectory(edir);
            try{
                e.loadValues(edir.child("settings.bin"));
                System.out.println("err none " + e.keySize());
            }catch(Throwable t){
                System.out.println("err " + t.getClass().getSimpleName() + ": " + t.getMessage() + " " + e.keySize());
            }
        }
        dir.deleteDirectory();
        System.exit(0);
    }
}
