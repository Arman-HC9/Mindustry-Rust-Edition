import arc.graphics.*;
import arc.graphics.g2d.*;
import java.nio.*;

public class PixmapOracle{
    static String hex(Pixmap p){
        StringBuilder s = new StringBuilder();
        ByteBuffer b = p.pixels;
        for(int i = 0; i < p.width * p.height * 4; i++) s.append(String.format("%02x", b.get(i) & 0xff));
        return s.toString();
    }

    static Pixmap pattern(int w, int h, int seed){
        Pixmap p = new Pixmap(w, h);
        int s = seed;
        for(int y = 0; y < h; y++) for(int x = 0; x < w; x++){
            s = s * 1103515245 + 12345;
            int a = (s >>> 16) & 3;
            p.setRaw(x, y, (s & 0xffffff00) | (a == 0 ? 0 : a == 1 ? 255 : (s >>> 8) & 0xff));
        }
        return p;
    }

    public static void main(String[] args){
        System.out.println("blend " + Pixmap.blend(0x80402080, 0x10203040) + " " + Pixmap.blend(0xff0000ff, 0x00ff0080) + " " + Pixmap.blend(0x12345600, 5) + " " + Pixmap.blend(7, 0x12345600));
        Pixmap a = pattern(9, 7, 1), b = pattern(5, 6, 2);
        System.out.println("pattern " + hex(a));
        Pixmap c = a.copy(); c.draw(b, 2, 3, true); System.out.println("drawblend " + hex(c));
        c = a.copy(); c.draw(b, -1, 4); System.out.println("drawcopy " + hex(c));
        c = a.copy(); c.draw(b, 0, 0, 5, 6, 1, 1, 7, 4, false); System.out.println("nearest " + hex(c));
        c = a.copy(); c.draw(b, 0, 0, 5, 6, 0, 0, 9, 9, true); System.out.println("bilinear " + hex(c));
        c = a.copy(); c.draw(b, 1, 1, 4, 5, 0, 0, 3, 2, true, true); System.out.println("bilinearblend " + hex(c));
        c = a.copy(); c.draw(c, 0, 0, 4, 4, 2, 2, 4, 4); System.out.println("self " + hex(c));
        c = new Pixmap(9, 9); c.drawLine(0, 0, 8, 5, 0xff00ffff); c.drawRect(1, 1, 6, 4, 0x11223344); c.drawCircle(4, 4, 3, 0x55667788); System.out.println("lines " + hex(c));
        c = new Pixmap(9, 9); c.fillRect(-2, 3, 6, 10, 0x01020304); c.fillCircle(5, 4, 3, 0x0a0b0c0d); System.out.println("fills " + hex(c));
        System.out.println("flip " + hex(a.flipX()) + " " + hex(a.flipY()) + " " + hex(a.crop(2, 1, 4, 3)));
        System.out.println("outline " + hex(a.outline(0xffffffff, 1)) + " " + hex(Pixmaps.outline(a, Color.red)) + " " + hex(Pixmaps.outline(new PixmapRegion(a, 1, 1, 6, 5), Color.blue, 2, 1)));
        System.out.println("scale " + hex(Pixmaps.scale(b, 1.7f, 0.6f)) + " " + hex(Pixmaps.scale(b, 7, 3, true)) + " " + hex(Pixmaps.resize(b, 7, 9, 0x01010101)) + " " + hex(Pixmaps.zoom(a, 2)) + " " + hex(Pixmaps.rotate(b, 90f)));
        c = a.copy(); Pixmaps.bleed(c); System.out.println("bleed1 " + hex(c));
        c = a.copy(); Pixmaps.bleed(c, 3); System.out.println("bleedn " + hex(c));
        c = a.copy(); Pixmaps.antialias(c); System.out.println("antialias " + hex(c));
        System.out.println("median " + hex(Pixmaps.median(a, 2, 0.5)));
        System.out.println("blendregion " + hex(Pixmaps.blend(new PixmapRegion(a, 0, 0, 5, 6), new PixmapRegion(b), 0.3f)));
        System.out.println("hue " + hex(Pixmaps.huePixmap(7, 1)));
        c = a.copy(); Pixmaps.flip(c); System.out.println("flipbuf " + hex(c));
    }
}
