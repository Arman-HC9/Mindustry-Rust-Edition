import arc.*;
import arc.backend.headless.*;
import arc.files.*;
import arc.struct.*;
import arc.util.*;
import mindustry.*;
import mindustry.core.*;
import mindustry.ctype.*;
import mindustry.game.EventType.*;
import mindustry.mod.*;
import mindustry.net.Net;
import arc.graphics.*;
import arc.graphics.g2d.*;
import arc.math.*;
import arc.math.geom.*;
import mindustry.entities.*;
import mindustry.entities.abilities.*;
import mindustry.entities.bullet.*;
import mindustry.entities.part.*;
import mindustry.entities.part.DrawPart.*;
import mindustry.entities.pattern.*;
import mindustry.game.Team;
import mindustry.type.*;
import mindustry.world.blocks.*;
import mindustry.world.blocks.units.*;
import mindustry.world.consumers.*;
import mindustry.world.draw.*;
import mindustry.world.meta.*;
import java.io.FileOutputStream;
import java.lang.reflect.Modifier;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.IdentityHashMap;
import java.util.LinkedHashMap;
import java.util.Locale;
import java.util.TreeSet;
import static mindustry.Vars.*;

/** Loads the mods of a data folder in the original game, prints its log and writes every field of every content: `java -Ddump=<out> ModDump <data folder>`. See tools/content-compare.sh. */
public class ModDump{
    public static void main(String[] args) throws Exception{
        Log.useColors = false;
        Throwable[] err = {null};
        boolean[] done = {false};
        ApplicationCore core = new ApplicationCore(){
            @Override
            public void setup(){
                Core.settings.setDataDirectory(new Fi(args[0]));
                Locale.setDefault(Locale.ENGLISH);
                Core.bundle = I18NBundle.createBundle(Core.files.internal("bundles/bundle"), Locale.ENGLISH);
                headless = true;
                net = new Net(null);
                tree = new FileTree();
                Vars.init();
                world = new World(){ @Override public float getDarkness(int x, int y){ return 0; } };
                content.createBaseContent();
                mods.loadScripts();
                content.createModContent();
                add(logic = new Logic());
                add(netServer = new NetServer());
                content.init();
                mods.eachClass(Mod::init);
            }
            @Override
            public void init(){
                super.init();
                try{
                    dump();
                }catch(Throwable t){
                    err[0] = t;
                }
                done[0] = true;
                Thread.currentThread().interrupt();
            }
        };
        new HeadlessApplication(core, t -> err[0] = t);
        while(!done[0]){
            if(err[0] != null) break;
            Thread.sleep(10);
        }
        if(err[0] != null){ err[0].printStackTrace(); }
        System.exit(0);
    }

    // ---- the content dump: one line per field, `<type>:<name>.<field>... = <value>` (its Rust twin: mindustry/tools/src/tools/dump_content.rs)

    static final IdentityHashMap<Object, String> names = new IdentityHashMap<>();
    static final ArrayList<Object> stack = new ArrayList<>();
    static final StringBuilder out = new StringBuilder();
    static final PartParams[] params = {part(0.3f, 0.2f, 0.4f, 0.5f, 0.6f, 0.7f, 0.8f), part(0.9f, 0.75f, 0.1f, 0.05f, 0.35f, 0.15f, 0.65f)};

    static PartParams part(float warmup, float reload, float smooth, float heat, float recoil, float life, float charge){
        PartParams p = new PartParams();
        p.warmup = warmup; p.reload = reload; p.smoothReload = smooth; p.heat = heat; p.recoil = recoil; p.life = life; p.charge = charge;
        return p;
    }

    static void statics(Class<?> c, String prefix) throws Exception{
        for(java.lang.reflect.Field f : c.getDeclaredFields()){
            if(!Modifier.isStatic(f.getModifiers()) || f.getType().isPrimitive()) continue;
            f.setAccessible(true);
            Object v = f.get(null);
            if(v != null) names.putIfAbsent(v, prefix + f.getName());
        }
    }

