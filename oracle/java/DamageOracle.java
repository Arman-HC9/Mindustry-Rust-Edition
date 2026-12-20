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

/** Damage: radius damage on units and buildings (tileDamage rays, multiblocks, complete), status in radius, damageUnits, applyArmor. */
public class DamageOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ":");
        for(Team t : new Team[]{Team.sharded, Team.crux, Team.derelict}){
            for(Building b : t.data().buildings){
                s.append(' ').append(b.block.name).append('/').append(t.id).append('@').append(b.tileX()).append(',').append(b.tileY()).append('=').append(f(b.health));
            }
        }
        System.out.println(s);
        s = new StringBuilder("  units:");
        for(Unit u : Groups.unit){
            s.append(' ').append(u.type.name).append('/').append(u.team.id).append('=').append(f(u.health)).append(',').append(f(u.shield)).append(" v=").append(f(u.vel.x)).append(',').append(f(u.vel.y)).append(" st=");
            for(StatusEffect e : Vars.content.statusEffects()) if(u.hasEffect(e)) s.append(e.name).append(';');
        }
        System.out.println(s);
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
        Vars.state.rules.disableUnitCap = true;

        Vars.world.loadGenerator(40, 30, tiles -> {
            tiles.fill();
            int[][] walls = {{10, 10}, {11, 10}, {12, 10}, {10, 11}, {10, 12}, {13, 13}};
            for(int[] p : walls) tiles.getn(p[0], p[1]).setBlock(Blocks.copperWall, Team.sharded);
            tiles.getn(20, 15).setBlock(Blocks.copperWallLarge, Team.sharded);
            tiles.getn(22, 10).setBlock(Blocks.copperWall, Team.crux);
            tiles.getn(8, 20).setBlock(Blocks.titaniumWall, Team.derelict);
        });
        Unit[] units = new Unit[5];
        UnitType[] types = {UnitTypes.dagger, UnitTypes.flare, UnitTypes.dagger, UnitTypes.flare, UnitTypes.mace};
        Team[] teams = {Team.sharded, Team.sharded, Team.crux, Team.crux, Team.sharded};
        float[][] pos = {{90, 90}, {100, 100}, {96, 100}, {110, 96}, {170, 130}};
        for(int i = 0; i < units.length; i++){
            Unit u = (types[i] == UnitTypes.flare) ? UnitEntity.create() : MechUnit.create();
            u.team = teams[i];
            u.setType(types[i]);
            u.set(pos[i][0], pos[i][1]);
            u.elevation = types[i].flying ? 1f : 0f;
            u.heal();
            u.add();
            units[i] = u;
        }
        Vars.state.teams.updateTeamStats();
        dump("start");

        //crux damages sharded things around (96,96): complete = false rays, units
        Damage.damage(Team.crux, 90f, 90f, 40f, 30f);
        Time.update();
        dump("radius");
        Damage.damage(Team.crux, 100f, 100f, 60f, 10f, false, true, false);
        Time.update();
        dump("air only");
        Damage.damage(Team.crux, 100f, 100f, 60f, 30f, false, false, true);
        Time.update();
        dump("ground only");
        Damage.damage(Team.crux, 96f, 96f, 40f, 20f, true);
        Time.update();
        dump("complete");
        //damage inside a multiblock (copperWallLarge at 20,15 -> center 160+4,120+4)
        Damage.damage(Team.crux, 164f, 124f, 30f, 60f);
        Time.update();
        dump("multiblock");
        //no team: damages everything
        Damage.damage(null, 90f, 90f, 25f, 10f);
        Time.update();
        dump("any team");
        Damage.status(Team.crux, 96f, 96f, 80f, StatusEffects.burning, 120f, true, true);
        Damage.damageUnits(Team.sharded, 100f, 100f, 40f, 15f, u -> u.type == UnitTypes.dagger, u -> {});
        dump("status+units");
        System.out.println("armor " + f(Damage.applyArmor(10f, 3f)) + " " + f(Damage.applyArmor(10f, 30f)) + " " + f(Damage.applyArmor(0.5f, 0f)));
        Building absorber = Damage.findAbsorber(Team.crux, 0f, 0f, 300f, 300f);
        System.out.println("absorber " + (absorber == null ? "null" : absorber.block.name));
    }
}
