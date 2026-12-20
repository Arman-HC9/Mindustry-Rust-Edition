import arc.*;
import arc.math.*;
import arc.math.geom.*;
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

/** Junction, router, sorter, overflow gate, item bridge, ducts and stack conveyors fed by conveyors. */
public class DistributionOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ":");
        for(int y = 0; y < 18; y++){
            for(int x = 0; x < 24; x++){
                Building b = Vars.world.build(x, y);
                if(b != null && b.tile.x == x && b.tile.y == y){
                    s.append(" [").append(b.block.name).append('@').append(x).append(',').append(y).append(" r").append(b.rotation).append(" t").append(b.items == null ? -1 : b.items.total());
                    if(b.items != null) for(Item it : Vars.content.items()) if(b.items.get(it) > 0) s.append(' ').append(it.name).append('=').append(b.items.get(it));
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

    static void conveyors(int x1, int x2, int y, int rot){
        for(int x = x1; x <= x2; x++) Vars.world.tile(x, y).setBlock(Blocks.conveyor, Team.sharded, rot);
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
        Mathf.rand.setSeed(11);

        Vars.world.loadGenerator(24, 18, tiles -> tiles.fill());
        Team t = Team.sharded;
        //junction line: conveyors -> junction -> conveyors
        conveyors(2, 3, 2, 0);
        Vars.world.tile(4, 2).setBlock(Blocks.junction, t, 0);
        conveyors(5, 7, 2, 0);
        //router with three outputs
        conveyors(2, 3, 5, 0);
        Vars.world.tile(4, 5).setBlock(Blocks.router, t, 0);
        conveyors(4, 4, 6, 1); conveyors(4, 4, 4, 3);
        conveyors(5, 5, 5, 0);
        //sorter set to copper
        Vars.world.tile(6, 5).setBlock(Blocks.sorter, t, 0);
        conveyors(7, 8, 5, 0); conveyors(6, 6, 6, 1); conveyors(6, 6, 4, 3);
        //overflow gate: front conveyor goes up into a dead end to clog
        conveyors(2, 3, 9, 0);
        Vars.world.tile(4, 9).setBlock(Blocks.overflowGate, t, 0);
        conveyors(5, 5, 9, 1); conveyors(5, 5, 10, 1); conveyors(5, 5, 11, 1);
        conveyors(4, 4, 10, 1); conveyors(4, 4, 8, 3);
        //item bridge: conveyor -> bridge (14,3) linked to (17,3) -> conveyor
        conveyors(11, 13, 3, 0);
        Vars.world.tile(14, 3).setBlock(Blocks.itemBridge, t, 0);
        Vars.world.tile(17, 3).setBlock(Blocks.itemBridge, t, 0);
        conveyors(18, 20, 3, 0);
        //duct chain
        Vars.world.tile(11, 7).setBlock(Blocks.duct, t, 0);
        Vars.world.tile(12, 7).setBlock(Blocks.duct, t, 0);
        Vars.world.tile(13, 7).setBlock(Blocks.ductRouter, t, 0);
        Vars.world.tile(14, 7).setBlock(Blocks.duct, t, 0);
        Vars.world.tile(13, 8).setBlock(Blocks.duct, t, 1);
        Vars.world.tile(13, 6).setBlock(Blocks.duct, t, 3);
        //stack conveyor line (loading dock -> mover -> unloading)
        for(int x = 11; x <= 16; x++) Vars.world.tile(x, 12).setBlock(Blocks.plastaniumConveyor, t, 0);

        Vars.world.tile(6, 5).build.configured(null, Items.copper);
        Vars.world.tile(13, 7).build.configured(null, Items.lead);
        Vars.world.tile(14, 3).build.configured(null, 3 + 17 * 0 + 0 == 3 ? Point2.pack(17, 3) : 0);
        dump("placed");

        Building[] feeders = {Vars.world.build(2, 2), Vars.world.build(2, 5), Vars.world.build(2, 9), Vars.world.build(11, 3)};
        Item[] seq = {Items.copper, Items.lead, Items.coal, Items.sand, Items.copper, Items.copper, Items.lead, Items.titanium};
        int n = 0;
        for(int round = 0; round < 8; round++){
            for(Building fb : feeders){
                Item it = seq[(n++) % seq.length];
                if(fb.acceptItem(fb, it)) fb.handleItem(fb, it);
            }
            run(7, "r" + round);
        }
        Building duct = Vars.world.build(11, 7);
        for(int i = 0; i < 6; i++){
            Item it = seq[i];
            if(duct.acceptItem(duct, it)) duct.handleItem(duct, it);
            run(9, "duct" + i);
        }
        run(150, "t200");
    }
}