    static void line(String path, String value){
        out.append(path).append(" = ").append(value.replace("\\", "\\\\").replace("\n", "\\n")).append('\n');
    }

    static void dump() throws Exception{
        statics(mindustry.gen.Sounds.class, "sound:");
        statics(mindustry.gen.Musics.class, "music:");
        statics(mindustry.content.Fx.class, "fx:");
        statics(arc.graphics.Blending.class, "blending:");
        statics(mindustry.graphics.CacheLayer.class, "layer:");
        statics(mindustry.entities.UnitSorts.class, "sort:");
        statics(mindustry.world.meta.BuildVisibility.class, "visibility:");
        for(ContentType type : ContentType.all){
            for(Content c : Vars.content.getBy(type)){
                String path = type + ":" + (c instanceof MappableContent m ? m.name : "" + c.id);
                line(path + ".id", "" + c.id);
                object(path, c);
            }
        }
        //what the "content errors" dialog shows
        ArrayList<String> errors = new ArrayList<>();
        for(var mod : mods.list()){
            for(Content c : mod.erroredContent) errors.add(mod.name + "/" + c.minfo.sourceFile.name() + ".error = " + c.minfo.error.replace("\\", "\\\\").replace("\n", "\\n"));
        }
        errors.sort(null);
        for(String error : errors) out.append("error:").append(error).append('\n');
        try(FileOutputStream f = new FileOutputStream(System.getProperty("dump", "java-dump.txt"))){
            f.write(out.toString().getBytes("UTF-8"));
        }
    }

    static Class<?> named(Object o){
        Class<?> c = o.getClass();
        while(c.isAnonymousClass()) c = c.getSuperclass();
        return c;
    }

    static void object(String path, Object o) throws Exception{
        for(Object other : stack){
            if(other == o){
                line(path, "cycle");
                return;
            }
        }
        stack.add(o);
        line(path + ".class", named(o).getSimpleName());
        ArrayList<Class<?>> chain = new ArrayList<>();
        for(Class<?> c = o.getClass(); c != Object.class; c = c.getSuperclass()) chain.add(0, c);
        LinkedHashMap<String, java.lang.reflect.Field> fields = new LinkedHashMap<>();
        for(Class<?> c : chain){
            for(java.lang.reflect.Field f : c.getDeclaredFields()){
                if(Modifier.isTransient(f.getModifiers()) || Modifier.isStatic(f.getModifiers()) || f.isSynthetic()) continue;
                fields.put(f.getName(), f);
            }
        }
        for(java.lang.reflect.Field f : fields.values()){
            if(f.getName().equals("minfo") || f.getName().equals("stats") || f.getName().equals("id") || f.getName().equals("removed")) continue;
            f.setAccessible(true);
            value(path + "." + f.getName(), f.get(o), f.getType());
        }
        stack.remove(stack.size() - 1);
    }

    static String f(float v){
        return Float.toString(v == 0f ? 0f : v);
    }

    static String f3(float v){
        String s = String.format(Locale.ROOT, "%.3f", v);
        return s.equals("-0.000") ? "0.000" : s;
    }

    static String key(Object k){
        if(k instanceof MappableContent m) return m.getContentType() + ":" + m.name;
        if(k instanceof Attribute a) return a.name;
        return String.valueOf(k);
    }

