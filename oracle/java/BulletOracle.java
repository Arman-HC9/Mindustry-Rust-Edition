import arc.*;
import arc.math.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.*;
import mindustry.entities.bullet.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;
import mindustry.world.*;

/** Bullets: create, update (movement, drag, homing, weaving), collisions with buildings (tileRaycast) and units, pierce, splash, frags, lightning, knockback, status. */
public class BulletOracle{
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
        }
        System.out.println(s);
    }

    static void run(int ticks, String name){
        for(int i = 0; i < ticks; i++){
            Time.update();
            Groups.update();
            Groups.unit.update();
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
        Unit[] units = new Unit[3];
        Team[] teams = {Team.sharded, Team.sharded, Team.crux};
        float[][] pos = {{230, 100}, {236, 140}, {120, 230}};
        for(int i = 0; i < units.length; i++){
            Unit u = MechUnit.create();
            u.team = teams[i];
            u.setType(UnitTypes.dagger);
            u.set(pos[i][0], pos[i][1]);
            u.elevation = 0f;
            u.heal();
            u.add();
            units[i] = u;
        }
        Vars.state.teams.updateTeamStats();

        BulletType plain = UnitTypes.dagger.weapons.first().bullet;
        plain.init();
        BulletType splash = new BasicBulletType(3f, 10f){{
            splashDamage = 40f; splashDamageRadius = 30f; knockback = 2f; status = StatusEffects.burning; statusDuration = 60f; lifetime = 90f;
            fragBullet = new BasicBulletType(2f, 5f){{ lifetime = 12f; }}; fragBullets = 3; fragRandomSpread = 90f;
        }};
        splash.init();
        BulletType pierce = new BasicBulletType(4f, 12f){{
            pierceCap = 2; pierce = true; pierceBuilding = true; lifetime = 70f; lightning = 2; lightningLength = 6; lightningDamage = 8f; lightningCone = 30f;
            homingPower = 0.05f; homingRange = 80f; weaveMag = 2f; weaveScale = 8f; drag = 0.01f;
        }};
        pierce.init();
        BulletType trailed = new BasicBulletType(2f, 4f){{ lifetime = 30f; accel = 0.05f; rotateSpeed = 1f; despawnHit = true; splashDamage = 12f; splashDamageRadius = 20f; }};
        trailed.init();

        plain.create(null, Team.crux, 100f, 80f, 0f);
        splash.create(null, Team.crux, 100f, 100f, 2f);
        pierce.create(null, Team.crux, 100f, 120f, 0f);
        trailed.create(null, Team.crux, 100f, 140f, 5f, 1f, 1.2f);
        dump("start");
        run(10, "t10");
        run(20, "t30");
        run(30, "t60");
        run(40, "t100");
    }
}
