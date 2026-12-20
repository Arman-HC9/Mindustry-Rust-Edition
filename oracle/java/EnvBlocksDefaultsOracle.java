import arc.graphics.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.world.*;

import java.lang.reflect.*;

/** Default primitive and Color field values of each environment block class created with a name (whole hierarchy). */
public class EnvBlocksDefaultsOracle{
    static final String[] classes = {"AirBlock", "Cliff", "ColoredFloor", "EmptyFloor", "OverlayFloor", "Prop", "RemoveOre",
    "RemoveWall", "RuneOverlay", "SeaBush", "Seaweed", "ShallowLiquid", "SpawnBlock", "StaticProp", "StaticWall", "SteamVent",
    "TallBlock", "TiledFloor", "TiledWall", "TreeBlock", "WobbleProp", "CharacterOverlay", "ColoredWall", "StaticTree", "OreBlock"};

    public static void main(String[] args) throws Exception{
        Vars.content = new ContentLoader();
        for(String name : classes){
            Class<?> type = Class.forName("mindustry.world.blocks.environment." + name);
            Object b = type.getConstructor(String.class).newInstance("test-" + name.toLowerCase());
            System.out.println("# " + name);
            java.util.ArrayList<Class<?>> chain = new java.util.ArrayList<>();
            for(Class<?> c = type; c != Object.class && c != mindustry.ctype.UnlockableContent.class; c = c.getSuperclass()) chain.add(0, c);
            for(Class<?> c : chain){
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
}
