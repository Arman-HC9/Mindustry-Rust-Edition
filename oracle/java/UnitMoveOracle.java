import arc.math.geom.*;
import arc.util.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.gen.*;

/** Movement of a dagger (MechUnit) and a flare (UnitEntity): rotateMove, moveAt, approach, speed, walkExtend. */
public class UnitMoveOracle{
    static String f(float v){ return Float.toString(v); }

    static boolean walked(Object unit){
        try{
            var field = unit.getClass().getDeclaredField("walked");
            field.setAccessible(true);
            return field.getBoolean(unit);
        }catch(Exception e){ throw new RuntimeException(e); }
    }

    static void print(String step, Unit u){
        String s = step + ": rot=" + f(u.rotation) + " vel=" + f(u.vel.x) + "," + f(u.vel.y) + " speed=" + f(u.speed()) + " x=" + f(u.x) + " y=" + f(u.y);
        if(u instanceof MechUnit m) s += " base=" + f(m.baseRotation) + " walked=" + walked(u);
        System.out.println(s);
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();

        for(var type : new mindustry.type.UnitType[]{UnitTypes.dagger, UnitTypes.flare}){
            Unit u = type == UnitTypes.dagger ? MechUnit.create() : UnitEntity.create();
            u.team = Team.sharded;
            u.setType(type);
            u.elevation = type.flying ? 1f : 0f;
            u.heal();
            print(type.name, u);
            float[][] moves = {{1f, 0f, 1f}, {0f, 2f, 1f}, {-3f, 1f, 0.5f}, {0f, 0f, 2f}, {0.0001f, 0f, 1f}, {5f, -5f, 3f}};
            for(float[] m : moves){
                Time.delta = m[2];
                u.rotateMove(new Vec2(m[0], m[1]));
                print("rotateMove " + f(m[0]) + "," + f(m[1]), u);
                u.moveAt(new Vec2(m[1], m[0]));
                print("moveAt", u);
                u.approach(new Vec2(m[0] * 0.5f, m[1]));
                print("approach", u);
                u.lookAt(m[0] * 10f, m[1] * 10f);
                print("lookAt", u);
            }
            u.wobble(); print("wobble", u);
            u.updateBoosting(true); print("boost", u);
            System.out.println("pref=" + f(u.prefRotation()) + " grounded=" + u.isGrounded() + " flying=" + u.isFlying() + " drown=" + (u.drownFloor() == null ? "null" : u.drownFloor().name));
            if(u instanceof MechUnit m){
                for(float t : new float[]{0f, 1f, 3.5f, 7f, 9.9f, 12f, 15.5f, 20f, 33.3f, 100f}){
                    m.walkTime = t;
                    System.out.println("walk " + f(t) + " " + f(m.walkExtend(false)) + " " + f(m.walkExtend(true)));
                }
            }
        }
    }
}
