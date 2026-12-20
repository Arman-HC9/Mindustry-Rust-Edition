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
import mindustry.world.blocks.storage.*;
import mindustry.world.blocks.storage.CoreBlock.*;
import mindustry.world.blocks.storage.StorageBlock.*;

/** Cores and storage blocks: item network, capacity, linked storage, incineration, team change, destruction. */
public class CoreOracle{
    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ":");
        for(Team t : new Team[]{Team.sharded, Team.crux}){
            for(Building c : t.data().cores){
                CoreBuild core = (CoreBuild)c;
                s.append(" core/").append(t.id).append('@').append(core.tileX()).append(',').append(core.tileY()).append(" cap").append(core.storageCapacity).append(" tot").append(core.items.total());
                for(Item it : Vars.content.items()) if(core.items.get(it) > 0) s.append(' ').append(it.name).append('=').append(core.items.get(it));
            }
        }
        for(int y = 0; y < 24; y++) for(int x = 0; x < 24; x++){
            Building b = Vars.world.build(x, y);
            if(b instanceof StorageBuild sb && b.tile.x == x && b.tile.y == y){
                s.append(" [").append(b.block.name).append('@').append(x).append(',').append(y).append(" t").append(b.team.id).append(" linked").append(sb.linkedCore != null).append(" tot").append(b.items.total()).append(" same").append(sb.linkedCore != null && sb.items == sb.linkedCore.items).append(']');
            }
        }
        System.out.println(s);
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
        Mathf.rand.setSeed(3);

        Vars.world.loadGenerator(24, 24, tiles -> tiles.fill());
        Team t = Team.sharded;
        Vars.world.tile(10, 10).setBlock(Blocks.coreShard, t);
        Vars.world.tile(12, 10).setBlock(Blocks.container, t);
        Vars.world.tile(10, 7).setBlock(Blocks.vault, t);
        Vars.world.tile(6, 10).setBlock(Blocks.container, t);
        dump("placed");
        Building core = Vars.world.build(10, 10);
        Building cont = Vars.world.build(12, 10);
        Building far = Vars.world.build(6, 10);
        core.handleItem(core, Items.copper);
        core.handleStack(Items.lead, 40, null);
        cont.handleItem(core, Items.titanium);
        far.handleStack(Items.sand, 30, null);
        for(int i = 0; i < 200; i++){ core.handleStack(Items.coal, 1000, null); }
        dump("items");
        System.out.println("accept " + core.acceptItem(core, Items.copper) + " " + cont.acceptItem(core, Items.copper) + " " + far.acceptItem(core, Items.sand) + " max " + core.getMaximumAccepted(Items.copper) + " " + cont.getMaximumAccepted(Items.copper) + " " + far.getMaximumAccepted(Items.copper));
        //second container joins
        Vars.world.tile(10, 12).setBlock(Blocks.container, t);
        dump("second container");
        //remove one container from the network
        Vars.world.tile(12, 10).remove();
        dump("removed container");
        //a rival core
        Vars.world.tile(18, 18).setBlock(Blocks.coreShard, Team.crux);
        dump("rival");
        Vars.world.tile(10, 10).remove();
        dump("removed core");
    }
}
