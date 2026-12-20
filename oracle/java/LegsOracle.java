import arc.math.geom.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.graphics.*;

/** Leg geometry of the leg units: resetLegs (joint/base), legAngle, legOffset, and InverseKinematics. */
public class LegsOracle{
    static String f(float v){ return Float.toString(v); }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();

        for(var type : new mindustry.type.UnitType[]{UnitTypes.corvus, UnitTypes.atrax, UnitTypes.merui, UnitTypes.cleroi, UnitTypes.anthicus, UnitTypes.tecta, UnitTypes.collaris}){
            LegsUnit u = LegsUnit.create();
            u.team = Team.sharded;
            u.setType(type);
            u.set(12.5f, -7f);
            u.rotation = 33f;
            for(float base : new float[]{0f, 47f}){
                u.baseRotation = base;
                u.resetLegs(type == UnitTypes.atrax ? 1f : type.legLength);
                StringBuilder s = new StringBuilder(type.name + " base=" + f(base) + " n=" + u.legs.length + ":");
                for(int i = 0; i < u.legs.length; i++){
                    var l = u.legs[i];
                    Vec2 off = u.legOffset(new Vec2(), i);
                    s.append(" [").append(f(l.joint.x)).append(',').append(f(l.joint.y)).append(' ').append(f(l.base.x)).append(',').append(f(l.base.y))
                        .append(" a=").append(f(u.legAngle(i))).append(" o=").append(f(off.x)).append(',').append(f(off.y)).append(']');
                }
                System.out.println(s);
            }
        }
        float[][] cases = {{10f, 10f, 5f, 5f}, {4f, 6f, -3f, 8f}, {2f, 2f, 10f, 0f}, {7f, 3f, 0.5f, -0.25f}};
        for(float[] c : cases){
            for(boolean side : new boolean[]{true, false}){
                Vec2 r = new Vec2();
                boolean ok = InverseKinematics.solve(c[0], c[1], new Vec2(c[2], c[3]), side, r);
                System.out.println("ik " + ok + " " + f(r.x) + "," + f(r.y));
            }
        }
    }
}
