import arc.*;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.mock.*;
import arc.util.*;
import mindustry.content.*;
import mindustry.entities.*;

import java.lang.reflect.*;

/** Fx: every effect rendered at three times of its life, with the vertices sent to the batch. */
public class FxOracle{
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
            System.out.println("R " + f(x) + " " + f(y) + " " + f(originX) + " " + f(originY) + " " + f(width) + " " + f(height) + " " + f(rotation)
            + " c=" + f(colorPacked) + " m=" + f(mixColorPacked));
        }

        @Override
        protected void flush(){
        }
    }

    public static void main(String[] args) throws Exception{
        Core.gl = Core.gl20 = new MockGL20();
        Core.graphics = new MockGraphics();
        Core.batch = new RecBatch();
        TextureAtlas atlas = new TextureAtlas();
        Texture tex = new Texture(new Pixmap(64, 64));
        atlas.addRegion("white", tex, 1, 1, 1, 1);
        atlas.addRegion("circle", tex, 0, 0, 32, 32);
        atlas.addRegion("shape-3", tex, 32, 0, 32, 32);
        Core.atlas = atlas;
        Lines.useLegacyLine = false;
        Color color = Color.valueOf("ff8040");
        for(Field field : Fx.class.getFields()){
            if(field.getType() != Effect.class) continue;
            Effect e = (Effect)field.get(null);
            System.out.println("# " + field.getName() + " id=" + e.id + " life=" + f(e.lifetime) + " clip=" + f(e.clip) + " layer=" + f(e.layer)
            + " follow=" + e.followParent + " rot=" + e.rotWithParent);
            for(float t : new float[]{0.1f, 0.5f, 0.9f}){
                System.out.println("t " + f(t));
                try{
                    float l = e.render(7, color, e.lifetime * t, e.lifetime, 30f, 100f, 50f, null);
                    System.out.println("= " + f(l) + " z=" + f(Draw.z()));
                }catch(Throwable ex){
                    System.out.println("EXC " + ex.getClass().getSimpleName());
                    Draw.reset();
                }
            }
        }
    }
}
