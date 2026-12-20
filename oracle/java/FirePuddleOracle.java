import arc.*;
import arc.math.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;
import mindustry.world.*;

/** Fires and puddles: creation, spreading, burning out, reactions between liquids, extinguishing. */
public class FirePuddleOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ": all=" + Groups.all.size() + " sync=" + Groups.sync.size() + " |");
        for(Tile t : Vars.world.tiles){
            Fire fire = Fires.get(t);
            if(fire != null) s.append(" F").append(t.x).append(',').append(t.y).append('=').append(f(fire.time)).append('/').append(f(fire.lifetime));
        }
        s.append(" |");
        for(Tile t : Vars.world.tiles){
            Puddle p = Puddles.get(t);
            if(p != null) s.append(" P").append(t.x).append(',').append(t.y).append('=').append(p.liquid == null ? "null" : p.liquid.name).append(':').append(f(p.amount));
        }
        System.out.println(s);
    }

    static void run(int ticks, String name){
        for(int i = 0; i < ticks; i++){
            Time.update();
            Groups.update();
            Groups.bullet.update();
        }
        dump(name);
    }

    public static void main(String[] args){
        Vars.headless = true;
        Core.app = (arc.Application)java.lang.reflect.Proxy.newProxyInstance(arc.Application.class.getClassLoader(), new Class[]{arc.Application.class}, (proxy, method, a) -> {
            if(method.getName().equals("post")) ((Runnable)a[0]).run();
            Class<?> r = method.getReturnType();
            if(method.getName().equals("isHeadless")) return true;
            if(r == boolean.class) return false;
            if(r == int.class) return 0;
            if(r == long.class) return 0L;
            if(r == float.class) return 0f;
            return null;
        });
        Core.audio = new arc.mock.MockAudio();
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        for(var s : Vars.content.statusEffects()) s.init();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);
        Vars.collisions = new EntityCollisions();
        Vars.indexer = new BlockIndexer();
        Vars.spawner = new WaveSpawner();
        Time.delta = 1f;
        Mathf.rand.setSeed(2024);

        Vars.world.loadGenerator(30, 30, tiles -> {
            tiles.fill();
        });
        Vars.world.tile(5, 5).setBlock(Blocks.container, Team.sharded);
        Vars.world.tile(8, 5).setBlock(Blocks.copperWall, Team.sharded);
        Vars.world.tile(5, 5).build.items.add(Items.coal, 100);
        Time.delta = 1f;

        Fires.create(Vars.world.tile(5, 5));
        Fires.create(Vars.world.tile(20, 20));
        dump("fires");
        for(int i = 0; i < 60; i++){ Time.update(); Groups.update(); Groups.bullet.update(); Building bb = Vars.world.tile(5,5).build; StringBuilder q = new StringBuilder("dbg " + i + " b=" + (bb == null ? "null" : f(bb.health)) + " bul=" + Groups.bullet.size() + " fires=" + Groups.all.size()); for(Bullet b : Groups.bullet) q.append(' ').append(b.type.id).append('@').append(f(b.x)).append(',').append(f(b.y)); System.out.println(q); }
        run(0, "t60");
        System.out.println("has " + Fires.has(5, 5) + " " + Fires.has(20, 20) + " " + Fires.has(1, 1));
        Fires.extinguish(Vars.world.tile(5, 5), 100f);
        run(1, "extinguished");

        Puddles.deposit(Vars.world.tile(10, 10), Liquids.oil, 40f);
        Puddles.deposit(Vars.world.tile(12, 10), Liquids.water, 30f);
        Puddles.deposit(Vars.world.tile(14, 10), Liquids.slag, 20f);
        Puddles.deposit(Vars.world.tile(10, 10), Vars.world.tile(10, 11), Liquids.oil, 5f);
        dump("puddles");
        run(40, "p40");
        //liquids reacting: slag onto oil (fire, fireballs), water onto slag (steam)
        Puddles.deposit(Vars.world.tile(14, 10), Liquids.water, 20f);
        Puddles.deposit(Vars.world.tile(10, 10), Liquids.slag, 20f);
        Puddles.deposit(Vars.world.tile(12, 10), Liquids.oil, 20f);
        run(60, "react60");
        Puddles.deposit(Vars.world.tile(25, 25), Liquids.neoplasm, 60f);
        Puddles.deposit(Vars.world.tile(26, 25), Liquids.cryofluid, 60f);
        for(int i = 0; i < 200; i++){ Time.update(); Groups.update(); Groups.bullet.update(); StringBuilder q = new StringBuilder("dbg2 " + i + " bul=" + Groups.bullet.size() + " all=" + Groups.all.size()); for(Bullet b : Groups.bullet) q.append(' ').append(b.type.id).append('@').append(f(b.x)).append(',').append(f(b.y)); System.out.println(q); }
        run(0, "t200");
        System.out.println("hasLiquid " + Puddles.hasLiquid(Vars.world.tile(12, 10), Liquids.oil) + " " + Puddles.hasLiquid(Vars.world.tile(12, 10), Liquids.water));
    }
}
