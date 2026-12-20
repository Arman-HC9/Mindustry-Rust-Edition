import arc.files.*;
import arc.graphics.*;
import arc.packer.*;
import arc.packer.TexturePacker.*;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;

/** arc.packer: packs generated images (aliases, ninepatches, whitespace stripping, pack.json merging, scales, grid,
 * slow mode, several pages) and prints the atlas bytes and the decoded pixels of every page. */
public class TexturePackerOracle{
    static int color(int x, int y, int seed){
        int r = (x * 37 + seed * 11) & 0xff, g = (y * 53 + seed * 7) & 0xff, b = ((x ^ y) * 29 + seed) & 0xff;
        return (r << 24) | (g << 16) | (b << 8) | 0xff;
    }

    static Pixmap image(int w, int h, int seed, int margin){
        Pixmap p = new Pixmap(w, h);
        for(int y = margin; y < h - margin; y++){
            for(int x = margin; x < w - margin; x++){
                p.set(x, y, color(x, y, seed));
            }
        }
        return p;
    }

    static void write(File dir, String name, Pixmap p){
        dir.mkdirs();
        PixmapIO.writePng(new Fi(new File(dir, name)), p);
    }

    static void text(File dir, String name, String text) throws IOException{
        dir.mkdirs();
        Files.write(new File(dir, name).toPath(), text.getBytes("UTF-8"));
    }

    static Pixmap patch(){
        Pixmap p = new Pixmap(10, 10);
        for(int y = 1; y < 9; y++) for(int x = 1; x < 9; x++) p.set(x, y, color(x, y, 99));
        int black = 0x000000ff;
        for(int x = 3; x <= 5; x++) p.set(x, 0, black);
        for(int y = 4; y <= 6; y++) p.set(0, y, black);
        for(int x = 2; x <= 7; x++) p.set(x, 9, black);
        for(int y = 2; y <= 6; y++) p.set(9, y, black);
        return p;
    }

    static void delete(File f){
        File[] children = f.listFiles();
        if(children != null) for(File c : children) delete(c);
        f.delete();
    }

    static void dump(File dir, String prefix) throws IOException{
        String[] names = dir.list();
        Arrays.sort(names);
        for(String name : names){
            File f = new File(dir, name);
            if(f.isDirectory()){
                dump(f, prefix + name + "/");
            }else if(name.endsWith(".png")){
                Pixmap p = new Pixmap(new Fi(f));
                CRC32 crc = new CRC32();
                byte[] bytes = new byte[p.pixels.capacity()];
                p.pixels.position(0);
                p.pixels.get(bytes);
                crc.update(bytes);
                System.out.println(prefix + name + " " + p.width + "x" + p.height + " " + Long.toHexString(crc.getValue()));
            }else{
                byte[] bytes = Files.readAllBytes(f.toPath());
                StringBuilder b = new StringBuilder(prefix + name + " " + bytes.length + ":");
                for(byte x : bytes) b.append(String.format(" %02x", x & 0xff));
                System.out.println(b);
            }
        }
    }

    public static void main(String[] args) throws Exception{
        File root = new File(System.getProperty("java.io.tmpdir"), "arc-packer-oracle-java");
        delete(root);
        File in = new File(root, "in"), out = new File(root, "out");

        write(in, "a.png", image(10, 7, 1, 0));
        write(in, "b.png", image(20, 20, 2, 3));
        write(in, "c.png", image(10, 7, 1, 0));
        write(in, "frame1.png", image(5, 5, 3, 0));
        write(in, "frame10.png", image(5, 5, 4, 0));
        write(in, "frame2.png", image(5, 5, 5, 0));
        write(in, "patch.9.png", patch());

        File sub = new File(in, "sub");
        text(sub, "pack.json", "{stripWhitespaceX: true, stripWhitespaceY: true, maxWidth: 32, maxHeight: 32, duplicatePadding: true, rotation: true, filterMin: linear, wrapY: repeat}");
        write(sub, "big.png", image(30, 12, 6, 0));
        write(sub, "tall.png", image(6, 25, 7, 0));
        write(sub, "blank.png", new Pixmap(4, 4));
        write(sub, "pad.png", image(16, 16, 8, 4));
        write(sub, "pad2.png", image(16, 16, 9, 5));

        File slow = new File(in, "slow");
        text(slow, "pack.json", "{fast: false, pot: false, multipleOfFour: true, edgePadding: false, paddingX: 1, paddingY: 3, alias: false}");
        write(slow, "s1.png", image(9, 3, 10, 0));
        write(slow, "s2.png", image(4, 11, 11, 0));
        write(slow, "s3.png", image(9, 3, 10, 0));
        write(slow, "s4.png", image(13, 6, 12, 0));

        File grid = new File(in, "grid");
        text(grid, "pack.json", "{grid: true, maxWidth: 32, maxHeight: 32, stripWhitespaceCenter: true}");
        for(int i = 0; i < 9; i++) write(grid, "g" + i + ".png", image(7 + i % 3, 6 + i % 2, 20 + i, i % 2 == 0 ? 0 : 2));

        File scaled = new File(in, "scaled");
        text(scaled, "pack.json", "{scale: [1, 0.5], scaleSuffix: [\"\", \"_half\"], square: true, bleedIterations: 1, ignoredWhitespaceStrings: [keep], stripWhitespaceX: true}");
        write(scaled, "keep.png", image(12, 12, 30, 3));
        write(scaled, "strip.png", image(12, 12, 31, 3));
        write(scaled, "edge.9.png", patch());

        Settings settings = new Settings();
        settings.silent = true;
        TexturePacker.process(settings, in.getAbsolutePath(), out.getAbsolutePath(), "sprites.aatls");
        dump(out, "");

        // Settings defaults and the scaled pack name rule.
        Settings s = new Settings();
        s.scale = new float[]{1, 2, 0.75f};
        s.scaleSuffix = new String[]{"", "", ""};
        System.out.println(s.getScaledPackFileName("pack", 0) + " " + s.getScaledPackFileName("pack", 1) + " " + s.getScaledPackFileName("pack", 2));
        System.out.println(TexturePacker.isModified(in.getAbsolutePath(), out.getAbsolutePath(), "sprites", new Settings()));
    }
}
