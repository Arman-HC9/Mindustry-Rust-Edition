import arc.graphics.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.entities.bullet.*;
import mindustry.type.*;
import mindustry.world.*;
import mindustry.world.consumers.*;

import java.lang.reflect.*;
import java.util.*;

/** Blocks.load() complete (after Items, StatusEffects, Liquids, Bullets, UnitTypes): every block after the
 * environment region with the primitive and Color fields of each class of its hierarchy (Block and below), its
 * requirements and consumers; then every bullet type created by the blocks (ids continue those of UnitTypes). */
public class BlocksOracle{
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

    static String vis(mindustry.world.meta.BuildVisibility v) throws Exception{
        for(Field f : mindustry.world.meta.BuildVisibility.class.getFields()){
            if(Modifier.isStatic(f.getModifiers()) && f.get(null) == v) return f.getName();
        }
        return "?";
    }

    static String name(Class<?> c){
        while(c.isAnonymousClass()) c = c.getSuperclass();
        return c.getSimpleName();
    }

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        Items.load();
        StatusEffects.load();
        Liquids.load();
        Bullets.load();
        UnitTypes.load();
        int firstBullet = Vars.content.getBy(ContentType.bullet).size;
        Blocks.load();
        int envCount = Integer.parseInt(System.getProperty("envCount", "167"));
        for(Block b : Vars.content.blocks()){
            if(b.id < envCount) continue;
            StringBuilder req = new StringBuilder();
            for(ItemStack s : b.requirements) req.append(' ').append(s.item.name).append(':').append(s.amount);
            System.out.println("# " + b.id + " " + b.name + " " + name(b.getClass()) + " category=" + b.category + " visibility=" + vis(b.buildVisibility) + " req=" + req.toString().trim());
            StringBuilder cons = new StringBuilder("consumers");
            Field cb = Block.class.getDeclaredField("consumeBuilder");
            cb.setAccessible(true);
            for(Consume c : (arc.struct.Seq<Consume>)cb.get(b)) cons.append(' ').append(name(c.getClass())).append(c.optional ? "?" : "").append(c.booster ? "+" : "");
            System.out.println(cons);
            chain(b, UnlockableContent.class, "");
        }
        for(Content c : Vars.content.getBy(ContentType.bullet)){
            if(c.id < firstBullet) continue;
            BulletType b = (BulletType)c;
            System.out.println("# bullet " + b.id + " " + name(b.getClass()) + " status=" + (b.status == null ? "null" : b.status.name)
                + " frag=" + (b.fragBullet == null ? "null" : b.fragBullet.id) + " interval=" + (b.intervalBullet == null ? "null" : b.intervalBullet.id)
                + " lightning=" + (b.lightningType == null ? "null" : b.lightningType.id));
            chain(b, Content.class, "");
        }
    }
}
