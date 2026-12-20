import arc.graphics.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.entities.abilities.*;
import mindustry.entities.bullet.*;
import mindustry.type.*;

import java.lang.reflect.*;
import java.util.*;

/** UnitTypes.load(): every unit type with its weapons and abilities, then every bullet type (ids follow the Java
 * evaluation order): the primitive and Color fields of each class of their hierarchies. */
public class UnitTypesOracle{
    static void fields(Class<?> c, Object b, String prefix) throws Exception{
        for(Field f : c.getDeclaredFields()){
            if(Modifier.isStatic(f.getModifiers())) continue;
            Class<?> t = f.getType();
            if(!(t.isPrimitive() || t == Color.class)) continue;
            f.setAccessible(true);
            Object v = f.get(b);
            System.out.println(prefix + c.getSimpleName() + "." + f.getName() + " " + (v instanceof Float x ? Float.toString(x) : String.valueOf(v)));
        }
    }

    static void chain(Object o, Class<?> stop, String prefix) throws Exception{
        List<Class<?>> chain = new ArrayList<>();
        for(Class<?> k = o.getClass(); k != stop; k = k.getSuperclass()) chain.add(0, k);
        for(Class<?> k : chain){
            if(k.isAnonymousClass()) continue;
            fields(k, o, prefix);
        }
    }

    static String name(Class<?> c){
        return c.isAnonymousClass() ? c.getSuperclass().getSimpleName() : c.getSimpleName();
    }

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Items.load();
        StatusEffects.load();
        Liquids.load();
        Bullets.load();
        UnitTypes.load();
        for(Content c : Vars.content.getBy(ContentType.unit)){
            UnitType u = (UnitType)c;
            System.out.println("# " + u.id + " " + u.name + " " + name(u.getClass()) + " weapons=" + u.weapons.size + " abilities=" + u.abilities.size);
            chain(u, UnlockableContent.class, "");
            for(Weapon w : u.weapons){
                System.out.println("## weapon " + w.name + " " + name(w.getClass()) + " bullet=" + (w.bullet == null ? "null" : w.bullet.id));
                chain(w, Object.class, "  ");
            }
            for(Ability a : u.abilities){
                System.out.println("## ability " + name(a.getClass()));
                chain(a, Object.class, "  ");
            }
        }
        for(Content c : Vars.content.getBy(ContentType.bullet)){
            BulletType b = (BulletType)c;
            System.out.println("# bullet " + b.id + " " + name(b.getClass()) + " status=" + (b.status == null ? "null" : b.status.name)
                + " frag=" + (b.fragBullet == null ? "null" : b.fragBullet.id) + " interval=" + (b.intervalBullet == null ? "null" : b.intervalBullet.id)
                + " lightning=" + (b.lightningType == null ? "null" : b.lightningType.id));
            chain(b, Content.class, "");
        }
    }
}
