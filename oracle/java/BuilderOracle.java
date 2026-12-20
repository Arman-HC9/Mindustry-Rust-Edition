import arc.*;
import arc.math.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.ai.types.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;
import mindustry.world.*;
import mindustry.world.blocks.*;
import mindustry.world.blocks.ConstructBlock.*;

/** BuilderComp.updateBuildLogic: placing, constructing, deconstructing, resource drain, stuck plans, out of range. */
public class BuilderOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step, Unit u, Building core){
        StringBuilder s = new StringBuilder(step + ":");
        for(int y = 8; y <= 13; y++){
            for(int x = 6; x <= 17; x++){
                Tile t = Vars.world.tile(x, y);
                if(t.build instanceof ConstructBuild c){
                    s.append(" [").append(x).append(',').append(y).append(' ').append(c.current.name).append('/').append(c.previous.name).append(" p").append(f(c.progress)).append(']');
                }else if(t.block() != Blocks.air && t.build != null && !(t.build instanceof mindustry.world.blocks.storage.CoreBlock.CoreBuild)){
                    s.append(" [").append(x).append(',').append(y).append(' ').append(t.block().name).append(" r").append(t.build.rotation).append(" t").append(t.team().id).append(']');
                }
            }
        }
        s.append(" core ").append(core.items.get(Items.copper)).append('/').append(core.items.get(Items.lead)).append('/').append(core.items.get(Items.graphite));
        s.append(" plans ").append(u.plans.size).append(" act ").append(u.activelyBuilding());
        for(BuildPlan p : u.plans) s.append(" {").append(p.x).append(',').append(p.y).append(p.breaking ? " brk" : "").append(" i").append(p.initialized).append(" s").append(p.stuck).append(" p").append(f(p.progress)).append('}');
        System.out.println(s);
    }

    static void run(int ticks, String name, Unit u, Building core){
        for(int i = 0; i < ticks; i++){
            Time.update();
            Groups.update();
            Groups.unit.update();
        }
        dump(name, u, core);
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
        for(Block b : new Block[]{Blocks.conveyor, Blocks.titaniumConveyor, Blocks.junction, Blocks.router, Blocks.duo, Blocks.graphitePress, Blocks.copperWall, Blocks.coreShard}) b.init();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);
        Vars.collisions = new EntityCollisions();
        Vars.indexer = new BlockIndexer();
        Vars.spawner = new WaveSpawner();
        Vars.pathfinder = new Pathfinder();
        Vars.controlPath = new ControlPathfinder();
        Vars.fogControl = new FogControl();
        Vars.state.rules.disableUnitCap = true;
        Time.delta = 1f;
        Mathf.rand.setSeed(5);

        Vars.world.loadGenerator(30, 20, tiles -> tiles.fill());
        Vars.world.tile(4, 10).setBlock(Blocks.coreShard, Team.sharded, 0);
        Building core = Vars.world.build(4, 10);
        core.items.add(Items.copper, 200);
        core.items.add(Items.lead, 100);
        //something to deconstruct
        Vars.world.tile(10, 12).setBlock(Blocks.copperWall, Team.sharded, 0);

        Unit u = UnitTypes.alpha.create(Team.sharded);
        u.set(9 * 8f, 10 * 8f);
        u.controller(new NoAI());
        u.add();

        u.addBuild(new BuildPlan(8, 10, 0, Blocks.conveyor));
        u.addBuild(new BuildPlan(9, 10, 0, Blocks.conveyor));
        u.addBuild(new BuildPlan(10, 10, 1, Blocks.junction));
        u.addBuild(new BuildPlan(12, 10, 2, Blocks.duo));
        u.addBuild(new BuildPlan(10, 12));
        u.addBuild(new BuildPlan(14, 10, 0, Blocks.graphitePress));
        dump("start", u, core);
        for(int i = 1; i <= 16; i++) run(25, "t" + (i * 25), u, core);
        //out of range plan
        u.addBuild(new BuildPlan(28, 18, 0, Blocks.conveyor));
        run(50, "far", u, core);
        //a plan blocked by the cost: titanium is missing
        u.plans.clear();
        u.addBuild(new BuildPlan(15, 13, 0, Blocks.titaniumConveyor));
        run(50, "stuck", u, core);
        core.items.add(Items.titanium, 10);
        run(100, "titanium", u, core);
        //infinite resources + instant build
        Vars.state.rules.infiniteResources = true;
        Vars.state.rules.instantBuild = true;
        u.addBuild(new BuildPlan(16, 9, 0, Blocks.router));
        u.addBuild(new BuildPlan(16, 10, 0, Blocks.router));
        run(5, "instant", u, core);
    }
}
