import arc.graphics.*;
import mindustry.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.entities.bullet.*;

import java.lang.reflect.*;
import java.util.*;

/** Bullets.load(): every bullet type, with the primitive and Color fields of each class of its hierarchy. */
public class BulletsOracle{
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
        Bullets.load();
        for(Content c : Vars.content.getBy(ContentType.bullet)){
            BulletType b = (BulletType)c;
            System.out.println("# " + b.id + " " + b.getClass().getSimpleName() + " status=" + (b.status == null ? "null" : b.status.name));
            List<Class<?>> chain = new ArrayList<>();
            for(Class<?> k = b.getClass(); k != Content.class; k = k.getSuperclass()) chain.add(0, k);
            for(Class<?> k : chain) fields(k, b);
        }
        //every bullet class with its default values (constructors without arguments)
        for(String n : new String[]{"ArtilleryBulletType", "BasicBulletType", "BombBulletType", "ContinuousBulletType", "ContinuousFlameBulletType", "ContinuousLaserBulletType", "EmpBulletType", "EmptyBulletType", "ExplosionBulletType", "FireBulletType", "FlakBulletType", "InterceptorBulletType", "LaserBoltBulletType", "LaserBulletType", "LightningBulletType", "LiquidBulletType", "MassDriverBolt", "MissileBulletType", "MultiBulletType", "PointBulletType", "PointLaserBulletType", "RailBulletType", "SapBulletType", "ShrapnelBulletType", "SpaceLiquidBulletType"}){
            Class<?> k = Class.forName("mindustry.entities.bullet." + n);
            BulletType b = (BulletType)k.getConstructor().newInstance();
            System.out.println("## " + n);
            List<Class<?>> chain = new ArrayList<>();
            for(Class<?> kk = k; kk != Content.class; kk = kk.getSuperclass()) chain.add(0, kk);
            for(Class<?> kk : chain) fields(kk, b);
        }
    }
}
