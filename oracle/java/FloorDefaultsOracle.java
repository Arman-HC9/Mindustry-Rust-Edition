import arc.graphics.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.world.*;
import mindustry.world.blocks.environment.*;

import java.lang.reflect.*;

/** The default values of the primitive and Color fields of a new Floor: those of Block, then those of Floor. */
public class FloorDefaultsOracle{
    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Floor b = new Floor("test-floor");
        for(Class<?> c : new Class<?>[]{Block.class, Floor.class}){
            for(Field f : c.getDeclaredFields()){
                if(Modifier.isStatic(f.getModifiers())) continue;
                Class<?> t = f.getType();
                if(!(t.isPrimitive() || t == Color.class)) continue;
                f.setAccessible(true);
                Object v = f.get(b);
                String s = v instanceof Float x ? Float.toString(x) : String.valueOf(v);
                System.out.println(f.getName() + " " + t.getSimpleName() + " " + s);
            }
        }
    }
}
