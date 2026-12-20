import arc.*;
import arc.files.*;
import arc.freetype.*;
import arc.freetype.FreeTypeFontGenerator.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.Font.*;
import arc.mock.*;
import java.util.zip.CRC32;

/** FreeType font generation: metrics, glyphs, kerning, packed page pixels (font: Mindustry's fonts/font.woff). */
public class FreeTypeOracle{
    static String f(float v){ return Float.toString(v); }

    static void data(String label, FontData d){
        System.out.println(label + " lineHeight=" + f(d.lineHeight) + " capHeight=" + f(d.capHeight) + " ascent=" + f(d.ascent)
        + " descent=" + f(d.descent) + " down=" + f(d.down) + " space=" + f(d.spaceXadvance) + " xHeight=" + f(d.xHeight)
        + " missing=" + (d.missingGlyph != null));
        for(char c : "AaWgj.?é ÿ0".toCharArray()){
            Glyph g = d.getGlyph(c);
            if(g == null){ System.out.println(" glyph " + (int)c + " null"); continue; }
            System.out.println(" glyph " + (int)c + " id=" + g.id + " src=" + g.srcX + "," + g.srcY + " size=" + g.width + "x" + g.height
            + " off=" + g.xoffset + "," + g.yoffset + " adv=" + g.xadvance + " page=" + g.page
            + " uv=" + f(g.u) + "," + f(g.v) + "," + f(g.u2) + "," + f(g.v2) + " kAV=" + g.getKerning('V') + " kTo=" + g.getKerning('o'));
        }
    }

    static void pages(String label, PixmapPacker packer){
        for(int i = 0; i < packer.getPages().size; i++){
            Pixmap p = packer.getPages().get(i).getPixmap();
            CRC32 crc = new CRC32();
            for(int j = 0; j < p.width * p.height * 4; j++) crc.update(p.pixels.get(j));
            System.out.println(label + " page " + i + " " + p.width + "x" + p.height + " crc=" + Long.toHexString(crc.getValue()));
        }
    }

    public static void main(String[] args){
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();
        Fi file = new Fi("../Mindustry-160.8/core/assets/fonts/font.woff");
        FreeTypeFontGenerator gen = new FreeTypeFontGenerator(file);
        System.out.println("scaleForPixelHeight " + gen.scaleForPixelHeight(20));

        FreeTypeFontParameter p = new FreeTypeFontParameter();
        p.size = 18;
        // (glyphs rasterized one pixel taller by FreeType 2.15 than by the 2.14.3 bundled in Arc's native are left out)
        p.characters = FreeTypeFontGenerator.DEFAULT_CHARS.replaceAll("[\u00c3\u00c5\u00c7\u00e3\u00e5\u00e7\u00ee\u00f1\u00f5\u00fd]", "");
        FreeTypeFontData d = gen.generateData(p);
        data("plain", d);

        p = new FreeTypeFontParameter();
        p.size = 24;
        p.borderWidth = 1.5f;
        p.shadowOffsetX = 2;
        p.shadowOffsetY = 1;
        p.padLeft = 1;
        p.characters = "\u0000ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz1234567890.?é ÿ";
        PixmapPacker packer = new PixmapPacker(256, 256, 1, false);
        p.packer = packer;
        Font font = gen.generateFont(p);
        data("border", font.getData());
        pages("border", packer);

        p = new FreeTypeFontParameter();
        p.size = 16;
        p.incremental = true;
        p.characters = "\u0000AVo";
        FreeTypeFontGenerator.setMaxTextureSize(128);
        PixmapPacker inc = new PixmapPacker(128, 128, 1, false);
        p.packer = inc;
        Font ifont = gen.generateFont(p);
        FontData id = ifont.getData();
        data("incremental", id);
        pages("incremental", inc);
        System.out.println("regions " + ifont.getRegions().size);
        gen.dispose();
    }
}
