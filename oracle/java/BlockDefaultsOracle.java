import arc.graphics.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.world.*;

import java.lang.reflect.*;

/** The default values of the primitive, String and Color fields of a new Block (declaration order). */
public class BlockDefaultsOracle{
    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Block b = new Block("test-block");
        for(Field f : Block.class.getDeclaredFields()){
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