    static void value(String path, Object v, Class<?> declared) throws Exception{
        if(TextureRegion.class.isAssignableFrom(declared) || declared == TextureRegion[].class || declared == TextureRegion[][].class || declared == TextureRegion[][][].class
        || declared == TextureRegion[][][][].class || Texture.class.isAssignableFrom(declared) || Pixmap.class.isAssignableFrom(declared)) return;
        if(v == null){
            line(path, "null");
            return;
        }
        String name = names.get(v);
        if(name != null){
            line(path, name);
        }else if(v instanceof Float x){
            line(path, f(x));
        }else if(v instanceof Number || v instanceof Boolean){
            line(path, v.toString());
        }else if(v instanceof String x){
            line(path, '"' + x + '"');
        }else if(v instanceof Enum<?> x){
            line(path, x.name());
        }else if(v instanceof Color x){
            line(path, x.toString());
        }else if(v instanceof Vec2 x){
            line(path, f(x.x) + "," + f(x.y));
        }else if(v instanceof Vec3 x){
            line(path, f(x.x) + "," + f(x.y) + "," + f(x.z));
        }else if(v instanceof Rect x){
            line(path, f(x.x) + "," + f(x.y) + "," + f(x.width) + "," + f(x.height));
        }else if(v instanceof Interp x){
            line(path, "interp " + f3(x.apply(0f)) + " " + f3(x.apply(0.1f)) + " " + f3(x.apply(0.3f)) + " " + f3(x.apply(0.5f)) + " " + f3(x.apply(0.8f)) + " " + f3(x.apply(1f)));
        }else if(v instanceof PartProgress x){
            line(path, "progress " + f3(x.get(params[0])) + " " + f3(x.get(params[1])));
        }else if(v instanceof BulletType x){
            line(path + ".id", "" + x.id);
            object(path, x);
        }else if(v instanceof MappableContent x){
            line(path, key(x));
        }else if(v instanceof Team x){
            line(path, "team:" + x.name);
        }else if(v instanceof Attribute x){
            line(path, "attribute:" + x.name);
        }else if(v instanceof Attributes x){
            for(Attribute a : Attribute.all){
                if(x.get(a) != 0f) line(path + "[" + a.name + "]", f(x.get(a)));
            }
        }else if(v instanceof ItemStack x){
            line(path, key(x.item) + "*" + x.amount);
        }else if(v instanceof LiquidStack x){
            line(path, key(x.liquid) + "*" + f(x.amount));
        }else if(v instanceof PayloadStack x){
            line(path, key(x.item) + "*" + x.amount);
        }else if(v instanceof mindustry.content.TechTree.TechNode x){
            line(path, (x.parent == null ? "root" : key(x.parent.content)) + " depth " + x.depth + " needs " + Arrays.toString(x.requirements));
            for(int i = 0; i < x.objectives.size; i++){
                Object o = x.objectives.get(i);
                line(path + ".objective." + i, o.toString());
            }
        }else if(v instanceof EnumSet<?> x){
            TreeSet<String> all = new TreeSet<>();
            for(Object e : x.array) all.add(e.toString());
            line(path, all.toString());
        }else if(v instanceof ObjectSet<?> x){
            TreeSet<String> all = new TreeSet<>();
            for(Object e : x) all.add(key(e));
            line(path, all.toString());
        }else if(v instanceof Seq<?> x){
            line(path + ".size", "" + x.size);
            for(int i = 0; i < x.size; i++) value(path + "." + i, x.get(i), Object.class);
        }else if(v.getClass().isArray()){
            int n = java.lang.reflect.Array.getLength(v);
            line(path + ".size", "" + n);
            for(int i = 0; i < n; i++) value(path + "." + i, java.lang.reflect.Array.get(v, i), Object.class);
        }else if(v instanceof ObjectMap<?, ?> x){
            line(path + ".size", "" + x.size);
            for(var e : x) value(path + "[" + key(e.key) + "]", e.value, Object.class);
        }else if(v instanceof ObjectFloatMap<?> x){
            line(path + ".size", "" + x.size);
            for(var e : x) line(path + "[" + key(e.key) + "]", f(e.value));
        }else if(v instanceof ObjectIntMap<?> x){
            line(path + ".size", "" + x.size);
            for(var e : x) line(path + "[" + key(e.key) + "]", "" + e.value);
        }else if(v instanceof Weapon || v instanceof Ability || v instanceof DrawBlock || v instanceof DrawPart || v instanceof DrawPart.PartMove || v instanceof ShootPattern || v instanceof Effect
        || v instanceof Consume || v instanceof UnitType.UnitEngine || v instanceof UnitFactory.UnitPlan || v instanceof UnitAssembler.AssemblerUnitPlan){
            object(path, v);
        }else{
            line(path, "?" + (v.getClass().isSynthetic() || v.getClass().isHidden() ? "lambda" : named(v).getSimpleName()));
        }
    }
}
