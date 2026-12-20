import arc.*;
import arc.math.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.*;
import mindustry.entities.bullet.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;
import mindustry.world.*;

/** Weapons: create, update (movement, drag, homing, weaving), collisions with buildings (tileRaycast) and units, pierce, splash, frags, lightning, knockback, status. */
public class WeaponOracle{
    static String f(float v){ return Float.toString(v); }

    static void dump(String step){
        StringBuilder s = new StringBuilder(step + ": bullets=" + Groups.bullet.size() + " |");
        for(Bullet b : Groups.bullet){
            s.append(' ').append(b.type.id).append('/').append(b.team.id).append('@').append(f(b.x)).append(',').append(f(b.y)).append(" t=").append(f(b.time)).append('/').append(f(b.lifetime)).append(" d=").append(f(b.damage)).append(" v=").append(f(b.vel.x)).append(',').append(f(b.vel.y)).append(" p=").append(b.collided.size);
        }
        System.out.println(s);
        s = new StringBuilder("  things:");
        for(Team t : new Team[]{Team.sharded, Team.crux}){
            for(Building b : t.data().buildings){
                s.append(' ').append(b.block.name).append('/').append(t.id).append('@').append(b.tileX()).append(',').append(b.tileY()).append('=').append(f(b.health));
            }
        }
        for(Unit u : Groups.unit){
            s.append(' ').append(u.type.name).append('/').append(u.team.id).append('=').append(f(u.health)).append(" @").append(f(u.x)).append(',').append(f(u.y)).append(" v=").append(f(u.vel.x)).append(',').append(f(u.vel.y)).append(" st=");
            for(StatusEffect e : Vars.content.statusEffects()) if(u.hasEffect(e)) s.append(e.name).append(';');
            for(WeaponMount m : u.mounts) s.append(" [r=").append(f(m.reload)).append(" rot=").append(f(m.rotation)).append(" h=").append(f(m.heat)).append(" rc=").append(f(m.recoil)).append(" w=").append(f(m.warmup)).append(" n=").append(m.totalShots).append(" b=").append(m.barrelCounter).append(" ch=").append(m.charging).append(']');
        }
        System.out.println(s);
    }

    static void run(int ticks, String name){
        for(int i = 0; i < ticks; i++){
            Time.update();
            Groups.update();
            for(Unit u : Groups.unit) for(WeaponMount m : u.mounts) m.weapon.update(u, m);
            Groups.bullet.update();
        }
        dump(name);
    }

    public static void main(String[] args){
        Vars.headless = true;
        //a minimal Core.app: `post` runs the task at once, headless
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
        Mathf.rand.setSeed(77);

        Vars.world.loadGenerator(40, 30, tiles -> {
            tiles.fill();
            tiles.getn(20, 10).setBlock(Blocks.copperWall, Team.sharded);
            tiles.getn(20, 12).setBlock(Blocks.copperWall, Team.sharded);
            tiles.getn(25, 15).setBlock(Blocks.copperWallLarge, Team.sharded);
        });
        UnitType[] types = {UnitTypes.dagger, UnitTypes.mace, UnitTypes.fortress, UnitTypes.dagger};
        Team[] teams = {Team.crux, Team.crux, Team.crux, Team.sharded};
        float[][] pos = {{60, 100}, {60, 140}, {60, 60}, {170, 100}};
        for(int i = 0; i < types.length; i++){
            Unit u = MechUnit.create();
            u.team = teams[i];
            u.setType(types[i]);
            u.set(pos[i][0], pos[i][1]);
            u.elevation = 0f;
            u.heal();
            u.add();
        }
        Vars.state.teams.updateTeamStats();
        for(Unit u : Groups.unit){
            if(u.team == Team.crux){
                u.controlWeapons(true, true);
                u.aim(170f, 100f);
            }
        }
        dump("start");
        run(10, "t10");
        run(20, "t30");
        run(40, "t70");
        run(60, "t130");
    }
}
