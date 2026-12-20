import arc.math.*;
import arc.struct.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;

/** WaveSpawner.spawnEnemies: ground and flyer spawn groups on waves, with and without airUseSpawns (no buildings: the shockwave hits nothing). */
public class WaveSpawnerOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ": units=" + Groups.unit.size() + " spawning=" + Vars.spawner.isSpawning());
        System.out.println(s);
        for(Unit u : Groups.unit){
            StringBuilder t = new StringBuilder("  " + u.type.name + " team=" + u.team.id + " x=" + f(u.x) + " y=" + f(u.y) + " rot=" + f(u.rotation) + " shield=" + f(u.shield)
                + " elev=" + f(u.elevation) + " item=" + u.stack.item.name + "x" + u.stack.amount + " statuses=");
            for(StatusEffect e : Vars.content.statusEffects()) if(u.hasEffect(e)) t.append(e.name).append(':').append(f(u.getDuration(e))).append(',');
            System.out.println(t);
        }
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        for(var s : Vars.content.statusEffects()) s.init();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();
        Vars.net = new mindustry.net.Net(null);
        Vars.indexer = new BlockIndexer();
        Vars.spawner = new WaveSpawner();
        Vars.state.rules.waves = true;
        Vars.state.rules.waveTeam = Team.crux;

        Vars.world.loadGenerator(60, 50, tiles -> {
            tiles.fill();
            tiles.getn(5, 25).setOverlay(Blocks.spawn);
            tiles.getn(40, 8).setOverlay(Blocks.spawn);
        });

        SpawnGroup dag = new SpawnGroup(UnitTypes.dagger);
        dag.unitAmount = 2; dag.unitScaling = 2f; dag.shields = 5f; dag.shieldScaling = 1f; dag.end = 8;
        SpawnGroup fl = new SpawnGroup(UnitTypes.flare);
        fl.begin = 1; fl.unitAmount = 2; fl.effect = StatusEffects.boss; fl.items = new ItemStack(Items.silicon, 3);
        SpawnGroup one = new SpawnGroup(UnitTypes.mace);
        one.spawn = Point2pack(40, 8); one.begin = 2; one.spacing = 2;
        Vars.state.rules.spawns = Seq.with(dag, fl, one);

        for(int wave : new int[]{1, 2, 3}){
            Vars.state.wave = wave;
            Mathf.rand.setSeed(1000 + wave);
            Groups.unit.clear();
            Vars.spawner.spawnEnemies();
            dump("wave " + wave);
        }
        Vars.state.rules.airUseSpawns = true;
        Vars.state.wave = 2;
        Mathf.rand.setSeed(77);
        Groups.unit.clear();
        Vars.spawner.spawnEnemies();
        dump("wave 2 airUseSpawns");
    }

    static int Point2pack(int x, int y){ return arc.math.geom.Point2.pack(x, y); }
}
