import arc.math.geom.*;
import mindustry.entities.*;

/** EntityCollisions.collide (swept AABB) on pseudo-random inputs. */
public class EntityCollisionsOracle{
    public static void main(String[] args){
        java.util.Random r = new java.util.Random(42);
        Vec2 out = new Vec2();
        for(int i = 0; i < 2000; i++){
            float[] v = new float[12];
            for(int j = 0; j < 12; j++) v[j] = (r.nextInt(5) == 0 ? 0f : (r.nextFloat() - 0.5f) * (j % 6 < 2 ? 40f : j % 6 < 4 ? 12f : 8f));
            v[2] = Math.abs(v[2]) + 1f; v[3] = Math.abs(v[3]) + 1f; v[8] = Math.abs(v[8]) + 1f; v[9] = Math.abs(v[9]) + 1f;
            out.set(-1f, -1f);
            boolean c = EntityCollisions.collide(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], out);
            System.out.println(c + " " + out.x + " " + out.y);
        }
    }
}
