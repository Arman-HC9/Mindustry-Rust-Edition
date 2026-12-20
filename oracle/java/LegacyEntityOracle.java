import arc.util.io.*;
import mindustry.*;
import mindustry.ai.*;
import mindustry.content.*;
import mindustry.core.*;
import mindustry.entities.units.*;
import mindustry.game.*;
import mindustry.gen.*;
import mindustry.type.*;

import java.io.*;

/** Legacy entity definitions (@EntityDef(legacy = true)): which classes the unit types create, their class ids, and whether they read back what they write. */
public class LegacyEntityOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x));
        return s.toString();
    }

    static void probe(UnitType type){
        Unit u = type.create(Team.crux);
        u.set(3f, 4f);
        u.health = 11f;
        var bo = new ByteArrayOutputStream();
        u.write(new Writes(new DataOutputStream(bo)));
        byte[] bytes = bo.toByteArray();
        System.out.println(type.name + " class=" + u.getClass().getSimpleName() + " id=" + u.classId() + " write=" + hex(bytes));
        try{
            Unit back = (Unit)EntityMapping.map(u.classId()).get();
            back.read(new Reads(new DataInputStream(new ByteArrayInputStream(bytes))));
            System.out.println(type.name + " read ok health=" + back.health + " x=" + back.x + " class=" + back.getClass().getSimpleName());
        }catch(Throwable e){
            System.out.println(type.name + " read error " + e);
        }
    }

    public static void main(String[] args){
        Vars.headless = true;
        Vars.content = new ContentLoader();
        UnitCommand.loadAll(); Items.load(); UnitStance.loadAll(); StatusEffects.load(); Liquids.load(); Bullets.load(); UnitTypes.load(); Blocks.load();
        Vars.state = new GameState();
        Vars.world = new World();
        Groups.init();

        for(UnitType t : new UnitType[]{UnitTypes.alpha, UnitTypes.beta, UnitTypes.gamma, UnitTypes.mono, UnitTypes.poly, UnitTypes.nova, UnitTypes.pulsar, UnitTypes.quasar, UnitTypes.oct, UnitTypes.quad, UnitTypes.spiroct, UnitTypes.arkyid, UnitTypes.toxopid, UnitTypes.dagger}){
            probe(t);
        }
    }
}
