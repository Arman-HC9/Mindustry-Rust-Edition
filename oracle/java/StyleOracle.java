import arc.*;
import arc.files.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.graphics.g2d.TextureAtlas.*;
import arc.graphics.g2d.TextureAtlas.TextureAtlasData.*;
import arc.mock.*;
import arc.scene.style.*;
import arc.scene.ui.layout.*;
import arc.util.io.*;
import java.io.*;

public class StyleOracle{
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
            + " c=" + f(colorPacked));
        }

        @Override
        protected void flush(){
        }
    }

    static void sizes(String label, Drawable d){
        System.out.println(label + " " + d + " min=" + f(d.getMinWidth()) + "x" + f(d.getMinHeight()) + " lrtb=" + f(d.getLeftWidth()) + "," + f(d.getRightWidth()) + "," + f(d.getTopHeight()) + "," + f(d.getBottomHeight()) + " img=" + f(d.imageSize()));
    }

    public static void main(String[] args) throws Exception{
        Core.app = new MockApplication(){
            @Override
            public ApplicationType getType(){
                return ApplicationType.desktop;
            }
        };
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();
        Core.batch = new RecBatch();
        Scl.setProduct(1.5f);

        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        Writes w = new Writes(new DataOutputStream(bytes));
        for(byte b : TextureAtlasData.formatHeader) w.b(b);
        w.b(0);
        w.b(1);
        w.str("page.png");
        w.s(64); w.s(64);
        w.b(0); w.b(0); w.b(0); w.b(0);
        w.i(3);
        Object[][] regions = {{"button", 0, 0, 16, 16, true}, {"plain", 16, 0, 8, 6, false}, {"error", 32, 0, 4, 4, false}};
        for(Object[] r : regions){
            w.str((String)r[0]);
            w.s((Integer)r[1]); w.s((Integer)r[2]); w.s((Integer)r[3]); w.s((Integer)r[4]);
            w.bool(false);
            boolean split = (Boolean)r[5];
            w.bool(split);
            if(split){ w.s(4); w.s(5); w.s(3); w.s(6); }
            w.bool(split);
            if(split){ w.s(1); w.s(2); w.s(3); w.s(4); }
        }
        w.close();
        File file = File.createTempFile("style", ".aatls");
        file.deleteOnExit();
        try(FileOutputStream out = new FileOutputStream(file)){ out.write(bytes.toByteArray()); }

        TextureAtlasData data = new TextureAtlasData(new Fi(file), new Fi("."), false);
        for(AtlasPage page : data.getPages()) page.texture = new Texture(new Pixmap(64, 64));
        TextureAtlas atlas = new TextureAtlas(data);
        atlas.setDrawableScale(2f);

        System.out.println("scl " + f(Scl.scl(3f)));
        Drawable plain = atlas.drawable("plain");
        sizes("plain", plain);
        System.out.println("cached " + (plain == atlas.drawable("plain")));
        Drawable button = atlas.drawable("button");
        sizes("button", button);
        sizes("missing", atlas.drawable("missing"));
        System.out.println("drawables " + atlas.getDrawables().size);

        sizes("scaledCopy", new ScaledNinePatchDrawable((NinePatchDrawable)button));
        sizes("npCopy", new NinePatchDrawable((NinePatchDrawable)button));
        sizes("npTint", ((NinePatchDrawable)button).tint(Color.red));
        sizes("trCopy", new TextureRegionDrawable((TextureRegionDrawable)plain));
        sizes("trTint", ((TextureRegionDrawable)plain).tint(Color.blue));
        TiledDrawable tiled = new TiledDrawable((TextureRegionDrawable)plain);
        sizes("tiled", tiled);
        sizes("tiledTint", tiled.tint(Color.green));
        BaseDrawable named = new BaseDrawable(plain);
        named.setName("named");
        sizes("named", new BaseDrawable(named));
        sizes("scaledNew", new ScaledNinePatchDrawable(atlas.createPatch("button"), 0.5f));

        System.out.println("# draw");
        plain.draw(1, 2, 30, 40);
        plain.draw(1, 2, 3, 4, 30, 40, 2, 0.5f, 45);
        ((TextureRegionDrawable)atlas.drawable("plain")).tint(Color.red).draw(0, 0, 5, 5);
        tiled.draw(0, 0, 20, 13);
        tiled.setTileSize(7, 4);
        tiled.draw(10, 10, 20, 9);
        button.draw(0, 0, 50, 30);
        button.draw(0, 0, 1, 1, 50, 30, 1, 1, 10);
        new NinePatchDrawable((NinePatchDrawable)button).draw(5, 5, 40, 20);

        System.out.println("# patch");
        NinePatch p = atlas.createPatch("button");
        System.out.println(f(p.getTotalWidth()) + " " + f(p.getTotalHeight()) + " " + f(p.getPadLeft()) + " " + f(p.getPadRight()) + " " + f(p.getPadTop()) + " " + f(p.getPadBottom()));
        System.out.println(atlas.createPatch("nothing"));
        try{
            atlas.createPatch("plain");
        }catch(IllegalArgumentException e){
            System.out.println("ERR " + e.getMessage());
        }
    }
}
