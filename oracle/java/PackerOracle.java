import arc.*;
import arc.graphics.*;
import arc.graphics.Texture.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.PixmapPacker.*;
import arc.graphics.g2d.TextureAtlas.*;
import arc.math.geom.*;
import arc.mock.*;
import arc.struct.*;
import java.util.*;

public class PackerOracle{
    static Pixmap pix(int w, int h, int seed){
        Pixmap p = new Pixmap(w, h);
        for(int y = 0; y < h; y++){
            for(int x = 0; x < w; x++){
                p.setRaw(x, y, (seed * 0x9E3779B1) ^ (x * 31 + y * 17) * 0x01010101 | 0xff);
            }
        }
        return p;
    }

    static long hash(Pixmap p){
        long h = 0;
        for(int y = 0; y < p.height; y++){
            for(int x = 0; x < p.width; x++){
                h = h * 31 + p.getRaw(x, y);
            }
        }
        return h;
    }

    static String r(Rect rect){
        PixmapPackerRect p = (PixmapPackerRect)rect;
        return (int)p.x + "," + (int)p.y + " " + (int)p.width + "x" + (int)p.height + " splits=" + Arrays.toString(p.splits) + " pads=" + Arrays.toString(p.pads)
        + " orig=" + p.originalWidth + "x" + p.originalHeight;
    }

    static void dump(String label, PixmapPacker packer){
        System.out.println(label + " pages=" + packer.getPages().size);
        for(int i = 0; i < packer.getPages().size; i++){
            Page page = packer.getPages().get(i);
            StringBuilder b = new StringBuilder("  page " + i + " hash=" + hash(page.getPixmap()) + " added=" + page.addedRects);
            for(var e : page.getRects()) b.append(" [").append(e.key).append(' ').append(r(e.value)).append(']');
            System.out.println(b);
        }
    }

    public static void main(String[] args){
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();

        for(int strategy = 0; strategy < 2; strategy++){
            PackStrategy s = strategy == 0 ? new GuillotineStrategy() : new SkylineStrategy();
            PixmapPacker packer = new PixmapPacker(64, 64, 2, strategy == 0, s);
            for(int i = 0; i < 12; i++){
                Rect rect = packer.pack("img" + i, pix(5 + (i * 7) % 19, 4 + (i * 5) % 13, i));
                System.out.println("pack img" + i + " -> " + r(rect) + " page=" + packer.getPageIndex("img" + i));
            }
            System.out.println("anon " + r(packer.pack(pix(3, 3, 99))));
            System.out.println("again " + r(packer.pack("img3", pix(5 + 21 % 19, 4 + 15 % 13, 50))));
            System.out.println("reserve " + r(packer.pack("blank", 6, 6)) + " " + r(packer.pack("blank", 6, 6)));
            try{
                packer.pack("huge", pix(80, 10, 1));
            }catch(Exception e){
                System.out.println("ERR " + e.getMessage());
            }
            dump("strategy" + strategy, packer);
            Seq<PixmapRegion> regions = new Seq<>();
            for(int i = 0; i < 6; i++) regions.add(new PixmapRegion(pix(3 + (i * 5) % 7, 2 + (i * 3) % 8, i)));
            packer.sort(regions);
            StringBuilder b = new StringBuilder("sorted");
            for(PixmapRegion reg : regions) b.append(' ').append(reg.width).append('x').append(reg.height);
            System.out.println(b);
            PixmapRegion region = packer.getRegion("img2");
            System.out.println("region " + region.x + "," + region.y + " " + region.width + "x" + region.height + " " + packer.getRect("nope") + " " + packer.getPageIndex("nope"));
        }

        // nine patch
        Pixmap patch = new Pixmap(10, 8);
        patch.fill(0x336699ff);
        for(int x = 0; x < 10; x++){ patch.setRaw(x, 0, 0); patch.setRaw(x, 7, 0); }
        for(int y = 0; y < 8; y++){ patch.setRaw(0, y, 0); patch.setRaw(9, y, 0); }
        patch.setRaw(3, 0, 0x000000ff); patch.setRaw(4, 0, 0x000000ff); patch.setRaw(5, 0, 0x000000ff);
        patch.setRaw(0, 2, 0x000000ff); patch.setRaw(0, 3, 0x000000ff);
        patch.setRaw(2, 7, 0x000000ff); patch.setRaw(3, 7, 0x000000ff); patch.setRaw(4, 7, 0x000000ff); patch.setRaw(5, 7, 0x000000ff); patch.setRaw(6, 7, 0x000000ff);
        PixmapPacker packer = new PixmapPacker(32, 32, 1, false);
        packer.setTransparentColor(new Color(0.1f, 0.2f, 0.3f, 0.4f));
        System.out.println("patch " + r(packer.pack("button.9", patch)));
        System.out.println("plain " + r(packer.pack("plain", pix(4, 4, 7))));
        dump("patches", packer);
        TextureAtlas atlas = packer.generateTextureAtlas(TextureFilter.nearest, TextureFilter.linear, false);
        for(AtlasRegion reg : atlas.getRegions()){
            System.out.println("atlas " + reg.name + " " + reg.getX() + "," + reg.getY() + " " + reg.width + "x" + reg.height + " off=" + reg.offsetX + "," + reg.offsetY
            + " orig=" + reg.originalWidth + "x" + reg.originalHeight + " splits=" + Arrays.toString(reg.splits) + " pads=" + Arrays.toString(reg.pads)
            + " uv=" + reg.u + "," + reg.v + "," + reg.u2 + "," + reg.v2);
        }
        System.out.println("textures " + atlas.getTextures().size + " added=" + packer.getPages().first().addedRects.size);
    }
}
