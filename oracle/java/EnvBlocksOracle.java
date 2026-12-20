import arc.graphics.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.world.*;
import mindustry.world.blocks.environment.*;
import mindustry.world.meta.*;

import java.lang.reflect.*;

/** Blocks.load(): the environment region (first blocks, same ids): class, Block and Floor fields, references. */
public class EnvBlocksOracle{
    static String n(Object o){
        return o == null ? "null" : o instanceof Block b ? b.name : o instanceof mindustry.ctype.MappableContent m ? m.name : o.toString();
    }

    static void fields(Class<?> c, Object b) throws Exception{
        for(Field f : c.getDeclaredFields()){
            if(Modifier.isStatic(f.getModifiers())) continue;
            Class<?> t = f.getType();
            if(!(t.isPrimitive() || t == Color.class)) continue;
            f.setAccessible(true);
            Object v = f.get(b);
            System.out.println(f.getName() + " " + (v instanceof Float x ? Float.toString(x) : String.valueOf(v)));
        }
    }

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Items.load();
        StatusEffects.load();
        Liquids.load();
        Blocks.load();
        int count = Integer.parseInt(System.getProperty("envCount", "167"));
        for(Block b : Vars.content.blocks()){
            if(b.id >= count) break;
            System.out.println("# " + b.id + " " + b.name + " " + b.getClass().getSimpleName());
            fields(Block.class, b);
            if(b instanceof Floor fl){
                fields(Floor.class, fl);
                System.out.println("refs " + n(fl.itemDrop) + " " + n(fl.liquidDrop) + " " + n(fl.status) + " " + n(fl.wall) + " " + n(fl.decoration) + " " + n(fl.blendGroup));
            }else{
                System.out.println("refs " + n(b.itemDrop));
            }
            StringBuilder at = new StringBuilder("attrs");
            for(Attribute a : Attribute.all) at.append(' ').append(b.attributes.get(a));
            System.out.println(at);
        }
    }
}
