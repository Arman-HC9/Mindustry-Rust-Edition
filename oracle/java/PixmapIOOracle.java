import arc.graphics.*;
import java.nio.*;
import java.nio.file.*;
import java.util.zip.*;

public class PixmapIOOracle{
    static long crc(Pixmap p){
        CRC32 c = new CRC32();
        ByteBuffer b = p.pixels;
        for(int i = 0; i < p.width * p.height * 4; i++) c.update(b.get(i));
        return c.getValue();
    }

    public static void main(String[] args) throws Exception{
        String[] files = {"sprites/caustics.png", "cursors/ibeam.png", "sprites/error.png", "sprites/logo.png"};
        for(String f : files){
            byte[] bytes = Files.readAllBytes(Paths.get("../Mindustry-160.8/core/assets/" + f));
            Pixmap a = PixmapIO.readPNG(bytes);
            Pixmap b = new Pixmap(bytes);
            System.out.println(f + " " + a.width + "x" + a.height + " " + crc(a) + " " + crc(b) + " " + Integer.toHexString(a.get(a.width / 2, a.height / 2)));
            Pixmap c = PixmapIO.readPNG(PixmapIO.writePngBytes(a));
            System.out.println("roundtrip " + crc(c));
        }
    }
}
