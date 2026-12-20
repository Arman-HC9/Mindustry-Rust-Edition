import arc.*;
import arc.files.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.Font.*;
import arc.graphics.g2d.GlyphLayout.*;
import arc.graphics.g2d.TextureAtlas.*;
import arc.mock.*;
import arc.struct.*;
import arc.util.*;

public class FontOracle{
    static String f(float v){ return Float.toString(v); }

    static class RecBatch extends Batch{
        @Override
        protected void draw(Texture texture, float[] v, int offset, int count){
            StringBuilder b = new StringBuilder("V " + texture.width + " " + count + ":");
            for(int i = offset; i < offset + count; i++) b.append(' ').append(f(v[i]));
            System.out.println(b);
        }

        @Override
        protected void draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation){
        }

        @Override
        protected void flush(){
        }
    }

    static void glyph(String name, Glyph g){
        if(g == null){
            System.out.println("glyph " + name + " null");
            return;
        }
        System.out.println("glyph " + name + " id=" + g.id + " src=" + g.srcX + "," + g.srcY + " size=" + g.width + "x" + g.height + " off=" + g.xoffset + "," + g.yoffset
        + " adv=" + g.xadvance + " page=" + g.page + " uv=" + f(g.u) + "," + f(g.v) + "," + f(g.u2) + "," + f(g.v2) + " fixed=" + g.fixedWidth
        + " k(B)=" + g.getKerning('B') + " k(A)=" + g.getKerning('A') + " k(b)=" + g.getKerning('b'));
    }

    static void layout(String label, GlyphLayout l){
        System.out.println("layout " + label + " " + f(l.width) + " " + f(l.height) + " runs=" + l.runs.size);
        for(GlyphRun run : l.runs){
            StringBuilder b = new StringBuilder("  run " + run + " adv:");
            for(int i = 0; i < run.xAdvances.size; i++) b.append(' ').append(f(run.xAdvances.get(i)));
            System.out.println(b);
        }
    }

    public static void main(String[] args){
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();
        Core.batch = new RecBatch();

        FontData data = new FontData(new Fi("oracle/data/test.fnt"), false);
        System.out.println("pad " + f(data.padTop) + " " + f(data.padRight) + " " + f(data.padBottom) + " " + f(data.padLeft));
        System.out.println("metrics lh=" + f(data.lineHeight) + " cap=" + f(data.capHeight) + " asc=" + f(data.ascent) + " desc=" + f(data.descent)
        + " down=" + f(data.down) + " xh=" + f(data.xHeight) + " space=" + f(data.spaceXadvance));
        System.out.println("images " + String.join(" ", data.imagePaths));
        glyph("missing", data.missingGlyph);

        Texture tex = new Texture(new Pixmap(128, 64));
        TextureRegion page0 = new TextureRegion(tex, 0, 0, 64, 64);
        AtlasRegion page1 = new AtlasRegion(tex, 64, 0, 60, 60);
        page1.offsetX = 2;
        page1.offsetY = 1;
        page1.originalHeight = 64;
        Font font = new Font(data, Seq.with(page0, page1), true);
        for(char c : "ABablxi-[Mz ".toCharArray()) glyph(String.valueOf(c), data.getGlyph(c));
        glyph("missing", data.missingGlyph);
        System.out.println("wrapIndex " + data.isWhitespace(' ') + " " + data.isBreakChar('-'));

        GlyphLayout l = new GlyphLayout();
        l.setText(font, "AB ab\nlix");
        layout("basic", l);
        l.setText(font, "AB ab li xx AB lil", Color.white, 30, Align.left, true);
        layout("wrap-left", l);
        l.setText(font, "AB ab li xx AB lil", Color.white, 30, Align.center, true);
        layout("wrap-center", l);
        l.setText(font, "AB ab li xx AB lil", Color.white, 30, Align.right, true);
        layout("wrap-right", l);
        l.setText(font, "ABABABAB", 0, 8, Color.white, 25, Align.left, false, "-");
        layout("truncate", l);
        l.setText(font, "ABABABAB", 0, 8, Color.white, 5, Align.left, false, "");
        layout("truncate-empty", l);
        l.setText(font, "AB    ", Color.white, 12, Align.left, true);
        layout("wrap-spaces", l);
        l.setText(font, "A\n\nB\n", Color.white, 0, Align.left, false);
        layout("blank", l);
        l.setText(font, "AzB", Color.white, 0, Align.left, false);
        layout("missing", l);
        data.markupEnabled = true;
        l.setText(font, "[#ff0000]A[]B[[x[red]a[#12345678]b[]l[unknown]i[#12]", Color.white, 0, Align.left, false);
        layout("markup", l);
        l.setText(font, "[sky]AB ab[] li [#00ff00]xx AB", Color.white, 28, Align.left, true);
        layout("markup-wrap", l);
        data.markupEnabled = false;
        data.breakChars = new char[]{'-'};
        l.setText(font, "AAA-BBB-AAA", Color.white, 25, Align.left, true);
        layout("break", l);
        data.breakChars = null;
        data.setScale(1.5f);
        l.setText(font, "AB ab li", Color.white, 40, Align.center, true);
        layout("scaled", l);
        data.setScale(1f);
        System.out.println("metrics lh=" + f(data.lineHeight) + " cap=" + f(data.capHeight) + " asc=" + f(data.ascent) + " desc=" + f(data.descent)
        + " down=" + f(data.down) + " xh=" + f(data.xHeight) + " space=" + f(data.spaceXadvance));

        System.out.println("# cache");
        font.setColor(0.5f, 0.25f, 1f, 1f);
        GlyphLayout drawn = font.draw("AB\nab x", 10.3f, 20.6f);
        layout("drawn", drawn);
        FontCache cache = font.getCache();
        cache.clear();
        cache.setText("ABab x", 0, 0);
        cache.tint(Color.red);
        cache.translate(1.6f, 2.4f);
        cache.setColors(Color.green, 1, 3);
        cache.draw();
        cache.setAlphas(0.5f);
        cache.draw(1, 4);
        cache.setUseIntegerPositions(false);
        cache.setText("lix", 0.3f, 0.7f);
        cache.setRotation(30, 1, 2);
        cache.draw(0.5f);
        System.out.println("cache " + f(cache.getX()) + " " + f(cache.getY()) + " " + cache.getVertexCount(0) + " " + cache.getVertexCount(1));
        font.setFixedWidthGlyphs("ABl");
        glyph("A", data.getGlyph('A'));
        glyph("l", data.getGlyph('l'));
        l.setText(font, "lAB l");
        layout("fixed", l);
        GlyphLayout scaled = font.draw("AB", 1, 2, Color.blue, 2f, false, Align.center);
        layout("draw-scaled", scaled);
    }
}
