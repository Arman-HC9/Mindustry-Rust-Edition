import java.io.*;
import java.util.*;
import java.util.zip.*;
import arc.*;
import arc.Files.*;
import arc.files.*;

public class FiOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x & 0xff));
        return s.toString();
    }

    static String safe(java.util.concurrent.Callable<Object> c){
        try{
            return String.valueOf(c.call());
        }catch(Throwable t){
            return "EX " + t.getClass().getSimpleName();
        }
    }

    static String base = "";

    static String list(Fi[] files){
        String[] s = new String[files.length];
        for(int i = 0; i < files.length; i++) s[i] = files[i].path().substring(base.length()) + (files[i].isDirectory() ? "/D" : "");
        Arrays.sort(s);
        return String.join(",", s);
    }

    public static void main(String[] args) throws Exception{
        String[] paths = {"a/b/c.txt", "/abs/x.tar.gz", "", "/", "noext", ".hidden", "dir/", "a//b", "a\\b.c", "/a", "a", "x/.y", "dots.in.dir/file", "dir.d/noext", "é/ü.ß", "//double//slash//"};
        FileType[] types = {FileType.absolute, FileType.local, FileType.classpath};
        for(String p : paths){
            for(FileType t : types){
                Fi f = new Fi(p, t);
                System.out.println("[" + p + "] " + t + " path=" + f.path() + " name=" + f.name() + " ext=" + f.extension()
                + " nwe=" + f.nameWithoutExtension() + " pwe=" + f.pathWithoutExtension() + " str=" + f
                + " parent=" + safe(() -> f.parent().path()) + " pparent=" + safe(() -> f.parent().parent().path())
                + " child=" + safe(() -> f.child("k.v").path()) + " sib=" + safe(() -> f.sibling("s").path())
                + " ph=" + f.path().hashCode() + " extEq=" + f.extEquals("TXT") + "," + f.extEquals("gz"));
            }
        }
        for(String a : paths){
            StringBuilder sb = new StringBuilder("cmp [" + a + "]");
            for(String b : paths){
                sb.append(" ").append(Integer.signum(new Fi(a).compareTo(new Fi(b))));
            }
            System.out.println(sb);
            System.out.println("eq [" + a + "] " + new Fi(a).equals(new Fi(a + "")) + " " + new Fi(a).equals(new Fi(a, FileType.local)));
        }

        //a zip archive: its bytes are printed so that the Rust test reads the same file
        ByteArrayOutputStream zb = new ByteArrayOutputStream();
        ZipOutputStream zo = new ZipOutputStream(zb);
        String[][] entries = {{"mod.json", "{name: test}"}, {"scripts/main.js", "print(1)"}, {"scripts/", null},
            {"content/blocks/wall.hjson", "health: 5"}, {"content/units/a/b.json", "{}"}, {"sprites/x.png", "PNG"}, {"bundles/", null},
            {"Aa", "collide"}, {"BB", "collide2"}};
        for(String[] e : entries){
            zo.putNextEntry(new ZipEntry(e[0]));
            if(e[1] != null) zo.write(e[1].getBytes("UTF-8"));
            zo.closeEntry();
        }
        ZipEntry stored = new ZipEntry("stored.txt");
        byte[] sdata = "stored data".getBytes("UTF-8");
        stored.setMethod(ZipEntry.STORED);
        stored.setSize(sdata.length);
        CRC32 crc = new CRC32();
        crc.update(sdata);
        stored.setCrc(crc.getValue());
        zo.putNextEntry(stored);
        zo.write(sdata);
        zo.closeEntry();
        zo.close();
        System.out.println("zip " + hex(zb.toByteArray()));
        File tmp = File.createTempFile("fioracle", ".zip");
        try(FileOutputStream fo = new FileOutputStream(tmp)){
            fo.write(zb.toByteArray());
        }
        ZipFi root = new ZipFi(new Fi(tmp));
        walkZip(root, 0);
        System.out.println("zchild " + root.child("mod.json").readString() + " " + root.child("missing").exists() + " " + root.child("missing").path()
            + " " + root.child("scripts").child("main.js").readString() + " " + root.child("stored.txt").readString() + " " + root.child("stored.txt").length());
        System.out.println("zparent " + (root.parent() == null) + " " + root.child("scripts").child("main.js").parent().path() + " " + root.child("scripts").parent().path().isEmpty());
        tmp.delete();

        //filesystem operations
        Fi dir = Fi.tempDirectory("fioracle");
        base = dir.path();
        Fi a = dir.child("a/b/c.txt");
        a.writeString("héllo");
        a.writeString(" wörld", true);
        System.out.println("fs read=" + a.readString() + " len=" + a.length() + " bytes=" + hex(a.readBytes()) + " exists=" + a.exists() + " dir=" + dir.child("a").isDirectory());
        dir.child("a/d.bin").writeBytes(new byte[]{1, 2, 3, 4, 5});
        dir.child("a/e/f.txt").writeString("f");
        System.out.println("fs list=" + list(dir.child("a").list()) + " suffix=" + list(dir.child("a").list(".bin")) + " all=" + dir.findAll().size);
        dir.child("a").copyTo(dir.child("copy"));
        System.out.println("fs copy=" + list(dir.child("copy").list()) + " " + list(dir.child("copy/a").list()));
        dir.child("a/d.bin").moveTo(dir.child("moved.bin"));
        System.out.println("fs moved=" + dir.child("moved.bin").exists() + " " + dir.child("a/d.bin").exists() + " " + hex(dir.child("moved.bin").readBytes()));
        dir.child("copy").copyFilesTo(dir.child("copy2"));
        System.out.println("fs copy2=" + list(dir.child("copy2").list()));
        dir.child("copy").emptyDirectory(true);
        System.out.println("fs empty=" + list(dir.child("copy/a").list()) + " " + list(dir.child("copy/a/e").list()));
        System.out.println("fs del=" + dir.child("copy").delete() + " " + dir.child("copy").deleteDirectory() + " " + dir.child("copy").exists());
        System.out.println("fs mkdirs=" + dir.child("m/n").mkdirs() + " " + dir.child("m/n").mkdirs());
        System.out.println("fs readMissing=" + safe(() -> dir.child("missing").readString()) + " len=" + dir.child("missing").length() + " lm=" + dir.child("missing").lastModified());
        System.out.println("fs sha=" + hex(a.sha256()));
        dir.deleteDirectory();
        System.out.println("fs gone=" + dir.exists());
    }

    static void walkZip(Fi f, int depth){
        Fi p = f.parent();
        System.out.println("z " + depth + " path=" + f.path() + " name=" + f.name() + " str=" + f + " dir=" + f.isDirectory() + " len=" + f.length()
            + " ext=" + f.extension() + " parent=" + (p == null ? "null" : p.path()));
        Fi[] children = f.list();
        for(Fi c : children){
            walkZip(c, depth + 1);
        }
    }
}
