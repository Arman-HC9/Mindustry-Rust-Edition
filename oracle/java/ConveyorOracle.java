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
import mindustry.world.blocks.distribution.*;
import mindustry.world.blocks.distribution.Conveyor.*;

/** Conveyors: item acceptance from the back and the sides, movement, blending, clog, stack moves, write/read. */
public class ConveyorOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ":");
        for(int y = 3; y <= 8; y++){
            for(int x = 3; x <= 12; x++){
                Building b = Vars.world.build(x, y);
                if(b instanceof ConveyorBuild c){
                    s.append(" [").append(x).append(',').append(y).append(" r").append(c.rotation).append(" n").append(c.len).append(" it").append(c.items.total()).append(" bl").append(c.blendbits).append('/').append(c.blending).append(" a").append(c.aligned).append(" m").append(c.mid).append(" mi").append(f(c.minitem)).append(" cl").append(f(c.clogHeat));
                    for(int i = 0; i < c.len; i++) s.append(' ').append(c.ids[i] == null ? "null" : c.ids[i].name).append(':').append(f(c.xs[i])).append(',').append(f(c.ys[i]));
                    s.append(']');
                }
            }
        }
        System.out.println(s);
    }

    static void run(int ticks, String name){
        for(int i = 0; i < ticks; i++){
            Time.update();
            Groups.update();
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
        Vars.state.rules.disableUnitCap = true;
        Time.delta = 1f;
        Mathf.rand.setSeed(5);

        Vars.world.loadGenerator(20, 12, tiles -> tiles.fill());
        //a row of conveyors at y=5 (rotation 0), a side feeder at (7,6) pointing down, a titanium line at y=8
        for(int x = 4; x <= 11; x++) Vars.world.tile(x, 5).setBlock(x < 8 ? Blocks.conveyor : Blocks.titaniumConveyor, Team.sharded, 0);
        Vars.world.tile(7, 6).setBlock(Blocks.conveyor, Team.sharded, 3);
        Vars.world.tile(7, 7).setBlock(Blocks.conveyor, Team.sharded, 3);
        for(int x = 4; x <= 9; x++) Vars.world.tile(x, 8).setBlock(Blocks.titaniumConveyor, Team.sharded, x == 9 ? 3 : 0);
        Vars.world.tile(9, 7).setBlock(Blocks.titaniumConveyor, Team.sharded, 3);
        Vars.world.tile(9, 6).setBlock(Blocks.titaniumConveyor, Team.sharded, 3);
        dump("placed");

        Building feeder = Vars.world.build(4, 5);
        Building side = Vars.world.build(7, 7);
        Building src = Vars.world.build(4, 8);
        feeder.handleItem(feeder, Items.copper);
        run(5, "t5");
        feeder.handleItem(feeder, Items.lead);
        side.handleItem(side, Items.coal);
        src.handleItem(src, Items.sand);
        run(20, "t25");
        for(int i = 0; i < 4; i++){ if(feeder.acceptItem(feeder, Items.copper)) feeder.handleItem(feeder, Items.copper); run(3, "feed" + i); }
        run(60, "t100");
        //stacks
        Building mid = Vars.world.build(6, 5);
        System.out.println("acceptStack " + mid.acceptStack(Items.copper, 2, null) + " " + mid.removeStack(Items.lead, 1));
        mid.handleStack(Items.titanium, 2, null);
        dump("stack");
        run(40, "t140");
        //write / read round trip
        arc.util.io.ReusableByteOutStream out = new arc.util.io.ReusableByteOutStream();
        arc.util.io.Writes w = new arc.util.io.Writes(new java.io.DataOutputStream(out));
        mid.write(w);
        StringBuilder hex = new StringBuilder("write:");
        byte[] bytes = out.toByteArray();
        for(byte b : bytes) hex.append(String.format("%02x", b));
        System.out.println(hex);
        run(200, "t340");
    }
}
