import arc.struct.*;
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
import mindustry.world.meta.*;

/** BlockIndexer on a small world: ores, flags, enemies, damaged buildings, queries, tile changes; WaveSpawner spawns. */
public class BlockIndexerOracle{
    static String f(float v){ return Float.toString(v); }

    static String at(Building b){ return b == null ? "null" : b.block.name + "@" + b.tileX() + "," + b.tileY(); }
    static String at(Tile t){ return t == null ? "null" : t.x + "," + t.y; }

    static void dump(String step){
        var idx = Vars.indexer;
        StringBuilder s = new StringBuilder(step + ":");
        s.append(" present=");
        for(Item i : idx.getAllPresentOres()) s.append(i.name).append(',');
        for(Item i : new Item[]{Items.copper, Items.lead, Items.beryllium, Items.sand}) s.append(" ").append(i.name).append("[").append(idx.hasOre(i)).append(",").append(idx.hasWallOre(i)).append("]");
        s.append(" blocks=").append(idx.isBlockPresent(Blocks.copperWall)).append(idx.isBlockPresent(Blocks.duo)).append(idx.isBlockPresent(Blocks.mender)).append(idx.isBlockPresent(Blocks.oreCopper))
            .append(idx.isBlockPresent(Blocks.router)).append(idx.isBlockPresent(Blocks.spawn));
        System.out.println(s);
        for(Team team : new Team[]{Team.sharded, Team.crux}){
            var d = team.data();
            StringBuilder t = new StringBuilder("  " + team.name + ": buildings=" + d.buildings.size + " cap=" + d.unitCap + " types=");
            for(Block b : new Block[]{Blocks.copperWall, Blocks.duo, Blocks.mender, Blocks.router}) t.append(d.getCount(b)).append(',');
            t.append(" flags=");
            for(BlockFlag flag : BlockFlag.all) t.append(idx.getFlagged(team, flag).size).append(',');
            t.append(" enemy=");
            for(BlockFlag flag : BlockFlag.all) t.append(idx.getEnemy(team, flag).size).append(',');
            t.append(" damaged=").append(idx.getDamaged(team).size);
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
            //floor ores in several quadrants
            int[][] copper = {{3, 3}, {4, 3}, {45, 10}, {22, 41}, {23, 41}, {58, 48}};
            for(int[] p : copper) tiles.getn(p[0], p[1]).setOverlay(Blocks.oreCopper);
            int[][] lead = {{30, 30}, {31, 30}, {2, 47}};
            for(int[] p : lead) tiles.getn(p[0], p[1]).setOverlay(Blocks.oreLead);
            //sand floor drops sand
            tiles.getn(10, 10).setFloor(Blocks.sand.asFloor());
            //wall ores
            int[][] walls = {{12, 12}, {13, 12}, {50, 40}};
            for(int[] p : walls){
                tiles.getn(p[0], p[1]).setBlock(Blocks.stoneWall);
                tiles.getn(p[0], p[1]).setOverlay(Blocks.wallOreBeryllium);
            }
            //spawns
            tiles.getn(5, 25).setOverlay(Blocks.spawn);
            tiles.getn(40, 8).setOverlay(Blocks.spawn);
            //buildings
            Object[][] builds = {
                {Blocks.copperWall, 20, 20, Team.sharded}, {Blocks.copperWall, 21, 20, Team.sharded}, {Blocks.duo, 22, 22, Team.sharded},
                {Blocks.mender, 25, 25, Team.sharded}, {Blocks.router, 26, 25, Team.sharded},
                {Blocks.copperWall, 40, 30, Team.crux}, {Blocks.duo, 41, 32, Team.crux}, {Blocks.duo, 43, 32, Team.crux}, {Blocks.mender, 38, 28, Team.crux},
            };
            for(Object[] b : builds) tiles.getn((int)b[1], (int)b[2]).setBlock((Block)b[0], (Team)b[3]);
        });
        dump("loaded");

        var idx = Vars.indexer;
        StringBuilder s = new StringBuilder("ores:");
        for(float[] p : new float[][]{{0, 0}, {200, 200}, {400, 100}, {160, 330}, {470, 390}}){
            for(Item i : new Item[]{Items.copper, Items.lead, Items.sand}) s.append(' ').append(at(idx.findClosestOre(p[0], p[1], i)));
            s.append(' ').append(at(idx.findClosestWallOre(p[0], p[1], Items.beryllium))).append(" |");
        }
        System.out.println(s);

        s = new StringBuilder("spawns: n=" + Vars.spawner.countSpawns() + " ground=" + Vars.spawner.countGroundSpawns() + " flyer=" + Vars.spawner.countFlyerSpawns() + " first=" + at(Vars.spawner.getFirstSpawn()) + " list=");
        for(Tile t : Vars.spawner.getSpawns()) s.append(at(t)).append(';');
        System.out.println(s + " hasSpawns=" + Vars.state.hasSpawns());

        s = new StringBuilder("queries:");
        for(Team team : new Team[]{Team.sharded, Team.crux}){
            for(float[] p : new float[][]{{160, 160}, {320, 240}, {200, 200}}){
                s.append(' ').append(at(idx.findTile(team, p[0], p[1], 80f, b -> true)));
                s.append(' ').append(at(idx.findTile(team, p[0], p[1], 400f, b -> true, true)));
                s.append(' ').append(at(idx.findEnemyTile(team, p[0], p[1], 400f, b -> true)));
                s.append(' ').append(at(idx.findClosestFlag(p[0], p[1], team, BlockFlag.turret)));
            }
            s.append(" |");
        }
        System.out.println(s);
        s = new StringBuilder("each:");
        for(float[] p : new float[][]{{160, 160}, {320, 240}}){
            Seq<String> seen = new Seq<>();
            idx.allBuildings(p[0], p[1], 150f, b -> seen.add(at(b)));
            s.append(" all=").append(seen.toString(","));
            seen.clear();
            boolean any = idx.eachBlock(Team.crux, p[0], p[1], 200f, b -> true, b -> seen.add(at(b)));
            s.append(" crux=").append(any).append(seen.toString(","));
        }
        System.out.println(s);
        System.out.println("targets: " + Units.closestTarget(Team.crux, 160, 160, 300) + " | " + Units.findDamagedTile(Team.sharded, 0, 0));

        //damage
        Building duo = Vars.world.build(22, 22);
        duo.damage(10f);
        dump("damaged");
        System.out.println("damagedTile " + at(Units.findDamagedTile(Team.sharded, 0, 0)) + " health " + f(duo.health));
        duo.heal();
        dump("healed");

        //tile changes (events not generating)
        Vars.world.tile(20, 20).setBlock(Blocks.air);
        Vars.world.tile(30, 30).setBlock(Blocks.copperWall, Team.sharded);
        Vars.world.tile(3, 3).setBlock(Blocks.stoneWall);
        Vars.world.tile(12, 12).setBlock(Blocks.air);
        Vars.world.tile(13, 12).setOverlay(Blocks.air);
        Vars.world.tile(40, 30).setTeam(Team.sharded);
        dump("changed");
        s = new StringBuilder("ores2:");
        for(Item i : new Item[]{Items.copper, Items.lead, Items.beryllium}) s.append(' ').append(at(idx.findClosestOre(0, 0, i))).append(' ').append(at(idx.findClosestWallOre(0, 0, i)));
        System.out.println(s);
    }
}
