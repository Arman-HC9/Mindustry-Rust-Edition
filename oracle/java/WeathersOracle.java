import arc.graphics.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.type.*;
import mindustry.world.meta.*;

import java.lang.reflect.*;
import java.util.*;

/** Weathers.load(): every weather with the primitive and Color fields of its class hierarchy and its attributes. */
public class WeathersOracle{
    static void fields(Class<?> c, Object b) throws Exception{
        for(Field f : c.getDeclaredFields()){
            if(Modifier.isStatic(f.getModifiers())) continue;
            Class<?> t = f.getType();
            if(!(t.isPrimitive() || t == Color.class)) continue;
            f.setAccessible(true);
            Object v = f.get(b);
            System.out.println(c.getSimpleName() + "." + f.getName() + " " + (v instanceof Float x ? Float.toString(x) : String.valueOf(v)));
        }
    }

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Items.load();
        StatusEffects.load();
        Liquids.load();
        Weathers.load();
        for(Content c : Vars.content.getBy(ContentType.weather)){
            Weather w = (Weather)c;
            Class<?> k = w.getClass();
            while(k.isAnonymousClass()) k = k.getSuperclass();
            System.out.println("# " + w.id + " " + w.name + " " + k.getSimpleName() + " status=" + w.status.name);
            List<Class<?>> chain = new ArrayList<>();
            for(Class<?> x = k; x != UnlockableContent.class; x = x.getSuperclass()) chain.add(0, x);
            for(Class<?> x : chain) fields(x, w);
            StringBuilder at = new StringBuilder("attrs");
            for(Attribute a : Attribute.all) at.append(' ').append(w.attrs.get(a));
            System.out.println(at);
        }
    }
}
