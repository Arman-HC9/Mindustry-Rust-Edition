import arc.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.math.geom.*;
import arc.mock.*;

public class DrawOracle{
    static StringBuilder out = new StringBuilder();

    static String f(float v){ return Float.toString(v); }

    static class RecBatch extends Batch{
        @Override
        protected void draw(Texture texture, float[] v, int offset, int count){
            StringBuilder b = new StringBuilder("V " + count + ":");
            for(int i = offset; i < offset + count; i++) b.append(' ').append(f(v[i]));
            System.out.println(b);
        }

        @Override
        protected void draw(TextureRegion region, float x, float y, float originX, float originY, float width, float height, float rotation){
            System.out.println("R " + f(region.u) + " " + f(region.v) + " " + f(region.u2) + " " + f(region.v2) + " | " + f(x) + " " + f(y) + " " + f(originX) + " " + f(originY) + " " + f(width) + " " + f(height) + " " + f(rotation)
            + " c=" + f(colorPacked) + " m=" + f(mixColorPacked));
        }

        float zval(){ return z; }

        @Override
        protected void flush(){
        }
    }

    public static void main(String[] args){
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();
        Core.batch = new RecBatch();
        TextureAtlas atlas = new TextureAtlas();
        Texture tex = new Texture(new Pixmap(64, 64));
        atlas.addRegion("white", tex, 1, 1, 1, 1);
        atlas.addRegion("circle", tex, 0, 0, 32, 32);
        Core.atlas = atlas;
        TextureRegion reg = new TextureRegion(tex, 8, 16, 16, 8);

        System.out.println("# draw");
        Draw.color(1f, 0.5f, 0.25f, 0.8f);
        System.out.println(f(Draw.getColorPacked()) + " " + Draw.getColor() + " a=" + f(Draw.getColorAlpha()));
        Draw.alpha(0.5f);
        System.out.println(Draw.getColor());
        Draw.mixcol(Color.red, 0.3f);
        System.out.println(Draw.getMixColor());
        Draw.mixcol(Color.red, Color.blue, 0.25f);
        System.out.println(Draw.getMixColor());
        Draw.tint(Color.green);
        System.out.println(Draw.getColor());
        Draw.color(Color.red, Color.blue, Color.green, 0.6f);
        System.out.println(Draw.getColor());
        Draw.color(0x11223344);
        System.out.println(Draw.getColor());
        Draw.mixcol();
        Draw.rect(reg, 10, 20);
        Draw.rect(reg, 10, 20, 30);
        Draw.rect(reg, 10, 20, 5, 6, 1, 2, 45);
        Draw.scl = 2f;
        Draw.scl(1.5f, 0.5f);
        Draw.rect(reg, 1, 2);
        Draw.reset();
        Draw.rectv(reg, 5, 6, 7, 8, 33, v -> v.scl(1.5f));
        Draw.quad(reg, 1, 2, 3f, 4, 5, 6f, 7, 8, 9f, 10, 11, 12f);
        Draw.zTransform(z -> z * 2f);
        Draw.z(3f);
        System.out.println("z " + f(Draw.z()) + " " + f(((RecBatch)Core.batch).zval()));
        Draw.zTransform();

        System.out.println("# fill");
        Draw.color(0.2f, 0.4f, 0.6f);
        Fill.quad(0, 0, 1, 0, 1, 1, 0, 1);
        Fill.tri(0, 0, 3, 0, 0, 3);
        Fill.poly(5, 5, 3, 10, 15);
        Fill.poly(5, 5, 4, 10, 15);
        Fill.poly(5, 5, 7, 10, 15);
        Fill.poly(5, 5, 8, 10);
        Fill.circle(1, 2, 3);
        Fill.rect(1, 2, 3, 4);
        Fill.rect(1, 2, 3, 4, 30);
        Fill.crect(1, 2, 3, 4);
        Fill.rects(1, 2, 3, 4, 5);
        Fill.square(1, 2, 3, 20);
        Fill.light(0, 0, 5, 10, Color.white, Color.clear);
        Fill.lightInner(0, 0, 3, 4, 10, 10, Color.white, Color.clear);
        Fill.dropShadow(0, 0, 10, 20, 4, 0.5f);
        Fill.arc(0, 0, 10, 0.3f, 10, 8);

        System.out.println("# lines");
        Lines.stroke(2f);
        Lines.line(0, 0, 10, 5);
        Lines.line(0, 0, 10, 5, false);
        Lines.lineAngle(1, 1, 30, 10);
        Lines.lineAngleCenter(1, 1, 30, 10);
        Lines.poly(0, 0, 6, 10);
        Lines.circle(0, 0, 5);
        Lines.polyline(new float[]{0, 0, 10, 0, 10, 10, 20, 10.5f, 0, 1}, 10, false);
        Lines.polyline(new float[]{0, 0, 10, 0, 10, 10, 0, 10}, 8, true);
        Lines.polyline(new float[]{0, 0, 10, 0, 0, 1, 5, 5}, 8, false);
        Lines.polyline(new float[]{0, 0, 10, 0, 20, 0}, 6, false);
        Lines.curve(0, 0, 5, 10, 15, 10, 20, 0, 4);
        Lines.arc(0, 0, 10, 0.25f, 5, 6);
        Lines.dashCircle(0, 0, 4);
        Lines.dashLine(0, 0, 10, 10, 4);
        Lines.spikes(0, 0, 3, 2, 3, 10);
        Lines.rect(1, 2, 10, 20, 1);
        Lines.square(0, 0, 5, 10);
        Lines.ellipse(12, 0, 0, 4, 2, 30);
        Lines.quad(0, 0, 5, 0, 5, 5, 0, 5);
        Lines.useLegacyLine = true;
        Lines.line(0, 0, 10, 5);
        Lines.line(0, 0, 10, 5, false);
        Lines.useLegacyLine = false;

        System.out.println("# ninepatch");
        Draw.color(0.9f, 0.8f, 0.7f, 0.6f);
        NinePatch np = new NinePatch(reg, 2, 3, 1, 2);
        np.setColor(new Color(0.5f, 1f, 1f, 1f));
        np.draw(1, 2, 30, 20);
        np.draw(1, 2, 3, 4, 30, 20, 1.5f, 2f, 15);
        np.draw(1, 2, 3, 4, 30, 20, 1.5f, 2f, 0);
        System.out.println(f(np.getTotalWidth()) + " " + f(np.getTotalHeight()) + " " + f(np.getPadLeft()) + " " + f(np.getPadBottom()));
        np.setPadding(1, 2, 3, 4);
        np.scale(2f, 0.5f);
        System.out.println(f(np.getPadLeft()) + " " + f(np.getPadRight()) + " " + f(np.getPadTop()) + " " + f(np.getPadBottom()) + " " + f(np.getLeftWidth()) + " " + f(np.getMiddleHeight()));
        tex.setFilter(Texture.TextureFilter.linear, Texture.TextureFilter.nearest);
        new NinePatch(reg, 0, 4, 0, 3).draw(0, 0, 10, 10);
        new NinePatch(reg).draw(5, 5, 6, 7);
        try{
            new NinePatch(new TextureRegion(tex, 0, 0, 4, 4), null, null, new TextureRegion(tex, 0, 0, 5, 4), null, null, null, null, null);
        }catch(Exception e){
            System.out.println("ERR " + e.getMessage());
        }
    }
}
