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

/** Bullet type classes: create, update (movement, drag, homing, weaving), collisions with buildings (tileRaycast) and units, pierce, splash, frags, lightning, knockback, status. */
public class BulletTypesOracle{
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

        java.util.List<BulletType> all = new java.util.ArrayList<>();
        BulletType laser = new LaserBulletType(20f); all.add(laser);
        BulletType shrapnel = new ShrapnelBulletType(){{ length = 120f; damage = 15f; }}; all.add(shrapnel);
        BulletType sap = new SapBulletType(){{ length = 150f; damage = 10f; }}; all.add(sap);
        BulletType rail = new RailBulletType(){{ length = 250f; damage = 40f; pierceDamageFactor = 0.5f; pierceCap = 3; }}; all.add(rail);
        BulletType point = new PointBulletType(){{ speed = 110f; damage = 30f; lifetime = 1.2f; }}; all.add(point);
        BulletType lightning = new LightningBulletType(){{ damage = 10f; lightningLength = 8; }}; all.add(lightning);
        BulletType flak = new FlakBulletType(4f, 5f); all.add(flak);
        BulletType artillery = new ArtilleryBulletType(2f, 3f){{ splashDamage = 30f; splashDamageRadius = 30f; lifetime = 60f; }}; all.add(artillery);
        BulletType emp = new EmpBulletType(){{ speed = 3f; damage = 10f; radius = 60f; lifetime = 60f; }}; all.add(emp);
        BulletType cont = new ContinuousLaserBulletType(10f){{ length = 120f; }}; all.add(cont);
        BulletType liquid = new LiquidBulletType(Liquids.water); all.add(liquid);
        BulletType m1 = new BasicBulletType(2f, 3f); all.add(m1);
        BulletType m2 = new BasicBulletType(3f, 4f); all.add(m2);
        BulletType multi = new MultiBulletType(2, m1, m2); all.add(multi);
        for(BulletType t : all) t.init();

        laser.create(null, Team.crux, 100f, 80f, 0f);
        shrapnel.create(null, Team.crux, 100f, 96f, 0f);
        sap.create(null, Team.crux, 100f, 100f, 0f);
        rail.create(null, Team.crux, 100f, 124f, 0f);
        point.create(null, Team.crux, 100f, 140f, 0f);
        lightning.create(null, Team.crux, 100f, 60f, 0f);
        flak.create(null, Team.crux, 100f, 100f, 0f);
        artillery.create(null, Team.crux, 100f, 140f, 0f);
        emp.create(null, Team.crux, 100f, 92f, 0f);
        cont.create(null, Team.crux, 100f, 96f, 0f);
        liquid.create(null, Team.crux, 100f, 88f, 0f);
        multi.create(null, Team.crux, 100f, 70f, 0f);
        dump("start");
        run(5, "t5");
        run(10, "t15");
        run(15, "t30");
        run(30, "t60");
    }
}
