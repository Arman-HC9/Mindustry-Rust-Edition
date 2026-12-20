import arc.*;
import arc.struct.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.ai.Pathfinder.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.game.EventType.*;
import mindustry.gen.*;
import mindustry.world.*;

import java.util.*;

/** Pathfinder: packed tile data, the ground/legs/naval flowfield costs toward the spawn, next tiles, and a refresh after a tile change. */
public class PathfinderOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step, Flowfield field){
        int[] w = field.completeWeights;
        int imp = 0, sum = 0, max = 0;
        for(int v : w){ if(v == -1) imp++; else { sum += v; max = Math.max(max, v); } }
        StringBuilder s = new StringBuilder(step + ": complete=" + field.hasCompleteWeights() + " len=" + w.length + " impassable=" + imp + " sum=" + sum + " max=" + max + " hash=" + Arrays.hashCode(w) + " targets=" + (field.hasTargets() ? 1 : 0) + " w=");
        for(int[] p : new int[][]{{0, 0}, {5, 5}, {25, 20}, {44, 34}, {45, 35}, {10, 30}, {30, 10}}) s.append(w[p[0] + p[1] * 50]).append(',');
        System.out.println(s);
    }

    static void next(String step, Flowfield field){
        StringBuilder s = new StringBuilder(step + ": next=");
        for(int[] p : new int[][]{{0, 0}, {5, 5}, {25, 20}, {10, 30}, {30, 10}, {44, 34}, {45, 35}}){
            Tile t = Vars.world.tile(p[0], p[1]);
            Tile n = Vars.pathfinder.getTargetTile(t, field);
            Tile n4 = Vars.pathfinder.getTargetTile(t, field, false);
            s.append(n.x).append(',').append(n.y).append('/').append(n4.x).append(',').append(n4.y).append(' ');
        }
        System.out.println(s);
    }

    public static void main(String[] args) throws Exception{
        Vars.headless = true;
        //a minimal Core.app: `post` runs the task at once
        Core.app = (Application)java.lang.reflect.Proxy.newProxyInstance(Application.class.getClassLoader(), new Class[]{Application.class}, (proxy, method, a) -> {
            if(method.getName().equals("post")) ((Runnable)a[0]).run();
            Class<?> r = method.getReturnType();
            if(r == boolean.class) return false;
            if(r == int.class) return 0;
            if(r == long.class) return 0L;
            if(r == float.class) return 0f;
            return null;
        });
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        for(var s : Vars.content.statusEffects()) s.init();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);
        Vars.indexer = new BlockIndexer();
        Vars.spawner = new WaveSpawner();
        Vars.pathfinder = new Pathfinder();
        Vars.controlPath = new ControlPathfinder();
        Vars.state.rules.waves = true;
        Vars.state.rules.waveTeam = Team.crux;
        Vars.state.set(GameState.State.playing);

        Vars.world.loadGenerator(50, 40, tiles -> {
            tiles.fill();
            //a wall with a gap, a lake, a team block and a damaging floor
            for(int y = 0; y < 30; y++) if(y != 12) tiles.getn(20, y).setBlock(Blocks.stoneWall);
            for(int x = 28; x < 44; x++) tiles.getn(x, 25).setBlock(Blocks.stoneWall);
            for(int x = 5; x < 15; x++) for(int y = 20; y < 28; y++) tiles.getn(x, y).setFloor(Blocks.deepwater.asFloor());
            for(int x = 25; x < 30; x++) for(int y = 3; y < 8; y++) tiles.getn(x, y).setFloor(Blocks.slag.asFloor());
            for(int x = 32; x < 36; x++) tiles.getn(x, 10).setBlock(Blocks.copperWall, Team.sharded);
            for(int x = 38; x < 42; x++) tiles.getn(x, 12).setBlock(Blocks.copperWall, Team.crux);
            tiles.getn(45, 35).setOverlay(Blocks.spawn);
        });

        //packed tile data
        StringBuilder s = new StringBuilder("packed:");
        for(int[] p : new int[][]{{0, 0}, {19, 12}, {20, 11}, {20, 12}, {10, 24}, {5, 20}, {27, 5}, {33, 10}, {40, 12}, {45, 35}, {44, 25}}) s.append(' ').append(Integer.toHexString(Vars.pathfinder.get(p[0], p[1])));
        System.out.println(s);

        Flowfield ground = Vars.pathfinder.getField(Team.sharded, Pathfinder.costGround, Pathfinder.fieldCore);
        Thread.sleep(2000);
        dump("ground", ground);
        next("ground", ground);
        Flowfield legs = Vars.pathfinder.getField(Team.sharded, Pathfinder.costLegs, Pathfinder.fieldCore);
        Flowfield naval = Vars.pathfinder.getField(Team.crux, Pathfinder.costNaval, Pathfinder.fieldCore);
        Flowfield none = Vars.pathfinder.getField(Team.sharded, Pathfinder.costNone, Pathfinder.fieldCore);
        Flowfield hover = Vars.pathfinder.getField(Team.sharded, Pathfinder.costHover, Pathfinder.fieldCore);
        Thread.sleep(2000);
        dump("legs", legs); next("legs", legs);
        dump("naval", naval);
        dump("none", none); next("none", none);
        dump("hover", hover);
        for(int c : new int[]{Pathfinder.costGround, Pathfinder.costLegs, Pathfinder.costNaval, Pathfinder.costNeoplasm, Pathfinder.costNone, Pathfinder.costHover}){
            StringBuilder t = new StringBuilder("cost " + c + ":");
            for(int[] p : new int[][]{{0, 0}, {19, 12}, {20, 11}, {10, 24}, {27, 5}, {33, 10}, {40, 12}}) t.append(' ').append(Pathfinder.costTypes.get(c).getCost(Team.sharded.id, Vars.pathfinder.get(p[0], p[1])));
            System.out.println(t);
        }

        //close the gap: tile changes mark the fields dirty and refresh them
        Vars.world.tile(20, 12).setBlock(Blocks.copperWall, Team.sharded);
        Thread.sleep(150);
        Events.fire(Trigger.afterGameUpdate);
        Thread.sleep(2000);
        dump("closed", ground);
        next("closed", ground);
        Vars.world.tile(20, 12).setBlock(Blocks.air);
        Thread.sleep(150);
        Events.fire(Trigger.afterGameUpdate);
        Thread.sleep(2000);
        dump("reopened", ground);
        System.exit(0);
    }
}
